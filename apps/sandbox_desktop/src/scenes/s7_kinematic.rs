//! S7: a kinematic body keeps its velocity, whatever gravity and damping say (owed from
//! Phase 3), beside a dynamic and a static body.

use super::{Scene, Stage, grid};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyType, PhysError, ShapeDesc, ShapeKind, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s7",
    title: "S7  Kinematic motion",
    todo: "Let it run. All three bodies have gravity on and a damping of 0.5 per second. Every \
           20 ticks a small white ball is left where a body was. The grid behind has cells of \
           1 m. R starts again.",
    right: "The blue kinematic cube goes to the right in a straight line at 1.5 m/s: its white \
            balls are half a metre apart and all at the same height, and it turns evenly. The \
            yellow dynamic cube falls faster and faster, so its marks are farther and farther \
            apart. The grey static cube stands still.",
    wrong: "The blue cube sinks or slows down: marks that bend down or come nearer to each \
            other.",
    button: None,
    build,
};

pub(super) const SPEED: f32 = 1.5;
pub(super) const DAMPING: f32 = 0.5;

fn build() -> Result<Stage, PhysError> {
    let camera = Camera::new([0.0, 0.0, 0.0], 0.0, 0.08, 19.0);
    let mut stage = Stage::new(&WorldConfig::default(), camera)?;
    let cube = ShapeDesc {
        kind: ShapeKind::Box {
            half_extents: Vec3::new(0.35, 0.35, 0.35),
        },
        ..ShapeDesc::default()
    };
    let spin = Vec3::new(0.0, 0.0, 1.0);
    let bodies = [
        (
            "kinematic",
            BodyType::Kinematic,
            Vec3::new(-7.0, 2.0, 0.0),
            Vec3::new(SPEED, 0.0, 0.0),
        ),
        (
            "dynamic",
            BodyType::Dynamic,
            Vec3::new(-3.0, 4.0, 0.0),
            Vec3::ZERO,
        ),
        (
            "static",
            BodyType::Static,
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::ZERO,
        ),
    ];
    for (name, body_type, position, linear_velocity) in bodies {
        let body = BodyDesc {
            body_type,
            position,
            linear_velocity,
            angular_velocity: spin,
            linear_damping: DAMPING,
            angular_damping: DAMPING,
            ..BodyDesc::default()
        };
        let handle = stage.add(&body, &[cube])?;
        stage.watched.push((name, handle));
    }
    stage.trail_every = 20;
    stage.guides = grid(
        Vec3::new(-9.0, -5.0, -0.8),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        [18, 10],
        [0.25, 0.28, 0.33],
    );
    Ok(stage)
}
