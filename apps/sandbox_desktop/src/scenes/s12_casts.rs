//! S12: a shape is cast along an arrow against a thin wall and a few other shapes. `caster.rs` asks.

use super::{Caster, Scene, Stage, shape_of, turned_about};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeKind, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s12",
    title: "S12  Casts along an arrow",
    todo: "Move the arrow with the arrow keys: up, down, and with left and right farther away and \
           nearer. The shape at its tail is cast along it. The button takes the next shape. Each \
           small white ball is one more cast of the same shape, 81 of them, 5 cm apart: it is \
           where the middle of the shape was stopped.",
    right: "The pale copy stands where the shape first touches something, and a line shows the \
            normal there. The panel says which shape it is and after how many metres. Before the \
            thin wall, 5 mm thick, the white balls make a straight line without a gap.",
    wrong: "A copy inside the wall or behind it; no copy although the path crosses something; a \
            white ball behind the wall; a gap in their line where the wall is.",
    button: Some(("Next shape", next)),
    build,
};

/// Every cast goes this far, metres.
const LENGTH: f32 = 7.0;
/// Half as thick as the wall is, metres.
pub(super) const WALL: f32 = 0.0025;
/// Where the wall stands, and how far up and down it goes.
pub(super) const WALL_AT: [f32; 2] = [2.0, 1.2];

static KINDS: [ShapeKind; 4] = [
    ShapeKind::Sphere { radius: 0.12 },
    ShapeKind::Box {
        half_extents: Vec3::new(0.2, 0.1, 0.15),
    },
    ShapeKind::Capsule {
        half_height: 0.2,
        radius: 0.06,
    },
    ShapeKind::Hull { asset: 2 },
];

fn lean() -> Quat {
    turned_about(Vec3::new(0.0, 0.0, 1.0), 0.6)
}

fn build() -> Result<Stage, PhysError> {
    // From the side the casts come from: the wall would hide where they stop.
    let camera = Camera::new([0.0, 0.0, 0.0], -0.3, 0.15, 9.6);
    let mut stage = Stage::new(&WorldConfig::default(), camera)?;
    let cuboid = |x: f32, y: f32, z: f32| ShapeKind::Box {
        half_extents: Vec3::new(x, y, z),
    };
    let [x, high] = WALL_AT;
    // Between the heights of 0 and 0.45 m nothing is in front of the wall, for the largest of the
    // shapes that are cast too.
    let still = [
        (
            cuboid(WALL, high, 0.6),
            Vec3::new(x, 0.0, 0.0),
            Quat::IDENTITY,
        ),
        (
            ShapeKind::Capsule {
                half_height: 0.5,
                radius: 0.15,
            },
            Vec3::new(0.4, 1.7, 0.0),
            lean(),
        ),
        (
            ShapeKind::Sphere { radius: 0.35 },
            Vec3::new(0.7, -1.8, 0.0),
            Quat::IDENTITY,
        ),
        (
            ShapeKind::Hull { asset: 3 },
            Vec3::new(-0.3, -1.1, 0.0),
            lean(),
        ),
        (cuboid(0.3, 0.3, 0.3), Vec3::new(3.0, 1.7, 0.0), lean()),
    ];
    for (kind, position, rotation) in still {
        let body = BodyDesc {
            body_type: BodyType::Static,
            position,
            rotation: rotation.normalized(),
            ..BodyDesc::default()
        };
        stage.add(&body, &[shape_of(kind)])?;
    }
    stage.caster = Some(Caster::new(
        &KINDS,
        turned_about(Vec3::new(0.0, 0.0, 1.0), 0.3).normalized(),
        Vec3::new(-3.6, 0.2, 0.0),
        Vec3::new(LENGTH, 0.0, 0.0),
    ));
    Ok(stage)
}

fn next(stage: &mut Stage) {
    stage.variant.number = (stage.variant.number + 1) % KINDS.len() as u32;
}
