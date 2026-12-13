//! Does a mod carry a hero model built before the game moved the camera points?
//!
//! The game update of 2026-10-16 changed the frame of the camera points in every hero model. A skin that replaces a
//! hero model and was compiled before that date still has the old values: with it the camera sits inside the hero
//! and stops following. This module looks at the hero models inside one VPK and says which case it is. It reads
//! the file and changes nothing.

use std::io::{Read, Seek};
use std::path::Path;

use deadloader_source2::camera::{CameraFrame, camera_frame};

use crate::library::{CameraNote, CameraState};
use crate::vpk::{self, VpkError};

/// The largest model that is read. The game's own hero bodies are 4–7 MB; skins seen so far stay under 60 MB.
pub const MAX_MODEL_BYTES: u32 = 256 * 1024 * 1024;

/// Raised whenever the check could answer differently for the same file, so stored answers are computed again.
pub const REVISION: u32 = 1;

/// What one VPK means for the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camera {
    /// At least one hero body has the old camera points: the camera breaks for that hero.
    Old,
    /// Every hero body in the file is built for the current game.
    Current,
    /// There is a hero model that could not be read or whose camera points fit neither case.
    Unknown,
    /// No hero body inside: the file cannot affect the camera this way.
    NoHeroBody,
}

/// The result for one VPK, with the detail the log needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraCheck {
    pub camera: Camera,
    /// Every hero model that mattered or failed, in the VPK's order. Models without camera points are left out.
    pub models: Vec<ModelCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCheck {
    /// The path inside the VPK, e.g. `models/heroes_wip/unicorn/unicorn.vmdl_c`.
    pub path: String,
    pub result: ModelResult,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelResult {
    Old,
    Current,
    /// The camera points disagree with each other or fit neither frame.
    Unclear,
    /// The model could not be read; the text is technical detail for the log.
    Unreadable(String),
}

/// Checks every hero model of a `_dir.vpk`. An error means the VPK itself could not be read.
pub fn check<R: Read + Seek>(r: &mut R) -> Result<CameraCheck, VpkError> {
    let index = vpk::read_index(r)?;
    let mut models = Vec::new();
    for entry in index.entries.iter().filter(|e| is_hero_model(&e.path)) {
        let result = match vpk::read_entry(r, &index, entry, MAX_MODEL_BYTES) {
            Err(error) => ModelResult::Unreadable(error.to_string()),
            Ok(data) => match camera_frame(&data) {
                Ok(CameraFrame::NoPivots) => continue,
                Ok(CameraFrame::Old) => ModelResult::Old,
                Ok(CameraFrame::Current) => ModelResult::Current,
                Ok(CameraFrame::Unclear) => ModelResult::Unclear,
                Err(error) => ModelResult::Unreadable(error.to_string()),
            },
        };
        models.push(ModelCheck {
            path: entry.path.clone(),
            result,
        });
    }
    let has = |wanted: fn(&ModelResult) -> bool| models.iter().any(|m| wanted(&m.result));
    let camera = if has(|r| *r == ModelResult::Old) {
        Camera::Old
    } else if has(|r| matches!(r, ModelResult::Unclear | ModelResult::Unreadable(_))) {
        Camera::Unknown
    } else if models.is_empty() {
        Camera::NoHeroBody
    } else {
        Camera::Current
    };
    Ok(CameraCheck { camera, models })
}

/// The answer for one library file, ready to store, with the detail for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCheck {
    pub note: CameraNote,
    pub models: Vec<ModelCheck>,
    /// Why the VPK itself could not be read, when it could not.
    pub error: Option<String>,
}

/// Checks the library file at `path`. A file that cannot be opened or is not a VPK is an answer too ("unknown"),
/// so it is not looked at again on every pass.
pub fn check_file(path: &Path) -> FileCheck {
    let checked = match std::fs::File::open(path) {
        Ok(file) => check(&mut std::io::BufReader::new(file)).map_err(|e| e.to_string()),
        Err(e) => Err(format!("opening the file failed: {e}")),
    };
    let (state, models, error) = match checked {
        Ok(found) => {
            let state = match found.camera {
                Camera::Old => CameraState::Old,
                Camera::Current => CameraState::Current,
                Camera::Unknown => CameraState::Unknown,
                Camera::NoHeroBody => CameraState::NoHeroBody,
            };
            (state, found.models, None)
        }
        Err(error) => (CameraState::Unknown, Vec::new(), Some(error)),
    };
    FileCheck {
        note: CameraNote {
            rev: REVISION,
            state,
        },
        models,
        error,
    }
}

