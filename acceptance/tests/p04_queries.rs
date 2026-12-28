//! AT-04-03: ray casts and overlap queries against a brute-force test of every shape
//! (gate item G4.3). `docs/spec/ACCEPTANCE.md`, section 3, Phase 4; `docs/spec/MATH.md`
//! 5.4 and 14. And AT-04-06 (`docs/research/BRIEF_CHANGES.md` BC-50; the rules are accepted,
//! `docs/DECISIONS.md` D-042, point 4): what a query does with arguments it cannot take.
//!
//! The oracle is `support/p04_query.rs`: every query against every shape, with the real
//! shapes in `f64` (`support/p04_geom.rs`), no tree and no boxes.
//!
//! Tolerance (AT-04-03): "distance within 1e-4 relative + 1e-5 m. Reason: the engine works
//! in `f32` and the oracle in `f64`." A ray that passes a surface within that band may be
//! reported either way; `p04_query.rs` says how the band is taken. The normal of a hit is
//! the shape's outward surface normal at the hit point, within `query::NORMAL_TOLERANCE`
//! (`docs/DECISIONS.md` D-043, point 2).

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::geom::{Placed, Solid};
use p04::query::{self, Filter, NormalModel, QueryModel, QueryShape, RayCase, Volume};
use p04::scene::{self, Book, Scene};
use p04::stored;
use phys_world::{
    BodyDesc, BodyHandle, BodyType, PhysError, Quat, QueryFilter, Ray, RayHit, ShapeDesc,
    ShapeHandle, ShapeKind, Vec3, World,
};

/// AT-04-01: "300 ticks"; AT-04-03: "the scenes of AT-04-01, queried between ticks".
const TICKS: u64 = 300;
/// AT-04-03: "1e4 random rays and 1e4 random query boxes and spheres per scene".
const QUERIES: usize = 10_000;
/// The queries of a scene are asked at this many moments of its run, evenly spread.
const MOMENTS: usize = 20;
/// Queries for each seed on which the rules are tried with models, before the engine.
const MODEL_QUERIES: usize = 2_000;
/// Rays for each seed that only graze a ball, for the rule of a hit that may be reported
/// and need not be.
const MODEL_GRAZES: usize = 200;
/// The normals a wrong engine may report; `query::check_normal` must reject each.
const WRONG_NORMALS: [NormalModel; 4] = [
    NormalModel::AgainstTheRay,
    NormalModel::Inward,
    NormalModel::NotTurned,
    NormalModel::FromTheMiddle,
];
/// Every hit's normal has length 1 within this, the engine's own rule for a unit vector it
/// is given (`BodyDesc::rotation`: "unit length within 1e-3"), also where the ray only may
/// hit the shape and the rule for the surface normal says nothing.
const NORMAL_LENGTH: f64 = 1.0e-3;
/// A ray enters a solid against the surface's outward normal: `normal . direction` is
/// not above this. Reason: it is negative or zero in exact numbers; the bound is the
/// length rule above.
const NORMAL_AGAINST: f64 = 1.0e-3;

const NO_HIT: RayHit = RayHit {
    shape: ShapeHandle::NONE,
    body: BodyHandle::NONE,
    distance: 0.0,
    point: Vec3::ZERO,
    normal: Vec3::ZERO,
};

// The engine's default, changed field by field, so that this file keeps compiling when a
// later phase adds a field to the filter.
fn every_body() -> QueryFilter {
    QueryFilter::default()
}

fn engine_filter(filter: &Filter, book: &Book) -> QueryFilter {
    let mut out = every_body();
    out.statics = filter.statics;
    out.kinematics = filter.kinematics;
    out.dynamics = filter.dynamics;
    if filter.exclude_body != 0 {
        out.exclude_body = book
            .bodies
            .iter()
            .map(|b| b.handle)
            .find(|h| scene::body_id(*h) == filter.exclude_body)
            .expect("the filter names a body the host does not hold");
    }
    out
}

fn engine_ray(ray: &RayCase) -> Ray {
    Ray {
        origin: base::vec3(ray.origin),
        direction: base::vec3(ray.direction),
        max_distance: ray.max_distance as f32,
    }
}

/// Every hit of a ray, through the two calls a host makes: one with no room, which must
/// say how many hits there are, and one with exactly that much room.
fn ray_all(world: &World, ray: &Ray, filter: &QueryFilter) -> Vec<RayHit> {
    let needed = match world.ray_cast_all(ray, filter, &mut []) {
        Ok(0) => return Vec::new(),
        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
        other => panic!("ray_cast_all with no room gave {other:?}"),
    };
    assert!(needed > 0, "BufferTooSmall for no hits");
    let mut hits = vec![NO_HIT; needed];
    let written = world
        .ray_cast_all(ray, filter, &mut hits)
        .expect("ray_cast_all refused a buffer of the size it asked for");
    assert_eq!(written as usize, needed, "ray_cast_all wrote another count");
    hits
}

/// Every shape a volume overlaps, through the same two calls.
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
        other => panic!("overlap with no room gave {other:?}"),
    };
    assert!(needed > 0, "BufferTooSmall for no shapes");
    let mut found = vec![ShapeHandle::NONE; needed];
    let written = world
        .overlap(kind, position, rotation, filter, &mut found)
        .expect("overlap refused a buffer of the size it asked for");
    assert_eq!(written as usize, needed, "overlap wrote another count");
    found
}

fn engine_volume(volume: &Volume, q: Q4) -> (ShapeKind, Vec3, Quat) {
    match volume {
        Volume::Sphere { center, radius } => (
            ShapeKind::Sphere {
                radius: *radius as f32,
            },
            base::vec3(*center),
            base::quat(q),
        ),
        Volume::Box(placed) => {
            let Solid::Box { half } = &placed.solid else {
                panic!("a box volume holds a box");
            };
            (
                ShapeKind::Box {
                    half_extents: base::vec3(*half),
                },
                base::vec3(placed.pos),
                base::quat(q),
            )
        }
    }
}

