//! S2: one box of 100 m, 300 balls of 1 cm and three kinematic cubes at 20 m/s. It shows
//! that sizes 10,000 times apart work together, and that a fast body's pairs come from its
//! way through the coming tick and not only from where it stands.

use super::{Scene, Stage, set_state};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyType, PhysError, ShapeDesc, ShapeKind, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s2",
    title: "S2  Sizes and speed",
    todo: "The ground is one box of 100 m. The small boxes hold balls of 1 cm: they hang in \
           three lanes, and more lie just above the ground. The scene opens paused and the \
           camera goes with the middle blue cube, which flies at 20 m/s. Press N and watch \
           the cube pass the balls of its lane, one third of a metre at each tick.",
    right: "The yellow line from the cube to a ball, and the orange boxes, are there in the \
            first picture in which the cube reaches the ball, though before that press the two \
            boxes were apart: the world looked along the cube's way before it moved the cube. \
            The balls just above the ground have a line to the middle of the 100 m box.",
    wrong: "The cube stands on a ball and the line comes one press later, or never; a ball near \
            the ground with no line to the ground's middle.",
    button: None,
    build,
};

/// The cubes turn round here, metres from the middle.
pub(super) const TURN: f32 = 42.0;
pub(super) const SPEED: f32 = 20.0;
pub(super) const CUBE: f32 = 0.2;
pub(super) const BALL: f32 = 0.005;
const LANES: [f32; 3] = [-2.0, 0.0, 2.0];

fn build() -> Result<Stage, PhysError> {
    let config = WorldConfig {
        gravity: Vec3::ZERO,
        ..WorldConfig::default()
    };
    let camera = Camera::new([0.0, 1.0, 0.0], 0.35, 0.3, 4.0);
    let mut stage = Stage::new(&config, camera)?;
    let ground = BodyDesc {
        body_type: BodyType::Static,
        position: Vec3::new(0.0, -50.0, 0.0),
        ..BodyDesc::default()
    };
    let side = ShapeKind::Box {
        half_extents: Vec3::new(50.0, 50.0, 50.0),
    };
    stage.add(&ground, &[shape(side)])?;

    let ball = shape(ShapeKind::Sphere { radius: BALL });
    for lane in LANES {
        for number in 0..30 {
            let x = -TURN + 4.0 + number as f32 * 2.6;
            let body = BodyDesc {
                position: Vec3::new(x, 1.0, lane + stage.dice.range(-0.1, 0.1)),
                ..BodyDesc::default()
            };
            stage.add(&body, &[ball])?;
        }
    }
    for _ in 0..210 {
        let beside = stage.dice.point([TURN, 0.0, 6.0]);
        let body = BodyDesc {
            position: beside + Vec3::new(0.0, 0.05, 0.0),
            ..BodyDesc::default()
        };
        stage.add(&body, &[ball])?;
    }

    for (lane, name) in LANES.into_iter().zip(["cube", "followed cube", "cube"]) {
        let body = BodyDesc {
            body_type: BodyType::Kinematic,
            position: Vec3::new(-TURN + 1.0, 1.0, lane),
            linear_velocity: Vec3::new(SPEED, 0.0, 0.0),
            ..BodyDesc::default()
        };
        let cube = shape(ShapeKind::Box {
            half_extents: Vec3::new(CUBE, CUBE, CUBE),
        });
        let handle = stage.add(&body, &[cube])?;
        stage.watched.push((name, handle));
    }
    stage.selected = Some(stage.watched[1].1);
    stage.follow = true;
    stage.paused = true;
    stage.show_boxes = true;
    stage.script = turn_round;
    Ok(stage)
}

fn shape(kind: ShapeKind) -> ShapeDesc {
    ShapeDesc {
        kind,
        ..ShapeDesc::default()
    }
}

/// A cube at the end of its lane flies back.
fn turn_round(stage: &mut Stage) -> Result<(), PhysError> {
    for at in 0..stage.watched.len() {
        let body = stage.watched[at].1;
        let mut state = stage.world.body_state(body)?;
        if state.position.x * state.linear_velocity.x > TURN * SPEED {
            state.linear_velocity.x = -state.linear_velocity.x;
            set_state(stage, body, &state)?;
        }
    }
    Ok(())
}
