//! Oracles for mass properties (AT-03-02; also the bodies of AT-03-04, 05, 06, 11).
//! Nothing here comes from the engine.
//!
//! Two oracles that share no formula:
//! 1. **Exact integration in `f64`.** Sphere and box: textbook closed forms. Capsule: the
//!    closed form of `docs/spec/MATH.md` 4.2, checked here against a slice integration
//!    that uses only the capsule's outline. Convex hull: the hull is found by brute force
//!    (every triple of points is a face if all other points lie on one side), then signed
//!    tetrahedra are summed (M. Eberly, "Polyhedral Mass Properties (Revisited)", 2002,
//!    gives the monomial integrals over a tetrahedron). Compound: the parts added with the
//!    parallel-axis rule (`MATH.md` 4.4).
//! 2. **Point sampling.** One million seeded points on a jittered grid in boxes around the
//!    parts; mass, centre and second moments are plain sums over the points that fall
//!    inside. No closed form, no tetrahedra, no parallel-axis rule.

use super::num::*;
use super::rng::{Draw, Rng};

/// A shape in its own frame. Every number is the exact `f64` of an `f32`, so the engine
/// can be given the same input bits.
#[derive(Clone, Debug)]
pub enum Geom {
    Sphere {
        radius: f64,
    },
    Box {
        half: V3,
    },
    /// Along Y; the cylinder part is `2 * half_height` long.
    Capsule {
        half_height: f64,
        radius: f64,
    },
    Hull {
        points: Vec<V3>,
    },
}

/// A shape attached to a body: geometry, local pose and density.
#[derive(Clone, Debug)]
pub struct Part {
    pub geom: Geom,
    pub pos: V3,
    /// Unit length to `f32` accuracy; the oracle normalises it again in `f64`.
    pub rot: Q4,
    pub density: f64,
}

/// Mass, centre of mass and the inertia tensor about the centre, in one frame.
#[derive(Clone, Copy, Debug)]
pub struct Props {
    pub mass: f64,
    pub center: V3,
    pub inertia: M3,
}

/// What a pass rule looks at: the form the engine reports (`MATH.md` 2.4).
#[derive(Clone, Copy, Debug)]
pub struct Principal {
    pub mass: f64,
    pub center: V3,
    /// Ascending.
    pub moments: V3,
    /// Unit axes of the three moments, in the frame of `center`.
    pub axes: [V3; 3],
}

pub fn principal(p: &Props) -> Principal {
    let (moments, axes) = sym_eigen(p.inertia);
    Principal {
        mass: p.mass,
        center: p.center,
        moments,
        axes,
    }
}

const PI: f64 = std::f64::consts::PI;

pub fn sphere_props(radius: f64, density: f64) -> Props {
    let mass = density * 4.0 / 3.0 * PI * radius * radius * radius;
    let i = 0.4 * mass * radius * radius;
    Props {
        mass,
        center: [0.0; 3],
        inertia: mat_diag([i, i, i]),
    }
}

/// Full sides `a, b, c = 2 half`: `Ixx = m (b^2 + c^2) / 12`.
pub fn box_props(half: V3, density: f64) -> Props {
    let (a, b, c) = (2.0 * half[0], 2.0 * half[1], 2.0 * half[2]);
    let mass = density * a * b * c;
    let inertia = mat_diag([
        mass * (b * b + c * c) / 12.0,
        mass * (a * a + c * c) / 12.0,
        mass * (a * a + b * b) / 12.0,
    ]);
    Props {
        mass,
        center: [0.0; 3],
        inertia,
    }
}

/// The closed form of `MATH.md` 4.2.
pub fn capsule_props(half_height: f64, radius: f64, density: f64) -> Props {
    let (l, r) = (2.0 * half_height, radius);
    let mc = density * PI * r * r * l;
    let mh = density * 2.0 / 3.0 * PI * r * r * r;
    let iyy = mc * r * r / 2.0 + 2.0 * 0.4 * mh * r * r;
    let ixx = mc * (r * r / 4.0 + l * l / 12.0)
        + 2.0 * mh * (83.0 / 320.0 * r * r + (l / 2.0 + 3.0 * r / 8.0).powi(2));
    Props {
        mass: mc + 2.0 * mh,
        center: [0.0; 3],
        inertia: mat_diag([ixx, iyy, ixx]),
    }
}

