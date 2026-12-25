//! AT-04-03 for a capsule and a hull as the query volume of `World::overlap` (gate item G4.3; the user's
//! decisions `docs/DECISIONS.md` D-042, point 4, D-057, point 4, and D-058): "the same set for overlap
//! queries" as "a brute-force test of every shape". The rules for bad arguments are AT-04-06's, in
//! `p04_queries.rs` (`docs/phases/phase-06/P06-queries.patch`).
//!
//! The scenes are those of AT-04-01, queried between ticks, as in `p04_queries.rs`, which does the
//! same for balls and boxes. The oracle is another one: `support/p06_distance.rs` and
//! `support/p06_overlap.rs`, the exact distance and the exact depth of the volume and of every
//! shape in `f64`, no tree and no boxes. The two share no code with the engine.
//!
//! Tolerance: AT-04-03's, "1e-4 relative + 1e-5 m. Reason: the engine works in `f32` and the oracle in
//! `f64`", taken on the larger of the two sizes: a shape that is farther from the volume than this
//! must not be reported, one that is deeper in it than this must be, and between the two it may.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::geom::Solid;
use p04::query::{self, Filter, OverlapTruth, QueryShape, Volume};
use p04::scene::{self, Book, HullAsset, Scene};
use p04::stored;
use p06::distance::gap;
use p06::on_all_processors;
use p06::overlap::overlap;
use p06::shapes::{Kind, Placed, Shape, overlap_along};
use phys_world::{PhysError, Quat, QueryFilter, ShapeHandle, ShapeKind, Vec3, World};
use std::sync::Arc;

/// AT-04-01: "300 ticks".
const TICKS: u64 = 300;
/// The queries of a scene are asked at this many moments of its run, evenly spread.
const MOMENTS: u64 = 20;
/// Capsules and hulls in turn, as many as AT-04-03 has "query boxes and spheres per scene".
const QUERIES: usize = 10_000;
/// While fewer than one volume in so many has a shape in it, the next is put on one. A scene can be
/// ten shapes far from each other; how many volumes hold one of them was then a matter of the
/// seed, and a right engine could fail for it.
const ON_A_SHAPE: usize = 5;
/// The models of the negative check are tried on every so many'th query.
const MODELS: usize = 5;

/// A shape of the world, as the Phase 6 oracles take it.
struct Known {
    placed: Placed,
    ball: (V3, f64),
}

fn known(s: &QueryShape, hulls: &[(HullAsset, Shape)]) -> Known {
    let shape = match &s.placed.solid {
        Solid::Sphere { radius } => Shape::sphere(*radius),
        Solid::Box { half } => Shape::cuboid(*half),
        Solid::Capsule {
            half_height,
            radius,
        } => Shape::capsule(*half_height, *radius),
        Solid::Hull(hull) => {
            let own = hulls.iter().find(|(a, _)| Arc::ptr_eq(&a.oracle, hull));
            own.expect("a hull of the scene").1.clone()
        }
    };
    // The pose is a product of two and no `f32`; the oracles read only the `f64` numbers.
    let placed = Placed {
        shape,
        pos: s.placed.pos,
        rot: s.placed.rot,
        pos32: [f32::NAN; 3],
        rot32: [f32::NAN; 4],
    };
    let ball = placed.ball();
    Known { placed, ball }
}

/// The tolerance for two shapes whose balls have these radii.
fn band(a: f64, b: f64) -> f64 {
    query::tolerance(2.0 * a.max(b))
}

/// Whether the two are farther apart than `by` along a direction that is easy to guess. "Yes" is
/// certain: the distance is never less than the gap along any direction.
fn plainly_apart(a: &Placed, b: &Placed, by: f64) -> bool {
    let faces = |p: &Placed| -> Vec<V3> {
        let faces = p.shape.poly().map_or(&[][..], |poly| &poly.faces);
        faces.iter().map(|f| mat_vec(p.rot, f.normal)).collect()
    };
    let between = sub(b.pos, a.pos);
    let mut ways = faces(a);
    ways.extend(faces(b).iter().map(|n| scale(*n, -1.0)));
    if norm(between) > 0.0 {
        ways.push(unit(between));
    }
    ways.iter().any(|n| overlap_along(a, b, *n) < -by)
}

