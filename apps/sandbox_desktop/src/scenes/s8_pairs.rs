//! S8: one pair of every two kinds of shape. The right one of each moves into the left one and
//! out again.

use super::{Scene, Stage, set_state, shape_of};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyHandle, BodyType, PhysError, Quat, ShapeKind, Vec3};

pub static SCENE: Scene = Scene {
    key: "s8",
    title: "S8  Every pair",
    todo: "Watch. Ten pairs, one for every two kinds of shape. The right shape of each moves \
           slowly into the grey one on its left and out again. There is no gravity. A ball marks \
           each contact point, a line its normal, and the colour is the ID of the point.",
    right: "The dots appear just before the shapes meet and lie on the surface of the grey one. \
            Every line points from the left shape to the right one. A sphere has one dot. A \
            capsule beside a box, a hull or a capsule has two. Box and hull in any mixture have \
            four. The shapes pass through each other: that is right in this phase.",
    wrong: "Dots in the air or deep inside a shape; a line that jumps to the other side; a pair \
            that never gets a dot; a colour that changes while a shape only goes on moving.",
    button: None,
    build,
};

/// Ticks from the start to the deepest place, and as many back.
pub(super) const WAY: u64 = 300;
/// 0.5 m in 300 ticks.
const SPEED: f32 = 0.1;
/// Between the two shapes at the start, metres.
pub(super) const GAP: f32 = 0.35;

/// The left shape, the right shape, the name, and how many dots they have when they meet.
pub(super) const PAIRS: [(ShapeKind, ShapeKind, &str, u32); 10] = [
    (BALL, BALL, "sphere sphere", 1),
    (BALL, CUBE, "sphere box", 1),
    (BALL, ROD, "sphere capsule", 1),
    (BALL, WEDGE, "sphere hull", 1),
    (CUBE, CUBE, "box box", 4),
    (CUBE, ROD, "box capsule", 2),
    (CUBE, WEDGE, "box hull", 4),
    (ROD, ROD, "capsule capsule", 2),
    (ROD, WEDGE, "capsule hull", 2),
    (WEDGE, WEDGE, "hull hull", 4),
];

const BALL: ShapeKind = ShapeKind::Sphere { radius: 0.5 };
const CUBE: ShapeKind = ShapeKind::Box {
    half_extents: Vec3::new(0.5, 0.5, 0.5),
};
/// It stands upright, so it lies along the side of the other shape.
const ROD: ShapeKind = ShapeKind::Capsule {
    half_height: 0.45,
    radius: 0.3,
};
/// The first hull of `hull_points`: its flat side is at x = -0.5.
const WEDGE: ShapeKind = ShapeKind::Hull { asset: 1 };

/// From the middle of a shape to the side that meets the other one, metres.
fn reach(kind: &ShapeKind) -> f32 {
    match kind {
        ShapeKind::Capsule { radius, .. } => *radius,
        _ => 0.5,
    }
}

/// Where the two surfaces of a pair meet.
pub(super) fn middle(number: usize) -> Vec3 {
    // Three rows of three, and the last one below in the middle.
    let (column, row) = if number < 9 {
        (number % 3, number / 3)
    } else {
        (1, 3)
    };
    Vec3::new(column as f32 * 3.0 - 3.0, 3.0 - row as f32 * 2.0, 0.0)
}

fn start(number: usize) -> Vec3 {
    middle(number) + Vec3::new(GAP + reach(&PAIRS[number].1), 0.0, 0.0)
}

fn build() -> Result<Stage, PhysError> {
    let mut stage = Stage::for_contacts(Camera::new([0.0, 0.0, 0.0], 0.3, 0.2, 10.5))?;
    for (number, (left, right, name, _)) in PAIRS.iter().enumerate() {
        // Half a turn about Y, so that the flat side of a hull looks to the right.
        let still = BodyDesc {
            body_type: BodyType::Static,
            position: middle(number) - Vec3::new(reach(left), 0.0, 0.0),
            rotation: Quat {
                x: 0.0,
                y: 1.0,
                z: 0.0,
                w: 0.0,
            },
            ..BodyDesc::default()
        };
        let still = stage.add(&still, &[shape_of(*left)])?;
        stage.watched.push((name, still));
        let moving = BodyDesc {
            position: start(number),
            ..BodyDesc::default()
        };
        stage.add(&moving, &[shape_of(*right)])?;
    }
    stage.script = script;
    Ok(stage)
}

/// Turns the moving shapes round at both ends of their way. At the outer end each is put exactly
/// where it began, so that nothing adds up over hours.
fn script(stage: &mut Stage) -> Result<(), PhysError> {
    let tick = stage.world.tick() % (2 * WAY);
    if !tick.is_multiple_of(WAY) {
        return Ok(());
    }
    let moving = stage.things.iter().take(2 * PAIRS.len()).skip(1).step_by(2);
    let moving: Vec<BodyHandle> = moving.map(|thing| thing.body).collect();
    for (number, body) in moving.into_iter().enumerate() {
        let mut state = stage.world.body_state(body)?;
        let inwards = if tick == 0 { -1.0 } else { 1.0 };
        state.linear_velocity = Vec3::new(inwards * SPEED, 0.0, 0.0);
        if tick == 0 {
            state.position = start(number);
        }
        set_state(stage, body, &state)?;
    }
    Ok(())
}
