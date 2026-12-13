//! Which frame the camera points of a hero model are in.
//!
//! The game update of 2026-10-16 changed how every attachment on the `root_motion` bone is expressed. A model
//! compiled before it has its camera pivots turned 120° away from where the game now expects them, and the
//! third-person camera ends up inside the hero. The two pivots are enough to tell: every hero body has them, and
//! nothing else does.

use crate::kv3::{self, Limits, Node, Slot};
use crate::{Error, resource};

const MESH_BLOCK: [u8; 4] = *b"MDAT";
const ROOT_BONE: &str = "root_motion";
const PIVOTS: [&str; 2] = ["standing_pivot", "crouching_pivot"];

/// The pivots' rotation (x, y, z, w) before the update, and since.
const OLD: [f64; 4] = [-0.5, -0.5, -0.5, 0.5];
const CURRENT: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
/// How far a pivot may be turned from a frame and still count as that frame. The two frames are 120° apart; what
/// authors and exporters add is a fraction of a degree, a deliberate camera tilt a few degrees.
pub const TOLERANCE_DEGREES: f64 = 30.0;

/// What the camera pivots of a model say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraFrame {
    /// Built before the update: the game will put the camera in the wrong place.
    Old,
    /// Built for the current game.
    Current,
    /// The pivots disagree with each other or match neither frame.
    Unclear,
    /// No camera pivots on `root_motion`: not a hero body (a prop, an ability, a weapon).
    NoPivots,
}

/// Reads every mesh of a compiled model (each level of detail carries its own copy of the points).
pub fn camera_frame(model: &[u8]) -> Result<CameraFrame, Error> {
    camera_frame_with(model, Limits::default())
}

pub fn camera_frame_with(model: &[u8], limits: Limits) -> Result<CameraFrame, Error> {
    let (mut old, mut current, mut other) = (0, 0, 0);
    for block in resource::blocks(model)? {
        if block.kind != MESH_BLOCK {
            continue;
        }
        let mesh = kv3::decode_with(block.data, limits)?;
        let Some(attachments) = mesh.root().get("m_attachments") else {
            continue;
        };
        for rotation in attachments.items().filter_map(pivot_rotation) {
            if degrees_between(rotation, OLD) <= TOLERANCE_DEGREES {
                old += 1;
            } else if degrees_between(rotation, CURRENT) <= TOLERANCE_DEGREES {
                current += 1;
            } else {
                other += 1;
            }
        }
    }
    Ok(match (old, current, other) {
        (0, 0, 0) => CameraFrame::NoPivots,
        (_, 0, 0) => CameraFrame::Old,
        (0, _, 0) => CameraFrame::Current,
        _ => CameraFrame::Unclear,
    })
}

/// One attachment of a mesh: a named point with up to three bones it hangs on.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    pub name: String,
    /// The influences in use, in the model's order.
    pub influences: Vec<Influence>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Influence {
    pub bone: String,
    /// x, y, z, w.
    pub rotation: [f64; 4],
    pub offset: [f64; 3],
}

