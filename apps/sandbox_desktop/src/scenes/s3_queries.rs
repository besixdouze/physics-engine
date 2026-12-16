//! S3: a field of mixed shapes for rays and overlap tests.

use super::{Kind, ProbeKind, Scene, Stage};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeDesc, ShapeKind, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s3",
    title: "S3  Rays and overlaps",
    todo: "Move the mouse over the picture: a ray goes from the eye through the mouse. C \
           changes it to a sphere and to a box; the slider sets how far away they are. V holds \
           the probe where it is, so that you can go round it with the right mouse button. Aim \
           between the two slanted grey capsules in the middle, with the boxes switched on (B).",
    right: "The white ball sits on the surface you see and the white stick stands straight on \
            it. The panel lists every shape on the ray, the nearest first. A ray between the \
            two grey capsules hits neither, though it goes through both of their boxes. With \
            the sphere or the box, the shapes it touches are pink and no other shape is.",
    wrong: "A hit in empty space at the side of a box; a farther shape listed before a nearer \
            one; a pink shape that the volume does not touch.",
    button: None,
    build,
};

/// The two capsules lean by 45 degrees and leave a gap between them.
const LEAN: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.382_683_43,
    w: 0.923_879_5,
};
const GAP: f32 = 0.45;

fn build() -> Result<Stage, PhysError> {
    let config = WorldConfig {
        gravity: Vec3::ZERO,
        ..WorldConfig::default()
    };
    let camera = Camera::new([0.0, 0.0, 0.0], 0.0, 0.1, 9.0);
    let mut stage = Stage::new(&config, camera)?;
    for (name, side) in [("capsule", -1.0), ("capsule", 1.0)] {
        // Beside the line that leans by 45 degrees through the middle.
        let aside = LEAN.rotate(Vec3::new(side * GAP, 0.0, 0.0));
        let body = BodyDesc {
            body_type: BodyType::Static,
            position: aside,
            rotation: LEAN,
            ..BodyDesc::default()
        };
        let shape = ShapeDesc {
            kind: ShapeKind::Capsule {
                half_height: 1.3,
                radius: 0.15,
            },
            ..ShapeDesc::default()
        };
        let handle = stage.add(&body, &[shape])?;
        stage.watched.push((name, handle));
    }
    // A ring of slowly turning shapes around them, and a compound of three shapes. From one
    // to the next it turns by the golden angle, so no two stand in one line.
    let golden = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.932_039,
        w: 0.362_375,
    }
    .normalized();
    let mut out = Vec3::new(1.0, 0.0, 0.0);
    for number in 0..48 {
        out = golden.rotate(out);
        let away = 2.6 + number as f32 * 0.09;
        let size = stage.dice.range(0.3, 0.6);
        let shape = ShapeDesc {
            kind: Kind::ALL[number % Kind::ALL.len()].shape(size, &mut stage.dice),
            ..ShapeDesc::default()
        };
        let body = BodyDesc {
            position: Vec3::new(
                away * out.x,
                away * out.y * 0.7,
                stage.dice.range(-4.0, 1.5),
            ),
            rotation: stage.dice.rotation(),
            angular_velocity: stage.dice.point([0.4; 3]),
            ..BodyDesc::default()
        };
        stage.add(&body, &[shape])?;
    }
    let arm = |x: f32, kind| ShapeDesc {
        kind,
        local_position: Vec3::new(x, 0.0, 0.0),
        ..ShapeDesc::default()
    };
    let body = BodyDesc {
        position: Vec3::new(0.0, -2.0, 1.0),
        angular_velocity: Vec3::new(0.0, 0.3, 0.0),
        ..BodyDesc::default()
    };
    let parts = [
        arm(-0.8, ShapeKind::Sphere { radius: 0.3 }),
        arm(
            0.0,
            ShapeKind::Box {
                half_extents: Vec3::new(0.6, 0.12, 0.12),
            },
        ),
        arm(0.8, ShapeKind::Sphere { radius: 0.3 }),
    ];
    stage.add(&body, &parts)?;
    stage.probe.kind = ProbeKind::Ray;
    Ok(stage)
}
