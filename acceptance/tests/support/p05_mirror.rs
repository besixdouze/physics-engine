//! The map between Unity's axes and the engine's, as the test's own table: written from
//! `docs/spec/FFI.md` 9 and not from `phys_ffi::convert`. With it, the wrong maps that the
//! tests must refuse.
//!
//! Where the table comes from: a change of handedness is a linear map `P` of determinant -1,
//! here the mirror of Z. A vector becomes `P v`. A vector that is defined by a cross product
//! becomes `-P w`, because `(P a) x (P b) = -P (a x b)`. The check `at_05_01` does not trust
//! the table either: it holds it to Unity's rule for turning a vector.

/// A map of the three kinds of numbers that cross the boundary.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    pub name: &'static str,
    pub vector: fn([f32; 3]) -> [f32; 3],
    pub axial: fn([f32; 3]) -> [f32; 3],
    pub rotation: fn([f32; 4]) -> [f32; 4],
}

fn flip_z(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[1], -v[2]]
}

fn flip_x_y(w: [f32; 3]) -> [f32; 3] {
    [-w[0], -w[1], w[2]]
}

/// `FFI.md` 9, the table "Unity".
pub const UNITY: Map = Map {
    name: "FFI.md 9",
    vector: flip_z,
    axial: flip_x_y,
    rotation: |q| [-q[0], -q[1], q[2], q[3]],
};

/// The wrong maps of AT-05-01's negative check, each with one fault.
pub const WRONG: [Map; 5] = [
    Map {
        name: "the naive rotation (x, y, -z, w)",
        rotation: |q| [q[0], q[1], -q[2], q[3]],
        ..UNITY
    },
    Map {
        name: "an angular velocity treated as an ordinary vector",
        axial: flip_z,
        ..UNITY
    },
    Map {
        name: "the conjugate rotation (-x, -y, -z, w)",
        rotation: |q| [-q[0], -q[1], -q[2], q[3]],
        ..UNITY
    },
    Map {
        name: "X mirrored in the vectors in place of Z",
        vector: |v| [-v[0], v[1], v[2]],
        ..UNITY
    },
    Map {
        name: "nothing converted but the vectors",
        axial: |w| w,
        rotation: |q| q,
        ..UNITY
    },
];
