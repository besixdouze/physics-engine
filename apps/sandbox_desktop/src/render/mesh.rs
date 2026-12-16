//! The meshes: one for each kind of shape, all of unit size. A copy of a mesh is drawn with
//! its own three axes, so the sizes of a shape are in its instance and not in the mesh.

use phys_collision::HullAsset;
use phys_world::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Position and outward normal.
pub type Vertex = [f32; 6];

/// Around a round mesh, and from pole to pole.
const AROUND: u32 = 32;
const DOWN: u32 = 16;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    /// Triangles, counter-clockwise seen from outside; or pairs of points for lines.
    pub indices: Vec<u32>,
}

impl Mesh {
    /// A grid of `rows` by `AROUND` quads. `point` gives the vertex of a row (0 at the
    /// top) and of an angle about Y.
    fn turned(rows: u32, point: impl Fn(f32, f32) -> Vertex) -> Mesh {
        let mut mesh = Mesh::default();
        for row in 0..=rows {
            for step in 0..=AROUND {
                let angle = step as f32 / AROUND as f32 * TAU;
                mesh.vertices.push(point(row as f32 / rows as f32, angle));
            }
        }
        for row in 0..rows {
            for step in 0..AROUND {
                let a = row * (AROUND + 1) + step;
                let b = a + AROUND + 1;
                mesh.indices.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
        mesh
    }

    /// Part of a ball of radius 1 from the top pole down to `to`, radians from the pole.
    fn ball_down_to(to: f32, rows: u32) -> Mesh {
        Mesh::turned(rows, |part, angle| {
            let (s, c) = (part * to).sin_cos();
            let p = [s * angle.sin(), c, s * angle.cos()];
            [p[0], p[1], p[2], p[0], p[1], p[2]]
        })
    }
}

/// A ball of radius 1.
pub fn sphere() -> Mesh {
    Mesh::ball_down_to(PI, DOWN)
}

/// The upper half of a ball of radius 1, open below: one end of a capsule.
pub fn dome() -> Mesh {
    Mesh::ball_down_to(FRAC_PI_2, DOWN / 2)
}

/// The side of a cylinder of radius 1 about Y, from -1 to 1, open at both ends: the middle
/// of a capsule.
pub fn cylinder() -> Mesh {
    Mesh::turned(1, |part, angle| {
        let (s, c) = angle.sin_cos();
        [s, 1.0 - 2.0 * part, c, s, 0.0, c]
    })
}

/// A box from -1 to 1 on each axis.
pub fn cube() -> Mesh {
    let mut mesh = Mesh::default();
    for axis in 0..3 {
        for side in [-1.0f32, 1.0] {
            let first = mesh.vertices.len() as u32;
            // `u x v` is the outward normal.
            let (u, v) = if side > 0.0 {
                ((axis + 1) % 3, (axis + 2) % 3)
            } else {
                ((axis + 2) % 3, (axis + 1) % 3)
            };
            for (s, t) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let mut vertex = [0.0f32; 6];
                vertex[axis] = side;
                vertex[u] = s;
                vertex[v] = t;
                vertex[3 + axis] = side;
                mesh.vertices.push(vertex);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
    mesh
}

/// The surface of a hull asset, with the triangles the engine made of it. Flat sides look
/// flat: each triangle has its own corners.
pub fn hull(asset: &HullAsset) -> Mesh {
    let mut mesh = Mesh::default();
    let corners = asset.corners();
    for triangle in asset.triangles() {
        let [a, b, c] = triangle.map(|corner| corners[usize::from(corner)]);
        let across = (b - a).cross(c - a);
        let length = across.length();
        let normal = if length > 0.0 {
            across.scale(1.0 / length)
        } else {
            Vec3::ZERO
        };
        for p in [a, b, c] {
            mesh.indices.push(mesh.vertices.len() as u32);
            mesh.vertices
                .push([p.x, p.y, p.z, normal.x, normal.y, normal.z]);
        }
    }
    mesh
}

/// The twelve edges of a box from -1 to 1, as lines.
pub fn wire_cube() -> Mesh {
    let mut mesh = Mesh::default();
    for corner in 0..8u32 {
        let side = |bit: u32| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };
        mesh.vertices
            .push([side(0), side(1), side(2), 0.0, 0.0, 0.0]);
        for bit in 0..3 {
            if corner >> bit & 1 == 0 {
                mesh.indices.extend([corner, corner | 1 << bit]);
            }
        }
    }
    mesh
}

/// One line from 0 to 1 on X. An instance's first axis says where it goes.
pub fn segment() -> Mesh {
    Mesh {
        vertices: vec![[0.0; 6], [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]],
        indices: vec![0, 1],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners_of(mesh: &Mesh, triangle: &[u32]) -> [[Vec3; 2]; 3] {
        [0, 1, 2].map(|k| {
            let v = mesh.vertices[triangle[k] as usize];
            [Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5])]
        })
    }

    /// Six times the volume the triangles close, seen from the origin; and a check that
    /// every triangle is counter-clockwise from outside and the normals agree with it.
    fn checked_volume(mesh: &Mesh) -> f64 {
        let mut volume = 0.0;
        assert_eq!(mesh.indices.len() % 3, 0);
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] = corners_of(mesh, triangle);
            let across = (b[0] - a[0]).cross(c[0] - a[0]);
            volume += f64::from(a[0].dot(b[0].cross(c[0]))) / 6.0;
            // The quads at a pole have one triangle with no area.
            if across.length() < 1e-6 {
                continue;
            }
            for [_, normal] in [a, b, c] {
                assert!((normal.length() - 1.0).abs() < 1e-5);
                assert!(
                    across.dot(normal) > 0.0,
                    "a triangle or a normal is inside out"
                );
            }
        }
        volume
    }

