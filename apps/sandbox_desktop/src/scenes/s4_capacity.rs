//! S4: a world with room for 16 candidate pairs. A step that finds more is refused as a
//! whole, says so, and changes nothing.

use super::{Scene, Stage};
use crate::camera::Camera;
use phys_world::{BodyDesc, Capacities, PhysError, ShapeDesc, ShapeKind, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s4",
    title: "S4  Capacity",
    todo: "Five cubes turn in one heap: 10 pairs, and the world has room for 16. Press X to add \
           a cube: the sixth makes 15 pairs, the seventh 21, and the step is refused. Then \
           press Y to reserve the room that was asked for.",
    right: "At the seventh cube a red banner says that the step was refused, for Pairs, and \
            that 21 are needed. The tick counter stands still and no cube turns. After Y the \
            banner goes, the counter runs on and the cubes turn again.",
    wrong: "Cubes that go on turning while the banner is there; no banner; a counter that \
            runs on while pairs are missing.",
    button: Some(("Add a cube to the heap", add_a_cube)),
    build,
};

/// The smallest half side of a cube, and how far from the middle one is put: so near that
/// every two of them overlap.
const HALF_SIDE: f32 = 0.5;
const BESIDE: f32 = 0.35;
const FIRST: usize = 5;

fn build() -> Result<Stage, PhysError> {
    let config = WorldConfig {
        gravity: Vec3::ZERO,
        capacities: Capacities {
            pairs: 16,
            ..Capacities::default()
        },
        ..WorldConfig::default()
    };
    let camera = Camera::new([0.0, 0.0, 0.0], 0.5, 0.35, 5.0);
    let mut stage = Stage::new(&config, camera)?;
    for _ in 0..FIRST {
        cube(&mut stage)?;
    }
    stage.show_boxes = true;
    Ok(stage)
}

fn cube(stage: &mut Stage) -> Result<(), PhysError> {
    let half = stage.dice.range(HALF_SIDE, HALF_SIDE + 0.2);
    let body = BodyDesc {
        position: stage.dice.point([BESIDE; 3]),
        rotation: stage.dice.rotation(),
        angular_velocity: stage.dice.point([1.5; 3]),
        ..BodyDesc::default()
    };
    let shape = ShapeDesc {
        kind: ShapeKind::Box {
            half_extents: Vec3::new(half, half, half),
        },
        ..ShapeDesc::default()
    };
    stage.add(&body, &[shape]).map(|_| ())
}

fn add_a_cube(stage: &mut Stage) {
    stage.touch();
    stage.message = match cube(stage) {
        Ok(()) => {
            let n = stage.things.len();
            format!("{n} cubes: {} pairs in the next tick", n * (n - 1) / 2)
        }
        Err(error) => format!("the cube was refused: {error:?}"),
    };
}
