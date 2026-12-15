//! The oracle and the pass rules of AT-04-03 (`docs/spec/ACCEPTANCE.md`, Phase 4;
//! `docs/spec/MATH.md` 5.4 and 14): ray casts and overlap queries against "a brute-force
//! test of every shape", and the wrong query models the rules must reject (the N-oracles).
//!
//! **Independent of any broad-phase:** every function here loops over every shape and asks
//! `p04_geom.rs` about that one shape. The only shortcut is a ball around each shape that
//! can say "this shape is too far to matter" and never anything else. Nothing here imports
//! the engine.
//!
//! **What a hit is.** The engine works in `f32`, so a ray that passes a shape's surface
//! within the tolerance may be reported either way. The oracle therefore asks three
//! questions about each shape: does the ray enter the shape itself (the distance to
//! compare), the shape shrunk by a band (then the hit **must** be reported), the shape
//! grown by the band (only then it **may** be reported). The band is AT-04-03's own
//! tolerance taken on the shape's size.

use super::geom::{
    Placed, Solid, box_overlaps, ray_entry, ray_exit, sphere_overlaps, surface_normals,
};
use crate::p03::num::*;
use crate::p03::rng::Rng;

/// AT-04-03: "distance within 1e-4 relative + 1e-5 m. Reason: the engine works in `f32`
/// and the oracle in `f64`."
pub const DISTANCE_REL: f64 = 1.0e-4;
pub const DISTANCE_ABS: f64 = 1.0e-5;
/// A hit's point is `origin + distance * direction`, stored in `f32`: beside the
/// tolerance of the distance it may be off by this many gaps of an `f32` at the size of
/// its largest coordinate. Reason: one rounding of the product, one of the sum and one of
/// the stored value, each half a gap, and as much again for an origin given in `f32`.
pub const POINT_GAPS: f64 = 4.0;
/// AT-04-03 (`docs/DECISIONS.md` D-043, point 2): the normal of a hit is the shape's
/// outward surface normal at the hit point. The length of the difference of the two
/// vectors is within this, which is 0.06 degrees, and on a ball and a capsule within this
/// and `e / r` together: a surface of radius `r` turns by that much over the distance `e`
/// that the hit point itself may be off. Reason: 1e-3 is the engine's own rule for a unit
/// vector it is given (`BodyDesc::rotation`: "unit length within 1e-3"). An `f32` normal
/// turned by an `f32` rotation is good to about 1e-6, so an honest engine has room, and
/// any other face, or the direction against the ray, is far outside.
pub const NORMAL_TOLERANCE: f64 = 1.0e-3;

/// The tolerance of a distance `d`.
pub fn tolerance(d: f64) -> f64 {
    DISTANCE_REL * d + DISTANCE_ABS
}

/// How a body takes part, as the image stores it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Static,
    Kinematic,
    Dynamic,
}

/// One shape of the world for the query oracle.
#[derive(Clone, Debug)]
pub struct QueryShape {
    pub index: u32,
    /// `generation << 32 | index`, the bits of its handle.
    pub id: u64,
    /// The same of its body.
    pub body_id: u64,
    pub kind: Kind,
    pub enabled: bool,
    pub placed: Placed,
    /// The largest distance from `placed.pos` to a point of the shape.
    pub radius: f64,
}

/// `QueryFilter` as plain data. `exclude_body` 0 excludes nothing.
#[derive(Clone, Copy, Debug)]
pub struct Filter {
    pub statics: bool,
    pub kinematics: bool,
    pub dynamics: bool,
    pub exclude_body: u64,
}

impl Filter {
    pub const ALL: Filter = Filter {
        statics: true,
        kinematics: true,
        dynamics: true,
        exclude_body: 0,
    };

    /// A disabled body is never found (`docs/DECISIONS.md` D-042, point 4).
    fn takes(&self, s: &QueryShape) -> bool {
        s.enabled
            && s.body_id != self.exclude_body
            && match s.kind {
                Kind::Static => self.statics,
                Kind::Kinematic => self.kinematics,
                Kind::Dynamic => self.dynamics,
            }
    }
}

