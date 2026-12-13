//! Which frame the camera points of a hero model are in.
//!
//! The game update of 2026-10-16 changed how every attachment on the `root_motion` bone is expressed. A model
//! compiled before it has its camera pivots turned 120° away from where the game now expects them, and the
//! third-person camera ends up inside the hero. The two pivots are enough to tell: every hero body has them, and
//! nothing else does.

use crate::kv3::{self, Limits, Node};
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
