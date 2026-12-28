//! S9: a box on a floor that rocks from its face to an edge, to a corner and back.

use super::{Scene, Stage, put_at, shape_of, turned_about};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeKind, Vec3};

pub static SCENE: Scene = Scene {
    key: "s9",
    title: "S9  A box tilts on a floor",
    todo: "Watch. Before every tick the scene puts the box where it has to be: on its face, then \
           tilted onto an edge, then onto a corner, and the same way back. The button turns it by \
           45 degrees about the vertical.",
    right: "Four dots while it stands on its face, two on the edge, one on the corner. While the \
            box rocks slowly a dot keeps its colour: the two of the edge are two of the four, and \
            the one of the corner is one of the two. All lines point straight up.",
    wrong: "Dots that change their colour while the box hardly moves; three dots or one on a flat \
            face; flicker between four and two; a line that is not upright.",
    button: Some(("Turn by 45 degrees", turn)),
    build,
};

/// Half a side of the box, metres.
const HALF: f32 = 0.5;
/// How deep its lowest corner is in the floor, metres.
pub(super) const DEPTH: f32 = 0.001;
/// Ticks: on the face, onto the edge, onto the corner, on the corner. Then the same way back.
pub(super) const PARTS: [u64; 4] = [90, 240, 240, 60];
/// How far it tilts onto the edge and onto the corner, radians.
const TILTS: [f32; 2] = [0.5, 0.45];

pub(super) const CUBE: ShapeKind = ShapeKind::Box {
    half_extents: Vec3::new(HALF, HALF, HALF),
};

/// How far the box has gone onto the edge and onto the corner, each from 0 to 1.
pub(super) fn progress(tick: u64) -> [f32; 2] {
    let length: u64 = PARTS.iter().sum();
    let at = tick % (2 * length);
    let at = if at < length { at } else { 2 * length - at };
    let done = |before: u64, part: u64| {
        let ticks = at.saturating_sub(before).min(part);
        ticks as f32 / part as f32
    };
    [
        done(PARTS[0], PARTS[1]),
        done(PARTS[0] + PARTS[1], PARTS[2]),
    ]
}

/// The rotation of the rocking box at a tick, and how high its middle is over the floor.
pub(super) fn rocking(tick: u64, turned: bool) -> (Quat, f32) {
    let [edge, corner] = progress(tick);
    let around = if turned {
        std::f32::consts::FRAC_PI_4
    } else {
        0.0
    };
    let whole = turned_about(Vec3::new(0.0, 1.0, 0.0), around)
        * turned_about(Vec3::new(1.0, 0.0, 0.0), corner * TILTS[1])
        * turned_about(Vec3::new(0.0, 0.0, 1.0), edge * TILTS[0]);
    let rotation = whole.normalized();
    let corners = [0, 1, 2, 3, 4, 5, 6, 7].map(|k: u32| {
        let side = |bit: u32| if k >> bit & 1 == 0 { -HALF } else { HALF };
        Vec3::new(side(0), side(1), side(2))
    });
    (rotation, height_of(&corners, rotation))
}

/// How high the middle of a shape with these corners is when its lowest one is [`DEPTH`] deep in a
/// floor at height 0.
pub(super) fn height_of(corners: &[Vec3], rotation: Quat) -> f32 {
    let heights = corners.iter().map(|corner| rotation.rotate(*corner).y);
    -heights.fold(f32::INFINITY, f32::min) - DEPTH
}

fn build() -> Result<Stage, PhysError> {
    let mut stage = Stage::for_contacts(Camera::new([0.0, 0.35, 0.0], 0.6, 0.35, 4.2))?;
    let floor = BodyDesc {
        body_type: BodyType::Static,
        position: Vec3::new(0.0, -0.1, 0.0),
        ..BodyDesc::default()
    };
    let slab = ShapeKind::Box {
        half_extents: Vec3::new(1.6, 0.1, 1.2),
    };
    stage.add(&floor, &[shape_of(slab)])?;
    let (rotation, height) = rocking(0, false);
    let cube = BodyDesc {
        position: Vec3::new(0.0, height, 0.0),
        rotation,
        ..BodyDesc::default()
    };
    let cube = stage.add(&cube, &[shape_of(CUBE)])?;
    stage.watched.push(("box", cube));
    stage.script = script;
    Ok(stage)
}

fn script(stage: &mut Stage) -> Result<(), PhysError> {
    let (_, body) = stage.watched[0];
    let (rotation, height) = rocking(stage.world.tick(), stage.variant.number == 1);
    put_at(stage, body, Vec3::new(0.0, height, 0.0), rotation)
}

fn turn(stage: &mut Stage) {
    stage.touch();
    stage.variant.number = 1 - stage.variant.number;
}
