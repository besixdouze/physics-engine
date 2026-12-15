//! AT-04-01 and AT-04-02: the candidate pairs of a step (gate items G4.1 and G4.2).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 4; `docs/spec/MATH.md` 5.2 and 5.3.
//!
//! The oracle is `support/p04_bp.rs`: every pair of shapes, the exact box of each shape in
//! `f64` (`support/p04_geom.rs`), no tree. The engine and the model broad-phases go
//! through the same rules (`bp::drive`).
//!
//! Tolerance: none for the pairs. "Reason: it is a comparison of sets." The one tolerance
//! is `bp::BOX_SLACK_*`, on how much larger than asked a new enlarged box may be; its
//! reason is written there.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use p03::num::fnv1a;
use p03::rng::{Draw, Rng, seeds};
use p03::scenes as base;
use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, PairStats, Subject};
use p04::scene::{self, Book, EngineSubject, Scene};
use phys_world::{BodyType, RollbackSnapshot, ShapeKind, World};

/// AT-04-01: "300 ticks".
const TICKS: u64 = 300;
/// Ticks of the scene that is built by hand (`probe_bodies`): the slow pair in it needs
/// 2.0 s to come within 15 mm, which is 120 ticks at 60 Hz and 240 at 120 Hz.
const PROBE_TICKS: u64 = 260;

fn ball(kind: ModelKind, pos: [f64; 3], vel: [f64; 3], radius: f64) -> ModelBody {
    ModelBody {
        kind,
        pos,
        vel,
        radius,
    }
}

/// A scene of balls built by hand, so that every case AT-04-01 names is in it for certain.
/// The same bodies go to the model broad-phases and to the engine.
///
/// - 0 and 1: two dynamic balls that creep towards each other at 0.05 m/s each, from
///   215 mm apart. After 2.0 s they are 15 mm apart and each has moved 0.1 m, which is
///   `AABB_MARGIN`: a box that was enlarged from the tight box, and is kept while the
///   tight box is inside it, still ends 15 mm short of the other. AT-04-01: "two shapes
///   15 mm apart must then be missing from the list in some tick."
/// - 2: a kinematic ball at 20 m/s that passes a small static ball (3) and a small
///   dynamic ball (4): "a fast kinematic body whose pairs come a tick late".
/// - 5, 6 and 7: two sleeping balls and a static one that overlap: no pair (`MATH.md`
///   5.3: "at least one body is dynamic and awake (or a moving kinematic one)").
/// - 8 and 9: a dynamic ball that travels 2.5 m to a static one: "a stale enlarged box".
fn probe_bodies() -> Vec<ModelBody> {
    use ModelKind::{Asleep, Dynamic, Kinematic, Static};
    vec![
        ball(Dynamic, [-0.6075, 0.0, 0.0], [0.05, 0.0, 0.0], 0.5),
        ball(Dynamic, [0.6075, 0.0, 0.0], [-0.05, 0.0, 0.0], 0.5),
        ball(Kinematic, [-10.0, 5.0, 0.0], [20.0, 0.0, 0.0], 0.25),
        ball(Static, [-4.75, 5.0, 0.0], [0.0; 3], 0.05),
        ball(Dynamic, [-2.75, 5.0, 0.0], [0.0; 3], 0.05),
        ball(Asleep, [0.0, -5.0, 0.0], [0.0; 3], 0.5),
        ball(Asleep, [0.6, -5.0, 0.0], [0.0; 3], 0.5),
        ball(Static, [-0.6, -5.0, 0.0], [0.0; 3], 0.5),
        ball(Dynamic, [20.0, 0.0, 0.0], [2.0, 0.0, 0.0], 0.5),
        ball(Static, [23.5, 0.0, 0.0], [0.0; 3], 0.5),
    ]
}

/// One tick of `1 / rate` seconds, as a model takes it.
fn model_tick(rate_hz: u32) -> f64 {
    base::tick_nanos(rate_hz) as f64 * 1.0e-9
}

/// Runs a model broad-phase on the hand-built scene under all the rules.
fn run_model(which: ModelBroadPhase, rate_hz: u32) -> Result<PairStats, String> {
    let mut model = ModelWorld::new(which, model_tick(rate_hz), probe_bodies());
    bp::drive(&mut model, PROBE_TICKS, &mut |_, _| {})
}