/// A ray as the engine is given it: every number the exact `f64` of an `f32`. The engine
/// normalises the direction; so does the oracle.
#[derive(Clone, Copy, Debug)]
pub struct RayCase {
    pub origin: V3,
    pub direction: V3,
    pub max_distance: f64,
}

/// Where a ray starts, as seen from one shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Inside the shrunk shape: the hit is at distance 0 with the normal against the ray.
    Inside,
    /// Within the band of the surface: inside or outside, the engine may see either.
    AtTheSurface,
    /// Outside the grown shape: the hit is where the ray enters.
    Outside,
}

/// What the oracle knows about one ray and one shape the ray may hit.
#[derive(Clone, Copy, Debug)]
pub struct RayTruth {
    pub index: u32,
    /// Where the ray enters the shape itself, if it does within the ray's length.
    pub exact: Option<f64>,
    /// The ray enters the shrunk shape well inside its length: the hit must be reported.
    pub must: bool,
    /// Where the ray enters the grown shape: no reported distance may be smaller.
    pub earliest: f64,
    /// Where the ray leaves the grown shape: no reported distance may be larger.
    pub latest: f64,
    pub start: Start,
}

fn band(size: f64) -> f64 {
    tolerance(size)
}

/// Every shape the ray may hit, in ascending shape index. Brute force over all shapes.
pub fn ray_truth(shapes: &[QueryShape], filter: &Filter, ray: &RayCase) -> Vec<RayTruth> {
    let d = unit(ray.direction);
    let max = ray.max_distance;
    let mut out = Vec::new();
    for s in shapes {
        if !filter.takes(s) {
            continue;
        }
        let b = band(2.0 * s.radius);
        // Too far to matter: the ball around the shape, grown by the band, is not reached.
        let to = sub(s.placed.pos, ray.origin);
        let along = dot(to, d).clamp(0.0, max + tolerance(max));
        if norm(sub(to, scale(d, along))) > s.radius + b {
            continue;
        }
        let Some(earliest) = ray_entry(&s.placed, ray.origin, d, b) else {
            continue;
        };
        if earliest > max + tolerance(max) {
            continue;
        }
        let exact = ray_entry(&s.placed, ray.origin, d, 0.0).filter(|t| *t <= max);
        let shrunk = ray_entry(&s.placed, ray.origin, d, -b);
        let must = exact.is_some() && shrunk.is_some_and(|t| t <= max - tolerance(max));
        out.push(RayTruth {
            index: s.index,
            exact,
            must,
            earliest,
            latest: ray_exit(&s.placed, ray.origin, d, b).unwrap_or(earliest),
            start: if shrunk == Some(0.0) {
                Start::Inside
            } else if earliest > 0.0 {
                Start::Outside
            } else {
                Start::AtTheSurface
            },
        });
    }
    out
}

fn check_hit(truth: &[RayTruth], max: f64, index: u32, distance: f64) -> Result<(), String> {
    let Ok(k) = truth.binary_search_by_key(&index, |t| t.index) else {
        return Err(format!(
            "shape {index} is reported at {distance}: the ray misses it by more than the \
             tolerance, or the filter excludes it"
        ));
    };
    let t = &truth[k];
    if !distance.is_finite() || distance < 0.0 || distance > max + tolerance(max) {
        return Err(format!(
            "shape {index}: the distance {distance} is outside the ray's length {max}"
        ));
    }
    match (t.must, t.exact) {
        (true, Some(exact)) => {
            if (distance - exact).abs() > tolerance(exact) {
                return Err(format!(
                    "shape {index}: distance {distance}, the oracle has {exact} (allowed {:e})",
                    tolerance(exact)
                ));
            }
        }
        _ => {
            if distance < t.earliest - tolerance(t.earliest) {
                return Err(format!(
                    "shape {index}: distance {distance} is before the ray can reach it ({})",
                    t.earliest
                ));
            }
            if distance > t.latest + tolerance(t.latest) {
                return Err(format!(
                    "shape {index}: distance {distance} is after the ray has left it ({})",
                    t.latest
                ));
            }
        }
    }
    Ok(())
}