/// How often a model is rejected, for the N-oracles.
#[derive(Default)]
struct Rejected {
    first_found: usize,
    found_order: usize,
    boxes_ray: usize,
    boxes_overlap: usize,
    /// By model of `WRONG_NORMALS`, in hits.
    normals: [usize; 4],
}

/// The rules on the models, with the shapes of a scene as it is planned (no engine): the
/// reference query passes every time; each wrong query is rejected often enough.
fn check_the_rules_on_the_models(seed: u64) {
    let made = Scene::random(seed, 100, 300);
    // The shapes are pulled together to a third of their distances from the middle of the
    // scene, so that a ray that hits anything mostly hits several shapes: a wrong order
    // can only show on those.
    let near = 1.0 / 3.0;
    let mut shapes = made.planned_shapes();
    for s in &mut shapes {
        s.placed.pos = add(made.center, scale(sub(s.placed.pos, made.center), near));
    }
    let made = Scene {
        half: made.half * near,
        ..made
    };
    check_the_rule_on_grazing_rays(seed);
    let mut rng = Rng::new(seed, 0x0403);
    let mut rejected = Rejected::default();
    let mut normals_judged = 0;
    for k in 0..MODEL_QUERIES {
        let at = format!("the rules on the models, seed {seed:#x}, query {k}");
        let filter = query::draw_filter(&mut rng, &shapes);
        let ray = query::draw_ray(&mut rng, &shapes, made.center, made.half);
        let truth = query::ray_truth(&shapes, &filter, &ray);
        let all = |model| query::model_ray_all(&shapes, &filter, &ray, model);
        let nearest = |model| query::model_ray_nearest(&shapes, &filter, &ray, model);
        if let Err(why) = query::check_ray_all(&truth, &ray, &all(QueryModel::Reference)) {
            panic!("{at}: the rule rejects the reference list of hits: {why}; {ray:?}");
        }
        if let Err(why) = query::check_ray_nearest(&truth, &ray, nearest(QueryModel::Reference)) {
            panic!("{at}: the rule rejects the reference nearest hit: {why}; {ray:?}");
        }
        let wrong = nearest(QueryModel::FirstFound);
        rejected.first_found += usize::from(query::check_ray_nearest(&truth, &ray, wrong).is_err());
        let wrong = all(QueryModel::FoundOrder);
        rejected.found_order += usize::from(query::check_ray_all(&truth, &ray, &wrong).is_err());
        let wrong = all(QueryModel::BoxesForShapes);
        rejected.boxes_ray += usize::from(query::check_ray_all(&truth, &ray, &wrong).is_err());
        for t in truth.iter().filter(|t| t.must) {
            let s = &shapes[t.index as usize];
            assert_eq!(s.index, t.index, "planned shapes are numbered in order");
            let right = query::model_normal(s, t, &ray, NormalModel::Reference);
            match query::check_normal(s, t, &ray, right) {
                Ok(judged) => assert!(judged, "{at}: a hit that must be reported is not judged"),
                Err(why) => panic!("{at}: the rule rejects the reference normal: {why}; {ray:?}"),
            }
            normals_judged += 1;
            for (count, model) in rejected.normals.iter_mut().zip(WRONG_NORMALS) {
                let wrong = query::model_normal(s, t, &ray, model);
                *count += usize::from(query::check_normal(s, t, &ray, wrong).is_err());
            }
        }

        let (volume, _) = query::draw_volume(&mut rng, &shapes, made.center, made.half, k % 2 == 0);
        let truth = query::overlap_truth(&shapes, &filter, &volume);
        let found = |model| query::model_overlap(&shapes, &filter, &volume, model);
        if let Err(why) = query::check_overlap(&truth, &found(QueryModel::Reference)) {
            panic!("{at}: the rule rejects the reference overlap set: {why}; {volume:?}");
        }
        let wrong = found(QueryModel::BoxesForShapes);
        rejected.boxes_overlap += usize::from(query::check_overlap(&truth, &wrong).is_err());
    }
    // One query in a hundred at the least. Reason: a wrong query is right whenever a ray
    // hits one shape or none, and "the first hit found" is right whenever the shape with
    // the lowest index is also the nearest, so neither can fail every time. Counted in
    // the plan run, of 2,000 queries for each of the three fixed seeds: the first hit
    // found 70 to 325, hits in the order found 293 to 475, boxes for shapes above 1,800.
    let least = MODEL_QUERIES / 100;
    for (name, count) in [
        ("the first hit found", rejected.first_found),
        ("hits in the order found", rejected.found_order),
        ("rays against the boxes of the shapes", rejected.boxes_ray),
        (
            "volumes against the boxes of the shapes",
            rejected.boxes_overlap,
        ),
    ] {
        assert!(
            count >= least,
            "N-oracle, seed {seed:#x}: the model \"{name}\" is rejected in only {count} of \
             {MODEL_QUERIES} queries"
        );
    }
    // One hit for every ten queries at the least. Reason: a ray that starts inside a shape
    // has its normal against the ray with every model, and these shapes are pulled so close
    // together that most hits are of that kind. Counted in the plan fix run 2, for the three
    // fixed seeds: 583 to 1,033 hits.
    for (model, count) in WRONG_NORMALS.iter().zip(rejected.normals) {
        assert!(
            count >= MODEL_QUERIES / 10,
            "N-oracle, seed {seed:#x}: the normal \"{model:?}\" is rejected in only {count} of \
             {normals_judged} hits"
        );
    }
    println!(
        "AT-04-03 N-oracles, seed {seed:#x}: of {normals_judged} hits that must be reported the \
         rule for the normal accepts the reference in all and rejects {WRONG_NORMALS:?} in {:?}",
        rejected.normals
    );
    println!(
        "AT-04-03 N-oracles, seed {seed:#x}: {MODEL_QUERIES} rays and volumes on {} planned \
         shapes: the reference passes all; rejected: the first hit found {}, hits in the order \
         found {}, boxes for shapes {} (rays) and {} (volumes)",
        shapes.len(),
        rejected.first_found,
        rejected.found_order,
        rejected.boxes_ray,
        rejected.boxes_overlap
    );
}