/// The attachments of every mesh of a model, mesh by mesh. Attachments whose data does not have the usual shape
/// are left out.
pub fn attachments(model: &[u8]) -> Result<Vec<Vec<Attachment>>, Error> {
    let mut meshes = Vec::new();
    for block in resource::blocks(model)? {
        if block.kind != MESH_BLOCK {
            continue;
        }
        let mesh = kv3::decode(block.data)?;
        let list = mesh.root().get("m_attachments");
        meshes.push(
            list.into_iter()
                .flat_map(Node::items)
                .filter_map(|attachment| {
                    let influences = influences(attachment)?
                        .into_iter()
                        .map(|i| {
                            Some(Influence {
                                bone: i.bone.to_owned(),
                                rotation: numbers(i.rotation)?,
                                offset: numbers(i.offset)?,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?;
                    Some(Attachment {
                        name: attachment.get("key")?.as_str()?.to_owned(),
                        influences,
                    })
                })
                .collect(),
        );
    }
    Ok(meshes)
}

/// One influence of an attachment as it sits in the mesh data.
struct RawInfluence<'a> {
    bone: &'a str,
    rotation: Node<'a>,
    offset: Node<'a>,
}

/// The influences an attachment uses (`m_nInfluences` of them; all that are there when the count is missing).
fn influences(attachment: Node<'_>) -> Option<Vec<RawInfluence<'_>>> {
    let value = attachment.get("value")?;
    let names = value.get("m_influenceNames")?;
    let rotations = value.get("m_vInfluenceRotations")?;
    let offsets = value.get("m_vInfluenceOffsets")?;
    let used = value
        .get("m_nInfluences")
        .and_then(Node::as_u64)
        .map_or(usize::MAX, |n| usize::try_from(n).unwrap_or(usize::MAX));
    names
        .items()
        .zip(rotations.items())
        .zip(offsets.items())
        .take(used)
        .map(|((name, rotation), offset)| {
            Some(RawInfluence {
                bone: name.as_str()?,
                rotation,
                offset,
            })
        })
        .collect()
}

fn numbers<const N: usize>(vector: Node<'_>) -> Option<[f64; N]> {
    let mut out = [0.0; N];
    let mut parts = vector.items();
    for slot in &mut out {
        *slot = parts.next()?.as_f64()?;
    }
    parts.next().is_none().then_some(out)
}

/// Why a model was not converted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertError {
    /// Only a model whose pivots are all in the old frame is converted; this is what its pivots say instead.
    NotOld(CameraFrame),
    /// The model could not be read.
    Read(Error),
    /// The model was read, but its attachments are stored in a way this code does not rewrite.
    Layout(&'static str),
}

impl std::fmt::Display for ConvertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotOld(frame) => {
                write!(f, "the camera points are not in the old frame ({frame:?})")
            }
            Self::Read(error) => write!(f, "{error}"),
            Self::Layout(what) => write!(f, "not supported: {what}"),
        }
    }
}

impl std::error::Error for ConvertError {}

/// A model after [`convert_to_current`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converted {
    pub model: Vec<u8>,
    /// Meshes that were rewritten.
    pub meshes: usize,
    /// Names of the attachments that were converted, each once, in the model's order.
    pub attachments: Vec<String>,
    /// Of those, the ones whose rotation was taken from the reference model instead (see
    /// [`convert_to_current_with`]).
    pub aligned: Vec<String>,
}

/// Re-expresses every attachment on `root_motion` of an old-camera model in the frame the game uses since
/// 2026-10-16. The author's own values are converted, not replaced: a camera the author moved stays moved.
/// Nothing else in the model changes, except that the rewritten mesh data is stored uncompressed.
pub fn convert_to_current(model: &[u8]) -> Result<Converted, ConvertError> {
    convert_to_current_with(model, None)
}

