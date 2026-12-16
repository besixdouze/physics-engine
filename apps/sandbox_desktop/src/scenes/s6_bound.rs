//! S6: the edge of the working range, 4,000 m from the origin on an axis. A body that
//! leaves is counted and not touched; a body cannot be made outside.

use super::{Scene, Stage, grid};
use crate::camera::Camera;
use phys_world::{BodyDesc, PhysError, ShapeDesc, ShapeKind, Vec3, WorldConfig};

pub static SCENE: Scene = Scene {
    key: "s6",
    title: "S6  The world bound",
    todo: "The scene stands at the edge of the world: the red grids are the planes x = 4,000 m \
           and y = -4,000 m. Only the viewer draws them; they hold nothing. Three balls fly to \
           the right at 4 m/s and one box falls. Watch \"outside the bound\" in the panel. \
           Press X to try to make a body outside.",
    right: "The counter rises by one when the middle of a body passes a red plane, up to 4: \
            the box after about 1.6 s, the balls after 2, 3 and 4 s. Every body flies on \
            through the plane as if it were not there. X answers InvalidArgument and the \
            number of bodies stays the same.",
    wrong: "A body that stops or bounces at a plane; a counter that stays at 0; a body that \
            appears outside.",
    button: Some(("Make a body outside, at x = 4,010 m", make_outside)),
    build,
};

pub(super) const BOUND: f32 = 4000.0;
const RED: [f32; 3] = [0.8, 0.25, 0.25];

fn build() -> Result<Stage, PhysError> {
    let camera = Camera::new([3996.0, -3992.0, 0.0], -0.35, 0.2, 36.0);
    let mut stage = Stage::new(&WorldConfig::default(), camera)?;
    let ball = ShapeDesc {
        kind: ShapeKind::Sphere { radius: 0.5 },
        ..ShapeDesc::default()
    };
    // 8, 12 and 16 m before the plane at 4 m/s: 2, 3 and 4 seconds.
    for (number, name) in ["ball 1", "ball 2", "ball 3"].into_iter().enumerate() {
        let body = BodyDesc {
            position: Vec3::new(
                BOUND - 8.0 - 4.0 * number as f32,
                -BOUND + 5.0 + 2.5 * number as f32,
                0.0,
            ),
            linear_velocity: Vec3::new(4.0, 0.0, 0.0),
            gravity_scale: 0.0,
            ..BodyDesc::default()
        };
        let handle = stage.add(&body, &[ball])?;
        stage.watched.push((name, handle));
    }
    let falling = BodyDesc {
        position: Vec3::new(BOUND - 4.0, -BOUND + 12.5, -2.0),
        ..BodyDesc::default()
    };
    let cube = ShapeDesc {
        kind: ShapeKind::Box {
            half_extents: Vec3::new(0.5, 0.5, 0.5),
        },
        ..ShapeDesc::default()
    };
    let handle = stage.add(&falling, &[cube])?;
    stage.watched.push(("falling box", handle));

    let (up, deep, back) = (
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::new(-2.0, 0.0, 0.0),
    );
    let corner = Vec3::new(BOUND, -BOUND, -6.0);
    stage.guides = grid(corner, up, deep, [7, 6], RED);
    stage.guides.extend(grid(corner, back, deep, [10, 6], RED));
    Ok(stage)
}

fn make_outside(stage: &mut Stage) {
    stage.touch();
    let body = BodyDesc {
        position: Vec3::new(BOUND + 10.0, -BOUND + 5.0, 0.0),
        ..BodyDesc::default()
    };
    let shape = ShapeDesc::default();
    stage.message = match stage.add(&body, &[shape]) {
        Ok(_) => "a body was made outside the bound: WRONG".into(),
        Err(error) => format!("create_body at x = 4,010 m was refused: {error:?}"),
    };
}