/// The rule for a hit that may be reported and need not be, on balls that a ray passes
/// within half the band: a miss is accepted, and a hit where the ray touches; a hit one
/// size of the ball before that, or one size after it, is not (the test review's m2).
fn check_the_rule_on_grazing_rays(seed: u64) {
    let mut rng = Rng::new(seed, 0x3403);
    for k in 0..MODEL_GRAZES {
        let size = rng.log_range(scene::SIZE_MIN, scene::SIZE_MAX);
        let radius = f64::from((size / 2.0) as f32);
        let placed = Placed {
            solid: Solid::Sphere { radius },
            pos: [0.0; 3],
            rot: qmat(IDENTITY_Q),
        };
        let ball = QueryShape {
            index: 0,
            id: 1 << 32,
            body_id: 1 << 32,
            kind: query::Kind::Static,
            enabled: true,
            radius,
            placed,
        };
        let direction = rng.unit_vec();
        let aside = unit(cross(direction, rng.unit_vec()));
        let passes = radius + rng.range(-0.5, 0.5) * query::tolerance(size);
        let before = size * rng.range(1.5, 3.0);
        let origin = add(scale(aside, passes), scale(direction, -before));
        let ray = RayCase {
            origin: base::v3(base::vec3(origin)),
            direction: base::v3(base::vec3(direction)),
            max_distance: 10.0 * size,
        };
        let at = format!("the rules on the models, seed {seed:#x}, grazing ray {k}");
        let truth = query::ray_truth(&[ball], &Filter::ALL, &ray);
        assert!(
            truth.len() == 1 && !truth[0].must,
            "{at}: the ball is not one the ray may hit and need not: {truth:?}"
        );
        let says = |hits: &[(u32, f64)]| query::check_ray_all(&truth, &ray, hits);
        for right in [vec![], vec![(0, before)]] {
            if let Err(why) = says(&right) {
                panic!("{at}: the rule rejects {right:?}: {why}; {ray:?}");
            }
        }
        for wrong in [before - size, before + size] {
            assert!(
                says(&[(0, wrong)]).is_err(),
                "N-oracle, {at}: a hit at {wrong} m is accepted; the ray touches the ball of \
                 {size} m at {before} m; {ray:?}"
            );
        }
    }
}

/// What a test asks at one moment: it gets the world, the host's list, the shapes as the
/// oracle sees them and how many queries to ask there.
type Ask<'a> = &'a mut dyn FnMut(&World, &Book, &[QueryShape], usize);

/// Runs a scene for `TICKS` ticks and calls `ask` at `MOMENTS` moments between ticks.
fn at_moments(made: &Scene, ask: Ask) {
    let (mut world, mut book) = made.build(made.pair_capacity());
    let every = TICKS / MOMENTS as u64;
    for tick in 1..=TICKS {
        scene::commands(made, &mut world, &mut book, tick);
        if tick % every == 0 {
            let held = stored::read(&base::image_of(&world));
            let shapes = scene::query_shapes(&held, &made.hulls);
            let hash = base::hash_of(&world);
            ask(&world, &book, &shapes, QUERIES / MOMENTS);
            assert_eq!(
                base::hash_of(&world),
                hash,
                "tick {tick}: the queries changed the state hash"
            );
        }
        world.step().expect("World::step failed on a valid world");
    }
}