/// What the oracle says of one shape: `None` if it must not be reported.
fn truth_of(volume: &Known, s: &Known, index: u32) -> Option<OverlapTruth> {
    let b = band(volume.ball.1, s.ball.1);
    if norm(sub(volume.ball.0, s.ball.0)) > volume.ball.1 + s.ball.1 + b
        || plainly_apart(&volume.placed, &s.placed, b)
        || gap(&volume.placed, &s.placed).distance > b
    {
        return None;
    }
    let depth = overlap(&volume.placed, &s.placed).map(|o| o.depth);
    Some(OverlapTruth {
        index,
        exact: depth.is_some(),
        must: depth.is_some_and(|d| d > b),
    })
}

fn takes(filter: &Filter, s: &QueryShape) -> bool {
    s.enabled
        && s.body_id != filter.exclude_body
        && match s.kind {
            query::Kind::Static => filter.statics,
            query::Kind::Kinematic => filter.kinematics,
            query::Kind::Dynamic => filter.dynamics,
        }
}

fn engine_filter(filter: &Filter, book: &Book) -> QueryFilter {
    let mut out = QueryFilter {
        statics: filter.statics,
        kinematics: filter.kinematics,
        dynamics: filter.dynamics,
        ..QueryFilter::default()
    };
    if filter.exclude_body != 0 {
        let mut all = book.bodies.iter().map(|b| b.handle);
        out.exclude_body = all
            .find(|h| scene::body_id(*h) == filter.exclude_body)
            .expect("the filter names a body the host does not hold");
    }
    out
}

/// Every shape a volume overlaps, through the two calls a host makes: one with no room, which must
/// say how many there are, and one with exactly that much room.
fn overlap_all(
    world: &World,
    kind: &ShapeKind,
    position: Vec3,
    rotation: Quat,
    filter: &QueryFilter,
) -> Vec<ShapeHandle> {
    let needed = match world.overlap(kind, position, rotation, filter, &mut []) {
        Ok(0) => return Vec::new(),
        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
        other => panic!("overlap of {kind:?} with no room gave {other:?}"),
    };
    let mut found = vec![ShapeHandle::NONE; needed];
    let written = world
        .overlap(kind, position, rotation, filter, &mut found)
        .expect("overlap refused a buffer of the size it asked for");
    assert_eq!(written as usize, needed, "overlap wrote another count");
    found
}

/// A volume near a shape or anywhere, by the rule of `query::draw_volume`: a capsule, or the hull
/// of the scene whose size is nearest.
fn draw_volume(
    rng: &mut Rng,
    made: &Scene,
    shapes: &[QueryShape],
    hulls: &[(HullAsset, Shape)],
    k: usize,
) -> (Placed, ShapeKind) {
    let (ball, _) = query::draw_volume(rng, shapes, made.center, made.half, true);
    let Volume::Sphere { center, radius } = ball else {
        panic!("a ball was asked for");
    };
    let (shape, kind) = if k.is_multiple_of(2) {
        let r = radius * rng.range(0.1, 1.0);
        // One in ten is a ball: a capsule with no cylinder part.
        let straight = if k.is_multiple_of(20) {
            0.0
        } else {
            radius - r
        };
        let shape = Shape::capsule(straight, r);
        let kind = ShapeKind::Capsule {
            half_height: straight as f32,
            radius: r as f32,
        };
        (shape, kind)
    } else {
        let far = |h: &HullAsset| (h.size / (2.0 * radius)).ln().abs();
        let nearest = hulls
            .iter()
            .min_by(|a, b| far(&a.0).total_cmp(&far(&b.0)))
            .expect("a scene has hulls");
        let kind = ShapeKind::Hull {
            asset: nearest.0.id,
        };
        (nearest.1.clone(), kind)
    };
    (Placed::new(shape, center, rng.quat()), kind)
}

/// Wrong volumes for the negative check: the box around it in its own axes, the ball around it, and
/// the volume with its rotation forgotten.
fn wrong_volumes(volume: &Placed) -> [Placed; 3] {
    let own = |d: V3| volume.reach(mat_vec(volume.rot, d));
    let axis = |k: usize| {
        let mut d = [0.0; 3];
        d[k] = 1.0;
        let (high, low) = (own(d), own(scale(d, -1.0)));
        (0.5 * (high + low), 0.5 * (high - low))
    };
    // `reach` is measured from the world's origin; the middle of the box is where the halves meet.
    let sides = [axis(0), axis(1), axis(2)];
    let middle = mat_vec(volume.rot, sides.map(|s| s.1));
    let as_is = |shape: Shape, pos: V3, rot: M3| Placed {
        shape,
        pos,
        rot,
        pos32: [f32::NAN; 3],
        rot32: [f32::NAN; 4],
    };
    let (at, radius) = volume.ball();
    let straight = qmat([0.0, 0.0, 0.0, 1.0]);
    [
        as_is(Shape::cuboid(sides.map(|s| s.0)), middle, volume.rot),
        as_is(Shape::sphere(radius), at, straight),
        as_is(volume.shape.clone(), volume.pos, straight),
    ]
}