/// Why a library file was not repaired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairError {
    /// No hero body in the file has the old camera.
    NothingToRepair,
    /// A hero body with the old camera is stored in a way this code does not rewrite.
    Model { path: String, reason: String },
    /// The source VPK could not be read, or the new one could not be put together.
    Vpk(VpkError),
    /// Reading the source or writing the new file failed.
    Io(std::io::ErrorKind),
    /// The file was written, checked again, and still has the old camera.
    NotRepaired,
}

impl std::fmt::Display for RepairError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NothingToRepair => f.write_str("no hero model in the file has the old camera"),
            Self::Model { path, reason } => write!(f, "{path}: {reason}"),
            Self::Vpk(e) => write!(f, "{e}"),
            Self::Io(kind) => write!(f, "{kind}"),
            Self::NotRepaired => f.write_str("the repaired file still has the old camera"),
        }
    }
}

impl std::error::Error for RepairError {}

/// What [`repair_vpk`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repaired {
    /// The hero models that were converted, by their path in the VPK.
    pub models: Vec<String>,
    /// How many camera points were converted in all of them.
    pub points: usize,
    /// What the camera check says about the new file.
    pub note: CameraNote,
    /// Whether the game's own models were at hand to compare with.
    pub with_game: bool,
    /// How many of the points took their rotation from the game's model because they were never in the old frame.
    pub aligned: usize,
}

/// Writes to `dst` a copy of the VPK at `src` in which every hero body with the old camera is converted to the
/// current one. `src` is only read. On any error `dst` is not left behind.
///
/// `game_pak` is the game's own `pak01_dir.vpk`, when the game is installed: the game's copy of each model is the
/// reference for points that were never in the old frame (see `convert_to_current_with`). Without it, or for a
/// model the game does not have, everything is converted as it is.
pub fn repair_vpk(
    src: &Path,
    dst: &Path,
    game_pak: Option<&Path>,
) -> Result<Repaired, RepairError> {
    use deadloader_source2::camera::{attachments, convert_to_current_with};
    let io = |e: std::io::Error| RepairError::Io(e.kind());
    let mut source = std::io::BufReader::new(std::fs::File::open(src).map_err(io)?);
    let index = vpk::read_index(&mut source).map_err(RepairError::Vpk)?;

    // The game's package, when it is there and readable; its directory is read once.
    let game = game_pak.and_then(|pak| {
        let file = std::fs::File::open(pak).ok()?;
        let index = vpk::read_index(&mut std::io::BufReader::new(file)).ok()?;
        Some((pak, index))
    });
    // One mesh of the game's copy of the model at `path`: its attachments are the same in every mesh.
    let games_points = |path: &str| {
        let (pak, index) = game.as_ref()?;
        let entry = index.entries.iter().find(|e| e.path == path)?;
        let model = vpk::read_entry_at(pak, index, entry, MAX_MODEL_BYTES).ok()?;
        attachments(&model).ok()?.into_iter().next()
    };

    let mut converted: Vec<(String, Vec<u8>)> = Vec::new();
    let (mut points, mut aligned) = (0, 0);
    for entry in index.entries.iter().filter(|e| is_hero_model(&e.path)) {
        // A model that cannot be read is not known to be old: it is copied as it is, like every other file.
        let Ok(data) = vpk::read_entry(&mut source, &index, entry, MAX_MODEL_BYTES) else {
            continue;
        };
        if camera_frame(&data) != Ok(CameraFrame::Old) {
            continue;
        }
        let reference = games_points(&entry.path);
        let model = convert_to_current_with(&data, reference.as_deref()).map_err(|e| {
            RepairError::Model {
                path: entry.path.clone(),
                reason: e.to_string(),
            }
        })?;
        points += model.attachments.len();
        aligned += model.aligned.len();
        converted.push((entry.path.clone(), model.model));
    }
    if converted.is_empty() {
        return Err(RepairError::NothingToRepair);
    }

    let replacements: Vec<(&str, &[u8])> = converted
        .iter()
        .map(|(path, data)| (path.as_str(), data.as_slice()))
        .collect();
    let written = (|| {
        let mut out = std::io::BufWriter::new(std::fs::File::create(dst).map_err(io)?);
        vpk::rewrite(&mut source, &replacements, &mut out).map_err(RepairError::Vpk)?;
        let file = out.into_inner().map_err(|e| io(e.into_error()))?;
        file.sync_all().map_err(io)
    })();
    // The same check that called the file old has the last word on the new one.
    let note = written.and_then(|()| match check_file(dst).note {
        note if note.state == CameraState::Old => Err(RepairError::NotRepaired),
        note => Ok(note),
    });
    match note {
        Ok(note) => Ok(Repaired {
            models: converted.into_iter().map(|(path, _)| path).collect(),
            points,
            note,
            with_game: game.is_some(),
            aligned,
        }),
        Err(error) => {
            let _ = std::fs::remove_file(dst);
            Err(error)
        }
    }
}