/// The pass rule for the normal of one hit, on a shape that `truth` is about: the shape's
/// outward surface normal where the ray enters it, within `NORMAL_TOLERANCE`; at an edge
/// or a corner that of any face that meets there; for a ray that starts inside the shape
/// the direction against the ray. `Ok(false)` if the rule says nothing of this hit,
/// because the ray only may hit the shape: there it may touch any part of the surface.
///
/// The point is the oracle's own (`RayTruth::exact`), and a face counts as meeting there if
/// its plane is as near as a hit's point may be off: the tolerance of the distance and
/// `POINT_GAPS` at the size of the numbers the engine works with.
pub fn check_normal(
    s: &QueryShape,
    truth: &RayTruth,
    ray: &RayCase,
    normal: V3,
) -> Result<bool, String> {
    let direction = unit(ray.direction);
    let mut right: Vec<(V3, f64)> = Vec::new();
    if truth.start != Start::Outside {
        right.push((scale(direction, -1.0), 0.0));
    }
    if truth.start != Start::Inside {
        let Some(exact) = truth.exact.filter(|_| truth.must) else {
            return Ok(false);
        };
        let x = add(ray.origin, scale(direction, exact));
        let largest = max_abs(x).max(max_abs(s.placed.pos) + s.radius);
        let slack = tolerance(exact) + POINT_GAPS * ulp32(largest);
        right.extend(surface_normals(&s.placed, x, slack));
    }
    let close = |(n, turn): &(V3, f64)| within(norm(sub(normal, *n)), NORMAL_TOLERANCE + turn);
    if right.iter().any(close) {
        return Ok(true);
    }
    Err(format!(
        "shape {}: the normal {normal:?} is not the outward normal of its surface where the \
         ray enters it; right are {right:?} (a vector, and how far it may turn), each within \
         {NORMAL_TOLERANCE:e}",
        s.index
    ))
}

/// The pass rule for "all hits": every shape that must be hit is there once, nothing is
/// there that may not be hit, each distance is the oracle's within the tolerance, and
/// the list is in the documented order: by distance, then by shape index (`MATH.md` 5.4),
/// judged on the numbers the engine itself reports.
pub fn check_ray_all(truth: &[RayTruth], ray: &RayCase, hits: &[(u32, f64)]) -> Result<(), String> {
    for w in hits.windows(2) {
        let ((i0, d0), (i1, d1)) = (w[0], w[1]);
        if d0 > d1 || (d0 == d1 && i0 >= i1) {
            return Err(format!(
                "not in order of distance, then shape index: shape {i0} at {d0} before \
                 shape {i1} at {d1}"
            ));
        }
    }
    for &(index, distance) in hits {
        check_hit(truth, ray.max_distance, index, distance)?;
        if hits.iter().filter(|h| h.0 == index).count() != 1 {
            return Err(format!("shape {index} is reported twice"));
        }
    }
    for t in truth.iter().filter(|t| t.must) {
        if !hits.iter().any(|h| h.0 == t.index) {
            return Err(format!(
                "shape {} is not reported; the ray enters it at {:?}",
                t.index, t.exact
            ));
        }
    }
    Ok(())
}

/// The pass rule for "the nearest hit": no hit only if nothing must be hit; else a hit
/// that passes the rule of one hit, and no shape that must be hit is nearer than it by
/// more than the tolerance.
pub fn check_ray_nearest(
    truth: &[RayTruth],
    ray: &RayCase,
    hit: Option<(u32, f64)>,
) -> Result<(), String> {
    let Some((index, distance)) = hit else {
        return match truth.iter().find(|t| t.must) {
            Some(t) => Err(format!(
                "no hit, but the ray enters shape {} at {:?}",
                t.index, t.exact
            )),
            None => Ok(()),
        };
    };
    check_hit(truth, ray.max_distance, index, distance)?;
    for t in truth.iter().filter(|t| t.must && t.index != index) {
        let exact = t.exact.expect("a shape that must be hit has a distance");
        if exact + tolerance(exact) < distance - tolerance(distance) {
            return Err(format!(
                "shape {index} at {distance} is not the nearest: shape {} is hit at {exact}",
                t.index
            ));
        }
    }
    Ok(())
}