/// Runs a model under the pair rule alone, without the rules for the boxes: the first
/// fault of its lists.
fn first_pair_fault(which: ModelBroadPhase, rate_hz: u32) -> Option<String> {
    let mut model = ModelWorld::new(which, model_tick(rate_hz), probe_bodies());
    for tick in 1..=PROBE_TICKS {
        let before = model.observe();
        let (pairs, reported) = model.step();
        if let Err(why) = bp::check_pairs(&before, &pairs, reported) {
            return Some(format!("tick {tick}: {why}"));
        }
    }
    None
}

/// The N-oracles of AT-04-01 and AT-04-02, run before the engine is asked anything: the
/// rules accept `MATH.md` 5.2 and 5.3 as written and reject each wrong broad-phase.
fn check_the_rules_on_the_models() {
    for rate in base::DEFAULT_RATES_HZ {
        let stats = match run_model(ModelBroadPhase::Reference, rate) {
            Ok(stats) => stats,
            Err(why) => panic!(
                "the rules reject the reference model at {rate} Hz, so no engine can pass: {why}"
            ),
        };
        assert!(
            stats.margin_only > 0 && stats.motion_only > 0,
            "the hand-built scene at {rate} Hz holds no pair inside the contact margin, or no \
             pair that only a motion box gives: {stats:?}"
        );
    }
    // The wrong models are run at 60 Hz. Reason: at 120 Hz a body at 20 m/s moves 0.167 m
    // in a tick, less than the margins of two fresh boxes together (0.2 m), so there a
    // broad-phase without motion boxes misses nothing in this scene; at 60 Hz the body
    // moves 0.333 m.
    let rate = 60;
    for (wrong, word) in [
        (
            ModelBroadPhase::TightBoxEnlarged,
            "does not contain the reach box",
        ),
        (ModelBroadPhase::NoRefit, "does not contain the reach box"),
        (ModelBroadPhase::NoMotionBox, "is missing: the motion box"),
        (ModelBroadPhase::Unsorted, "not in ascending key order"),
        (
            ModelBroadPhase::EveryPair,
            "the enlarged boxes do not overlap",
        ),
        (ModelBroadPhase::HugeBoxes, "is larger than the reach box"),
        (ModelBroadPhase::IgnoresSleep, "not allowed by MATH.md 5.3"),
    ] {
        match run_model(wrong, rate) {
            Ok(_) => panic!("N-oracle: the rules accept the model {wrong:?}"),
            Err(why) => assert!(
                why.contains(word),
                "N-oracle: the model {wrong:?} is rejected for another reason than its fault: {why}"
            ),
        }
    }
    // AT-04-01's own words for the second mutation: with the pair rule alone, "two shapes
    // 15 mm apart must then be missing from the list in some tick".
    let fault = first_pair_fault(ModelBroadPhase::TightBoxEnlarged, rate);
    assert!(
        fault
            .as_ref()
            .is_some_and(|why| why.contains("the pair (0, 1) is missing")),
        "N-oracle: with the tight box enlarged in place of the reach box, the pair of the two \
         balls that come within 15 mm is not found missing; the pair rule says: {fault:?}"
    );
    assert_eq!(
        first_pair_fault(ModelBroadPhase::Reference, rate),
        None,
        "the pair rule rejects the reference model"
    );
    println!(
        "AT-04-01 and AT-04-02 N-oracles: the rules accept the reference broad-phase at 60 and \
         120 Hz and reject, each for its own fault: the tight box enlarged, no refit, no motion \
         box, an unsorted list, every pair, huge boxes, sleeping pairs"
    );
}

/// The random scenes of one seed, with what AT-04-01's ranges ask of each.
fn scenes_of(seed: u64) -> Vec<Scene> {
    scene::scenes_of(seed)
        .into_iter()
        .enumerate()
        .map(|(case, made)| {
            let at = format!("seed {seed:#x}, scene {case}");
            // "10 to 2,000 shapes": both ends are among the scenes of every seed.
            if case < 2 {
                assert_eq!(
                    made.shape_count() as i64,
                    [scene::SHAPES_MIN, scene::SHAPES_MAX][case],
                    "{at}: the number of shapes"
                );
            }
            // "sizes from 0.01 to 100 m in one scene (ratio 1e4)": a sphere at each end.
            for (k, size) in [(0, scene::SIZE_MIN), (1, scene::SIZE_MAX)] {
                assert_eq!(
                    made.bodies[k].shapes[0].kind,
                    ShapeKind::Sphere {
                        radius: (size / 2.0) as f32
                    },
                    "{at}: the shape at the end {size} m of the size range"
                );
            }
            // "kinematic bodies at up to 20 m/s": one at 20 m/s.
            let fastest = &made.bodies[2].desc;
            assert!(
                fastest.body_type == BodyType::Kinematic
                    && fastest.linear_velocity.x.abs() == scene::KINEMATIC_SPEED_MAX as f32,
                "{at}: no kinematic body at 20 m/s"
            );
            made
        })
        .collect()
}

