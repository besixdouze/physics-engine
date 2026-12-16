//! S5: save, run on, restore, and run again: the same state hash at the same tick.

use super::{Kind, Scene, Stage, set_state};
use crate::camera::{Camera, V3, dot};
use phys_world::{BodyDesc, PhysError, ShapeDesc, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s5",
    title: "S5  Save and restore",
    todo: "Press K to save, wait some seconds, press L to go back (or I to build a new world \
           from the portable image). The second run is compared with the first at every tick. \
           Press T at any time to build the trees of the broad-phase again. If you spawn or \
           change something, the comparison stops until you go back again.",
    right: "The panel shows the hash of the first run and of this run at the same tick, side \
            by side, and they are equal; \"different\" stays at 0. T says that the hash and \
            the pairs are the same as before.",
    wrong: "Two hashes that differ, or a number of different ticks above 0; pairs that change \
            at T.",
    button: None,
    build,
};

/// The bodies stay within this distance of the middle, metres.
const REACH: f32 = 5.0;

fn build() -> Result<Stage, PhysError> {
    let config = WorldConfig {
        gravity: Vec3::ZERO,
        ..WorldConfig::default()
    };
    let camera = Camera::new([0.0, 0.0, 0.0], 0.6, 0.3, 17.0);
    let mut stage = Stage::new(&config, camera)?;
    for number in 0..80 {
        let size = stage.dice.range(0.25, 0.6);
        let shape = ShapeDesc {
            kind: Kind::ALL[number % Kind::ALL.len()].shape(size, &mut stage.dice),
            ..ShapeDesc::default()
        };
        let body = BodyDesc {
            position: stage.dice.point([3.5; 3]),
            rotation: stage.dice.rotation(),
            linear_velocity: stage.dice.point([2.0; 3]),
            angular_velocity: stage.dice.point([3.0; 3]),
            ..BodyDesc::default()
        };
        stage.add(&body, &[shape])?;
    }
    stage.script = turn_back;
    stage.show_boxes = true;
    Ok(stage)
}

/// A body that flies out of the middle is sent back: its velocity is turned towards the
/// middle. It looks at the world's state only, so a restored world gets the same commands.
fn turn_back(stage: &mut Stage) -> Result<(), PhysError> {
    for at in 0..stage.things.len() {
        let body = stage.things[at].body;
        let mut state = stage.world.body_state(body)?;
        let wide = |v: Vec3| -> V3 { [v.x, v.y, v.z].map(f64::from) };
        let (p, v) = (wide(state.position), wide(state.linear_velocity));
        let outside = dot(p, p) > f64::from(REACH * REACH);
        if outside && dot(p, v) > 0.0 {
            state.linear_velocity = -state.linear_velocity;
            set_state(stage, body, &state)?;
        }
    }
    Ok(())
}