/// The same capsule from its outline alone: thin discs along Y, midpoint rule. A disc of
/// radius `p` and thickness `dy` at height `y` has mass `density pi p^2 dy`, moment
/// `p^2 / 2` per unit mass about Y and `p^2 / 4 + y^2` about X.
pub fn capsule_props_by_slices(
    half_height: f64,
    radius: f64,
    density: f64,
    slices: usize,
) -> Props {
    let top = half_height + radius;
    let dy = 2.0 * top / slices as f64;
    let (mut mass, mut iyy, mut ixx) = (0.0, 0.0, 0.0);
    for k in 0..slices {
        let y = -top + (k as f64 + 0.5) * dy;
        let beyond = (y.abs() - half_height).max(0.0);
        let p2 = radius * radius - beyond * beyond;
        let dm = density * PI * p2 * dy;
        mass += dm;
        iyy += dm * p2 / 2.0;
        ixx += dm * (p2 / 4.0 + y * y);
    }
    Props {
        mass,
        center: [0.0; 3],
        inertia: mat_diag([ixx, iyy, ixx]),
    }
}

/// The faces of the convex hull of `points`, by brute force, each wound counter-clockwise
/// seen from outside. Panics if the points are not in general position (four hull points
/// in one plane): the test generators never make such a set, and a silent wrong hull
/// would be worse than a stop.
pub fn hull_triangles(points: &[V3]) -> Vec<[usize; 3]> {
    let n = points.len();
    assert!(n >= 4, "a hull needs at least four points");
    let mut extent: f64 = 0.0;
    for p in points {
        extent = extent.max(norm(sub(*p, points[0])));
    }
    let mut faces = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let (a, b, c) = (points[i], points[j], points[k]);
                let normal = cross(sub(b, a), sub(c, a));
                let eps = 1e-10 * norm(normal) * extent;
                let (mut above, mut below, mut on_plane) = (false, false, false);
                for (m, p) in points.iter().enumerate() {
                    if m == i || m == j || m == k {
                        continue;
                    }
                    let side = dot(sub(*p, a), normal);
                    if side > eps {
                        above = true;
                    } else if side < -eps {
                        below = true;
                    } else {
                        on_plane = true;
                    }
                    if above && below {
                        break;
                    }
                }
                if above && below {
                    continue;
                }
                assert!(
                    norm(normal) > 0.0 && !on_plane,
                    "oracle: hull points not in general position"
                );
                // All other points are on one side. Outward is away from them.
                faces.push(if above { [i, k, j] } else { [i, j, k] });
            }
        }
    }
    // A closed surface: every directed edge appears once, and its reverse once.
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for f in &faces {
        edges.extend([(f[0], f[1]), (f[1], f[2]), (f[2], f[0])]);
    }
    for &(u, v) in &edges {
        assert_eq!(
            edges.iter().filter(|&&e| e == (u, v)).count(),
            1,
            "oracle: hull is not a closed surface"
        );
        assert_eq!(
            edges.iter().filter(|&&e| e == (v, u)).count(),
            1,
            "oracle: hull is not a closed surface"
        );
    }
    faces
}

/// Mass properties of a closed triangle mesh by signed tetrahedra (`MATH.md` 4.3). The
/// tetrahedra start at the first vertex, not at the origin, so that a small mesh far from
/// the origin loses no digits. With `d = a . (b x c)` and `s = a + b + c`, the integrals
/// over the tetrahedron `(0, a, b, c)` are: volume `d / 6`; of `x`: `d s / 24`; of
/// `x x^T`: `d (s s^T + a a^T + b b^T + c c^T) / 120`.
pub fn mesh_props(points: &[V3], triangles: &[[usize; 3]], density: f64) -> Props {
    let origin = points[0];
    let mut volume = 0.0;
    let mut first = [0.0; 3];
    let mut second = [[0.0; 3]; 3];
    for t in triangles {
        let (a, b, c) = (
            sub(points[t[0]], origin),
            sub(points[t[1]], origin),
            sub(points[t[2]], origin),
        );
        let d = dot(a, cross(b, c));
        let s = add(add(a, b), c);
        volume += d / 6.0;
        first = add(first, scale(s, d / 24.0));
        for i in 0..3 {
            for j in 0..3 {
                second[i][j] += d / 120.0 * (s[i] * s[j] + a[i] * a[j] + b[i] * b[j] + c[i] * c[j]);
            }
        }
    }
    let mass = density * volume;
    let local_center = scale(first, 1.0 / volume);
    let trace = second[0][0] + second[1][1] + second[2][2];
    let mut about_origin = mat_scale(second, -density);
    for (i, row) in about_origin.iter_mut().enumerate() {
        row[i] += density * trace;
    }
    let inertia = mat_add(
        about_origin,
        mat_scale(point_inertia(mass, local_center), -1.0),
    );
    Props {
        mass,
        center: add(local_center, origin),
        inertia,
    }
}