/// [`convert_to_current`] with the game's own copy of the model at hand: `reference` holds the attachments of one
/// of its meshes. Some skins carry points on `root_motion` that were never in the old frame (an `aim` or `zipline`
/// turned a quarter away from the game's, which the game did not mind before the update). Converting those gives
/// nonsense, so a converted rotation that is further than [`TOLERANCE_DEGREES`] from the game's rotation of the
/// same point is replaced by the game's. Offsets are always the author's own, converted.
pub fn convert_to_current_with(
    model: &[u8],
    reference: Option<&[Attachment]>,
) -> Result<Converted, ConvertError> {
    match camera_frame(model).map_err(ConvertError::Read)? {
        CameraFrame::Old => {}
        other => return Err(ConvertError::NotOld(other)),
    }
    let not_floats = ConvertError::Layout("attachment values are not stored as 32-bit floats");
    let blocks = resource::blocks(model).map_err(ConvertError::Read)?;
    let mut rewritten: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut aligned: Vec<String> = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if block.kind != MESH_BLOCK {
            continue;
        }
        let mut mesh = kv3::unpack(block.data, Limits::default()).map_err(ConvertError::Read)?;
        let mut edits: Vec<(Slot, f32)> = Vec::new();
        let list = mesh.document().root().get("m_attachments");
        for attachment in list.into_iter().flat_map(Node::items) {
            let Some(found) = influences(attachment) else {
                continue;
            };
            let name = attachment.get("key").and_then(Node::as_str);
            // The game's rotation of the same point, where the game has it on the same bone.
            let in_game = reference
                .into_iter()
                .flatten()
                .find(|a| Some(a.name.as_str()) == name)
                .and_then(|a| a.influences.iter().find(|i| i.bone == ROOT_BONE))
                .map(|i| i.rotation);
            let mut converted = false;
            for influence in found.iter().filter(|i| i.bone == ROOT_BONE) {
                let rotation = stored::<4>(influence.rotation).ok_or(not_floats)?;
                let offset = stored::<3>(influence.offset).ok_or(not_floats)?;
                let [x, y, z, w] = rotation.map(|(_, value)| f64::from(value));
                // The old frame is the current one turned by (0.5, 0.5, 0.5, 0.5), a third of a turn about the
                // diagonal: the rotation is multiplied by it from the left …
                let mut turned = [
                    0.5 * (x + w + z - y),
                    0.5 * (y - z + w + x),
                    0.5 * (z + y - x + w),
                    0.5 * (w - x - y - z),
                ];
                // A point that was not in the old frame to begin with: the game's own rotation is the safe one.
                if let Some(game) = in_game
                    && degrees_between(turned, game) > TOLERANCE_DEGREES
                {
                    turned = game;
                    if let Some(name) = name
                        && !aligned.iter().any(|known| known == name)
                    {
                        aligned.push(name.to_owned());
                    }
                }
                for ((slot, _), value) in rotation.iter().zip(turned) {
                    edits.push((*slot, value as f32));
                }
                // … and the offset is turned by it, which only renames the axes: (x, y, z) becomes (z, x, y).
                let [(sx, vx), (sy, vy), (sz, vz)] = offset;
                edits.extend([(sx, vz), (sy, vx), (sz, vy)]);
                converted = true;
            }
            if converted
                && let Some(name) = name
                && !names.iter().any(|known| known == name)
            {
                names.push(name.to_owned());
            }
        }
        if edits.is_empty() {
            continue;
        }
        for (slot, value) in edits {
            mesh.set_f32(slot, value).map_err(ConvertError::Read)?;
        }
        rewritten.push((index, mesh.into_block().map_err(ConvertError::Read)?));
    }
    let replacements: Vec<(usize, &[u8])> = rewritten
        .iter()
        .map(|(index, data)| (*index, data.as_slice()))
        .collect();
    let converted = resource::replace_blocks(model, &replacements).map_err(ConvertError::Read)?;
    // The proof that the conversion did what it is for: the same check that called the model old.
    if camera_frame(&converted) != Ok(CameraFrame::Current) {
        return Err(ConvertError::Layout(
            "the converted pivots are not in the current frame",
        ));
    }
    Ok(Converted {
        model: converted,
        meshes: rewritten.len(),
        attachments: names,
        aligned,
    })
}

/// The values of a vector with where each is stored, when all `N` of them are 32-bit floats.
fn stored<const N: usize>(vector: Node<'_>) -> Option<[(Slot, f32); N]> {
    let mut parts = vector.items();
    let mut out = Vec::with_capacity(N);
    for _ in 0..N {
        let part = parts.next()?;
        out.push((part.f32_slot()?, part.as_f64()? as f32));
    }
    if parts.next().is_some() {
        return None;
    }
    out.try_into().ok()
}

/// The rotation of an attachment's first influence, when the attachment is a camera pivot on `root_motion`.
/// A pivot whose rotation cannot be read counts as one that matches no frame.
fn pivot_rotation(attachment: Node<'_>) -> Option<[f64; 4]> {
    let name = attachment.get("key")?.as_str()?;
    if !PIVOTS.contains(&name) {
        return None;
    }
    let value = attachment.get("value")?;
    if value.get("m_influenceNames")?.first()?.as_str()? != ROOT_BONE {
        return None;
    }
    let unreadable = [0.0; 4];
    let Some(first) = value.get("m_vInfluenceRotations").and_then(Node::first) else {
        return Some(unreadable);
    };
    let mut rotation = [0.0; 4];
    let mut parts = first.items();
    for slot in &mut rotation {
        match parts.next().and_then(Node::as_f64) {
            Some(part) => *slot = part,
            None => return Some(unreadable),
        }
    }
    Some(rotation)
}