/// A query volume as the engine is given it.
#[derive(Clone, Debug)]
pub enum Volume {
    Sphere {
        center: V3,
        radius: f64,
    },
    /// A `Placed` whose solid is a box.
    Box(Placed),
}

impl Volume {
    fn center(&self) -> V3 {
        match self {
            Volume::Sphere { center, .. } => *center,
            Volume::Box(p) => p.pos,
        }
    }

    fn radius(&self) -> f64 {
        match self {
            Volume::Sphere { radius, .. } => *radius,
            Volume::Box(p) => p.farthest(p.pos),
        }
    }

    /// The volume grown by `by` on every side (shrunk if negative).
    fn grown(&self, by: f64) -> Volume {
        match self {
            Volume::Sphere { center, radius } => Volume::Sphere {
                center: *center,
                radius: radius + by,
            },
            Volume::Box(p) => {
                let Solid::Box { half } = &p.solid else {
                    panic!("oracle: a box volume holds a box");
                };
                Volume::Box(Placed {
                    solid: Solid::Box {
                        half: [half[0] + by, half[1] + by, half[2] + by],
                    },
                    pos: p.pos,
                    rot: p.rot,
                })
            }
        }
    }

    fn overlaps(&self, shape: &Placed) -> bool {
        match self {
            Volume::Sphere { center, radius } => sphere_overlaps(shape, *center, *radius),
            Volume::Box(q) => box_overlaps(shape, q),
        }
    }
}

/// One shape an overlap query may report.
#[derive(Clone, Copy, Debug)]
pub struct OverlapTruth {
    pub index: u32,
    /// The shape overlaps the volume itself.
    pub exact: bool,
    /// It overlaps the shrunk volume too: it must be reported.
    pub must: bool,
}

/// Every shape the volume may overlap, in ascending shape index. Brute force over all
/// shapes, against the real shapes.
pub fn overlap_truth(shapes: &[QueryShape], filter: &Filter, volume: &Volume) -> Vec<OverlapTruth> {
    let mut out = Vec::new();
    for s in shapes {
        if !filter.takes(s) {
            continue;
        }
        let b = band((2.0 * s.radius).max(2.0 * volume.radius()));
        if norm(sub(s.placed.pos, volume.center())) > s.radius + volume.radius() + b {
            continue;
        }
        if !volume.grown(b).overlaps(&s.placed) {
            continue;
        }
        out.push(OverlapTruth {
            index: s.index,
            exact: volume.overlaps(&s.placed),
            must: volume.grown(-b).overlaps(&s.placed),
        });
    }
    out
}