// AT-04-01: "at every tick the engine's pair list, as a set, contains every pair whose
// reach boxes overlap (the exact AABBs grown by `SPECULATIVE_MARGIN`; brute-force oracle),
// and every pair that a moving kinematic shape's motion box makes with a reach box
// (`MATH.md` 5.3). It contains nothing else than pairs whose enlarged AABBs overlap or
// that a motion box gives."
// Catches: "a missed pair after a fast move, a stale enlarged box, a tree that loses
// leaves, a pair inside the contact margin that is not reported, a fast kinematic body
// whose pairs come a tick late"; and: a finder that gives up on two shapes of very
// different sizes (the count of such pairs has a floor, for every seed), a list that holds every pair, boxes far larger than
// the shapes, pairs of two sleeping bodies, a pair of a disabled body, a wrong count in
// the step's report.
// Negative checks (N-oracle, in this test): model broad-phases with the tight box
// enlarged, with no refit, with no motion box, with every pair, with huge boxes and with
// sleeping pairs are each rejected by the rules the engine is judged by.
// N-mutation (gate review): skip the refit of moved shapes; enlarge the tight box where
// the reach box is asked for.
#[test]
fn at_04_01_pairs_equal_brute_force() {
    check_the_rules_on_the_models();

    // The hand-built scene on the engine, at both rates.
    for rate in base::DEFAULT_RATES_HZ {
        let probe = Scene::of_model(&probe_bodies(), rate);
        let (world, book) = probe.build(probe.pair_capacity());
        let mut subject = EngineSubject {
            scene: &probe,
            world,
            book,
        };
        match bp::drive(&mut subject, PROBE_TICKS, &mut |_, _| {}) {
            Ok(stats) => assert!(
                stats.margin_only > 0 && stats.motion_only > 0,
                "the hand-built scene at {rate} Hz: {stats:?}"
            ),
            Err(why) => panic!("the hand-built scene at {rate} Hz: {why}"),
        }
    }

    for seed in seeds() {
        let mut total = PairStats::default();
        for (case, made) in scenes_of(seed).iter().enumerate() {
            let (world, book) = made.build(made.pair_capacity());
            let mut subject = EngineSubject {
                scene: made,
                world,
                book,
            };
            let stats = match bp::drive(&mut subject, TICKS, &mut |_, _| {}) {
                Ok(stats) => stats,
                Err(why) => panic!(
                    "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz): {why}",
                    made.shape_count(),
                    made.rate_hz
                ),
            };
            println!(
                "AT-04-01: seed {seed:#x}, scene {case}: {} shapes at the start, {} Hz, {TICKS} \
                 ticks: {stats:?}",
                made.shape_count(),
                made.rate_hz
            );
            total.add(&stats);
        }
        assert!(
            total.margin_only > 0 && total.motion_only > 0 && total.listed >= total.must,
            "seed {seed:#x}: the scenes hold no pair inside the contact margin, or no pair \
             that only a motion box gives: {total:?}"
        );
        // "sizes from 0.01 to 100 m in one scene (ratio 1e4)": the spheres at the two ends
        // may be destroyed between ticks, so pairs of a very large and a very small shape
        // are counted, over the whole run. Ten a tick at the least, in five scenes together;
        // counted in the plan fix run 2 for the three fixed seeds: 350 a tick and more.
        assert!(
            total.large_ratio >= 10 * TICKS,
            "seed {seed:#x}: the scenes hold only {} pairs of two shapes of which one is \
             {} times as large as the other: {total:?}",
            total.large_ratio,
            bp::LARGE_RATIO
        );
    }
}

/// What one tick left behind, for the comparison of two runs: the state hash, the pair
/// list (its length and the hash of its handles) and the hash of the enlarged boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    state: u64,
    pairs: u32,
    pair_hash: u64,
    box_hash: u64,
}