/// Hero models live under `models/heroes…/` (`heroes_wip`, `heroes_staging`, and whatever comes next).
fn is_hero_model(path: &str) -> bool {
    path.strip_prefix("models/heroes")
        .is_some_and(|rest| rest.contains('/') && rest.ends_with(".vmdl_c"))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use deadloader_source2::camera::{CameraFrame, camera_frame};
    use deadloader_source2::testing::{self as s2, CURRENT_ROTATION, OLD_ROTATION, Point, point};

    use super::*;
    use crate::testing::vpk_with;

    fn body(rotation: [f32; 4]) -> Vec<u8> {
        let pivots: [Point; 2] = [
            point("standing_pivot", "root_motion", rotation),
            point("crouching_pivot", "root_motion", rotation),
        ];
        s2::model(&[&pivots, &pivots])
    }

    fn prop() -> Vec<u8> {
        s2::model(&[&[point("muzzle", "weapon", OLD_ROTATION)]])
    }

    fn check_files(files: &[(&str, &[u8])]) -> CameraCheck {
        check(&mut Cursor::new(vpk_with(files))).expect("readable")
    }

    fn results(check: &CameraCheck) -> Vec<(&str, &ModelResult)> {
        check
            .models
            .iter()
            .map(|m| (m.path.as_str(), &m.result))
            .collect()
    }

    const UNICORN: &str = "models/heroes_wip/unicorn/unicorn.vmdl_c";
    const YAMATO: &str = "models/heroes_staging/yamato_v2/yamato.vmdl_c";

    #[test]
    fn a_skin_built_before_the_update_has_the_old_camera() {
        let checked = check_files(&[
            ("materials/skin.vmat_c", b"not a model"),
            (UNICORN, &body(OLD_ROTATION)),
        ]);
        assert_eq!(checked.camera, Camera::Old);
        assert_eq!(results(&checked), [(UNICORN, &ModelResult::Old)]);
    }

    #[test]
    fn a_skin_built_for_the_current_game_is_current() {
        let checked = check_files(&[(UNICORN, &body(CURRENT_ROTATION))]);
        assert_eq!(checked.camera, Camera::Current);
        assert_eq!(results(&checked), [(UNICORN, &ModelResult::Current)]);
    }

    #[test]
    fn one_old_hero_body_is_enough_whatever_else_is_in_the_file() {
        let checked = check_files(&[
            (UNICORN, &body(CURRENT_ROTATION)),
            ("models/heroes_wip/unicorn/broken.vmdl_c", b"damaged"),
            (YAMATO, &body(OLD_ROTATION)),
        ]);
        assert_eq!(checked.camera, Camera::Old);
        assert_eq!(checked.models.len(), 3);
    }

    #[test]
    fn mods_without_a_hero_body_cannot_affect_the_camera() {
        assert_eq!(check_files(&[]).camera, Camera::NoHeroBody);
        let checked = check_files(&[
            ("sounds/hit.vsnd_c", b"sound"),
            // A model outside the heroes folders is not opened at all.
            ("models/props/crate.vmdl_c", b"damaged"),
            ("models/heroes_other.vmdl_c", b"damaged"),
            // A prop that ships next to a hero has no camera pivots.
            ("models/heroes_wip/unicorn/horn.vmdl_c", &prop()),
        ]);
        assert_eq!(checked.camera, Camera::NoHeroBody);
        assert_eq!(checked.models, []);
    }

    #[test]
    fn a_hero_model_that_cannot_be_read_is_unknown_and_says_why() {
        let checked = check_files(&[(UNICORN, &body(CURRENT_ROTATION)), (YAMATO, b"damaged")]);
        assert_eq!(checked.camera, Camera::Unknown);
        assert_eq!(
            results(&checked),
            [
                (UNICORN, &ModelResult::Current),
                (
                    YAMATO,
                    &ModelResult::Unreadable("not a compiled resource".into())
                ),
            ]
        );
    }

    #[test]
    fn pivots_that_fit_neither_frame_are_unknown() {
        let half_turn = [0.0, 0.0, 1.0, 0.0];
        let checked = check_files(&[(UNICORN, &body(half_turn))]);
        assert_eq!(checked.camera, Camera::Unknown);
        assert_eq!(results(&checked), [(UNICORN, &ModelResult::Unclear)]);
    }

    #[test]
    fn a_model_damaged_inside_the_vpk_is_reported_not_trusted() {
        let mut file = vpk_with(&[(UNICORN, &body(OLD_ROTATION))]);
        let last = file.len() - 1;
        file[last] ^= 0x40;
        let checked = check(&mut Cursor::new(file)).expect("readable");
        assert_eq!(checked.camera, Camera::Unknown);
        assert_eq!(
            results(&checked),
            [(
                UNICORN,
                &ModelResult::Unreadable("the file inside the VPK is damaged".into())
            )]
        );
    }

    #[test]
    fn a_file_that_is_not_a_vpk_is_an_error() {
        assert_eq!(
            check(&mut Cursor::new(b"PK\x03\x04".to_vec())),
            Err(VpkError::NotAVpk)
        );
    }

    fn repair_case(
        name: &str,
        files: &[(&str, &[u8])],
    ) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let dir = crate::testing::temp_dir("camera-repair", name);
        let src = dir.join("source.vpk");
        std::fs::write(&src, vpk_with(files)).expect("written");
        let dst = dir.join("repaired.vpk");
        (dir, src, dst)
    }

    fn files_in(path: &Path) -> Vec<(String, Vec<u8>)> {
        let mut r = std::io::BufReader::new(std::fs::File::open(path).expect("opened"));
        let index = vpk::read_index(&mut r).expect("a valid vpk");
        index
            .entries
            .iter()
            .map(|e| {
                let data = vpk::read_entry(&mut r, &index, e, u32::MAX).expect("a readable entry");
                (e.path.clone(), data)
            })
            .collect()
    }

    #[test]
    fn repairing_converts_the_old_hero_bodies_and_copies_everything_else() {
        let (old, current) = (body(OLD_ROTATION), body(CURRENT_ROTATION));
        let (dir, src, dst) = repair_case(
            "ok",
            &[
                ("materials/skin.vmat_c", b"a material"),
                (UNICORN, &old),
                (YAMATO, &current),
                ("models/heroes_wip/unicorn/horn.vmdl_c", &prop()),
                ("sounds/hit.vsnd_c", b"a sound"),
            ],
        );
        let source_before = std::fs::read(&src).expect("read");
        let repaired = repair_vpk(&src, &dst, None).expect("repaired");
        assert_eq!(repaired.models, [UNICORN]);
        assert_eq!(repaired.points, 2);
        assert_eq!(
            repaired.note,
            CameraNote {
                rev: REVISION,
                state: CameraState::Current
            }
        );
        assert_eq!(
            std::fs::read(&src).expect("read"),
            source_before,
            "the source is only read"
        );

        let (before, after) = (files_in(&src), files_in(&dst));
        assert_eq!(before.len(), after.len());
        for ((path, was), (new_path, is)) in before.iter().zip(&after) {
            assert_eq!(path, new_path);
            if path == UNICORN {
                assert_ne!(was, is);
                assert_eq!(camera_frame(is), Ok(CameraFrame::Current));
            } else {
                assert_eq!(was, is, "{path}");
            }
        }
        assert_eq!(check_file(&dst).note.state, CameraState::Current);
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn the_games_own_model_straightens_points_that_were_never_in_the_old_frame() {
        use deadloader_source2::camera::attachments;
        let odd = [
            0.0,
            -std::f32::consts::FRAC_1_SQRT_2,
            0.0,
            std::f32::consts::FRAC_1_SQRT_2,
        ];
        let old_skin = s2::model(&[&[
            point("standing_pivot", "root_motion", OLD_ROTATION),
            point("crouching_pivot", "root_motion", OLD_ROTATION),
            point("aim", "root_motion", odd),
        ]]);
        let games = s2::model(&[&[
            point("standing_pivot", "root_motion", CURRENT_ROTATION),
            point("crouching_pivot", "root_motion", CURRENT_ROTATION),
            point("aim", "root_motion", CURRENT_ROTATION),
        ]]);
        let (dir, src, dst) = repair_case("game", &[(UNICORN, &old_skin), (YAMATO, &old_skin)]);
        // The game has the first hero's model, in its numbered part, and not the second's.
        let (pak_dir, pak_part) =
            crate::testing::vpk_in_parts(&[("sounds/a.vsnd_c", b"x"), (UNICORN, &games)]);
        let pak = dir.join("pak01_dir.vpk");
        std::fs::write(&pak, pak_dir).expect("written");
        std::fs::write(dir.join("pak01_000.vpk"), pak_part).expect("written");

        let repaired = repair_vpk(&src, &dst, Some(&pak)).expect("repaired");
        assert!(repaired.with_game);
        assert_eq!(repaired.aligned, 1, "the first hero's aim");
        assert_eq!(repaired.points, 6);
        let aim_of = |path: &str| {
            let files = files_in(&dst);
            let model = &files.iter().find(|(p, _)| p == path).expect("the model").1;
            let meshes = attachments(model).expect("readable");
            let aim = meshes[0].iter().find(|a| a.name == "aim").expect("aim");
            aim.influences[0].rotation
        };
        assert_eq!(aim_of(UNICORN), [0.0, 0.0, 0.0, 1.0], "the game's rotation");
        assert_ne!(
            aim_of(YAMATO),
            [0.0, 0.0, 0.0, 1.0],
            "nothing to compare with: converted as it is"
        );

        // A game package that cannot be read is the same as no game: the repair still happens.
        std::fs::remove_file(&dst).expect("removed");
        let no_game = repair_vpk(&src, &dst, Some(&dir.join("gone_dir.vpk"))).expect("repaired");
        assert!(!no_game.with_game);
        assert_eq!(no_game.aligned, 0);
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn a_file_with_nothing_old_in_it_is_not_repaired() {
        let current = body(CURRENT_ROTATION);
        for (name, files) in [
            ("current", vec![(UNICORN, current.as_slice())]),
            ("sounds", vec![("sounds/hit.vsnd_c", &b"a sound"[..])]),
            ("damaged", vec![(UNICORN, &b"damaged"[..])]),
        ] {
            let (dir, src, dst) = repair_case(name, &files);
            assert_eq!(
                repair_vpk(&src, &dst, None),
                Err(RepairError::NothingToRepair),
                "{name}"
            );
            assert!(!dst.exists(), "{name}: nothing is left behind");
            crate::testing::remove_all(&dir);
        }
    }

    #[test]
    fn an_old_body_that_cannot_be_rewritten_stops_the_repair_and_says_which() {
        use deadloader_source2::testing::{Packing, Version};
        let pivots = [point("standing_pivot", "root_motion", OLD_ROTATION)];
        let older_layout = s2::kv3(&s2::mesh(&pivots), Version::V4, Packing::Raw);
        let unsupported = s2::resource(&[(*b"MDAT", &older_layout)]);
        let fine = body(OLD_ROTATION);
        let (dir, src, dst) = repair_case("layout", &[(UNICORN, &fine), (YAMATO, &unsupported)]);
        assert_eq!(
            repair_vpk(&src, &dst, None),
            Err(RepairError::Model {
                path: YAMATO.to_owned(),
                reason: "not supported: rewriting the older KeyValues3 layout".to_owned(),
            })
        );
        assert!(!dst.exists(), "a half-repaired file is not left behind");
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn a_source_that_cannot_be_read_is_an_error() {
        let dir = crate::testing::temp_dir("camera-repair", "missing");
        let dst = dir.join("repaired.vpk");
        assert_eq!(
            repair_vpk(&dir.join("gone.vpk"), &dst, None),
            Err(RepairError::Io(std::io::ErrorKind::NotFound))
        );
        let not_a_vpk = dir.join("zip.vpk");
        std::fs::write(&not_a_vpk, b"PK\x03\x04").expect("written");
        assert_eq!(
            repair_vpk(&not_a_vpk, &dst, None),
            Err(RepairError::Vpk(VpkError::NotAVpk))
        );
        assert!(!dst.exists());
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn a_library_file_gets_a_note_of_this_revision_with_its_detail() {
        let dir = crate::testing::temp_dir("camera", "file");
        let cases = [
            ("old.vpk", UNICORN, body(OLD_ROTATION), CameraState::Old, 1),
            (
                "current.vpk",
                UNICORN,
                body(CURRENT_ROTATION),
                CameraState::Current,
                1,
            ),
            (
                "unknown.vpk",
                UNICORN,
                b"damaged".to_vec(),
                CameraState::Unknown,
                1,
            ),
            (
                "sounds.vpk",
                "sounds/hit.vsnd_c",
                b"sound".to_vec(),
                CameraState::NoHeroBody,
                0,
            ),
        ];
        for (name, inner, data, state, models) in cases {
            let path = dir.join(name);
            std::fs::write(&path, vpk_with(&[(inner, &data)])).expect("written");
            let checked = check_file(&path);
            assert_eq!(
                checked.note,
                CameraNote {
                    rev: REVISION,
                    state
                },
                "{name}"
            );
            assert_eq!(checked.models.len(), models, "{name}");
            assert_eq!(checked.error, None, "{name}");
        }
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_unknown_and_says_why() {
        let dir = crate::testing::temp_dir("camera", "unreadable");
        let unknown = CameraNote {
            rev: REVISION,
            state: CameraState::Unknown,
        };
        let missing = check_file(&dir.join("gone.vpk"));
        assert_eq!(missing.note, unknown);
        assert!(
            missing.error.is_some_and(|e| e.contains("opening")),
            "the reason names the step"
        );

        let path = dir.join("zip.vpk");
        std::fs::write(&path, b"PK\x03\x04").expect("written");
        let not_a_vpk = check_file(&path);
        assert_eq!(not_a_vpk.note, unknown);
        assert_eq!(not_a_vpk.error.as_deref(), Some("not a VPK file"));
        crate::testing::remove_all(&dir);
    }

    #[test]
    fn hero_models_are_recognised_by_their_folder() {
        for path in [
            UNICORN,
            YAMATO,
            "models/heroes/haze/haze.vmdl_c",
            "models/heroes_v9/a/b/c.vmdl_c",
        ] {
            assert!(is_hero_model(path), "{path}");
        }
        for path in [
            "models/heroes_wip/unicorn/unicorn.vmat_c",
            "models/heroes.vmdl_c",
            "models/props/heroes/statue.vmdl_c",
            "heroes_wip/unicorn/unicorn.vmdl_c",
            "models/heroes_wip/unicorn/unicorn.vmdl_c.bak",
        ] {
            assert!(!is_hero_model(path), "{path}");
        }
    }

    /// Runs only where the game is installed: `DEADLOADER_TEST_GAME_PAK` names the game's `pak01_dir.vpk`.
    /// It is the guard against the game changing the format again: every hero body the game ships must still be
    /// readable, and the bodies must be in the frame this code calls current.
    #[test]
    fn the_installed_games_hero_bodies_read_as_current() {
        let Some(pak) = std::env::var_os("DEADLOADER_TEST_GAME_PAK") else {
            return;
        };
        let pak = std::path::PathBuf::from(pak);
        let index = vpk::read_index(&mut std::io::BufReader::new(
            std::fs::File::open(&pak).expect("readable"),
        ))
        .expect("readable");
        let (mut current, mut old, mut none, mut failed) = (0, Vec::new(), 0, Vec::new());
        for entry in index.entries.iter().filter(|e| is_hero_model(&e.path)) {
            // The game keeps its data in numbered parts next to the directory file.
            let part = pak
                .to_str()
                .expect("readable")
                .replace("_dir.vpk", &format!("_{:03}.vpk", entry.archive_index));
            let mut data = vec![0; entry.length as usize];
            let mut file = std::fs::File::open(part).expect("readable");
            file.seek(std::io::SeekFrom::Start(u64::from(entry.offset)))
                .expect("readable");
            file.read_exact(&mut data).expect("readable");
            assert_eq!(vpk::crc32(&data), entry.crc32, "{}", entry.path);
            match camera_frame(&data) {
                Ok(CameraFrame::Current) => current += 1,
                Ok(CameraFrame::Old) => old.push(entry.path.clone()),
                Ok(CameraFrame::NoPivots) => none += 1,
                Ok(CameraFrame::Unclear) => failed.push(format!("{}: unclear", entry.path)),
                Err(error) => failed.push(format!("{}: {error}", entry.path)),
            }
        }
        println!("current {current}, old {old:?}, without pivots {none}");
        assert_eq!(failed, Vec::<String>::new());
        // The game still ships a leftover or two in the old frame (an unused earlier body of a hero).
        assert!(
            current >= 30 && old.len() * 10 < current,
            "current {current}, old {old:?}"
        );
    }
}