/// The pass rule for an overlap query: "the same set" as the brute-force test, up to the
/// shapes that touch the volume within the tolerance, in ascending shape index.
pub fn check_overlap(truth: &[OverlapTruth], got: &[u32]) -> Result<(), String> {
    for w in got.windows(2) {
        if w[0] >= w[1] {
            return Err(format!(
                "not in ascending shape index: {} before {}",
                w[0], w[1]
            ));
        }
    }
    for index in got {
        if truth.binary_search_by_key(index, |t| t.index).is_err() {
            return Err(format!(
                "shape {index} is reported: it is farther from the volume than the \
                 tolerance, or the filter excludes it"
            ));
        }
    }
    for t in truth.iter().filter(|t| t.must) {
        if got.binary_search(&t.index).is_err() {
            return Err(format!(
                "shape {} overlaps the volume and is not reported",
                t.index
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- models (N-oracles)

/// Query models. `Reference` is `MATH.md` 5.4 and 14 as written and must pass; each of
/// the others has one fault and must fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryModel {
    Reference,
    /// AT-04-03's N-oracle: "a query that returns the first hit it finds". Here: the hit
    /// with the lowest shape index, as a walk over the shapes finds it.
    FirstFound,
    /// All hits in the order they were found (by shape index), not sorted by distance.
    FoundOrder,
    /// The shapes' boxes in place of the shapes (CLAUDE.md, never 1).
    BoxesForShapes,
}

fn boxed(s: &QueryShape) -> Placed {
    let b = s.placed.tight_box();
    Placed {
        solid: Solid::Box {
            half: scale(sub(b.max, b.min), 0.5),
        },
        pos: scale(add(b.max, b.min), 0.5),
        rot: qmat(IDENTITY_Q),
    }
}

fn as_f32(x: f64) -> f64 {
    f64::from(x as f32)
}

/// Every hit of the model, as the engine would report it.
pub fn model_ray_all(
    shapes: &[QueryShape],
    filter: &Filter,
    ray: &RayCase,
    model: QueryModel,
) -> Vec<(u32, f64)> {
    let d = unit(ray.direction);
    let mut hits: Vec<(u32, f64)> = shapes
        .iter()
        .filter(|s| filter.takes(s))
        .filter_map(|s| {
            let placed = if model == QueryModel::BoxesForShapes {
                boxed(s)
            } else {
                s.placed.clone()
            };
            ray_entry(&placed, ray.origin, d, 0.0)
                .filter(|t| *t <= ray.max_distance)
                .map(|t| (s.index, as_f32(t)))
        })
        .collect();
    if model != QueryModel::FoundOrder {
        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    }
    hits
}

pub fn model_ray_nearest(
    shapes: &[QueryShape],
    filter: &Filter,
    ray: &RayCase,
    model: QueryModel,
) -> Option<(u32, f64)> {
    let found = if model == QueryModel::FirstFound {
        QueryModel::FoundOrder
    } else {
        model
    };
    model_ray_all(shapes, filter, ray, found).first().copied()
}

/// What a model reports as the normal of a hit. `Reference` must pass `check_normal`; each
/// of the others has one fault and must fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalModel {
    Reference,
    /// The direction against the ray, for every hit. It is a unit vector against the ray,
    /// so a rule that asks only for those two things accepts it (the test review's M2).
    AgainstTheRay,
    /// The surface normal, pointing into the shape.
    Inward,
    /// The surface normal in the shape's own frame, not turned into the world.
    NotTurned,
    /// From the middle of the shape to the hit point: right for a ball only.
    FromTheMiddle,
}

/// The normal a model reports for a shape that the ray enters (`truth.exact` is there).
pub fn model_normal(s: &QueryShape, truth: &RayTruth, ray: &RayCase, model: NormalModel) -> V3 {
    let direction = unit(ray.direction);
    let against = scale(direction, -1.0);
    let exact = truth.exact.expect("a model is asked about a real hit");
    if exact == 0.0 || model == NormalModel::AgainstTheRay {
        return r32v(against);
    }
    let x = add(ray.origin, scale(direction, exact));
    // Of the faces that meet at the point, the one that faces the ray most.
    let outward = surface_normals(&s.placed, x, 1.0e-9 * (1.0 + exact + s.radius))
        .into_iter()
        .map(|(n, _)| n)
        .min_by(|a, b| dot(*a, direction).total_cmp(&dot(*b, direction)))
        .expect("the entry point is on the surface");
    r32v(match model {
        NormalModel::Inward => scale(outward, -1.0),
        NormalModel::NotTurned => mat_vec(mat_t(s.placed.rot), outward),
        NormalModel::FromTheMiddle => unit(sub(x, s.placed.pos)),
        _ => outward,
    })
}

pub fn model_overlap(
    shapes: &[QueryShape],
    filter: &Filter,
    volume: &Volume,
    model: QueryModel,
) -> Vec<u32> {
    shapes
        .iter()
        .filter(|s| filter.takes(s))
        .filter(|s| {
            if model == QueryModel::BoxesForShapes {
                volume.overlaps(&boxed(s))
            } else {
                volume.overlaps(&s.placed)
            }
        })
        .map(|s| s.index)
        .collect()
}

// ---------------------------------------------------------------- the queries of a scene

fn r32v(v: V3) -> V3 {
    [as_f32(v[0]), as_f32(v[1]), as_f32(v[2])]
}

fn in_cube(rng: &mut Rng, center: V3, half: f64) -> V3 {
    [
        center[0] + rng.range(-half, half),
        center[1] + rng.range(-half, half),
        center[2] + rng.range(-half, half),
    ]
}

/// A random ray in the cube of a scene. Four in ten are anywhere; five in ten are aimed at
/// a shape from near or far, so that small shapes are hit as well; one in ten starts at a
/// shape's own origin, which is inside most shapes.
pub fn draw_ray(rng: &mut Rng, shapes: &[QueryShape], center: V3, half: f64) -> RayCase {
    let direction = rng.unit_vec();
    let mode = if shapes.is_empty() { 0 } else { rng.int(0, 9) };
    let (origin, max_distance) = if mode < 4 {
        (
            in_cube(rng, center, 1.2 * half),
            rng.log_range(0.1, 2.0 * half),
        )
    } else {
        let s = &shapes[rng.int(0, shapes.len() as i64 - 1) as usize];
        let size = 2.0 * s.radius;
        if mode < 9 {
            let target = add(
                s.placed.pos,
                scale(rng.unit_vec(), rng.range(0.0, 0.75 * size)),
            );
            let distance = rng.log_range(0.01 + 1.0e-3 * size, 1.0 + 3.0 * size);
            (
                sub(target, scale(direction, distance)),
                distance * rng.range(0.5, 2.0),
            )
        } else {
            (s.placed.pos, rng.log_range(0.01, 1.0 + size))
        }
    };
    RayCase {
        origin: r32v(origin),
        direction: r32v(direction),
        max_distance: as_f32(max_distance),
    }
}

/// A random filter: seven in ten take everything.
pub fn draw_filter(rng: &mut Rng, shapes: &[QueryShape]) -> Filter {
    if rng.unit() < 0.7 || shapes.is_empty() {
        return Filter::ALL;
    }
    Filter {
        statics: rng.unit() < 0.7,
        kinematics: rng.unit() < 0.7,
        dynamics: rng.unit() < 0.7,
        exclude_body: if rng.unit() < 0.5 {
            shapes[rng.int(0, shapes.len() as i64 - 1) as usize].body_id
        } else {
            0
        },
    }
}

/// A random query volume, a ball or a box in turn: six in ten are near a shape and of a
/// like size, the others anywhere, from 1 cm to 20 m.
pub fn draw_volume(
    rng: &mut Rng,
    shapes: &[QueryShape],
    center: V3,
    half: f64,
    sphere: bool,
) -> (Volume, Q4) {
    let (at, size) = if shapes.is_empty() || rng.unit() < 0.4 {
        (in_cube(rng, center, half), rng.log_range(0.01, 20.0))
    } else {
        let s = &shapes[rng.int(0, shapes.len() as i64 - 1) as usize];
        let size = 2.0 * s.radius;
        (
            add(
                s.placed.pos,
                scale(rng.unit_vec(), rng.range(0.0, 1.5 * size)),
            ),
            (size * rng.log_range(0.1, 2.0)).max(0.01),
        )
    };
    let at = r32v(at);
    if sphere {
        return (
            Volume::Sphere {
                center: at,
                radius: as_f32(size / 2.0),
            },
            IDENTITY_Q,
        );
    }
    let q = q4_of(q4_to_f32(rng.quat()));
    let half_extents = r32v([
        size / 2.0,
        size / 2.0 * rng.range(0.2, 1.0),
        size / 2.0 * rng.range(0.2, 1.0),
    ]);
    (
        Volume::Box(Placed {
            solid: Solid::Box { half: half_extents },
            pos: at,
            rot: qmat(qnormalize(q)),
        }),
        q,
    )
}