/// What one scene showed.
#[derive(Clone, Copy, Default)]
struct Tally {
    /// Volumes asked, by capsule and hull; those that a shape must be reported for.
    asked: [usize; 2],
    some: [usize; 2],
    /// Volumes whose filter took no shape of the world at that moment.
    none_taken: usize,
    /// Shapes that must be reported, by their kind.
    by_kind: [usize; 4],
    /// Capsules with no cylinder part that found something, compared with the ball.
    balls: usize,
    /// Queries on which the wrong volumes were tried, and how many of each the rule refused.
    models: usize,
    refused: [usize; 3],
}

fn ask_scene(seed: u64, case: usize, made: &Scene) -> Tally {
    let mut rng = Rng::new(seed, 0x0604_0300 + case as u64);
    let mut tally = Tally::default();
    // Of the points of an asset some lie inside its hull; the oracle takes only corners.
    let corners = |h: &HullAsset| -> Vec<V3> {
        let on = |k: &usize| h.oracle.triangles.iter().flatten().any(|c| c == k);
        let all = (0..h.points.len()).filter(on);
        all.map(|k| h.points[k]).collect()
    };
    let hulls = made.hulls.iter();
    let hulls: Vec<(HullAsset, Shape)> = hulls
        .map(|h| (h.clone(), Shape::hull(&corners(h))))
        .collect();
    let (mut world, mut book) = made.build(made.pair_capacity());
    for tick in 1..=TICKS {
        scene::commands(made, &mut world, &mut book, tick);
        if tick % (TICKS / MOMENTS) != 0 {
            base::plain_step(&mut world);
            continue;
        }
        let hash = base::hash_of(&world);
        let shapes = scene::query_shapes(&stored::read(&base::image_of(&world)), &made.hulls);
        let all: Vec<Known> = shapes.iter().map(|s| known(s, &hulls)).collect();
        for _ in 0..QUERIES / MOMENTS as usize {
            let k = tally.asked[0] + tally.asked[1];
            let filter = query::draw_filter(&mut rng, &shapes);
            let (mut placed, kind) = draw_volume(&mut rng, made, &shapes, &hulls, k);
            let taken = shapes.iter().zip(&all).filter(|(s, _)| takes(&filter, s));
            let taken: Vec<&Known> = taken.map(|(_, known)| known).collect();
            tally.none_taken += usize::from(taken.is_empty());
            let of = usize::from(placed.shape.kind == Kind::Hull);
            if tally.some[of] * ON_A_SHAPE <= tally.asked[of] && !taken.is_empty() {
                // Middle on middle; the other volumes are the ones that only just reach a shape.
                let (middle, _) = taken[rng.int(0, taken.len() as i64 - 1) as usize].ball;
                let own = sub(placed.pos, placed.ball().0);
                placed = Placed::new(placed.shape.clone(), add(middle, own), q4_of(placed.rot32));
            }
            let volume = Known {
                ball: placed.ball(),
                placed,
            };
            let sees = |volume: &Known| -> Vec<OverlapTruth> {
                let taken = shapes.iter().zip(&all).filter(|(s, _)| takes(&filter, s));
                taken
                    .filter_map(|(s, known)| truth_of(volume, known, s.index))
                    .collect()
            };
            let truth = sees(&volume);
            let at = || {
                format!(
                    "seed {seed:#x}, scene {case}, tick {tick}, volume {k}: {kind:?} at {:?}, {:?}, \
                     {filter:?}",
                    volume.placed.pos32, volume.placed.rot32
                )
            };
            let by = engine_filter(&filter, &book);
            let position = p06::engine::vec3(volume.placed.pos32);
            let [x, y, z, w] = volume.placed.rot32;
            let rotation = Quat { x, y, z, w };
            let found = overlap_all(&world, &kind, position, rotation, &by);
            let listed: Vec<u32> = found.iter().map(|h| h.index()).collect();
            if let Err(why) = query::check_overlap(&truth, &listed) {
                panic!("{}: {why}", at());
            }
            for h in &found {
                let known = shapes.iter().any(|s| s.id == scene::shape_id(*h));
                assert!(known, "{}: {h:?} is not a shape in use", at());
            }
            // Counted with the oracle, not with what the engine reported.
            let is_hull = usize::from(volume.placed.shape.kind == Kind::Hull);
            let must = truth.iter().filter(|t| t.must);
            tally.asked[is_hull] += 1;
            tally.some[is_hull] += usize::from(must.clone().count() > 0);
            for t in must {
                let own = shapes.iter().position(|s| s.index == t.index);
                let kind = all[own.expect("a shape")].placed.shape.kind;
                let kinds = p06::shapes::KINDS;
                tally.by_kind[kinds.iter().position(|x| *x == kind).expect("a kind")] += 1;
            }
            // `MATH.md` 6.1: a capsule with half height 0 is the ball, for every question.
            if let ShapeKind::Capsule {
                half_height: 0.0,
                radius,
            } = kind
            {
                let ball = ShapeKind::Sphere { radius };
                let same = overlap_all(&world, &ball, position, rotation, &by);
                assert_eq!(found, same, "{}: not the set of the ball", at());
                tally.balls += usize::from(!same.is_empty());
            }
            if k.is_multiple_of(MODELS) {
                tally.models += 1;
                for (m, wrong) in wrong_volumes(&volume.placed).into_iter().enumerate() {
                    let wrong = Known {
                        ball: wrong.ball(),
                        placed: wrong,
                    };
                    let seen = sees(&wrong);
                    let seen = seen.iter().filter(|t| t.exact).map(|t| t.index);
                    let seen: Vec<u32> = seen.collect();
                    tally.refused[m] += usize::from(query::check_overlap(&truth, &seen).is_err());
                }
            }
        }
        assert_eq!(base::hash_of(&world), hash, "the queries changed the world");
        base::plain_step(&mut world);
    }
    tally
}