pub fn hull_props(points: &[V3], density: f64) -> Props {
    mesh_props(points, &hull_triangles(points), density)
}

/// The part's properties in its own frame.
pub fn geom_props(geom: &Geom, density: f64) -> Props {
    match geom {
        Geom::Sphere { radius } => sphere_props(*radius, density),
        Geom::Box { half } => box_props(*half, density),
        Geom::Capsule {
            half_height,
            radius,
        } => capsule_props(*half_height, *radius, density),
        Geom::Hull { points } => hull_props(points, density),
    }
}

/// Oracle 1 for a body: every part turned into the body's frame and added with the
/// parallel-axis rule (`MATH.md` 4.4).
pub fn body_props(parts: &[Part]) -> Props {
    let mut mass = 0.0;
    let mut first = [0.0; 3];
    let mut placed = Vec::new();
    for part in parts {
        let local = geom_props(&part.geom, part.density);
        let r = qmat(qnormalize(part.rot));
        let center = add(part.pos, mat_vec(r, local.center));
        let inertia = mat_mul(mat_mul(r, local.inertia), mat_t(r));
        mass += local.mass;
        first = add(first, scale(center, local.mass));
        placed.push((local.mass, center, inertia));
    }
    let center = scale(first, 1.0 / mass);
    let mut inertia = [[0.0; 3]; 3];
    for (m, c, i) in placed {
        inertia = mat_add(inertia, mat_add(i, point_inertia(m, sub(c, center))));
    }
    Props {
        mass,
        center,
        inertia,
    }
}

/// The largest distance from `center` to any point of the body, to within the size of a
/// part (an upper bound). The scale for "relative" errors of a centre.
pub fn body_radius(parts: &[Part], center: V3) -> f64 {
    let mut radius: f64 = 0.0;
    for part in parts {
        let r = qmat(qnormalize(part.rot));
        let reach = match &part.geom {
            Geom::Sphere { radius } => *radius,
            Geom::Box { half } => norm(*half),
            Geom::Capsule {
                half_height,
                radius,
            } => half_height + radius,
            Geom::Hull { points } => {
                let mut far: f64 = 0.0;
                for p in points {
                    far = far.max(norm(sub(add(part.pos, mat_vec(r, *p)), center)));
                }
                radius = radius.max(far);
                continue;
            }
        };
        radius = radius.max(norm(sub(part.pos, center)) + reach);
    }
    radius
}

/// The number of sample points of oracle 2 (`docs/spec/ACCEPTANCE.md` AT-03-02).
pub const SAMPLE_POINTS: usize = 1_000_000;