// AT-04-03, rays: "the same hit shape and distance as a brute-force test of every shape";
// "results in the documented order (distance, then shape index)"; and the normal of a hit:
// the shape's outward surface normal at the hit point, or, for a ray that starts inside
// the shape, the direction against the ray (D-043, points 2 and 4).
// Catches: "early exit that skips the nearest hit; order from tree layout"; a shape that
// is tested as its box; a hit of a disabled or filtered body; a ray that starts inside a
// shape and reports its far side; a hit beyond the ray's length; a count that is not the
// number of hits; a nearest hit that is not the first of all hits; a normal that is always
// the direction against the ray, that points into the shape, that is not turned with the
// body, or that is a ball's on every shape.
// Negative checks (N-oracle, in this test): "a query that returns the first hit it finds
// must be rejected"; so must all hits in the order found, rays against boxes, each of the
// four wrong normals, and a grazing hit reported before or after the ray is near the ball.
#[test]
fn at_04_03_rays_equal_brute_force() {
    for seed in seeds() {
        check_the_rules_on_the_models(seed);
        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
            let mut rng = Rng::new(seed, 0x1403 + case as u64);
            let (mut asked, mut hit, mut several) = (0usize, 0usize, 0usize);
            // Normals judged, and those of them that a normal against the ray would fail.
            let (mut judged, mut telling) = (0usize, 0usize);
            at_moments(made, &mut |world, book, shapes, count| {
                for _ in 0..count {
                    let filter = query::draw_filter(&mut rng, shapes);
                    let ray = query::draw_ray(&mut rng, shapes, made.center, made.half);
                    let at = format!(
                        "seed {seed:#x}, scene {case}, tick {}, ray {asked}: {ray:?}, {filter:?}",
                        world.tick()
                    );
                    let truth = query::ray_truth(shapes, &filter, &ray);
                    let (given, by) = (engine_ray(&ray), engine_filter(&filter, book));
                    let hits = ray_all(world, &given, &by);
                    let listed: Vec<(u32, f64)> = hits
                        .iter()
                        .map(|h| (h.shape.index(), f64::from(h.distance)))
                        .collect();
                    if let Err(why) = query::check_ray_all(&truth, &ray, &listed) {
                        panic!("{at}: all hits: {why}");
                    }
                    let direction = unit(ray.direction);
                    for h in &hits {
                        let shape = shapes
                            .iter()
                            .find(|s| s.index == h.shape.index())
                            .expect("checked by the rule above");
                        assert!(
                            scene::shape_id(h.shape) == shape.id
                                && scene::body_id(h.body) == shape.body_id,
                            "{at}: the hit names {:?} of {:?}; shape {} is another, or of \
                             another body",
                            h.shape,
                            h.body,
                            shape.index
                        );
                        let d = f64::from(h.distance);
                        let (point, normal) = (base::v3(h.point), base::v3(h.normal));
                        let off = norm(sub(point, add(ray.origin, scale(direction, d))));
                        let allowed =
                            query::tolerance(d) + query::POINT_GAPS * ulp32(max_abs(point));
                        assert!(
                            within(off, allowed),
                            "{at}: the point {point:?} of the hit on shape {} is {off:e} m from \
                             origin + distance * direction (allowed {allowed:e})",
                            shape.index
                        );
                        assert!(
                            within((norm(normal) - 1.0).abs(), NORMAL_LENGTH)
                                && dot(normal, direction) <= NORMAL_AGAINST,
                            "{at}: the normal {normal:?} of the hit on shape {} is not a unit \
                             vector against the ray",
                            shape.index
                        );
                        let t = truth
                            .iter()
                            .find(|t| t.index == shape.index)
                            .expect("checked by the rule above");
                        match query::check_normal(shape, t, &ray, normal) {
                            Ok(false) => {}
                            Ok(true) => {
                                judged += 1;
                                let against = scale(direction, -1.0);
                                telling += usize::from(
                                    query::check_normal(shape, t, &ray, against).is_err(),
                                );
                            }
                            Err(why) => panic!("{at}: {why}"),
                        }
                    }
                    // The nearest hit is the first of all hits, bit for bit.
                    let nearest = world
                        .ray_cast(&given, &by)
                        .expect("ray_cast refused a valid ray");
                    assert_eq!(
                        nearest,
                        hits.first().copied(),
                        "{at}: ray_cast and the first hit of ray_cast_all"
                    );
                    let one = nearest.map(|h| (h.shape.index(), f64::from(h.distance)));
                    if let Err(why) = query::check_ray_nearest(&truth, &ray, one) {
                        panic!("{at}: the nearest hit: {why}");
                    }
                    // Counted with the oracle, not with what the engine reported.
                    let must = truth.iter().filter(|t| t.must).count();
                    asked += 1;
                    hit += usize::from(must > 0);
                    several += usize::from(must > 1);
                }
            });
            assert_eq!(asked, QUERIES, "seed {seed:#x}, scene {case}: rays asked");
            // The rays must be worth asking. A scene of 10 shapes may have no ray that
            // hits two of them, so that part is asked of the larger scenes only.
            assert!(
                hit >= QUERIES / 10 && (several >= QUERIES / 100 || made.shape_count() < 100),
                "seed {seed:#x}, scene {case}: of {QUERIES} rays, {hit} hit a shape and \
                 {several} hit more than one"
            );
            // And the normals worth judging: a wrong one must be able to show. Counted in the
            // plan fix run 2, for the 15 scenes of the three fixed seeds: 867 to 1,864.
            assert!(
                telling >= QUERIES / 50,
                "seed {seed:#x}, scene {case}: of {judged} normals judged, a normal that is \
                 always against the ray is wrong in only {telling}"
            );
            println!(
                "AT-04-03: seed {seed:#x}, scene {case} ({} shapes at the start): {QUERIES} \
                 rays, {hit} with a hit, {several} with more than one; {judged} normals judged, \
                 {telling} of them where a normal against the ray is wrong",
                made.shape_count()
            );
        }
    }
}

// AT-04-03, volumes: "the same set for overlap queries" as "a brute-force test of every
// shape", in ascending shape index.
// Catches: a query that tests the shapes' boxes (CLAUDE.md, never 1), a tree walk that
// stops early, a set in tree order, a shape of a disabled or filtered body, a count that
// is not the size of the set.
// Negative check (N-oracle, in this test): volumes tested against the boxes of the shapes
// must be rejected.
#[test]
fn at_04_03_overlaps_equal_brute_force() {
    for seed in seeds() {
        check_the_rules_on_the_models(seed);
        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
            let mut rng = Rng::new(seed, 0x2403 + case as u64);
            let (mut asked, mut some) = (0usize, 0usize);
            at_moments(made, &mut |world, book, shapes, count| {
                for _ in 0..count {
                    let filter = query::draw_filter(&mut rng, shapes);
                    let (volume, q) = query::draw_volume(
                        &mut rng,
                        shapes,
                        made.center,
                        made.half,
                        asked % 2 == 0,
                    );
                    let at = format!(
                        "seed {seed:#x}, scene {case}, tick {}, volume {asked}: {volume:?}, \
                         {filter:?}",
                        world.tick()
                    );
                    let truth = query::overlap_truth(shapes, &filter, &volume);
                    let (kind, position, rotation) = engine_volume(&volume, q);
                    let by = engine_filter(&filter, book);
                    let found = overlap_all(world, &kind, position, rotation, &by);
                    let listed: Vec<u32> = found.iter().map(|h| h.index()).collect();
                    if let Err(why) = query::check_overlap(&truth, &listed) {
                        panic!("{at}: {why}");
                    }
                    for h in &found {
                        assert!(
                            shapes.iter().any(|s| s.id == scene::shape_id(*h)),
                            "{at}: the set names {h:?}, which is not a shape in use"
                        );
                    }
                    // Counted with the oracle, not with what the engine reported.
                    asked += 1;
                    some += usize::from(truth.iter().any(|t| t.must));
                }
            });
            assert_eq!(
                asked, QUERIES,
                "seed {seed:#x}, scene {case}: volumes asked"
            );
            assert!(
                some >= QUERIES / 10,
                "seed {seed:#x}, scene {case}: of {QUERIES} volumes only {some} overlap a shape"
            );
            println!(
                "AT-04-03: seed {seed:#x}, scene {case} ({} shapes at the start): {QUERIES} \
                 boxes and spheres, {some} that overlap a shape",
                made.shape_count()
            );
        }
    }
}

