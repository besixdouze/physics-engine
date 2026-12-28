//! S11: shapes that are hard for a narrow-phase, one pair after the other.

use super::{Scene, Stage, Variant, shape_of, turned_about};
use crate::camera::Camera;
use phys_world::{BodyDesc, BodyType, PhysError, Quat, ShapeKind, Vec3};

pub static SCENE: Scene = Scene {
    key: "s11",
    title: "S11  Hard shapes",
    todo: "Go through the six pairs with the button. The line under the buttons says which one it \
           is and what is right there. Nothing moves. The camera goes to each pair; the third one \
           is 5 mm large.",
    right: "Dots where the two shapes are nearest to each other. For the small box inside the \
            large one the line shows the shortest way out. The six-sided hull has four dots, and \
            two corners of its hexagon have none.",
    wrong: "No dots; a line along a needle instead of across it; a way out through the far side.",
    button: Some(("Next pair", next)),
    build,
};

/// One pair: the still shape stands on the grey side, the other one is free.
pub(super) struct Case {
    /// What it is and what is right.
    pub says: &'static str,
    pub still: (ShapeKind, Quat),
    pub free: (ShapeKind, Quat, Vec3),
    camera: Camera,
    /// The radius of a dot and the length of a normal, metres.
    sizes: [f32; 2],
}

const fn cuboid(x: f32, y: f32, z: f32) -> ShapeKind {
    ShapeKind::Box {
        half_extents: Vec3::new(x, y, z),
    }
}

const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);
/// The six-sided hull lies on one of its hexagons: asset 4 of `hull_points`.
const HEXAGON: ShapeKind = ShapeKind::Hull { asset: 4 };

pub(super) fn cases() -> [Case; 6] {
    let none = Quat::IDENTITY;
    let degrees = |axis: Vec3, by: f32| turned_about(axis, by.to_radians());
    [
        Case {
            says: "1 of 6: two needles, 3 m long and 2 cm thick, 5 mm apart, edge over edge. One dot \
                   where they cross; the line goes from one to the other, never along a needle.",
            still: (cuboid(1.5, 0.01, 0.01), degrees(Z, 25.0) * degrees(X, 45.0)),
            free: (
                cuboid(1.5, 0.01, 0.01),
                degrees(Z, -25.0) * degrees(X, 45.0),
                Vec3::new(0.0, 0.0, 0.02 * std::f32::consts::SQRT_2 + 0.005),
            ),
            camera: Camera::new([0.0, 0.0, 0.02], 0.9, 0.3, 0.35),
            sizes: [0.004, 0.06],
        },
        Case {
            says: "2 of 6: two plates, 2 m wide and 1 cm thick, turned by 30 degrees, 5 mm apart. \
                   Four dots near the rim, and all lines upright.",
            still: (cuboid(1.0, 0.005, 1.0), none),
            free: (
                cuboid(1.0, 0.005, 1.0),
                degrees(Y, 30.0),
                Vec3::new(0.0, 0.015, 0.0),
            ),
            camera: Camera::new([0.0, 0.0, 0.0], 0.4, 0.5, 4.0),
            sizes: [0.03, 0.3],
        },
        Case {
            says: "3 of 6: a box of 5 mm on a box of 5 m. Four dots under the corners of the small \
                   one.",
            still: (cuboid(2.5, 2.5, 2.5), none),
            free: (
                cuboid(0.0025, 0.0025, 0.0025),
                degrees(Y, 20.0),
                Vec3::new(0.7, 2.5025, 0.4),
            ),
            camera: Camera::new([0.7, 2.502, 0.4], 0.5, 0.35, 0.03),
            sizes: [0.0003, 0.004],
        },
        Case {
            says: "4 of 6: a small box deep inside a large one. The line shows the shortest way \
                   out: to the right, 0.7 m, and not through the far side.",
            still: (cuboid(1.0, 1.0, 1.0), none),
            free: (
                cuboid(0.2, 0.2, 0.2),
                degrees(X, 20.0),
                Vec3::new(0.5, 0.1, -0.2),
            ),
            camera: Camera::new([0.2, 0.0, 0.0], 0.5, 0.35, 5.0),
            sizes: [0.03, 0.5],
        },
        Case {
            says: "5 of 6: two boxes with parallel edges, one above the other, 5 mm apart. One dot, \
                   somewhere on the piece that the edges share, and the line upright. Two edges \
                   have one point, also when they are parallel (MATH.md 6.5).",
            still: (cuboid(0.5, 0.5, 0.8), degrees(Z, 45.0)),
            free: (
                cuboid(0.4, 0.4, 0.8),
                degrees(Z, 45.0),
                Vec3::new(0.0, 0.9 * std::f32::consts::SQRT_2 + 0.005, 0.4),
            ),
            camera: Camera::new([0.0, 0.7, 0.2], 1.0, 0.15, 4.0),
            sizes: [0.03, 0.4],
        },
        Case {
            says: "6 of 6: a six-sided hull on a floor. Four dots under its corners; two corners of \
                   the hexagon have none. More than four are never needed to stand still.",
            still: (cuboid(1.2, 0.1, 1.2), none),
            free: (HEXAGON, none, Vec3::new(0.0, 0.1 + 0.3 - 0.001, 0.0)),
            camera: Camera::new([0.0, 0.2, 0.0], 0.3, 0.55, 3.2),
            sizes: [0.03, 0.4],
        },
    ]
}

fn build() -> Result<Stage, PhysError> {
    let mut stage = Stage::for_contacts(cases()[0].camera)?;
    show(&mut stage, 0)?;
    Ok(stage)
}

/// Takes the pair before away and puts this one there.
fn show(stage: &mut Stage, number: u32) -> Result<(), PhysError> {
    let case = &cases()[number as usize];
    // The slot that is free last is taken first. Backwards, so that the still shape has the lower
    // index in every case, and the lines go from it to the free one.
    for (_, body) in std::mem::take(&mut stage.watched).into_iter().rev() {
        stage.world.destroy_body(body)?;
        stage.things.retain(|thing| thing.body != body);
    }
    let still = BodyDesc {
        body_type: BodyType::Static,
        rotation: case.still.1.normalized(),
        ..BodyDesc::default()
    };
    let still = stage.add(&still, &[shape_of(case.still.0)])?;
    let free = BodyDesc {
        position: case.free.2,
        rotation: case.free.1.normalized(),
        ..BodyDesc::default()
    };
    let free = stage.add(&free, &[shape_of(case.free.0)])?;
    // Without a name: a label would cover the dots.
    stage.watched = vec![("", still), ("", free)];
    stage.variant = Variant {
        number,
        says: case.says,
        camera: Some(case.camera),
        dot: case.sizes[0],
        normal: case.sizes[1],
    };
    Ok(())
}

fn next(stage: &mut Stage) {
    stage.touch();
    let number = (stage.variant.number + 1) % cases().len() as u32;
    if let Err(error) = show(stage, number) {
        stage.message = format!("the pair was refused: {error:?}");
    }
}