/// Oracle 2: point sampling. Each part gets a box in a frame of its own (for a hull: the
/// principal frame of its vertices, so that the box is tight) and an `n x n x n` jittered
/// grid of points in it, at least `SAMPLE_POINTS` in all. A point counts if it is inside
/// the part. The point's `x` and `y` are drawn once per grid column and its `z` once per
/// cell; where the column's line is inside the part is found once per column.
pub fn sampled_props(parts: &[Part], seed: u64) -> Props {
    let mut rng = Rng::new(seed, 0x5A3D_11E5);
    let mut n = 1usize;
    while n * n * n * parts.len() < SAMPLE_POINTS {
        n += 1;
    }
    let mut mass = 0.0;
    let mut first = [0.0; 3];
    let mut second = [[0.0; 3]; 3];
    for part in parts {
        // The sampling frame: body point = origin + basis (as columns) * u.
        let rot = qmat(qnormalize(part.rot));
        let (basis, origin, lo, hi, planes) = match &part.geom {
            Geom::Sphere { radius } => (rot, part.pos, [-radius; 3], [*radius; 3], Vec::new()),
            Geom::Box { half } => (rot, part.pos, scale(*half, -1.0), *half, Vec::new()),
            Geom::Capsule {
                half_height,
                radius,
            } => {
                let top = half_height + radius;
                (
                    rot,
                    part.pos,
                    [-radius, -top, -radius],
                    [*radius, top, *radius],
                    Vec::new(),
                )
            }
            Geom::Hull { points } => {
                let mut mean = [0.0; 3];
                for p in points {
                    mean = add(mean, scale(*p, 1.0 / points.len() as f64));
                }
                let mut cov = [[0.0; 3]; 3];
                for p in points {
                    let d = sub(*p, mean);
                    for i in 0..3 {
                        for j in 0..3 {
                            cov[i][j] += d[i] * d[j];
                        }
                    }
                }
                let (_, axes) = sym_eigen(cov);
                let frame_t: M3 = [axes[0], axes[1], axes[2]]; // rows are the axes
                let local: Vec<V3> = points
                    .iter()
                    .map(|p| mat_vec(frame_t, sub(*p, mean)))
                    .collect();
                let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for u in &local {
                    for i in 0..3 {
                        lo[i] = lo[i].min(u[i]);
                        hi[i] = hi[i].max(u[i]);
                    }
                }
                let mut planes = Vec::new();
                for t in hull_triangles(&local) {
                    let normal =
                        cross(sub(local[t[1]], local[t[0]]), sub(local[t[2]], local[t[0]]));
                    planes.push((normal, dot(normal, local[t[0]])));
                }
                (
                    mat_mul(rot, mat_t(frame_t)),
                    add(part.pos, mat_vec(rot, mean)),
                    lo,
                    hi,
                    planes,
                )
            }
        };
        let cell = [
            (hi[0] - lo[0]) / n as f64,
            (hi[1] - lo[1]) / n as f64,
            (hi[2] - lo[2]) / n as f64,
        ];
        let (mut count, mut s1, mut s2) = (0u64, [0.0; 3], [[0.0; 3]; 3]);
        for i in 0..n {
            for j in 0..n {
                let x = lo[0] + (i as f64 + rng.unit()) * cell[0];
                let y = lo[1] + (j as f64 + rng.unit()) * cell[1];
                // Where the line through (x, y) along z is inside the part.
                let (mut z_lo, mut z_hi) = (lo[2], hi[2]);
                match &part.geom {
                    Geom::Sphere { radius } => {
                        let d2 = radius * radius - x * x - y * y;
                        (z_lo, z_hi) = if d2 >= 0.0 {
                            (-d2.sqrt(), d2.sqrt())
                        } else {
                            (1.0, -1.0)
                        };
                    }
                    Geom::Box { .. } => {}
                    Geom::Capsule {
                        half_height,
                        radius,
                    } => {
                        let beyond = (y.abs() - half_height).max(0.0);
                        let d2 = radius * radius - x * x - beyond * beyond;
                        (z_lo, z_hi) = if d2 >= 0.0 {
                            (-d2.sqrt(), d2.sqrt())
                        } else {
                            (1.0, -1.0)
                        };
                    }
                    Geom::Hull { .. } => {
                        for (normal, offset) in &planes {
                            // Inside: normal . u <= offset.
                            let rest = offset - normal[0] * x - normal[1] * y;
                            if normal[2] > 0.0 {
                                z_hi = z_hi.min(rest / normal[2]);
                            } else if normal[2] < 0.0 {
                                z_lo = z_lo.max(rest / normal[2]);
                            } else if rest < 0.0 {
                                (z_lo, z_hi) = (1.0, -1.0);
                            }
                        }
                    }
                }
                for k in 0..n {
                    let z = lo[2] + (k as f64 + rng.unit()) * cell[2];
                    if z < z_lo || z > z_hi {
                        continue;
                    }
                    let u = [x, y, z];
                    count += 1;
                    s1 = add(s1, u);
                    for a in 0..3 {
                        for b in 0..3 {
                            s2[a][b] += u[a] * u[b];
                        }
                    }
                }
            }
        }
        assert!(count > 0, "oracle: no sample point fell inside a part");
        let box_volume = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
        let part_mass = part.density * box_volume * count as f64 / (n * n * n) as f64;
        let mean_u = scale(s1, 1.0 / count as f64);
        let mean_uu = mat_scale(s2, 1.0 / count as f64);
        // x = origin + B u, so E[x] = origin + B E[u] and
        // E[x x^T] = origin origin^T + origin (B E[u])^T + (B E[u]) origin^T + B E[u u^T] B^T.
        let bu = mat_vec(basis, mean_u);
        let buu = mat_mul(mat_mul(basis, mean_uu), mat_t(basis));
        mass += part_mass;
        first = add(first, scale(add(origin, bu), part_mass));
        for a in 0..3 {
            for b in 0..3 {
                second[a][b] += part_mass
                    * (origin[a] * origin[b] + origin[a] * bu[b] + bu[a] * origin[b] + buu[a][b]);
            }
        }
    }
    let center = scale(first, 1.0 / mass);
    let trace = second[0][0] + second[1][1] + second[2][2];
    let mut about_origin = mat_scale(second, -1.0);
    for (i, row) in about_origin.iter_mut().enumerate() {
        row[i] += trace;
    }
    let inertia = mat_add(about_origin, mat_scale(point_inertia(mass, center), -1.0));
    Props {
        mass,
        center,
        inertia,
    }
}