/// A world with one body of each type at known places, for the argument rules: a static
/// box at the origin, a kinematic sphere at x = 10, a dynamic sphere at x = 20, each 1 m
/// across; a sleeping dynamic sphere at x = 30 and a disabled one at x = 40.
fn row_of_bodies() -> (World, Vec<BodyHandle>) {
    let mut world = base::new_world(&base::config(
        base::tick_nanos(60),
        None,
        [0.0; 3],
        base::capacities(8, 8, 1),
    ));
    let sphere = base::default_shape();
    let cube = ShapeDesc {
        kind: ShapeKind::Box {
            half_extents: Vec3::new(0.5, 0.5, 0.5),
        },
        ..sphere
    };
    let mut bodies = Vec::new();
    for (k, (body_type, shape)) in [
        (BodyType::Static, cube),
        (BodyType::Kinematic, sphere),
        (BodyType::Dynamic, sphere),
        (BodyType::Dynamic, sphere),
        (BodyType::Dynamic, sphere),
    ]
    .into_iter()
    .enumerate()
    {
        let body = world
            .create_body(&BodyDesc {
                body_type,
                position: Vec3::new(10.0 * k as f32, 0.0, 0.0),
                ..BodyDesc::default()
            })
            .expect("create_body refused a valid body");
        world
            .create_shape(body, &shape)
            .expect("create_shape refused a valid shape");
        bodies.push(body);
    }
    world.set_asleep(bodies[3], true).expect("set_asleep");
    world.set_enabled(bodies[4], false).expect("set_enabled");
    (world, bodies)
}