fn mark(world: &World) -> Mark {
    let pairs = scene::pair_list(world);
    // AT-04-02: "the list is in ascending key order (`MATH.md` 5.3) at every tick".
    for w in pairs.windows(2) {
        let key = |p: &phys_world::ShapePair| (p.a.index(), p.b.index());
        assert!(
            key(&w[0]) < key(&w[1]),
            "tick {}: the pair list is not in ascending key order: {:?} before {:?}",
            world.tick(),
            key(&w[0]),
            key(&w[1])
        );
    }
    let mut bytes = Vec::with_capacity(16 * pairs.len());
    for p in &pairs {
        assert!(p.a.index() < p.b.index(), "a pair without A < B: {p:?}");
        bytes.extend_from_slice(&scene::shape_id(p.a).to_le_bytes());
        bytes.extend_from_slice(&scene::shape_id(p.b).to_le_bytes());
    }
    let mut boxes = Vec::new();
    for (id, _, b) in scene::enlarged_boxes(world) {
        boxes.extend_from_slice(&id.to_le_bytes());
        for x in b.min.iter().chain(&b.max) {
            boxes.extend_from_slice(&(*x as f32).to_bits().to_le_bytes());
        }
    }
    Mark {
        state: base::hash_of(world),
        pairs: pairs.len() as u32,
        pair_hash: fnv1a(&bytes),
        box_hash: fnv1a(&boxes),
    }
}

/// Steps the world from its tick to `until`, with the host's commands before each tick,
/// and returns the mark of each of those ticks.
fn run(made: &Scene, world: &mut World, book: &mut Book, until: u64) -> Vec<Mark> {
    let mut marks = Vec::new();
    while world.tick() < until {
        scene::commands(made, world, book, world.tick() + 1);
        world.step().expect("World::step failed on a valid world");
        marks.push(mark(world));
    }
    marks
}

/// Compares the marks of a run with the uninterrupted one's, tick by tick. `first` is the
/// tick of `got[0]`. This is the whole pass rule of the restore and rebuild parts.
fn same_run(reference: &[Mark], got: &[Mark], first: u64) -> Result<(), String> {
    for (k, m) in got.iter().enumerate() {
        let tick = first + k as u64;
        let want = reference[tick as usize - 1];
        if *m == want {
            continue;
        }
        return Err(format!(
            "tick {tick}: {}",
            if m.state != want.state {
                "the state hashes differ"
            } else if (m.pairs, m.pair_hash) != (want.pairs, want.pair_hash) {
                "the pair lists differ (the state hashes are equal)"
            } else {
                "the enlarged boxes differ (the state hashes and the pair lists are equal)"
            }
        ));
    }
    Ok(())
}

/// The N-oracle of AT-04-02's rebuild part, on the models: a broad-phase that lists its
/// pairs in an order that depends on its history. "Uninterrupted" it lists them in one
/// order for the whole run; "rebuilt" at tick `at` it lists them in another from then
/// on. The bodies move the same way in both, so a comparison of state hashes alone could
/// not tell the two runs apart; `same_run` must.
fn check_the_comparison_on_the_models() {
    let rate = 60;
    let marks = |rebuild_at: Option<u64>| -> Vec<Mark> {
        let mut model =
            ModelWorld::new(ModelBroadPhase::Unsorted, model_tick(rate), probe_bodies());
        (1..=PROBE_TICKS)
            .map(|tick| {
                if rebuild_at == Some(tick) {
                    model.which = ModelBroadPhase::Reference;
                }
                let (pairs, count) = model.step();
                let positions: Vec<u8> = model
                    .bodies
                    .iter()
                    .flat_map(|b| b.pos)
                    .flat_map(f64::to_le_bytes)
                    .collect();
                let listed: Vec<u8> = pairs
                    .iter()
                    .flat_map(|p| [p.0, p.1])
                    .flat_map(u32::to_le_bytes)
                    .collect();
                Mark {
                    state: fnv1a(&positions),
                    pairs: count,
                    pair_hash: fnv1a(&listed),
                    box_hash: 0,
                }
            })
            .collect()
    };
    let uninterrupted = marks(None);
    assert_eq!(
        same_run(&uninterrupted, &marks(None), 1),
        Ok(()),
        "the comparison rejects a run that is the same"
    );
    let rebuilt = marks(Some(40));
    assert!(
        uninterrupted
            .iter()
            .zip(&rebuilt)
            .all(|(a, b)| a.state == b.state),
        "the two model runs move their bodies differently"
    );
    match same_run(&uninterrupted, &rebuilt, 1) {
        Err(why) => assert!(
            why.contains("the pair lists differ"),
            "N-oracle: the model whose pair order depends on its history is rejected for \
             another reason: {why}"
        ),
        Ok(()) => panic!(
            "N-oracle: a model whose pair order changes when its tree is rebuilt passes the \
             comparison of the two runs"
        ),
    }
}