// AT-04-03 (`docs/DECISIONS.md` D-057, point 4: "the test against an independent oracle"), volumes that
// are capsules and hulls, against shapes of all four kinds, in ascending shape index.
// Catches: a capsule or a hull that is answered with its box or its ball (CLAUDE.md, never 1); a
// rotation that is forgotten; a pair of kinds that is only right with the shapes in the other
// order; a set in tree order; a shape of a disabled or filtered body; `Unsupported`.
// Negative check (N-oracle): the box around the volume, the ball around it and the volume without
// its rotation go through the same rule and must be refused often.
#[test]
fn at_04_03_overlaps_of_capsules_and_hulls_equal_brute_force() {
    let mut scenes: Vec<(u64, usize, Scene)> = Vec::new();
    for seed in seeds() {
        let made = scene::scenes_of(seed).into_iter().enumerate();
        scenes.extend(made.map(|(case, made)| (seed, case, made)));
    }
    let found = on_all_processors(scenes.len(), |k| {
        let (seed, case, made) = &scenes[k];
        ask_scene(*seed, *case, made)
    });
    let mut by_kind = [0; 4];
    for ((seed, case, made), tally) in scenes.iter().zip(&found) {
        println!(
            "AT-04-03: seed {seed:#x}, scene {case} ({} shapes at the start): [capsules, hulls] \
             {:?}, {:?} with a shape in them, {} with a filter that takes none, {:?} shapes by kind, {} \
             capsules that are balls; of {} the box, the ball and the unturned volume are refused in \
             {:?}",
            made.shape_count(),
            tally.asked,
            tally.some,
            tally.none_taken,
            tally.by_kind,
            tally.balls,
            tally.models,
            tally.refused
        );
        assert_eq!(tally.asked, [QUERIES / 2; 2], "volumes asked");
        assert!(
            tally.some.iter().all(|n| n * 10 > QUERIES / 2) && tally.balls > 0,
            "seed {seed:#x}, scene {case}: too few volumes with a shape in them: {:?}",
            tally.some
        );
        (0..4).for_each(|k| by_kind[k] += tally.by_kind[k]);
    }
    let sum = |part: &dyn Fn(&Tally) -> usize| found.iter().map(part).sum::<usize>();
    let models = sum(&|t| t.models);
    let refused = [0, 1, 2].map(|m| sum(&|t: &Tally| t.refused[m]));
    println!("AT-04-03: {by_kind:?} shapes by kind; of {models} queries refused {refused:?}");
    // Most volumes hold nothing, and a small shape near the middle is in all of them. The share is the
    // one `p04_queries.rs` asks of its wrong normals.
    assert!(
        refused.iter().all(|n| n * 50 > models),
        "N-oracle: the box, the ball or the unturned volume passes: {refused:?} of {models}"
    );
    assert!(
        by_kind.iter().all(|n| *n > 1_000),
        "too few shapes of one kind: {by_kind:?}"
    );
}