// AT-04-06 (BC-50; the rules: `docs/DECISIONS.md` D-042, point 4): a ray
// whose direction is not a unit vector within 1e-3, or with a number that is not finite,
// or with a negative length, is `InvalidArgument`; so is a query volume with a size that
// is not positive or a rotation that is not a unit quaternion. A capsule and a hull are
// query volumes like a sphere and a box since Phase 6 (D-057, point 4; D-058); a hull that
// is not registered is `AssetMissing`. A disabled body is never found; a sleeping one is.
// No query changes the world.
// A ray that starts inside a shape hits it at distance 0 with the normal against the ray.
// Catches: a NaN that reaches the tree walk, a direction that is used without being
// normalised (the distances are then in other units), a query volume that is silently
// replaced by its box or its ball, a disabled body that still answers queries, a ray from
// inside a shape that misses it, finds its far side or has the normal of a face.
// Negative check (N-oracle): each refused query is asked again with the one bad number
// made good, and must then succeed with the hits written here. Every ray from inside is
// one for which no surface normal of its shape is near the direction against the ray.
#[test]
fn at_04_06_query_arguments() {
    check_the_row_with_the_oracle();
    let (mut world, bodies) = row_of_bodies();
    let corners = [0, 1, 2, 3, 4, 5, 6, 7].map(|k: u32| {
        let side = |axis: u32, half: f64| if k >> axis & 1 == 0 { -half } else { half };
        base::vec3([side(0, ROD[0]), side(1, ROD[1]), side(2, ROD[0])])
    });
    world.register_hull(7, &corners).expect("register_hull");
    let before = base::image_of(&world);
    let all = every_body();
    // A ray along +x from x = -5, 100 m long: it meets the static box at 4.5 m, the
    // kinematic sphere at 14.5, the dynamic one at 24.5 and the sleeping one at 34.5. The
    // disabled body at x = 40 is not found.
    let good = Ray {
        origin: Vec3::new(-5.0, 0.0, 0.0),
        direction: Vec3::new(1.0, 0.0, 0.0),
        max_distance: 100.0,
    };
    let hits = ray_all(&world, &good, &all);
    let found: Vec<(BodyHandle, f32)> = hits.iter().map(|h| (h.body, h.distance)).collect();
    assert_eq!(found.len(), 4, "the hits of the good ray: {found:?}");
    for (k, (body, distance)) in found.iter().enumerate() {
        let want = 4.5 + 10.0 * k as f64;
        assert!(
            *body == bodies[k]
                && within((f64::from(*distance) - want).abs(), query::tolerance(want)),
            "hit {k} of the good ray is {body:?} at {distance}; body {k} is at {want} m"
        );
    }
    // A direction of length 1 within 1e-3 is taken and normalised: the distances are
    // metres, not multiples of the direction's length.
    for length in [0.9995f32, 1.0005] {
        let mut ray = good;
        ray.direction = Vec3::new(length, 0.0, 0.0);
        let hit = world
            .ray_cast(&ray, &all)
            .expect("ray_cast refused a direction of length 1 within 1e-3")
            .expect("the ray along +x hits the static box");
        assert!(
            within((f64::from(hit.distance) - 4.5).abs(), query::tolerance(4.5)),
            "with a direction of length {length} the box is at {} m, not at 4.5",
            hit.distance
        );
    }
    // A ray of length zero is a point: it finds what the point is inside, at distance 0.
    let mut point = good;
    point.origin = Vec3::new(10.0, 0.25, 0.0);
    point.max_distance = 0.0;
    let hit = world
        .ray_cast(&point, &all)
        .expect("ray_cast refused a ray of length 0")
        .expect("a ray of length 0 from inside the kinematic sphere");
    assert!(
        hit.body == bodies[1] && hit.distance == 0.0,
        "a ray of length 0 from inside the kinematic sphere gave {hit:?}"
    );
    // A ray that starts inside a shape hits it at distance 0, at its origin, with the
    // normal against the ray (D-043, point 4): not the normal of the nearest face, not the
    // face where the ray leaves, and no miss. For the box, the two spheres and the ray of
    // length 0 above.
    for (k, start, direction) in STARTS_INSIDE {
        let ray = Ray {
            origin: base::vec3(start),
            direction: base::vec3(direction),
            max_distance: 100.0,
        };
        check_the_hit_of_a_start_inside(&ray, &ray_all(&world, &ray, &all), bodies[k]);
        let nearest = world.ray_cast(&ray, &all).expect("ray_cast");
        check_the_hit_of_a_start_inside(&ray, nearest.as_slice(), bodies[k]);
    }
    check_the_hit_of_a_start_inside(&point, &[hit], bodies[1]);

    let bad_rays: [(&str, Ray); 8] = [
        (
            "a direction of length 0",
            Ray {
                direction: Vec3::ZERO,
                ..good
            },
        ),
        (
            "a direction of length 1.01",
            Ray {
                direction: Vec3::new(1.01, 0.0, 0.0),
                ..good
            },
        ),
        (
            "a direction of length 0.99",
            Ray {
                direction: Vec3::new(0.0, 0.99, 0.0),
                ..good
            },
        ),
        (
            "a NaN in the direction",
            Ray {
                direction: Vec3::new(1.0, f32::NAN, 0.0),
                ..good
            },
        ),
        (
            "an infinite origin",
            Ray {
                origin: Vec3::new(f32::NEG_INFINITY, 0.0, 0.0),
                ..good
            },
        ),
        (
            "a negative length",
            Ray {
                max_distance: -1.0,
                ..good
            },
        ),
        (
            "an infinite length",
            Ray {
                max_distance: f32::INFINITY,
                ..good
            },
        ),
        (
            "a length that is NaN",
            Ray {
                max_distance: f32::NAN,
                ..good
            },
        ),
    ];
    for (what, ray) in bad_rays {
        assert_eq!(
            world.ray_cast(&ray, &all),
            Err(PhysError::InvalidArgument),
            "ray_cast with {what}"
        );
        assert_eq!(
            world.ray_cast_all(&ray, &all, &mut [NO_HIT; 8]),
            Err(PhysError::InvalidArgument),
            "ray_cast_all with {what}"
        );
    }

    // The filter: by type of body, and one body left out.
    for (statics, kinematics, dynamics, want) in [
        (true, false, false, vec![0]),
        (false, true, false, vec![1]),
        (false, false, true, vec![2, 3]),
        (false, false, false, vec![]),
    ] {
        let mut by = every_body();
        (by.statics, by.kinematics, by.dynamics) = (statics, kinematics, dynamics);
        let got: Vec<BodyHandle> = ray_all(&world, &good, &by).iter().map(|h| h.body).collect();
        let want: Vec<BodyHandle> = want.into_iter().map(|k: usize| bodies[k]).collect();
        assert_eq!(
            got, want,
            "the ray with statics {statics}, kinematics {kinematics}, dynamics {dynamics}"
        );
    }
    let mut by = every_body();
    by.exclude_body = bodies[0];
    let nearest = world
        .ray_cast(&good, &by)
        .expect("ray_cast")
        .map(|h| h.body);
    assert_eq!(
        nearest,
        Some(bodies[1]),
        "the nearest hit with the static body left out"
    );

    // Volumes. A sphere of radius 1 at x = 10.9 touches the kinematic sphere only; one of
    // radius 30 at x = 20 holds every enabled body.
    let unit = Quat::IDENTITY;
    let ball = ShapeKind::Sphere { radius: 1.0 };
    let near = overlap_all(&world, &ball, Vec3::new(10.9, 0.0, 0.0), unit, &all);
    assert_eq!(near.len(), 1, "a ball of 1 m at x = 10.9: {near:?}");
    let wide = ShapeKind::Sphere { radius: 30.0 };
    let every = overlap_all(&world, &wide, Vec3::new(20.0, 0.0, 0.0), unit, &all);
    assert_eq!(
        every.len(),
        4,
        "a ball of 30 m at x = 20 finds the four enabled bodies, not the disabled one: {every:?}"
    );
    assert!(
        every.windows(2).all(|w| w[0].index() < w[1].index()),
        "the set is not in ascending shape index: {every:?}"
    );
    // One room short: refused with the count, never a shorter set.
    assert_eq!(
        world.overlap(
            &wide,
            Vec3::new(20.0, 0.0, 0.0),
            unit,
            &all,
            &mut [ShapeHandle::NONE; 3]
        ),
        Err(PhysError::BufferTooSmall { needed: 4 }),
        "overlap with room for 3 of 4 shapes"
    );
    assert_eq!(
        world.ray_cast_all(&good, &all, &mut [NO_HIT; 3]),
        Err(PhysError::BufferTooSmall { needed: 4 }),
        "ray_cast_all with room for 3 of 4 hits"
    );

    let at = Vec3::new(10.0, 0.0, 0.0);
    let cube = |half: f32| ShapeKind::Box {
        half_extents: Vec3::new(half, 1.0, 1.0),
    };
    let bad_volumes: [(&str, ShapeKind, Vec3, Quat); 6] = [
        ("a radius of 0", ShapeKind::Sphere { radius: 0.0 }, at, unit),
        (
            "a negative radius",
            ShapeKind::Sphere { radius: -1.0 },
            at,
            unit,
        ),
        (
            "a radius that is NaN",
            ShapeKind::Sphere { radius: f32::NAN },
            at,
            unit,
        ),
        ("a box with a side of 0", cube(0.0), at, unit),
        (
            "a position that is not finite",
            ball,
            Vec3::new(f32::INFINITY, 0.0, 0.0),
            unit,
        ),
        (
            "a rotation of length 2",
            cube(1.0),
            at,
            Quat {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 2.0,
            },
        ),
    ];
    for (what, kind, position, rotation) in bad_volumes {
        assert_eq!(
            world.overlap(&kind, position, rotation, &all, &mut [ShapeHandle::NONE; 8]),
            Err(PhysError::InvalidArgument),
            "overlap with {what}"
        );
    }
    // The same box with a side that is not zero is taken.
    assert_eq!(
        overlap_all(&world, &cube(1.0), at, unit, &all).len(),
        1,
        "a box of 2 m at x = 10"
    );
    // A capsule and a hull, never answered with their box or their ball: the slanted rod
    // meets nothing, though its box and its ball hold the kinematic sphere.
    let rod = |half_height: f32, radius: f32| ShapeKind::Capsule {
        half_height,
        radius,
    };
    let good_rod = rod((ROD[1] - ROD[0]) as f32, ROD[0] as f32);
    let hull = ShapeKind::Hull { asset: 7 };
    for kind in [good_rod, hull] {
        for (x, degrees, want) in RODS {
            let position = Vec3::new(x as f32, 0.0, 0.0);
            let rotation = base::quat(about_z(degrees));
            let mut by = every_body();
            let find = |by: &QueryFilter| -> Vec<BodyHandle> {
                let found = overlap_all(&world, &kind, position, rotation, by);
                assert!(
                    found.windows(2).all(|w| w[0].index() < w[1].index()),
                    "the set is not in ascending shape index: {found:?}"
                );
                let ray = |h: &ShapeHandle| hits.iter().find(|r| r.shape == *h);
                let body = |h| ray(h).expect("a shape the good ray hits").body;
                found.iter().map(body).collect()
            };
            let want: Vec<BodyHandle> = want.iter().map(|k| bodies[*k]).collect();
            let at = format!("{kind:?} at x = {x}, turned by {degrees} degrees");
            assert_eq!(find(&all), want, "{at}");
            // The filter: without the first body found, and without bodies that move.
            if let Some(first) = want.first() {
                by.exclude_body = *first;
                assert_eq!(find(&by), want[1..], "{at}, without {first:?}");
            }
            by = every_body();
            (by.kinematics, by.dynamics) = (false, false);
            let fixed = want.iter().filter(|b| **b == bodies[0]).copied();
            assert_eq!(find(&by), fixed.collect::<Vec<_>>(), "{at}, only statics");
        }
        // One room short: refused with the count, as for a sphere.
        let lying = base::quat(about_z(90.0));
        let place = Vec3::new(15.0, 0.0, 0.0);
        assert_eq!(
            world.overlap(&kind, place, lying, &all, &mut [ShapeHandle::NONE; 1]),
            Err(PhysError::BufferTooSmall { needed: 2 }),
            "overlap of {kind:?} with room for 1 of 2 shapes"
        );
    }
    let unknown = ShapeKind::Hull { asset: 8 };
    let far = Vec3::new(f32::NAN, 0.0, 0.0);
    let long = Quat { w: 2.0, ..unit };
    let refused: [(&str, ShapeKind, Vec3, Quat, PhysError); 12] = {
        use PhysError::{AssetMissing, InvalidArgument};
        [
            ("a radius of 0", rod(1.0, 0.0), at, unit, InvalidArgument),
            ("radius -1", rod(1.0, -1.0), at, unit, InvalidArgument),
            ("radius NaN", rod(1.0, f32::NAN), at, unit, InvalidArgument),
            ("height -1", rod(-1.0, 1.0), at, unit, InvalidArgument),
            ("height NaN", rod(f32::NAN, 1.0), at, unit, InvalidArgument),
            ("a capsule nowhere", good_rod, far, unit, InvalidArgument),
            ("a hull nowhere", hull, far, unit, InvalidArgument),
            ("a long rotation", good_rod, at, long, InvalidArgument),
            ("the same, a hull", hull, at, long, InvalidArgument),
            ("an unknown hull", unknown, at, unit, AssetMissing),
            // As in `create_shape`: a bad number is reported before a missing asset.
            ("both faults", unknown, far, unit, InvalidArgument),
            ("both, turned", unknown, at, long, InvalidArgument),
        ]
    };
    for (what, kind, position, rotation, why) in refused {
        assert_eq!(
            world.overlap(&kind, position, rotation, &all, &mut [ShapeHandle::NONE; 8]),
            Err(why),
            "overlap with {what}: {kind:?}"
        );
    }
    // With the bad number made good each is taken; a capsule of half height 0 is a ball.
    for kind in [rod(1.0, 1.0), rod(0.0, 1.0), good_rod, hull] {
        assert_eq!(
            overlap_all(&world, &kind, at, unit, &all).len(),
            1,
            "{kind:?} at x = 10"
        );
    }
    assert!(
        base::image_of(&world) == before,
        "the queries of this test changed the world"
    );
}

