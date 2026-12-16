//! S1: shapes of every kind fall and pass through each other. It shows the boxes of the
//! broad-phase, the candidate pairs, the pause and the single step.

use super::{Kind, Scene, Stage, set_state};
use crate::camera::Camera;
use phys_world::{BodyDesc, PhysError, ShapeDesc, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s1",
    title: "S1  Falling shapes",
    todo: "Nothing collides in Phase 4: there is no floor, and shapes pass through each other. \
           Look at the boxes and the pair lines. Pause with SPACE, then press N for one tick \
           at a time. A body that has fallen 12 m below the middle is set back to the top by \
           the scene, with a game's command.",
    right: "Every shape is inside its box with a visible gap. Boxes of shapes in a pair are \
            orange, and one yellow line joins the two; there are as many lines as the panel \
            says there are pairs. Pausing changes nothing. The pairs are the ones the last \
            tick began with: two boxes that overlap for the first time in this picture become \
            orange at the next tick.",
    wrong: "A shape that sticks out of its box; two boxes that still overlap after one more \
            tick and are not orange; a colour that flickers while paused.",
    button: None,
    build,
};

/// The bodies fall from the top of this space to its bottom.
const HALF: [f32; 3] = [5.0, 12.0, 3.0];
const BODIES: usize = 120;

fn build() -> Result<Stage, PhysError> {
    let camera = Camera::new([0.0, 0.0, 0.0], 0.45, 0.15, 24.0);
    let mut stage = Stage::new(&WorldConfig::default(), camera)?;
    for number in 0..BODIES {
        let size = stage.dice.range(0.3, 0.7);
        let shape = ShapeDesc {
            kind: Kind::ALL[number % Kind::ALL.len()].shape(size, &mut stage.dice),
            ..ShapeDesc::default()
        };
        let body = BodyDesc {
            position: stage.dice.point(HALF),
            rotation: stage.dice.rotation(),
            linear_velocity: Vec3::new(0.0, stage.dice.range(-6.0, 0.0), 0.0),
            angular_velocity: stage.dice.point([2.0; 3]),
            ..BodyDesc::default()
        };
        stage.add(&body, &[shape])?;
    }
    stage.script = back_to_the_top;
    stage.show_boxes = true;
    Ok(stage)
}

/// A fountain: what has left the space at the bottom starts again at the top. A command of a
/// game, and the same at every run, because it looks at the world's state only.
fn back_to_the_top(stage: &mut Stage) -> Result<(), PhysError> {
    for at in 0..stage.things.len() {
        let body = stage.things[at].body;
        let mut state = stage.world.body_state(body)?;
        if state.position.y < -HALF[1] {
            state.position.y = HALF[1];
            state.linear_velocity = Vec3::ZERO;
            set_state(stage, body, &state)?;
        }
    }
    Ok(())
}