/// The pass rule of AT-03-02: mass, centre and the three principal moments within `rel`
/// (relative), and, if `axis_tol` is given, each principal axis whose moment differs from
/// both others by more than 1% within that angle, up to its sign. The centre's error is
/// taken relative to `center_scale`.
pub fn compare(
    got: &Principal,
    want: &Principal,
    rel: f64,
    center_scale: f64,
    axis_tol: Option<f64>,
) -> Result<(), String> {
    if !within((got.mass - want.mass).abs(), rel * want.mass) {
        return Err(format!(
            "mass {} but the oracle has {}",
            got.mass, want.mass
        ));
    }
    let off = norm(sub(got.center, want.center));
    if !within(off, rel * center_scale) {
        return Err(format!(
            "centre off by {off} m (allowed {} m)",
            rel * center_scale
        ));
    }
    for i in 0..3 {
        if !within(
            (got.moments[i] - want.moments[i]).abs(),
            rel * want.moments[i],
        ) {
            return Err(format!(
                "principal moments {:?} but the oracle has {:?}",
                got.moments, want.moments
            ));
        }
    }
    if let Some(tol) = axis_tol {
        for i in 0..3 {
            let apart = |j: usize| {
                (want.moments[i] - want.moments[j]).abs()
                    > 0.01 * want.moments[i].max(want.moments[j])
            };
            if !(apart((i + 1) % 3) && apart((i + 2) % 3)) {
                continue;
            }
            let c = dot(got.axes[i], want.axes[i]).abs().min(1.0);
            let s = norm(cross(got.axes[i], want.axes[i]));
            let angle = s.atan2(c);
            if !within(angle, tol) {
                return Err(format!(
                    "principal axis {i} off by {angle} rad (allowed {tol})"
                ));
            }
        }
    }
    Ok(())
}

/// The largest relative difference in mass and in the three principal moments: how far
/// two oracles are apart. Centres and axes are compared by `compare`.
pub fn spread(a: &Principal, b: &Principal) -> f64 {
    let mut worst = (a.mass / b.mass - 1.0).abs();
    for i in 0..3 {
        worst = worst.max((a.moments[i] / b.moments[i] - 1.0).abs());
    }
    worst
}