/// The half thickness and the half length of a rod along Y. The hull has square ends; the
/// capsule lies inside the hull.
const ROD: [f64; 2] = [0.25, 6.0];
/// Where the rod is asked for on the row's line: x, its turn about Z in degrees, and the
/// bodies of the row that it meets.
const RODS: [(f64, f64, &[usize]); 5] = [
    (-0.6, 0.0, &[0]),
    (10.6, 0.0, &[1]),
    (15.0, 90.0, &[1, 2]),
    (14.0, 45.0, &[]),
    (35.0, 90.0, &[3]),
];

fn about_z(degrees: f64) -> Q4 {
    let half = degrees.to_radians() / 2.0;
    [0.0, 0.0, half.sin(), half.cos()]
}

/// Rays that start inside a body of the row: the body's place in the row, the origin and
/// the direction, which meets no other body.
const STARTS_INSIDE: [(usize, V3, V3); 4] = [
    (0, [0.1, 0.4, 0.0], [0.6, 0.8, 0.0]),
    (0, [-0.45, 0.0, 0.1], [0.0, -0.6, 0.8]),
    (1, [10.0, 0.25, 0.0], [0.6, 0.0, 0.8]),
    (2, [20.0, 0.3, 0.2], [0.0, 0.6, -0.8]),
];