    #[test]
    fn the_closed_meshes_hold_their_volume() {
        assert!((checked_volume(&cube()) - 8.0).abs() < 1e-6);
        // A ball of flat pieces is a little smaller than the ball.
        let ball = checked_volume(&sphere());
        let exact = 4.0 / 3.0 * std::f64::consts::PI;
        assert!(ball < exact && ball > 0.97 * exact, "{ball}");
    }

    #[test]
    fn two_domes_and_a_side_are_a_capsule() {
        // The dome is open at y = 0 and the side at both ends. Seen from the origin, the
        // open disc of the dome closes nothing, and the side closes two cones less than
        // the cylinder: pi * 2 - 2 * pi / 3.
        let dome = checked_volume(&dome());
        let half = 2.0 / 3.0 * std::f64::consts::PI;
        assert!(dome < half && dome > 0.97 * half, "{dome}");
        let side = checked_volume(&cylinder());
        let exact = std::f64::consts::PI * (2.0 - 2.0 / 3.0);
        assert!(side < exact && side > 0.98 * exact, "{side}");
        assert!(dome_edge_is_the_circle());
    }

    fn dome_edge_is_the_circle() -> bool {
        let mesh = dome();
        let last = &mesh.vertices[mesh.vertices.len() - (AROUND as usize + 1)..];
        last.iter()
            .all(|v| v[1].abs() < 1e-6 && (v[0].hypot(v[2]) - 1.0).abs() < 1e-6)
    }

    #[test]
    fn a_hulls_mesh_is_its_triangles() {
        let points = crate::scenes::hull_points();
        for points in &points {
            let asset = HullAsset::build(points).expect("a hull");
            let mesh = hull(&asset);
            assert_eq!(mesh.indices.len(), asset.triangles().len() * 3);
            let volume = checked_volume(&mesh);
            // The engine's own solid of density 1 has the same volume.
            let mass = asset.unit_solid().mass;
            assert!((volume / mass - 1.0).abs() < 1e-5, "{volume} {mass}");
        }
    }

    #[test]
    fn the_lines_are_the_edges() {
        let wire = wire_cube();
        assert_eq!((wire.vertices.len(), wire.indices.len()), (8, 24));
        for edge in wire.indices.chunks(2) {
            let (a, b) = (
                wire.vertices[edge[0] as usize],
                wire.vertices[edge[1] as usize],
            );
            let differing = (0..3).filter(|k| a[*k] != b[*k]).count();
            assert_eq!(differing, 1, "an edge goes along one axis");
        }
        let line = segment();
        assert_eq!(line.vertices[1][0] - line.vertices[0][0], 1.0);
    }
}