/// The angle between two rotations given as quaternions; 180 when either is not a rotation at all.
fn degrees_between(a: [f64; 4], b: [f64; 4]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norms =
        a.iter().map(|x| x * x).sum::<f64>().sqrt() * b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if !norms.is_finite() || norms < 1e-9 || !dot.is_finite() {
        return 180.0;
    }
    // A quaternion and its negative are the same rotation.
    2.0 * (dot.abs() / norms).min(1.0).acos().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        self, CURRENT_ROTATION, OLD_ROTATION, Packing, Point, Tv, Version, point,
    };

    fn pivots(rotation: [f32; 4]) -> [Point; 2] {
        [
            point("standing_pivot", "root_motion", rotation),
            point("crouching_pivot", "root_motion", rotation),
        ]
    }

    fn frame(meshes: &[&[Point]]) -> CameraFrame {
        camera_frame(&testing::model(meshes)).expect("a readable model")
    }

    /// A rotation of `degrees` about the vertical axis.
    fn yaw(degrees: f32) -> [f32; 4] {
        let half = (degrees / 2.0).to_radians();
        [0.0, 0.0, half.sin(), half.cos()]
    }

    /// The old frame with a further turn of `degrees` on top.
    fn old_with_yaw(degrees: f32) -> [f32; 4] {
        let ([ax, ay, az, aw], [bx, by, bz, bw]) = (OLD_ROTATION, yaw(degrees));
        [
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ]
    }

    /// Sine and cosine of 45°: the parts of a quarter turn as a quaternion.
    const QUARTER_TURN_PART: f32 = std::f32::consts::FRAC_1_SQRT_2;

    fn close(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
    }

    fn named<'a>(mesh: &'a [Attachment], name: &str) -> &'a Attachment {
        mesh.iter()
            .find(|a| a.name == name)
            .expect("the attachment")
    }

    fn convert(model: &[u8]) -> Converted {
        convert_to_current(model).expect("converted")
    }

    #[test]
    fn an_old_model_is_converted_to_the_current_frame_in_every_mesh() {
        let model = testing::model(&[&pivots(OLD_ROTATION), &pivots(OLD_ROTATION)]);
        let converted = convert(&model);
        assert_eq!(converted.meshes, 2);
        assert_eq!(converted.attachments, ["standing_pivot", "crouching_pivot"]);
        assert_eq!(camera_frame(&converted.model), Ok(CameraFrame::Current));

        let meshes = attachments(&converted.model).expect("readable");
        assert_eq!(meshes.len(), 2);
        for mesh in &meshes {
            for name in PIVOTS {
                let pivot = &named(mesh, name).influences[0];
                assert_eq!(
                    pivot.rotation,
                    [0.0, 0.0, 0.0, 1.0],
                    "exactly the game's value"
                );
                assert_eq!(
                    pivot.offset,
                    [0.0, 0.0, 94.0],
                    "the height moves to the third axis"
                );
            }
        }
    }

    #[test]
    fn the_authors_own_camera_is_converted_not_replaced() {
        let mut tilted = pivots(old_with_yaw(10.0));
        tilted[0].offset = [3.0, 101.5, -2.0];
        let converted = convert(&testing::model(&[&tilted]));
        let meshes = attachments(&converted.model).expect("readable");
        let standing = &named(&meshes[0], "standing_pivot").influences[0];
        let want: Vec<f64> = yaw(10.0).iter().map(|x| f64::from(*x)).collect();
        assert!(close(&standing.rotation, &want), "{:?}", standing.rotation);
        assert_eq!(standing.offset, [-2.0, 3.0, 101.5]);
    }

    #[test]
    fn every_point_on_root_motion_is_converted_and_points_on_other_bones_are_left_alone() {
        let mut aim = point(
            "aim",
            "root_motion",
            [0.0, -QUARTER_TURN_PART, 0.0, QUARTER_TURN_PART],
        );
        aim.offset = [0.5, 58.0, -0.25];
        let hand = point("weapon_hand", "hand_R", OLD_ROTATION);
        let mut points = pivots(OLD_ROTATION).to_vec();
        points.extend([aim, hand]);
        let model = testing::model(&[&points]);
        let before = attachments(&model).expect("readable");
        let converted = convert(&model);
        let after = attachments(&converted.model).expect("readable");

        assert_eq!(
            converted.attachments,
            ["standing_pivot", "crouching_pivot", "aim"]
        );
        assert_eq!(
            named(&after[0], "weapon_hand"),
            named(&before[0], "weapon_hand")
        );
        let aim = &named(&after[0], "aim").influences[0];
        assert_eq!(aim.offset, [-0.25, 0.5, 58.0]);
        // (0.5, 0.5, 0.5, 0.5) times the old value.
        assert!(
            close(
                &aim.rotation,
                &[
                    f64::from(QUARTER_TURN_PART),
                    0.0,
                    0.0,
                    f64::from(QUARTER_TURN_PART)
                ]
            ),
            "{:?}",
            aim.rotation
        );
    }

    #[test]
    fn each_influence_on_root_motion_is_converted_and_only_those() {
        let mut both = point("zipline", "root_motion", OLD_ROTATION);
        both.second = Some(("root_motion", OLD_ROTATION, [1.0, 2.0, 3.0]));
        let mut mixed = point("lean", "root_motion", OLD_ROTATION);
        mixed.second = Some(("spine_2", OLD_ROTATION, [1.0, 2.0, 3.0]));
        let mut points = pivots(OLD_ROTATION).to_vec();
        points.extend([both, mixed]);
        let converted = convert(&testing::model(&[&points]));
        let after = attachments(&converted.model).expect("readable");

        let both = named(&after[0], "zipline");
        assert_eq!(both.influences.len(), 2);
        assert_eq!(both.influences[1].rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(both.influences[1].offset, [3.0, 1.0, 2.0]);
        let mixed = named(&after[0], "lean");
        assert_eq!(mixed.influences[0].rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(mixed.influences[1].bone, "spine_2");
        assert_eq!(mixed.influences[1].rotation, [-0.5, -0.5, -0.5, 0.5]);
        assert_eq!(mixed.influences[1].offset, [1.0, 2.0, 3.0]);
    }

    fn reference_point(name: &str, bone: &str, rotation: [f64; 4]) -> Attachment {
        Attachment {
            name: name.to_owned(),
            influences: vec![Influence {
                bone: bone.to_owned(),
                rotation,
                offset: [7.0, 7.0, 7.0],
            }],
        }
    }

    #[test]
    fn a_point_that_was_never_in_the_old_frame_takes_the_games_rotation_and_keeps_its_own_place() {
        // The quarter turn some skins carry on `aim` and `zipline`: converted, it is a quarter turn off the game's.
        let odd = [0.0, -QUARTER_TURN_PART, 0.0, QUARTER_TURN_PART];
        let mut aim = point("aim", "root_motion", odd);
        aim.offset = [0.5, 58.0, -0.25];
        let mut points = pivots(old_with_yaw(10.0)).to_vec();
        points.extend([
            aim,
            point("zipline", "root_motion", odd),
            point("mod_only", "root_motion", odd),
            point("lean", "root_motion", OLD_ROTATION),
        ]);
        let game = [
            reference_point("standing_pivot", "root_motion", [0.0, 0.0, 0.0, 1.0]),
            reference_point("aim", "root_motion", [0.0, 0.0, 0.0, 1.0]),
            // The game hangs this one on another bone: nothing to compare with.
            reference_point("zipline", "spine_0", [0.0, 0.0, 0.0, 1.0]),
            reference_point("lean", "root_motion", [0.0, 0.0, 0.0, 1.0]),
        ];
        let model = testing::model(&[&points, &points]);
        let converted = convert_to_current_with(&model, Some(&game)).expect("converted");
        assert_eq!(converted.aligned, ["aim"]);
        assert_eq!(converted.attachments.len(), 6);

        let quarter = [
            f64::from(QUARTER_TURN_PART),
            0.0,
            0.0,
            f64::from(QUARTER_TURN_PART),
        ];
        for mesh in attachments(&converted.model).expect("readable") {
            let aim = &named(&mesh, "aim").influences[0];
            assert_eq!(aim.rotation, [0.0, 0.0, 0.0, 1.0], "the game's rotation");
            assert_eq!(
                aim.offset,
                [-0.25, 0.5, 58.0],
                "the author's place, converted"
            );
            // The author's tilted camera is within the tolerance of the game's: it stays the author's.
            let standing = &named(&mesh, "standing_pivot").influences[0];
            let tilt: Vec<f64> = yaw(10.0).iter().map(|x| f64::from(*x)).collect();
            assert!(close(&standing.rotation, &tilt), "{:?}", standing.rotation);
            // Nothing in the game to compare with: converted like everything else.
            for name in ["zipline", "mod_only"] {
                let rotation = named(&mesh, name).influences[0].rotation;
                assert!(close(&rotation, &quarter), "{name}: {rotation:?}");
            }
            assert_eq!(
                named(&mesh, "lean").influences[0].rotation,
                [0.0, 0.0, 0.0, 1.0]
            );
        }
        // Without the game's model everything is converted.
        let alone = convert(&model);
        assert_eq!(alone.aligned, Vec::<String>::new());
        let mesh = &attachments(&alone.model).expect("readable")[0];
        assert!(close(&named(mesh, "aim").influences[0].rotation, &quarter));
    }

    #[test]
    fn nothing_but_the_mesh_blocks_changes() {
        let model = testing::model(&[&pivots(OLD_ROTATION)]);
        let converted = convert(&model);
        let before = resource::blocks(&model).expect("a valid resource");
        let after = resource::blocks(&converted.model).expect("a valid resource");
        assert_eq!(before.len(), after.len());
        for (was, is) in before.iter().zip(&after) {
            assert_eq!(was.kind, is.kind);
            if was.kind != MESH_BLOCK {
                assert_eq!(was.data, is.data);
            }
        }
    }

    #[test]
    fn only_a_model_with_the_old_camera_is_converted() {
        for (points, frame) in [
            (pivots(CURRENT_ROTATION).to_vec(), CameraFrame::Current),
            (pivots(yaw(60.0)).to_vec(), CameraFrame::Unclear),
            (
                vec![point("aim", "root_motion", OLD_ROTATION)],
                CameraFrame::NoPivots,
            ),
            (
                vec![
                    point("standing_pivot", "root_motion", OLD_ROTATION),
                    point("crouching_pivot", "root_motion", CURRENT_ROTATION),
                ],
                CameraFrame::Unclear,
            ),
        ] {
            let model = testing::model(&[&points]);
            assert_eq!(convert_to_current(&model), Err(ConvertError::NotOld(frame)));
        }
        // A converted model is current: converting it again is refused, so nothing is ever converted twice.
        let once = convert(&testing::model(&[&pivots(OLD_ROTATION)]));
        assert_eq!(
            convert_to_current(&once.model),
            Err(ConvertError::NotOld(CameraFrame::Current))
        );
    }

    #[test]
    fn a_model_that_cannot_be_read_or_rewritten_is_refused_with_the_reason() {
        assert_eq!(
            convert_to_current(b"not a model"),
            Err(ConvertError::Read(Error::NotAResource))
        );

        // The older layout of the mesh data is read but not rewritten.
        let old_layout = testing::kv3(
            &testing::mesh(&pivots(OLD_ROTATION)),
            Version::V4,
            Packing::Raw,
        );
        let file = testing::resource(&[(*b"MDAT", &old_layout)]);
        assert_eq!(
            convert_to_current(&file),
            Err(ConvertError::Read(Error::Unsupported(
                "rewriting the older KeyValues3 layout"
            )))
        );

        // Values stored as 64-bit numbers: the game's tools never write them so, and this code does not guess.
        let wide = |v: &[f64]| Tv::TypedShort(v.iter().map(|x| Tv::F64(*x)).collect());
        let mesh = Tv::Object(vec![(
            "m_attachments",
            Tv::Array(vec![Tv::Object(vec![
                ("key", Tv::Str("standing_pivot")),
                (
                    "value",
                    Tv::Object(vec![
                        ("m_influenceNames", Tv::Array(vec![Tv::Str("root_motion")])),
                        (
                            "m_vInfluenceRotations",
                            Tv::Array(vec![wide(&[-0.5, -0.5, -0.5, 0.5])]),
                        ),
                        (
                            "m_vInfluenceOffsets",
                            Tv::Array(vec![wide(&[0.0, 94.0, 0.0])]),
                        ),
                        ("m_nInfluences", Tv::U8(1)),
                    ]),
                ),
            ])]),
        )]);
        let block = testing::kv3(&mesh, Version::V5, Packing::Lz4);
        let file = testing::resource(&[(*b"MDAT", &block)]);
        assert_eq!(camera_frame(&file), Ok(CameraFrame::Old));
        assert_eq!(
            convert_to_current(&file),
            Err(ConvertError::Layout(
                "attachment values are not stored as 32-bit floats"
            ))
        );
    }

    #[test]
    fn a_model_built_before_the_update_has_the_old_camera() {
        assert_eq!(
            frame(&[&pivots(OLD_ROTATION), &pivots(OLD_ROTATION)]),
            CameraFrame::Old
        );
    }

    #[test]
    fn a_model_built_for_the_current_game_is_current() {
        assert_eq!(frame(&[&pivots(CURRENT_ROTATION)]), CameraFrame::Current);
    }

    #[test]
    fn exporter_noise_and_a_negated_quaternion_do_not_change_the_answer() {
        let noisy = [-0.499_999_7, -0.500_000_3, -0.499_871, 0.500_128];
        assert_eq!(frame(&[&pivots(noisy)]), CameraFrame::Old);
        assert_eq!(frame(&[&pivots([0.5, 0.5, 0.5, -0.5])]), CameraFrame::Old);
        assert_eq!(
            frame(&[&pivots([0.0, 0.0, 0.0, -1.0])]),
            CameraFrame::Current
        );
    }

    #[test]
    fn a_camera_the_author_tilted_still_belongs_to_its_frame() {
        assert_eq!(frame(&[&pivots(yaw(10.0))]), CameraFrame::Current);
        assert_eq!(frame(&[&pivots(yaw(29.0))]), CameraFrame::Current);
        assert_eq!(frame(&[&pivots(old_with_yaw(10.0))]), CameraFrame::Old);
        assert_eq!(frame(&[&pivots(old_with_yaw(29.0))]), CameraFrame::Old);
    }

    #[test]
    fn a_pivot_in_neither_frame_is_unclear() {
        assert_eq!(frame(&[&pivots(yaw(60.0))]), CameraFrame::Unclear);
        assert_eq!(frame(&[&pivots([0.0; 4])]), CameraFrame::Unclear);
        assert_eq!(
            frame(&[&pivots([f32::NAN, 0.0, 0.0, 1.0])]),
            CameraFrame::Unclear
        );
    }

    #[test]
    fn pivots_that_disagree_are_unclear() {
        let split = [
            point("standing_pivot", "root_motion", OLD_ROTATION),
            point("crouching_pivot", "root_motion", CURRENT_ROTATION),
        ];
        assert_eq!(frame(&[&split]), CameraFrame::Unclear);
        // The same when the meshes of one model disagree.
        assert_eq!(
            frame(&[&pivots(OLD_ROTATION), &pivots(CURRENT_ROTATION)]),
            CameraFrame::Unclear
        );
    }

    #[test]
    fn one_pivot_is_enough() {
        let standing = [point("standing_pivot", "root_motion", OLD_ROTATION)];
        assert_eq!(frame(&[&standing]), CameraFrame::Old);
    }

    #[test]
    fn only_the_pivots_on_root_motion_count() {
        let others = [
            // Other points on root_motion were re-framed too, but authors move them freely; they are not asked.
            point("aim", "root_motion", OLD_ROTATION),
            // A point with a pivot's name on another bone did not change with the update.
            point("standing_pivot", "pelvis", OLD_ROTATION),
            point("muzzle", "weapon", OLD_ROTATION),
        ];
        assert_eq!(frame(&[&others]), CameraFrame::NoPivots);

        let mut with_pivots = others.to_vec();
        with_pivots.extend(pivots(CURRENT_ROTATION));
        assert_eq!(frame(&[&with_pivots]), CameraFrame::Current);
    }

    #[test]
    fn a_model_without_attachments_or_meshes_has_no_pivots() {
        assert_eq!(frame(&[&[]]), CameraFrame::NoPivots);
        assert_eq!(frame(&[]), CameraFrame::NoPivots);
        let bare = testing::kv3(
            &Tv::Object(vec![("_class", Tv::Str("CRenderMesh"))]),
            Version::V4,
            Packing::Raw,
        );
        let file = testing::resource(&[(*b"MDAT", &bare)]);
        assert_eq!(camera_frame(&file), Ok(CameraFrame::NoPivots));
    }

    #[test]
    fn every_layout_of_the_mesh_data_is_read() {
        for version in [Version::V4, Version::V5] {
            for packing in [Packing::Raw, Packing::Lz4] {
                let mesh = testing::kv3(&testing::mesh(&pivots(OLD_ROTATION)), version, packing);
                let file = testing::resource(&[(*b"MDAT", &mesh)]);
                assert_eq!(
                    camera_frame(&file),
                    Ok(CameraFrame::Old),
                    "{version:?} {packing:?}"
                );
            }
        }
    }

    #[test]
    fn a_pivot_whose_rotation_is_missing_is_unclear_not_ignored() {
        let pivot = |value: Vec<(&'static str, Tv)>| {
            let mesh = Tv::Object(vec![(
                "m_attachments",
                Tv::Array(vec![Tv::Object(vec![
                    ("key", Tv::Str("standing_pivot")),
                    ("value", Tv::Object(value)),
                ])]),
            )]);
            let block = testing::kv3(&mesh, Version::V5, Packing::Raw);
            camera_frame(&testing::resource(&[(*b"MDAT", &block)]))
        };
        let bone = || ("m_influenceNames", Tv::Array(vec![Tv::Str("root_motion")]));
        assert_eq!(pivot(vec![bone()]), Ok(CameraFrame::Unclear));
        let three = Tv::Array(vec![Tv::TypedAux(vec![Tv::F32(0.0); 3])]);
        assert_eq!(
            pivot(vec![bone(), ("m_vInfluenceRotations", three)]),
            Ok(CameraFrame::Unclear)
        );
        let text = Tv::Array(vec![Tv::Array(vec![Tv::Str("x"); 4])]);
        assert_eq!(
            pivot(vec![bone(), ("m_vInfluenceRotations", text)]),
            Ok(CameraFrame::Unclear)
        );
        // Without a bone it is not a root_motion pivot at all.
        assert_eq!(pivot(vec![]), Ok(CameraFrame::NoPivots));
    }

    #[test]
    fn a_file_that_is_not_a_model_or_a_mesh_that_cannot_be_read_is_an_error() {
        assert_eq!(camera_frame(b"not a model"), Err(Error::NotAResource));
        let file = testing::resource(&[(*b"MDAT", b"not kv3 at all")]);
        assert_eq!(camera_frame(&file), Err(Error::NotKv3));

        let mut zstd = testing::kv3(
            &testing::mesh(&pivots(OLD_ROTATION)),
            Version::V5,
            Packing::Raw,
        );
        zstd[20] = 2;
        let file = testing::resource(&[(*b"MDAT", &zstd)]);
        assert_eq!(
            camera_frame(&file),
            Err(Error::Unsupported("Zstandard compression"))
        );
    }

    #[test]
    fn blocks_that_are_not_meshes_are_not_read() {
        let mesh = testing::kv3(
            &testing::mesh(&pivots(CURRENT_ROTATION)),
            Version::V5,
            Packing::Lz4,
        );
        let file = testing::resource(&[(*b"DATA", b"garbage"), (*b"MDAT", &mesh), (*b"PHYS", b"")]);
        assert_eq!(camera_frame(&file), Ok(CameraFrame::Current));
    }

    #[test]
    fn the_limits_reach_the_mesh_reader() {
        let limits = Limits {
            values: 5,
            ..Limits::default()
        };
        let file = testing::model(&[&pivots(OLD_ROTATION)]);
        assert_eq!(
            camera_frame_with(&file, limits),
            Err(Error::TooLarge("values in a block"))
        );
    }

    #[test]
    fn no_damaged_model_panics() {
        let file = testing::model(&[&pivots(OLD_ROTATION), &pivots(OLD_ROTATION)]);
        for len in 0..file.len() {
            let _ = camera_frame(&file[..len]);
        }
        for at in 0..file.len() {
            for change in [0x01u8, 0x80, 0xFF] {
                let mut damaged = file.clone();
                damaged[at] ^= change;
                let _ = camera_frame(&damaged);
            }
        }
    }
}