fn check_the_hit_of_a_start_inside(ray: &Ray, hits: &[RayHit], body: BodyHandle) {
    let [hit] = hits else {
        panic!("{ray:?} starts inside one body and meets no other; its hits: {hits:?}");
    };
    let (normal, against) = (base::v3(hit.normal), scale(base::v3(ray.direction), -1.0));
    assert!(
        hit.body == body && hit.distance == 0.0 && hit.point == ray.origin,
        "{ray:?} starts inside {body:?} and must hit it at distance 0, at its origin: {hit:?}"
    );
    assert!(
        within(norm(sub(normal, against)), query::NORMAL_TOLERANCE),
        "{ray:?} starts inside {body:?}: the normal is {normal:?} and not against the ray"
    );
}

/// The oracle's own geometry on the row of bodies, so that the numbers written in
/// `at_04_06_query_arguments` (4.5 m, 14.5 m and so on) are not taken on trust.
fn check_the_row_with_the_oracle() {
    let at = |x: f64, solid: Solid| Placed {
        solid,
        pos: [x, 0.0, 0.0],
        rot: qmat(IDENTITY_Q),
    };
    let row = [
        at(0.0, Solid::Box { half: [0.5; 3] }),
        at(10.0, Solid::Sphere { radius: 0.5 }),
        at(20.0, Solid::Sphere { radius: 0.5 }),
        at(30.0, Solid::Sphere { radius: 0.5 }),
    ];
    for (k, placed) in row.iter().enumerate() {
        let entry = p04::geom::ray_entry(placed, [-5.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.0);
        assert_eq!(entry, Some(4.5 + 10.0 * k as f64), "body {k} of the row");
    }
    // A ray from inside starts in its body and meets no other. The surface normals where
    // it leaves, and on its way back where it would have come in, are far from the answer.
    for (k, start, direction) in STARTS_INSIDE {
        for (other, placed) in row.iter().enumerate() {
            assert_eq!(
                p04::geom::ray_entry(placed, start, direction, 0.0),
                (other == k).then_some(0.0),
                "the ray from {start:?} and body {other}"
            );
        }
        let against = scale(direction, -1.0);
        for way in [direction, against] {
            let out = p04::geom::ray_exit(&row[k], start, way, 0.0).expect("a way out");
            let x = add(start, scale(way, out));
            let normals = p04::geom::surface_normals(&row[k], x, 1.0e-9);
            assert!(
                !normals.is_empty() && normals.iter().all(|(n, _)| norm(sub(*n, against)) > 0.2),
                "the ray from {start:?}: a surface normal of body {k} is the answer: {normals:?}"
            );
        }
    }
    let touches =
        |k: usize, x: f64, radius: f64| p04::geom::sphere_overlaps(&row[k], [x, 0.0, 0.0], radius);
    assert!(touches(1, 10.9, 1.0) && !touches(0, 10.9, 1.0) && !touches(2, 10.9, 1.0));
    assert!((0..4).all(|k| touches(k, 20.0, 30.0)));
    // The rods, 5 cm or more from any other answer: the thinner capsule still meets what the
    // hull meets, and a box thicker by 5 cm meets no more.
    for (x, degrees, want) in RODS {
        let placed = |solid: Solid| Placed {
            solid,
            pos: [x, 0.0, 0.0],
            rot: qmat(about_z(degrees)),
        };
        let thin = placed(Solid::Capsule {
            half_height: ROD[1] - ROD[0] - 0.05,
            radius: ROD[0] - 0.05,
        });
        let thick = ROD[0] + 0.05;
        let thick = placed(Solid::Box {
            half: [thick, ROD[1] + 0.05, thick],
        });
        for (k, body) in row.iter().enumerate() {
            let sure = match &body.solid {
                Solid::Box { .. } => p04::geom::box_overlaps(&thin, body),
                _ => p04::geom::sphere_overlaps(&thin, body.pos, 0.5),
            };
            assert_eq!(
                (sure, p04::geom::box_overlaps(body, &thick)),
                (want.contains(&k), want.contains(&k)),
                "the rod at x = {x}, turned by {degrees} degrees, and body {k}"
            );
        }
        let around = thin.tight_box();
        let ball = p04::geom::sphere_overlaps(&row[1], [x, 0.0, 0.0], ROD[1]);
        assert!(
            degrees != 45.0 || ball && around.overlaps(&row[1].tight_box()),
            "the box and the ball around the slanted rod must hold body 1"
        );
    }
}
