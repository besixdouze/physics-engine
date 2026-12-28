//! S10: the same three contacts at the origin and at the edge of the working range, side by side.

use super::s9_rocking::{CUBE, height_of, rocking};
use super::{Scene, Stage, hull_points, narrow, put_at, shape_of, turned_about};
use crate::camera::{Camera, V3};
use phys_world::{BodyDesc, BodyHandle, BodyType, PhysError, Quat, ShapeKind, Vec3};

pub static SCENE: Scene = Scene {
    key: "s10",
    title: "S10  Far away",
    todo: "Compare the left half with the right half. The left floor is at the origin. The right \
           one is the same, moved by 3,990 m on each of the three axes; the picture draws it next \
           to the other one. A box rocks, a capsule lifts one end, a hull slides.",
    right: "Both halves look the same at every moment: the same number of dots, in the same \
            colours, at the same places.",
    wrong: "Dots on the right that tremble, stand beside the surface, or come and go while those \
            on the left stay.",
    button: None,
    build,
};

/// Where the two floors are, metres. A number out there has steps of 0.24 mm.
pub(super) const ANCHORS: [V3; 2] = [[-2.2, 0.0, 0.0], [3990.0, 3990.0, 3990.0]];
/// Where the picture shows the second one.
const SHOWN: V3 = [2.2, 0.0, 0.0];

const HALF_LENGTH: f32 = 0.35;
const RADIUS: f32 = 0.2;

/// The rotation and the place on its floor of the box, the capsule and the hull at a tick.
fn poses(tick: u64) -> [(Quat, Vec3); 3] {
    let (rocks, height) = rocking(tick, false);
    // 4 seconds up and 4 down.
    let part = tick % 480;
    let lifted = (if part < 240 { part } else { 480 - part }) as f32 / 240.0;
    // It lies along Z.
    let quarter = std::f32::consts::FRAC_PI_2;
    let lies = turned_about(Vec3::new(1.0, 0.0, 0.0), quarter + 0.3 * lifted);
    let ends = [-HALF_LENGTH, HALF_LENGTH].map(|y| Vec3::new(0.0, y, 0.0));
    let slides = 0.25 * (lifted - 0.5);
    let wedge = &hull_points()[0];
    [
        (rocks, Vec3::new(-1.0, height, 0.0)),
        (lies, Vec3::new(0.1, height_of(&ends, lies) + RADIUS, 0.0)),
        (
            Quat::IDENTITY,
            Vec3::new(1.1 + slides, height_of(wedge, Quat::IDENTITY), slides),
        ),
    ]
}

fn build() -> Result<Stage, PhysError> {
    let mut stage = Stage::for_contacts(Camera::new([0.0, 0.2, 0.0], 0.0, 0.45, 10.0))?;
    stage.far = [0, 1, 2].map(|k| SHOWN[k] - ANCHORS[1][k]);
    let floor = ShapeKind::Box {
        half_extents: Vec3::new(1.9, 0.1, 1.0),
    };
    let capsule = ShapeKind::Capsule {
        half_height: HALF_LENGTH,
        radius: RADIUS,
    };
    let wedge = ShapeKind::Hull { asset: 1 };
    for (anchor, name) in ANCHORS.into_iter().zip(["at the origin", "3,990 m away"]) {
        let ground = BodyDesc {
            body_type: BodyType::Static,
            position: narrow(anchor) - Vec3::new(0.0, 0.1, 0.0),
            ..BodyDesc::default()
        };
        let ground = stage.add(&ground, &[shape_of(floor)])?;
        stage.watched.push((name, ground));
        for (kind, (rotation, at)) in [CUBE, capsule, wedge].into_iter().zip(poses(0)) {
            let body = BodyDesc {
                position: narrow(anchor) + at,
                rotation,
                ..BodyDesc::default()
            };
            stage.add(&body, &[shape_of(kind)])?;
        }
    }
    stage.script = script;
    Ok(stage)
}

/// The bodies that move, on the first floor and on the second.
pub(super) fn moving(stage: &Stage) -> [[BodyHandle; 3]; 2] {
    [1, 5].map(|first| [0, 1, 2].map(|k| stage.things[first + k].body))
}

fn script(stage: &mut Stage) -> Result<(), PhysError> {
    let poses = poses(stage.world.tick());
    for (anchor, bodies) in ANCHORS.into_iter().zip(moving(stage)) {
        for (body, (rotation, at)) in bodies.into_iter().zip(poses) {
            put_at(stage, body, narrow(anchor) + at, rotation)?;
        }
    }
    Ok(())
}