// AT-04-02: "the list is in ascending key order (`MATH.md` 5.3) at every tick. Restore at
// tick T (both snapshot kinds) and continue: the lists and hashes equal the uninterrupted
// run. Rebuild the tree from scratch at a random tick (a public `rebuild_broadphase()`
// call; this part was found missing): hashes for the next 300 ticks do not change."
// The lists and the enlarged boxes are compared as well as the hashes: in Phase 4 the
// pairs do not act on the bodies yet, so a state hash alone could not show the order of
// the list (`MATH.md` 5.2: "the enlarged boxes are simulation state").
// Catches: "results that depend on tree history or insertion order"; enlarged boxes that
// a restore makes anew (the lists after it then differ from the uninterrupted run's); a
// restore that leaves the old trees in place; a rebuild that changes a box.
// Negative checks (N-oracle, in this test): an unsorted list is rejected by the order
// rule (`check_the_rules_on_the_models`); a model whose pair order changes when it is
// rebuilt is rejected by the comparison, which a comparison of hashes alone would pass.
// N-mutation (gate review): "emit pairs in tree order (skip the sort); the rebuild part
// must fail."
#[test]
fn at_04_02_pair_order_restore_and_rebuild() {
    check_the_rules_on_the_models();
    check_the_comparison_on_the_models();

    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0402);
        for (case, made) in scenes_of(seed).iter().enumerate() {
            // "restore tick and rebuild tick random in 1 to 300", with both ends in the
            // first scenes of every seed.
            let mut d = Draw::new(&mut rng, case);
            let (restore_at, rebuild_at) = (d.int(1, TICKS as i64), d.int(1, TICKS as i64));
            let (restore_at, rebuild_at) = (restore_at as u64, rebuild_at as u64);
            let overshoot = d.rng().int(1, 20) as u64;
            let last = rebuild_at + TICKS;
            let at = format!(
                "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz), restore at tick \
                 {restore_at}, rebuild at tick {rebuild_at}",
                made.shape_count(),
                made.rate_hz
            );
            let pairs = made.pair_capacity();

            // The uninterrupted run, with both kinds of snapshot taken at the restore tick.
            let (mut world, mut book) = made.build(pairs);
            let mut reference = run(made, &mut world, &mut book, restore_at);
            let mut snapshot = RollbackSnapshot::new();
            world.save_rollback(&mut snapshot).expect("save_rollback");
            let (image, saved_book) = (base::image_of(&world), book.clone());
            reference.extend(run(made, &mut world, &mut book, last));
            drop(world);

            // A rollback snapshot, restored into a world that has gone further, so that
            // its trees have another history.
            let (mut world, mut book) = made.build(pairs);
            run(made, &mut world, &mut book, restore_at + overshoot);
            world.restore_rollback(&snapshot).expect("restore_rollback");
            let mut book = saved_book.clone();
            let got = run(made, &mut world, &mut book, last);
            if let Err(why) = same_run(&reference, &got, restore_at + 1) {
                panic!("{at}: after the restore of a rollback snapshot: {why}");
            }
            drop(world);

            // A portable image, read into a new world.
            let mut world = World::read_image(&image, &made.asset_table(), &made.capacities(pairs))
                .expect("read_image refused the engine's own image");
            let mut book = saved_book;
            let got = run(made, &mut world, &mut book, last);
            if let Err(why) = same_run(&reference, &got, restore_at + 1) {
                panic!("{at}: after the load of a portable image: {why}");
            }
            drop(world);

            // The trees built again from scratch.
            let (mut world, mut book) = made.build(pairs);
            run(made, &mut world, &mut book, rebuild_at);
            let (hash, boxes) = (base::hash_of(&world), scene::enlarged_boxes(&world));
            world
                .rebuild_broadphase()
                .expect("rebuild_broadphase failed on a valid world");
            assert_eq!(
                base::hash_of(&world),
                hash,
                "{at}: rebuild_broadphase changed the state hash"
            );
            assert!(
                scene::enlarged_boxes(&world) == boxes,
                "{at}: rebuild_broadphase changed an enlarged box"
            );
            let got = run(made, &mut world, &mut book, last);
            assert_eq!(got.len() as u64, TICKS, "{at}: ticks after the rebuild");
            if let Err(why) = same_run(&reference, &got, rebuild_at + 1) {
                panic!("{at}: after rebuild_broadphase: {why}");
            }
            println!("AT-04-02: {at}: {last} ticks, three runs equal the uninterrupted one");
        }
    }
}