/// The wrong model of AT-03-02's negative check: the body's axis-aligned bounding box as
/// a solid box of the same density.
pub fn bounding_box_model(points: &[V3], density: f64) -> Principal {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in points {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let mut props = box_props(scale(sub(hi, lo), 0.5), density);
    props.center = scale(add(lo, hi), 0.5);
    principal(&props)
}

/// The exact `f64` of the nearest `f32`.
fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

fn r32v(v: V3) -> V3 {
    [r32(v[0]), r32(v[1]), r32(v[2])]
}

/// A rotation as the exact `f64` of a quaternion normalised in `f32`.
pub fn rot32(q: Q4) -> Q4 {
    q4_of(q4_to_f32(q))
}

/// AT-03-02's ranges: every full dimension from 0.02 m to 5 m, the longest at most 50
/// times the shortest. Returns three full sides.
pub const SIZE_MIN: f64 = 0.02;
pub const SIZE_MAX: f64 = 5.0;
pub const ASPECT_MAX: f64 = 50.0;
pub const DENSITY_MIN: f64 = 100.0;
pub const DENSITY_MAX: f64 = 5000.0;
pub const HULL_OFFSET_MAX: f64 = 100.0;

fn sides(d: &mut Draw) -> V3 {
    let longest = d.log_range(SIZE_MIN, SIZE_MAX);
    let floor = SIZE_MIN.max(longest / ASPECT_MAX);
    let b = d.log_range(floor, longest);
    let c = d.log_range(floor, longest);
    [longest, b, c]
}

pub fn gen_sphere(d: &mut Draw) -> Geom {
    Geom::Sphere {
        radius: r32(d.log_range(SIZE_MIN, SIZE_MAX) / 2.0),
    }
}

pub fn gen_box(d: &mut Draw) -> Geom {
    let s = sides(d);
    // Which axis is the long one is random.
    let turn = d.rng().int(0, 2) as usize;
    Geom::Box {
        half: r32v([
            s[turn] / 2.0,
            s[(turn + 1) % 3] / 2.0,
            s[(turn + 2) % 3] / 2.0,
        ]),
    }
}

/// Diameter from 0.02 m to 5 m; whole length from 1.02 to 50 diameters, at most 5 m.
pub fn gen_capsule(d: &mut Draw) -> Geom {
    let diameter = d.log_range(SIZE_MIN, SIZE_MAX / 1.02);
    let length = (diameter * d.log_range(1.02, ASPECT_MAX)).min(SIZE_MAX);
    Geom::Capsule {
        half_height: r32((length - diameter) / 2.0),
        radius: r32(diameter / 2.0),
    }
}

/// 4 to 64 random points in a box with AT-03-02's sizes, turned by a random rotation and
/// moved `offset` metres from the origin in a random direction.
pub fn gen_hull(d: &mut Draw, offset: f64) -> Geom {
    let count = d.int(4, 64) as usize;
    let s = sides(d);
    let rot = qmat(d.rng().quat());
    let shift = scale(d.rng().unit_vec(), offset);
    let mut points = Vec::with_capacity(count);
    for _ in 0..count {
        let rng = d.rng();
        let p = [
            rng.range(-0.5, 0.5) * s[0],
            rng.range(-0.5, 0.5) * s[1],
            rng.range(-0.5, 0.5) * s[2],
        ];
        points.push(r32v(add(mat_vec(rot, p), shift)));
    }
    Geom::Hull { points }
}

pub fn gen_density(d: &mut Draw) -> f64 {
    r32(d.log_range(DENSITY_MIN, DENSITY_MAX))
}

/// A shape of a random kind at the body's origin, unturned.
pub fn gen_any_geom(d: &mut Draw) -> Geom {
    match d.rng().int(0, 3) {
        0 => gen_sphere(d),
        1 => gen_box(d),
        2 => gen_capsule(d),
        _ => gen_hull(d, 0.0),
    }
}

fn reach(geom: &Geom) -> f64 {
    match geom {
        Geom::Sphere { radius } => *radius,
        Geom::Box { half } => norm(*half),
        Geom::Capsule {
            half_height,
            radius,
        } => half_height + radius,
        Geom::Hull { points } => points.iter().map(|p| norm(*p)).fold(0.0, f64::max),
    }
}

/// A compound of 2 to 6 parts of random kinds, turned at random and placed so that their
/// bounding spheres do not touch: "children overlap nowhere".
pub fn gen_compound(d: &mut Draw) -> Vec<Part> {
    let count = d.int(2, 6) as usize;
    let mut parts: Vec<Part> = Vec::new();
    let mut spheres: Vec<(V3, f64)> = Vec::new();
    for _ in 0..count {
        let geom = gen_any_geom(d);
        let density = gen_density(d);
        let rot = rot32(d.rng().quat());
        let radius = reach(&geom);
        let mut spread = radius;
        let pos = loop {
            let rng = d.rng();
            let candidate = r32v(scale(rng.unit_vec(), rng.range(0.0, spread)));
            if spheres
                .iter()
                .all(|(c, r)| norm(sub(candidate, *c)) > 1.05 * (r + radius))
            {
                break candidate;
            }
            spread = spread * 1.3 + 0.01;
        };
        spheres.push((pos, radius));
        parts.push(Part {
            geom,
            pos,
            rot,
            density,
        });
    }
    parts
}

/// One part at the body's origin, unturned.
pub fn single(geom: Geom, density: f64) -> Vec<Part> {
    vec![Part {
        geom,
        pos: [0.0; 3],
        rot: IDENTITY_Q,
        density,
    }]
}

/// The volume of a body: its mass at density 1.
pub fn volume(parts: &[Part]) -> f64 {
    let unit: Vec<Part> = parts
        .iter()
        .map(|p| Part {
            density: 1.0,
            ..p.clone()
        })
        .collect();
    body_props(&unit).mass
}
