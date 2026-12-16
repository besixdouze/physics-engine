# Source diff

````diff
diff --git a/acceptance/tests/p04_alloc.rs b/acceptance/tests/p04_alloc.rs
new file mode 100644
index 0000000..07d464a
--- /dev/null
+++ b/acceptance/tests/p04_alloc.rs
@@ -0,0 +1,206 @@
+//! Gate item E6 in Phase 4: "AT-03-10, with each phase's scenes added" (`docs/ROADMAP.md`,
+//! "Every gate"): no heap allocation in `World::step()` on the scenes of AT-04-01, where
+//! a step now finds and sorts pairs and refits boxes, while the host creates, destroys,
+//! moves, disables and wakes bodies between the steps.
+//!
+//! This file is a test binary of its own with one test in it: `support/p04_counting.rs`
+//! replaces the global allocator and counts every thread of the process but the test
+//! harness's own, which allocates when it prints that a test is slow.
+//!
+//! Tolerance: none. "Reason: the requirement is zero (BRIEF section 8)."
+//!
+//! As in AT-03-10 since its fix run (`docs/DECISIONS.md` D-036), every step of every world
+//! is counted, from its first: a world is ready when `Scene::build` returns.
+//!
+//! The steps must also have done the work of Phase 4, or "no allocation" would be true of
+//! a step that finds no pairs: the count a step reports is the length of the pair list,
+//! and the scenes with 100 shapes or more must report pairs.
+
+#[path = "support/p04_counting.rs"]
+mod counting;
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use counting::{NOTHING, watch};
+use p03::rng::{Rng, seeds};
+use p04::scene;
+
+/// AT-03-10: "10 warm-up ticks, then 1,000 measured". Both are counted.
+const WARM_UP_TICKS: u64 = 10;
+const MEASURED_TICKS: u64 = 1000;
+/// The pair list is read, outside the window, at the first tick and at every 50th.
+const LOOK_EVERY: u64 = 50;
+/// The most pairs a model step finds, and the room of its stack for a tree walk. 2,000
+/// keys of 8 bytes are more than a sort may keep on the stack (measured in the plan run
+/// with rustc 1.100.1: the model `StableSort` is counted on every plan).
+const MODEL_PAIRS_MAX: i64 = 2_000;
+const MODEL_STACK_ROOM: usize = 64;
+
+/// Where a model of a step keeps what a broad-phase needs.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum PairModel {
+    /// The pair buffer and the stack are sized when the world is made, and the pairs are
+    /// sorted in place: what the engine has to do.
+    SizedAtStart,
+    /// The pair buffer starts empty and grows when a step finds more pairs than before.
+    GrowsWithThePairs,
+    /// The pairs are sorted with a sort that keeps the order of equal keys and takes a
+    /// second buffer for it.
+    StableSort,
+    /// The stack of the tree walk is made in every step.
+    FreshStack,
+}
+
+/// How many pairs the model step of each tick finds: anything from 1 to the most, so
+/// that the largest count so far is passed many times.
+fn pair_plan(seed: u64, case: usize) -> Vec<usize> {
+    let mut rng = Rng::new(seed, 0x0310 + case as u64);
+    (0..WARM_UP_TICKS + MEASURED_TICKS)
+        .map(|_| rng.log_int(1, MODEL_PAIRS_MAX) as usize)
+        .collect()
+}
+
+/// What the counter sees inside the steps of a model, with no engine.
+fn model_counts(plan: &[usize], model: PairModel) -> [u64; 3] {
+    let mut pairs: Vec<u64> = match model {
+        PairModel::GrowsWithThePairs => Vec::new(),
+        _ => Vec::with_capacity(MODEL_PAIRS_MAX as usize),
+    };
+    let mut stack: Vec<u32> = Vec::with_capacity(MODEL_STACK_ROOM);
+    let mut key = 0x9E37_79B9_7F4A_7C15u64;
+    let mut totals = NOTHING;
+    for &found in plan {
+        let ((), counts) = watch(|| {
+            if model == PairModel::FreshStack {
+                let mut fresh: Vec<u32> = Vec::with_capacity(MODEL_STACK_ROOM);
+                fresh.push(found as u32);
+                std::hint::black_box(&fresh);
+            } else {
+                stack.clear();
+                stack.push(found as u32);
+                std::hint::black_box(&stack);
+            }
+            pairs.clear();
+            for _ in 0..found {
+                // Keys in no order (Knuth's multiplier for a 64-bit sequence).
+                key = key
+                    .wrapping_mul(6_364_136_223_846_793_005)
+                    .wrapping_add(1_442_695_040_888_963_407);
+                pairs.push(key >> 16);
+            }
+            if model == PairModel::StableSort {
+                pairs.sort();
+            } else {
+                pairs.sort_unstable();
+            }
+            std::hint::black_box(&pairs);
+        });
+        for k in 0..3 {
+            totals[k] += counts[k];
+        }
+    }
+    totals
+}
+
+// Catches: a pair buffer, a sort buffer, a tree-walk stack or a node pool that a step
+// makes or grows; a tree that allocates a node when a shape created between two steps is
+// inserted inside the next step, or when a box is refitted; a `Vec` returned by a helper
+// inside the step; work that a create, a destroy, a move, an enable or a wake between
+// ticks leaves for the next step to allocate.
+// Negative checks (N-oracle, before any world exists): an allocation, a free and a
+// reallocation inside a window are each counted; a model step whose buffers are sized at
+// the start is counted as nothing; one whose pair buffer grows, one that sorts with a
+// second buffer and one that makes its stack anew are each counted.
+#[test]
+fn at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4() {
+    counting::check_the_counter();
+    for seed in seeds() {
+        for case in 0..scene::SCENES {
+            let plan = pair_plan(seed, case);
+            let at = format!("seed {seed:#x}, the pair plan of scene {case}");
+            assert_eq!(
+                model_counts(&plan, PairModel::SizedAtStart),
+                NOTHING,
+                "{at}: the model whose buffers are sized when the world is made is counted \
+                 as allocating in a step, so the rule cannot be met"
+            );
+            for model in [
+                PairModel::GrowsWithThePairs,
+                PairModel::StableSort,
+                PairModel::FreshStack,
+            ] {
+                assert_ne!(
+                    model_counts(&plan, model),
+                    NOTHING,
+                    "N-oracle, {at}: the model {model:?} is not counted"
+                );
+            }
+        }
+    }
+    println!(
+        "E6 in Phase 4, N-oracles: an allocation, a free and a reallocation are each \
+         counted; on {} pair plans a model with buffers sized at the start is counted as \
+         nothing, and one whose pair buffer grows, one that sorts with a second buffer and \
+         one that makes its stack anew are each counted",
+        seeds().len() * scene::SCENES
+    );
+
+    for seed in seeds() {
+        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
+            let at = format!(
+                "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz)",
+                made.shape_count(),
+                made.rate_hz
+            );
+            let (mut world, mut book) = made.build(made.pair_capacity());
+            let mut totals = [NOTHING; 2];
+            let mut first_tick = None;
+            let mut pairs_found = 0u64;
+            for tick in 1..=WARM_UP_TICKS + MEASURED_TICKS {
+                // The host's commands come between two steps, outside the window.
+                scene::commands(made, &mut world, &mut book, tick);
+                // Only the call itself is inside the window. The result is looked at
+                // after it, because a panic message allocates.
+                let (result, counts) = watch(|| world.step());
+                let report = result.expect("World::step failed on a valid world");
+                if counts != NOTHING && first_tick.is_none() {
+                    first_tick = Some(tick);
+                }
+                let part = usize::from(tick > WARM_UP_TICKS);
+                for k in 0..3 {
+                    totals[part][k] += counts[k];
+                }
+                pairs_found += u64::from(report.pairs);
+                if tick == 1 || tick % LOOK_EVERY == 0 {
+                    assert_eq!(
+                        scene::pair_list(&world).len() as u32,
+                        report.pairs,
+                        "{at}, tick {tick}: the pairs the step reports and the pair list"
+                    );
+                }
+            }
+            assert_eq!(
+                totals, [NOTHING; 2],
+                "{at}: [allocations, frees, reallocations] inside step(), in the first \
+                 {WARM_UP_TICKS} ticks of the world and in the {MEASURED_TICKS} after them, \
+                 with bodies coming and going between steps; the first at tick {first_tick:?}"
+            );
+            assert!(
+                pairs_found > 0 || made.shape_count() < 100,
+                "{at}: no step found a pair, so the steps did not do the work of Phase 4"
+            );
+            println!(
+                "E6 in Phase 4: {at}: {} ticks, {pairs_found} pairs found in all, nothing \
+                 allocated inside step()",
+                WARM_UP_TICKS + MEASURED_TICKS
+            );
+        }
+    }
+    println!(
+        "E6 in Phase 4: kept apart and not counted: {:?} by threads that were there before \
+         the test started: [1, 1, 0] of the counter's own check, the rest of the test harness",
+        counting::of_the_harness()
+    );
+}
diff --git a/acceptance/tests/p04_bound.rs b/acceptance/tests/p04_bound.rs
new file mode 100644
index 0000000..c99ee91
--- /dev/null
+++ b/acceptance/tests/p04_bound.rs
@@ -0,0 +1,1316 @@
+//! AT-04-05 (`docs/research/BRIEF_CHANGES.md` BC-51, for `docs/spec/ACCEPTANCE.md`): the
+//! world bound. The rules are the user's decision of 2026-12-14 (`docs/DECISIONS.md` D-042,
+//! point 2).
+//!
+//! The bound is the working range of `docs/spec/ARCHITECTURE.md` 4.2, 4 km from the origin,
+//! and it is enforced from the phase that adds the broad-phase (D-034). Where, and how:
+//!
+//! - A position is inside if every coordinate of the body's stored position, its centre of
+//!   mass, is within 4,000 m of zero, 4,000 m itself included. That is a cube, not a ball:
+//!   the gap between two `f32` values, which is the reason for the bound, depends on each
+//!   coordinate alone. The API speaks of the body's origin (`ARCHITECTURE.md` 6). In most
+//!   tests here the two are one point: every shape is `default_shape()`, whose centre is
+//!   the origin. `check_the_bound_is_on_the_centre_of_mass` holds the bodies where they
+//!   are not.
+//! - `create_body` and `set_body_state` refuse a position outside with `InvalidArgument`
+//!   and change nothing, as they refuse a number that is not finite.
+//! - A body that leaves during a step is not stopped, clamped, moved back, put to sleep or
+//!   disabled (`CLAUDE.md`, never 2). The step succeeds, and `StepReport` counts the
+//!   bodies in use whose position is outside, in every tick, for as long as they are.
+//!   The host decides what to do with them.
+//! - "Any image the engine writes, its loader must accept. The loader accepts bodies outside
+//!   the bound and counts them like step does; it refuses only non-finite values and the
+//!   other BadImage cases" (D-042, point 2). So the loader has no bound. The count can be
+//!   read at any time with `World::out_of_range_bodies`, which is how these tests see that
+//!   a loaded world counts before its first step.
+//!
+//! The step's check for numbers that are not finite comes first and is not changed:
+//! AT-03-12 stays as it is.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use p03::image;
+use p03::num::*;
+use p03::rigid::{self, FallCase, FallRow};
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, Observation, Subject};
+use p04::scene::{self, EngineSubject, Scene};
+use p04::stored;
+use phys_world::{
+    AssetTable, BodyDesc, BodyHandle, BodyType, Capacities, PhysError, RollbackSnapshot, ShapeDesc,
+    WakeMode, World, image_schema,
+};
+
+/// The working range: "within 4 km of the origin" (`ARCHITECTURE.md` 4.2; D-016, D-034).
+const WORLD_BOUND: f64 = 4000.0;
+/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed"), in the
+/// tests of the commands, of the step and of the loader. The scene with bodies far outside
+/// is one scene, built by hand, at two rates.
+const CASES: usize = 100;
+/// Ticks of the run with bodies far outside the bound.
+const FAR_TICKS: u64 = 120;
+/// Ticks that a loaded world runs beside the world it was written from.
+const SIDE_BY_SIDE: u64 = 10;
+
+const KINDS: [BodyType; 3] = [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic];
+
+/// The nearest `f32`, as an `f64`: what the engine is given.
+fn r32(x: f64) -> f64 {
+    f64::from(x as f32)
+}
+
+/// The next `f32` farther from zero.
+fn beyond(x: f32) -> f32 {
+    f32::from_bits(x.to_bits() + 1)
+}
+
+fn is_outside(x: V3) -> bool {
+    x.iter().any(|c| c.abs() > WORLD_BOUND)
+}
+
+/// A position inside the bound, anywhere in the cube.
+fn inside(rng: &mut Rng) -> V3 {
+    [
+        r32(rng.range(-WORLD_BOUND, WORLD_BOUND)),
+        r32(rng.range(-WORLD_BOUND, WORLD_BOUND)),
+        r32(rng.range(-WORLD_BOUND, WORLD_BOUND)),
+    ]
+}
+
+/// Six positions that are inside and as far out as a position can be: one on each face
+/// of the cube.
+fn on_the_faces(rng: &mut Rng) -> Vec<V3> {
+    let mut out = Vec::new();
+    for axis in 0..3 {
+        for sign in [-1.0, 1.0] {
+            let mut x = inside(rng);
+            x[axis] = sign * WORLD_BOUND;
+            out.push(x);
+        }
+    }
+    out
+}
+
+/// The coordinates that are outside, on the positive side: the first `f32` beyond the
+/// bound, one anywhere up to the largest `f32`, and the largest `f32`.
+fn coordinates_outside(rng: &mut Rng) -> [f32; 3] {
+    let edge = beyond(WORLD_BOUND as f32);
+    [
+        edge,
+        rng.log_range(f64::from(edge), f64::from(f32::MAX)) as f32,
+        f32::MAX,
+    ]
+}
+
+/// Eighteen positions with one coordinate outside the bound and the two others inside.
+fn outside_the_faces(rng: &mut Rng) -> Vec<V3> {
+    let mut out = Vec::new();
+    for axis in 0..3 {
+        for sign in [-1.0, 1.0] {
+            for value in coordinates_outside(rng) {
+                let mut x = inside(rng);
+                x[axis] = sign * f64::from(value);
+                out.push(x);
+            }
+        }
+    }
+    out
+}
+
+fn body_at(body_type: BodyType, position: V3) -> BodyDesc {
+    BodyDesc {
+        body_type,
+        position: base::vec3(position),
+        ..BodyDesc::default()
+    }
+}
+
+fn same_bits(got: phys_world::Vec3, want: V3) -> bool {
+    let want = base::vec3(want);
+    got.x.to_bits() == want.x.to_bits()
+        && got.y.to_bits() == want.y.to_bits()
+        && got.z.to_bits() == want.z.to_bits()
+}
+
+/// "A body's stored position, its centre of mass" (`ARCHITECTURE.md` 4.2): a body whose one
+/// shape is 1 to 10 m from its origin, put where the origin and the centre of mass are on
+/// different sides of a face of the cube, by a command and by an image. The centre decides.
+/// Dynamic bodies only, enabled and disabled: the stored position of a static or a
+/// kinematic body is its origin, because the engine gives it no mass properties.
+/// Catches a bound, or a count, on the body's origin.
+fn check_the_bound_is_on_the_centre_of_mass(seed: u64, case: usize) {
+    let mut rng = Rng::new(seed, 0x4405 + case as u64);
+    let enabled = case.is_multiple_of(2);
+    let caps = base::capacities(1, 1, 1);
+    let mut world = base::new_world(&base::config(base::tick_nanos(60), None, [0.0; 3], caps));
+    let mut desc = body_at(BodyType::Dynamic, [0.0; 3]);
+    desc.rotation = base::quat(rng.quat());
+    desc.enabled = enabled;
+    let body = world.create_body(&desc).expect("create_body");
+    world
+        .create_shape(
+            body,
+            &ShapeDesc {
+                local_position: base::vec3(scale(rng.unit_vec(), rng.range(1.0, 10.0))),
+                ..base::default_shape()
+            },
+        )
+        .expect("create_shape refused a valid shape");
+    let centre = |world: &World| stored::read(&base::image_of(world)).bodies[0].pos;
+    // With the origin at zero the stored position is the way from the origin to the centre.
+    let arm = centre(&world);
+    let axis = (0..3)
+        .max_by(|a, b| arm[*a].abs().total_cmp(&arm[*b].abs()))
+        .expect("three axes");
+    assert!(
+        norm(arm) > 0.99 && arm[axis].abs() > 0.5,
+        "the centre of mass is {arm:?} from the origin"
+    );
+    let mut origin = [
+        r32(rng.range(-3000.0, 3000.0)),
+        r32(rng.range(-3000.0, 3000.0)),
+        r32(rng.range(-3000.0, 3000.0)),
+    ];
+    let half = 0.5 * arm[axis].abs();
+    let at = format!(
+        "seed {seed:#x}, case {case}, a dynamic body, enabled {enabled}, its centre of mass \
+         {arm:?} from its origin"
+    );
+
+    // The centre outside and the origin inside: refused, and nothing changes.
+    origin[axis] = r32(arm[axis].signum() * (WORLD_BOUND - half));
+    assert!(
+        is_outside(add(origin, arm)) && !is_outside(origin),
+        "N-oracle, {at}: the origin and the centre are on the same side"
+    );
+    let image = base::image_of(&world);
+    let modes = [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto];
+    for mode in modes {
+        let mut state = world.body_state(body).expect("body_state");
+        state.position = base::vec3(origin);
+        assert_eq!(
+            world.set_body_state(body, &state, mode),
+            Err(PhysError::InvalidArgument),
+            "{at}: set_body_state with {mode:?} to the origin {origin:?}, which puts the centre \
+             of mass outside the bound"
+        );
+    }
+    assert!(
+        base::image_of(&world) == image,
+        "{at}: the refused command changed the world"
+    );
+    // The same place in an image: the loader takes it, and it is counted.
+    let mut changed = image;
+    let place = field_of(&changed, "position", 0).at;
+    for (i, x) in add(origin, arm).into_iter().enumerate() {
+        image::write_f32(&mut changed, place + 4 * i, x as f32);
+    }
+    let assets = AssetTable::new(1).expect("an asset table");
+    let what = format!("{at}, its origin inside the bound");
+    taken_and_counted(&changed, &[body], 1, &assets, &caps, &what);
+
+    // The centre inside and the origin outside: taken, and nobody is counted.
+    origin[axis] = r32(-arm[axis].signum() * (WORLD_BOUND + half));
+    assert!(
+        !is_outside(add(origin, arm)) && is_outside(origin),
+        "N-oracle, {at}: the origin and the centre are on the same side"
+    );
+    for mode in modes {
+        let mut state = world.body_state(body).expect("body_state");
+        state.position = base::vec3(origin);
+        world
+            .set_body_state(body, &state, mode)
+            .unwrap_or_else(|why| {
+                panic!(
+                    "{at}: set_body_state with {mode:?} to the origin {origin:?}, which puts the \
+                     centre of mass inside the bound: {why:?}"
+                )
+            });
+        assert!(!is_outside(centre(&world)), "{at}: the stored position");
+        assert_eq!(
+            world.out_of_range_bodies(),
+            0,
+            "{at}: bodies counted outside the bound with {mode:?}"
+        );
+    }
+    let what = format!("{at}, its origin outside the bound");
+    taken_and_counted(&base::image_of(&world), &[body], 0, &assets, &caps, &what);
+}
+
+// AT-04-05, the commands: `create_body` and `set_body_state` refuse a position with a
+// coordinate beyond 4,000 m with `InvalidArgument` and change nothing; 4,000 m itself is
+// inside. For the three body types, enabled and disabled, and the three wake modes. The
+// position is the centre of mass, also where the origin is on the other side of the bound.
+// Catches: no bound at all (the engine of Phase 3), a bound that is a ball (the corners
+// of the cube are then refused), a bound that leaves out its own edge, a bound on one
+// axis or on one sign, a bound that `set_body_state` does not have, a refusal that still
+// stores the position or takes a slot, a bound or a count on the body's origin.
+// Negative check (N-oracle): the same calls with the coordinate on the face of the cube
+// must be taken and must store the position bit for bit; they run first, for every seed.
+#[test]
+fn at_04_05_commands_refuse_a_position_outside_the_bound() {
+    // "0.24 mm at 4 km" (`ARCHITECTURE.md` 4.2): the first `f32` beyond the bound is one
+    // such gap beyond it, so the test's edge is the edge.
+    assert_eq!(
+        f64::from(beyond(WORLD_BOUND as f32)) - WORLD_BOUND,
+        ulp32(WORLD_BOUND),
+        "the first f32 beyond the bound"
+    );
+    for refuse in [false, true] {
+        for seed in seeds() {
+            for case in 0..CASES {
+                let mut rng = Rng::new(seed, 0x0405 + case as u64);
+                let kind = KINDS[case % 3];
+                let mut world = base::new_world(&base::config(
+                    base::tick_nanos(60),
+                    None,
+                    [0.0, -9.81, 0.0],
+                    base::capacities(8, 8, 1),
+                ));
+                // The body that `set_body_state` is tried on.
+                let home = inside(&mut rng);
+                let body = world
+                    .create_body(&body_at(kind, home))
+                    .expect("create_body refused a body inside the bound");
+                world
+                    .create_shape(body, &base::default_shape())
+                    .expect("create_shape refused a valid shape");
+                if case % 2 == 1 {
+                    world.set_enabled(body, false).expect("set_enabled");
+                }
+                let at = format!("seed {seed:#x}, case {case}, a {kind:?} body");
+                if !refuse {
+                    for x in on_the_faces(&mut rng) {
+                        let made = world.create_body(&body_at(kind, x)).unwrap_or_else(|why| {
+                            panic!("N-oracle, {at}: create_body at {x:?} was refused: {why:?}")
+                        });
+                        let stored = world.body_state(made).expect("body_state").position;
+                        assert!(
+                            same_bits(stored, x),
+                            "{at}: created at {x:?}, is at {stored:?}"
+                        );
+                        world.destroy_body(made).expect("destroy_body");
+                        for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
+                            let mut state = world.body_state(body).expect("body_state");
+                            state.position = base::vec3(x);
+                            world
+                                .set_body_state(body, &state, mode)
+                                .unwrap_or_else(|why| {
+                                    panic!(
+                                        "N-oracle, {at}: set_body_state to {x:?} with {mode:?} \
+                                         was refused: {why:?}"
+                                    )
+                                });
+                            let stored = world.body_state(body).expect("body_state").position;
+                            assert!(same_bits(stored, x), "{at}: set to {x:?}, is at {stored:?}");
+                            state.position = base::vec3(home);
+                            world
+                                .set_body_state(body, &state, WakeMode::Keep)
+                                .expect("set_body_state refused the position the body had");
+                        }
+                    }
+                    continue;
+                }
+                for x in outside_the_faces(&mut rng) {
+                    let image = base::image_of(&world);
+                    assert_eq!(
+                        world.create_body(&body_at(kind, x)),
+                        Err(PhysError::InvalidArgument),
+                        "{at}: create_body at {x:?}, outside the bound of {WORLD_BOUND} m"
+                    );
+                    for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
+                        let mut state = world.body_state(body).expect("body_state");
+                        state.position = base::vec3(x);
+                        assert_eq!(
+                            world.set_body_state(body, &state, mode),
+                            Err(PhysError::InvalidArgument),
+                            "{at}: set_body_state to {x:?} with {mode:?}, outside the bound of \
+                             {WORLD_BOUND} m"
+                        );
+                    }
+                    assert!(
+                        base::image_of(&world) == image,
+                        "{at}: the refused commands for {x:?} changed the world"
+                    );
+                }
+            }
+        }
+    }
+    for seed in seeds() {
+        for case in 0..CASES {
+            check_the_bound_is_on_the_centre_of_mass(seed, case);
+        }
+    }
+}
+
+fn field_of(bytes: &[u8], name: &str, record: usize) -> image::FieldAt {
+    *image::walk(bytes, image_schema())
+        .expect("the image of a healthy world")
+        .iter()
+        .find(|f| f.part == "bodies" && f.name == name && f.record == record)
+        .unwrap_or_else(|| panic!("the image has no field bodies.{name} of record {record}"))
+}
+
+/// Loads an image and holds the loader to what it says of every image it takes: writing
+/// the new world gives the bytes that were read (`SNAPSHOT.md` 1: "The loader keeps the
+/// bits it reads").
+fn load_and_keep(bytes: &[u8], assets: &AssetTable, caps: &Capacities, at: &str) -> World {
+    let loaded = World::read_image(bytes, assets, caps)
+        .unwrap_or_else(|why| panic!("{at}: the loader refused the image with {why:?}"));
+    assert!(
+        base::image_of(&loaded) == bytes,
+        "{at}: the loader did not keep the bytes"
+    );
+    loaded
+}
+
+/// Six bodies inside the bound, at rest, in a world with no gravity: the three types, each
+/// without a shape and with one. Nothing moves, so a position that is different after a
+/// step was changed by something that should not have touched it.
+fn bodies_at_rest(rng: &mut Rng, disabled: bool, caps: Capacities) -> (World, Vec<BodyHandle>) {
+    let mut world = base::new_world(&base::config(base::tick_nanos(60), None, [0.0; 3], caps));
+    let mut bodies = Vec::new();
+    for with_shape in [false, true] {
+        for kind in KINDS {
+            let body = world
+                .create_body(&body_at(kind, inside(rng)))
+                .expect("create_body refused a body inside the bound");
+            if with_shape {
+                world
+                    .create_shape(body, &base::default_shape())
+                    .expect("create_shape refused a valid shape");
+            }
+            if disabled {
+                world.set_enabled(body, false).expect("set_enabled");
+            }
+            bodies.push(body);
+        }
+    }
+    (world, bodies)
+}
+
+/// The bytes of every position field of the bodies of an image.
+fn position_bytes(bytes: &[u8], bodies: &[BodyHandle]) -> Vec<u8> {
+    bodies
+        .iter()
+        .flat_map(|b| {
+            let at = field_of(bytes, "position", b.index() as usize).at;
+            bytes[at..at + 12].to_vec()
+        })
+        .collect()
+}
+
+/// An image with `outside` bodies beyond the bound: it is taken, counted before and after
+/// a step, not touched, and what the stepped world writes is taken as well.
+fn taken_and_counted(
+    bytes: &[u8],
+    bodies: &[BodyHandle],
+    outside: u32,
+    assets: &AssetTable,
+    caps: &Capacities,
+    at: &str,
+) {
+    let mut loaded = load_and_keep(bytes, assets, caps, at);
+    assert_eq!(
+        loaded.out_of_range_bodies(),
+        outside,
+        "{at}: bodies counted outside the bound right after the load"
+    );
+    let report = loaded
+        .step()
+        .unwrap_or_else(|why| panic!("{at}: the step after the load failed with {why:?}"));
+    assert_eq!(
+        (report.out_of_range_bodies, loaded.out_of_range_bodies()),
+        (outside, outside),
+        "{at}: bodies counted outside the bound by the step after the load, and after it"
+    );
+    let stepped = base::image_of(&loaded);
+    assert!(
+        position_bytes(&stepped, bodies) == position_bytes(bytes, bodies),
+        "{at}: the step moved a body that is at rest"
+    );
+    let again = load_and_keep(
+        &stepped,
+        assets,
+        caps,
+        &format!("{at}, written after a step"),
+    );
+    assert_eq!(
+        again.out_of_range_bodies(),
+        outside,
+        "{at}: bodies counted after the second load"
+    );
+}
+
+// AT-04-05, the loader, with images the test has changed: a finite position outside the
+// bound, from the first `f32` beyond 4,000 m to the largest `f32`, is taken, its bytes are
+// kept, and it is counted as `step` counts it: before the first step, by that step, and
+// after it. One to six bodies at once; the three body types, enabled and disabled, with a
+// shape and without one. A position that is not finite is `BadImage` at the field.
+// Catches: a loader that refuses such a body (PLAN.md's first version), moves it to the
+// bound or drops it; a count that starts at 0 after a load, that says only whether there is
+// such a body, or that leaves out static, disabled or shapeless ones; a step after the load
+// that overflows the box of a shape at 3.4e38 m, and an engine that then writes an image
+// its own loader refuses; a loader with no check of the position at all.
+// Negative checks (N-oracle): the unchanged image, and the same field set to exactly 4,000
+// m, must count nobody: a count that is always 1, or a bound without its own edge, fails.
+// The refusals are asked in the same loop and at the same fields as the acceptances.
+#[test]
+fn at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it() {
+    for seed in seeds() {
+        for case in 0..CASES {
+            let mut rng = Rng::new(seed, 0x1405 + case as u64);
+            let caps = base::capacities(8, 8, 1);
+            let assets = AssetTable::new(1).expect("an asset table");
+            let disabled = case % 2 == 1;
+            let (world, bodies) = bodies_at_rest(&mut rng, disabled, caps);
+            let original = base::image_of(&world);
+            let at = format!("seed {seed:#x}, case {case}, disabled {disabled}");
+            taken_and_counted(
+                &original,
+                &bodies,
+                0,
+                &assets,
+                &caps,
+                &format!("N-oracle, {at}, the unchanged image"),
+            );
+            for (k, body) in bodies.iter().enumerate() {
+                let field = field_of(&original, "position", body.index() as usize);
+                let who = format!(
+                    "{at}: the {:?} body with {}",
+                    KINDS[k % 3],
+                    if k < 3 { "no shape" } else { "one shape" }
+                );
+                for axis in 0..3 {
+                    let place = field.at + 4 * axis;
+                    for sign in [-1.0f32, 1.0] {
+                        let mut changed = original.clone();
+                        let value = sign * WORLD_BOUND as f32;
+                        image::write_f32(&mut changed, place, value);
+                        let what = format!("N-oracle, {who}, position[{axis}] = {value}");
+                        taken_and_counted(&changed, &bodies, 0, &assets, &caps, &what);
+                        for value in coordinates_outside(&mut rng) {
+                            let mut changed = original.clone();
+                            image::write_f32(&mut changed, place, sign * value);
+                            let what = format!("{who}, position[{axis}] = {:e}", sign * value);
+                            taken_and_counted(&changed, &bodies, 1, &assets, &caps, &what);
+                        }
+                    }
+                    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
+                        let mut changed = original.clone();
+                        image::write_f32(&mut changed, place, bad);
+                        match World::read_image(&changed, &assets, &caps) {
+                            Err(PhysError::BadImage { offset }) => assert!(
+                                (field.at..field.at + 12).contains(&(offset as usize)),
+                                "{who}, position[{axis}] = {bad}: refused at byte {offset}; the \
+                                 field is at bytes {} to {}",
+                                field.at,
+                                field.at + 11
+                            ),
+                            other => panic!(
+                                "{who}, position[{axis}] = {bad}: expected BadImage at the \
+                                 field, got {:?}",
+                                other.map(|_| "a world")
+                            ),
+                        }
+                    }
+                }
+            }
+            // One more body outside each time, until all six are.
+            let mut changed = original.clone();
+            for (k, body) in bodies.iter().enumerate() {
+                let field = field_of(&original, "position", body.index() as usize);
+                let value = rng.sign() as f32 * coordinates_outside(&mut rng)[k % 3];
+                let axis = rng.int(0, 2) as usize;
+                image::write_f32(&mut changed, field.at + 4 * axis, value);
+                let outside = k as u32 + 1;
+                let what = format!("{at}, {outside} bodies outside");
+                taken_and_counted(&changed, &bodies, outside, &assets, &caps, &what);
+            }
+            // The commands keep their bound in a loaded world: a body that is outside can
+            // be moved back inside, and not to a place outside, its own included.
+            let mut loaded = load_and_keep(&changed, &assets, &caps, &at);
+            for (k, body) in bodies.iter().enumerate() {
+                let mut state = loaded.body_state(*body).expect("body_state");
+                assert_eq!(
+                    loaded.set_body_state(*body, &state, WakeMode::Keep),
+                    Err(PhysError::InvalidArgument),
+                    "{at}: set_body_state to the place outside the bound where body {k} is"
+                );
+                state.position = base::vec3(inside(&mut rng));
+                loaded
+                    .set_body_state(*body, &state, WakeMode::Keep)
+                    .expect("set_body_state refused to move a body back inside the bound");
+                assert_eq!(
+                    loaded.out_of_range_bodies() as usize,
+                    bodies.len() - 1 - k,
+                    "{at}: bodies counted after body {k} was moved back inside"
+                );
+            }
+        }
+    }
+}
+
+/// A world and the world that was loaded from its image take the same step: the same
+/// report and, after it, the same image.
+fn same_step(world: &mut World, twin: &mut World, at: &str) -> u32 {
+    let report = world.step().expect("World::step failed on a valid world");
+    assert_eq!(
+        twin.step(),
+        Ok(report),
+        "{at}: the step of the loaded world and the step of the world it was written from"
+    );
+    assert!(
+        base::image_of(twin) == base::image_of(world),
+        "{at}: the loaded world is not in the state of the world it was written from"
+    );
+    report.out_of_range_bodies
+}
+
+// AT-04-05, the loader, with images the engine wrote itself: "any image the engine writes,
+// its loader must accept". Bodies leave the bound by flying out during steps; whenever the
+// count changes, and at the end, the image of the world is loaded, must give the same bytes
+// and the same count, and must then step as the world it was written from. And the scene
+// with bodies at 100 km, 1,000 km and 1e28 m, with its pairs.
+// Catches: a late joiner, a replay file or a desync dump that cannot be loaded because one
+// body has flown off; a loader that puts that body back, or gives its shapes other boxes.
+// Negative check (N-oracle): the count the image is held to comes from the stored
+// positions, and every run must end with at least the three leavers of its case outside.
+#[test]
+fn at_04_05_the_loader_takes_every_image_the_engine_writes() {
+    let assets = AssetTable::new(1).expect("an asset table");
+    for seed in seeds() {
+        for case in 0..CASES {
+            let c = draw_case(seed, case);
+            let (mut world, bodies) = build_the_case(&c);
+            let caps = world.config().capacities;
+            let mut twin: Option<World> = None;
+            let (mut last, mut loads) = (0, 0);
+            for tick in 1..=c.ticks {
+                let at = format!("seed {seed:#x}, case {case}, {} Hz, tick {tick}", c.rate_hz);
+                match twin.take() {
+                    Some(mut loaded) => {
+                        same_step(&mut world, &mut loaded, &at);
+                    }
+                    None => base::plain_step(&mut world),
+                }
+                let outside = stored_outside(&world, &bodies);
+                if outside == last && tick + 1 != c.ticks {
+                    continue;
+                }
+                last = outside;
+                loads += 1;
+                let loaded = load_and_keep(&base::image_of(&world), &assets, &caps, &at);
+                assert_eq!(
+                    (loaded.out_of_range_bodies(), world.out_of_range_bodies()),
+                    (outside, outside),
+                    "{at}: bodies counted outside the bound by the loaded world and by the world"
+                );
+                twin = Some(loaded);
+            }
+            assert!(
+                last as usize >= LEAVERS.len() && loads >= 2,
+                "N-oracle, seed {seed:#x}, case {case}: {loads} images, the last with {last} \
+                 bodies outside the bound"
+            );
+        }
+    }
+
+    for rate in base::DEFAULT_RATES_HZ {
+        let made = Scene::of_model(&far_bodies(), rate);
+        let (mut world, _) = made.build(made.pair_capacity());
+        for _ in 0..FAR_TICKS {
+            base::plain_step(&mut world);
+        }
+        let at = format!("the scene with bodies far outside the bound at {rate} Hz");
+        let caps = world.config().capacities;
+        let mut loaded = load_and_keep(&base::image_of(&world), &made.asset_table(), &caps, &at);
+        for _ in 0..SIDE_BY_SIDE {
+            assert_eq!(
+                loaded.out_of_range_bodies(),
+                3,
+                "{at}: bodies counted outside"
+            );
+            assert_eq!(
+                same_step(&mut world, &mut loaded, &at),
+                3,
+                "{at}: the report"
+            );
+            let (got, want) = (scene::pair_list(&loaded), scene::pair_list(&world));
+            assert!(
+                got == want && !want.is_empty(),
+                "{at}: the pairs of the loaded world are {got:?}, those of the world it was \
+                 written from are {want:?}"
+            );
+        }
+    }
+}
+
+/// One body of the test of the step.
+#[derive(Clone, Copy, Debug)]
+struct Mover {
+    kinematic: bool,
+    /// A dynamic body with gravity scale 1. The others have gravity scale 0 or are
+    /// kinematic, and move at the velocity they have.
+    falls: bool,
+    x0: V3,
+    v0: V3,
+}
+
+/// One case of the test of the step. Every number is the exact `f64` of an `f32`.
+#[derive(Clone, Debug)]
+struct LeaveCase {
+    rate_hz: u32,
+    /// Gravity is `(0, -g, 0)`.
+    g: f64,
+    h: f64,
+    substeps: u32,
+    ticks: u32,
+    movers: Vec<Mover>,
+}
+
+/// The movers whose path the case is built around, by their place in the list.
+const AT_REST_ON_A_FACE: usize = 0;
+const INWARD_FROM_A_FACE: usize = 1;
+const LEAVERS: [usize; 3] = [2, 3, 4];
+const THROWN_OUT_AND_BACK: usize = 5;
+const FAR_INSIDE: usize = 6;
+
+/// A point `depth` metres inside a face of the cube, with its two other coordinates
+/// well inside, and the face: its axis and its side.
+fn near_a_face(rng: &mut Rng, depth: f64) -> (V3, usize, f64) {
+    let (axis, sign) = (rng.int(0, 2) as usize, rng.sign());
+    let mut x = [
+        r32(rng.range(-3000.0, 3000.0)),
+        r32(rng.range(-3000.0, 3000.0)),
+        r32(rng.range(-3000.0, 3000.0)),
+    ];
+    x[axis] = r32(sign * (WORLD_BOUND - depth));
+    (x, axis, sign)
+}
+
+fn draw_case(seed: u64, case: usize) -> LeaveCase {
+    let mut rng = Rng::new(seed, 0x2405 + case as u64);
+    let rate_hz = base::DEFAULT_RATES_HZ[case % 2];
+    let substeps = base::default_substeps();
+    let h = f64::from(base::expected_h(base::tick_nanos(rate_hz), substeps));
+    // 2.5 to 4 seconds.
+    let ticks = rng.int(5, 8) as u32 * rate_hz / 2;
+    let seconds = f64::from(ticks) / f64::from(rate_hz);
+    let g = r32(rng.range(8.0, 20.0));
+    let mut movers = Vec::new();
+    let sideways = |rng: &mut Rng, axis: usize, along: f64| -> V3 {
+        let mut v = [
+            r32(rng.range(-5.0, 5.0)),
+            r32(rng.range(-5.0, 5.0)),
+            r32(rng.range(-5.0, 5.0)),
+        ];
+        v[axis] = r32(along);
+        v
+    };
+
+    // 0: at rest on a face. It is inside, and stays: the bound includes its own edge.
+    let (x0, _, _) = near_a_face(&mut rng, 0.0);
+    movers.push(Mover {
+        kinematic: false,
+        falls: false,
+        x0,
+        v0: [0.0; 3],
+    });
+    // 1: starts on a face and moves inward. Never outside.
+    let (x0, axis, sign) = near_a_face(&mut rng, 0.0);
+    let speed = rng.range(1.0, 10.0);
+    movers.push(Mover {
+        kinematic: false,
+        falls: false,
+        x0,
+        v0: sideways(&mut rng, axis, -sign * speed),
+    });
+    // 2 and 3: a kinematic and a dynamic body that leave through a face at 1 to 20 m/s,
+    // from 1 mm to 5 m inside it, and in the first half of the run at the latest.
+    for kinematic in [true, false] {
+        let speed = rng.range(1.0, 20.0);
+        let depth = rng.log_range(0.001, (speed * seconds / 2.0).min(5.0));
+        let (x0, axis, sign) = near_a_face(&mut rng, depth);
+        movers.push(Mover {
+            kinematic,
+            falls: false,
+            x0,
+            v0: sideways(&mut rng, axis, sign * speed),
+        });
+    }
+    // 4: falls out through the bottom from 1 mm to 2 m above it: after 0.64 s at most.
+    let depth = rng.log_range(0.001, 2.0);
+    movers.push(Mover {
+        kinematic: false,
+        falls: true,
+        x0: [
+            r32(rng.range(-3000.0, 3000.0)),
+            r32(-(WORLD_BOUND - depth)),
+            r32(rng.range(-3000.0, 3000.0)),
+        ],
+        v0: sideways(&mut rng, 1, 0.0),
+    });
+    // 5: thrown up from 1 cm to 0.5 m under the top, to 0.5 to 1.5 m above it, and falls
+    // back in: it is outside for a while and inside again, with no command. It is back
+    // at the height it started from after 2 sqrt(2 (depth + rise) / g) <= 1.42 s.
+    let (depth, rise) = (rng.log_range(0.01, 0.5), rng.range(0.5, 1.5));
+    movers.push(Mover {
+        kinematic: false,
+        falls: true,
+        x0: [
+            r32(rng.range(-3000.0, 3000.0)),
+            r32(WORLD_BOUND - depth),
+            r32(rng.range(-3000.0, 3000.0)),
+        ],
+        v0: sideways(&mut rng, 1, (2.0 * g * (depth + rise)).sqrt()),
+    });
+    // 6: far inside, falling. Never outside.
+    let along = rng.range(-10.0, 10.0);
+    movers.push(Mover {
+        kinematic: false,
+        falls: true,
+        x0: [
+            r32(rng.range(-1000.0, 1000.0)),
+            r32(rng.range(-1000.0, 1000.0)),
+            r32(rng.range(-1000.0, 1000.0)),
+        ],
+        v0: sideways(&mut rng, 0, along),
+    });
+    // 7 to 11: towards a face at 1 to 50 m/s from a distance that about half of them
+    // cover before the run ends.
+    for k in 0..5 {
+        let speed = rng.range(1.0, 50.0);
+        let depth = rng.log_range(0.001, 2.0 * speed * seconds);
+        let (x0, axis, sign) = near_a_face(&mut rng, depth);
+        movers.push(Mover {
+            kinematic: k % 2 == 1,
+            falls: false,
+            x0,
+            v0: sideways(&mut rng, axis, sign * speed),
+        });
+    }
+    LeaveCase {
+        rate_hz,
+        g,
+        h,
+        substeps,
+        ticks,
+        movers,
+    }
+}
+
+/// For each mover and axis, the formula of `MATH.md` 3.1 after every tick and AT-03-01's
+/// bound on how far an honest engine is from it: `fall_table` of the locked helpers,
+/// with `g = 0` on every axis but the y axis of a body that falls.
+fn tables(c: &LeaveCase) -> Vec<[Vec<FallRow>; 3]> {
+    c.movers
+        .iter()
+        .map(|m| {
+            std::array::from_fn(|i| {
+                rigid::fall_table(&FallCase {
+                    g: if i == 1 && m.falls { c.g } else { 0.0 },
+                    v0: m.v0[i],
+                    y0: m.x0[i],
+                    h: c.h,
+                    substeps: c.substeps,
+                    ticks: c.ticks,
+                })
+            })
+        })
+        .collect()
+}
+
+/// Outside by the formula, whatever the rounding did.
+fn surely_outside(rows: &[Vec<FallRow>; 3], tick: usize) -> bool {
+    rows.iter()
+        .any(|axis| axis[tick].y.abs() - axis[tick].bound > WORLD_BOUND)
+}
+
+/// Inside by the formula, whatever the rounding did.
+fn surely_inside(rows: &[Vec<FallRow>; 3], tick: usize) -> bool {
+    rows.iter()
+        .all(|axis| axis[tick].y.abs() + axis[tick].bound <= WORLD_BOUND)
+}
+
+/// The case holds what the test is for, by the formula alone.
+fn check_the_case(c: &LeaveCase, at: &str) {
+    let rows = tables(c);
+    let last = c.ticks as usize - 1;
+    let on_face = &c.movers[AT_REST_ON_A_FACE];
+    assert!(
+        on_face.x0.iter().any(|x| x.abs() == WORLD_BOUND)
+            && !is_outside(on_face.x0)
+            && on_face.v0 == [0.0; 3],
+        "{at}: mover {AT_REST_ON_A_FACE} is not at rest on a face of the bound"
+    );
+    for k in LEAVERS {
+        assert!(
+            surely_outside(&rows[k], last),
+            "{at}: mover {k} does not leave the bound"
+        );
+    }
+    for k in [INWARD_FROM_A_FACE, FAR_INSIDE] {
+        assert!(
+            (0..=last).all(|tick| !surely_outside(&rows[k], tick)) && surely_inside(&rows[k], last),
+            "{at}: mover {k} does not stay inside the bound"
+        );
+    }
+    let k = THROWN_OUT_AND_BACK;
+    let out = (0..=last).find(|&tick| surely_outside(&rows[k], tick));
+    assert!(
+        out.is_some_and(|out| (out..=last).any(|tick| surely_inside(&rows[k], tick))),
+        "{at}: mover {k} is not outside for a while and then inside again"
+    );
+}
+
+/// What a world shows after every tick: where each mover is, and the count it reports.
+#[derive(Clone, Debug, Default)]
+struct Seen {
+    positions: Vec<Vec<V3>>,
+    counts: Vec<u32>,
+}
+
+/// The pass rule of the test of the step. The engine's run and every model's go through
+/// this one function.
+///
+/// 1. Every mover is where the formula puts it, on every axis, within AT-03-01's bound:
+///    nothing stopped it, held it at the bound or moved it back.
+/// 2. The count is at least the number of movers that are outside by the formula
+///    whatever the rounding did, and at most the number that can be.
+/// 3. The count is the number of movers whose stored position has a coordinate beyond
+///    4,000 m. No tolerance: it is a count of stored numbers.
+fn leave_rule(c: &LeaveCase, seen: &Seen) -> Result<(), String> {
+    let rows = tables(c);
+    if seen.positions.len() != c.ticks as usize || seen.counts.len() != c.ticks as usize {
+        return Err(format!("{} ticks seen of {}", seen.counts.len(), c.ticks));
+    }
+    for tick in 0..c.ticks as usize {
+        let (mut surely, mut maybe, mut stored) = (0u32, 0u32, 0u32);
+        for k in 0..c.movers.len() {
+            let x = seen.positions[tick][k];
+            for (i, axis) in rows[k].iter().enumerate() {
+                let row = &axis[tick];
+                if !within((x[i] - row.y).abs(), row.bound) {
+                    return Err(format!(
+                        "tick {}: mover {k} ({:?}) is at {x:?}; on axis {i} the formula gives \
+                         {}, off by {:e} m, bound {:e} m",
+                        tick + 1,
+                        c.movers[k],
+                        row.y,
+                        (x[i] - row.y).abs(),
+                        row.bound
+                    ));
+                }
+            }
+            surely += u32::from(surely_outside(&rows[k], tick));
+            maybe += u32::from(!surely_inside(&rows[k], tick));
+            stored += u32::from(is_outside(x));
+        }
+        let got = seen.counts[tick];
+        if got < surely || got > maybe {
+            return Err(format!(
+                "tick {}: {got} bodies reported outside the bound; by the formula {surely} are \
+                 outside for certain and {maybe} at the most",
+                tick + 1
+            ));
+        }
+        if got != stored {
+            return Err(format!(
+                "tick {}: {got} bodies reported outside the bound; {stored} stored positions \
+                 have a coordinate beyond {WORLD_BOUND} m",
+                tick + 1
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// Models of a step with a world bound, for the N-oracles.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum LeaveModel {
+    /// `MATH.md` 3.1 in `f32`; counts the positions with a coordinate beyond the bound.
+    Reference,
+    /// Holds every body at the bound.
+    Clamped,
+    /// Takes the velocity of a body that is outside.
+    Stopped,
+    /// Reports no body: the placeholder of the plan run.
+    CountsNothing,
+    /// Counts a body on the face of the cube as outside.
+    CountsTheFace,
+    /// Counts a body in the tick it leaves and not while it stays outside.
+    CountsTheLeavingTick,
+    /// Counts the dynamic bodies only.
+    SkipsKinematic,
+    /// Counts by the distance from the origin: a ball where the bound is a cube.
+    CountsByDistance,
+}
+
+fn leave_model(c: &LeaveCase, model: LeaveModel) -> Seen {
+    let (g, h) = (c.g as f32, c.h as f32);
+    let edge = WORLD_BOUND as f32;
+    let mut x: Vec<[f32; 3]> = c.movers.iter().map(|m| m.x0.map(|c| c as f32)).collect();
+    let mut v: Vec<[f32; 3]> = c.movers.iter().map(|m| m.v0.map(|c| c as f32)).collect();
+    let mut was_outside = vec![false; c.movers.len()];
+    let mut seen = Seen::default();
+    for _ in 0..c.ticks {
+        let mut count = 0;
+        for (k, m) in c.movers.iter().enumerate() {
+            for _ in 0..c.substeps {
+                if m.falls {
+                    v[k][1] += h * -g;
+                }
+                for i in 0..3 {
+                    x[k][i] += h * v[k][i];
+                    if model == LeaveModel::Clamped {
+                        x[k][i] = x[k][i].clamp(-edge, edge);
+                    }
+                }
+            }
+            let now = x[k].map(f64::from);
+            let outside = is_outside(now);
+            if model == LeaveModel::Stopped && outside {
+                v[k] = [0.0; 3];
+            }
+            count += u32::from(match model {
+                LeaveModel::CountsNothing => false,
+                LeaveModel::CountsTheFace => now.iter().any(|c| c.abs() >= WORLD_BOUND),
+                LeaveModel::CountsTheLeavingTick => outside && !was_outside[k],
+                LeaveModel::SkipsKinematic => outside && !m.kinematic,
+                LeaveModel::CountsByDistance => norm(now) > WORLD_BOUND,
+                _ => outside,
+            });
+            was_outside[k] = outside;
+        }
+        seen.positions
+            .push(x.iter().map(|p| p.map(f64::from)).collect());
+        seen.counts.push(count);
+    }
+    seen
+}
+
+fn build_the_case(c: &LeaveCase) -> (World, Vec<BodyHandle>) {
+    let room = c.movers.len() as u32;
+    let mut world = base::new_world(&base::config(
+        base::tick_nanos(c.rate_hz),
+        Some(c.substeps),
+        [0.0, -c.g, 0.0],
+        base::capacities(room, room, 1),
+    ));
+    let bodies = c
+        .movers
+        .iter()
+        .map(|m| {
+            let body = world
+                .create_body(&BodyDesc {
+                    body_type: if m.kinematic {
+                        BodyType::Kinematic
+                    } else {
+                        BodyType::Dynamic
+                    },
+                    position: base::vec3(m.x0),
+                    linear_velocity: base::vec3(m.v0),
+                    gravity_scale: if m.falls { 1.0 } else { 0.0 },
+                    linear_damping: 0.0,
+                    angular_damping: 0.0,
+                    ..BodyDesc::default()
+                })
+                .expect("create_body refused a body inside the bound");
+            world
+                .create_shape(body, &base::default_shape())
+                .expect("create_shape refused a valid shape");
+            body
+        })
+        .collect();
+    (world, bodies)
+}
+
+fn position_of(world: &World, body: BodyHandle) -> V3 {
+    base::v3(world.body_state(body).expect("body_state").position)
+}
+
+/// The rule of the count on the positions a world reports for these bodies. It reports the
+/// origin; every body this is used for has its centre of mass there (`default_shape()`).
+fn stored_outside(world: &World, bodies: &[BodyHandle]) -> u32 {
+    bodies
+        .iter()
+        .filter(|b| is_outside(position_of(world, **b)))
+        .count() as u32
+}
+
+/// One step, with the count checked against the positions of the bodies in use: before the
+/// step by `World::out_of_range_bodies`, after it by that call and by the report.
+fn step_and_count(world: &mut World, bodies: &[BodyHandle], at: &str) -> u32 {
+    assert_eq!(
+        world.out_of_range_bodies(),
+        stored_outside(world, bodies),
+        "{at}: the bodies counted outside the bound before the step, and the stored positions \
+         that are"
+    );
+    let report = world.step().expect("World::step failed on a valid world");
+    assert_eq!(
+        (report.out_of_range_bodies, world.out_of_range_bodies()),
+        (stored_outside(world, bodies), stored_outside(world, bodies)),
+        "{at}: the bodies reported outside the bound, and the stored positions that are"
+    );
+    report.out_of_range_bodies
+}
+
+// AT-04-05, the step: a body that leaves the bound during a step goes on by the rules of
+// `MATH.md` 3, and `StepReport::out_of_range_bodies` counts, after every tick, the bodies
+// in use whose stored position has a coordinate beyond 4,000 m: kinematic and dynamic
+// ones, falling and coasting ones, through every face; a body at rest on a face is not
+// counted; a body that comes back in is no longer counted. Then, between ticks: a
+// disabled body outside is still counted; a body the host moves back inside or destroys
+// is not; after a restore the count is that of the restored state.
+// Catches: "Hide bugs with damping, velocity clamps, snapping, teleports, forced sleep"
+// (`CLAUDE.md`, never 2) as the way to enforce a bound; a count that stays 0 (the plan
+// run's placeholder), counts the leaving tick only, leaves out kinematic bodies, takes a
+// ball for the cube or counts the face; a count kept from tick to tick that a destroy, a
+// move or a restore does not correct.
+// Negative checks (N-oracle, in this test, for every case before the engine is called):
+// the rule accepts `MATH.md` 3.1 in `f32` with the count as written and rejects each of
+// the seven wrong models above.
+#[test]
+fn at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched() {
+    use LeaveModel::*;
+    let wrong = [
+        Clamped,
+        Stopped,
+        CountsNothing,
+        CountsTheFace,
+        CountsTheLeavingTick,
+        SkipsKinematic,
+        CountsByDistance,
+    ];
+    for seed in seeds() {
+        for case in 0..CASES {
+            let c = draw_case(seed, case);
+            let at = format!("seed {seed:#x}, case {case}, {} Hz", c.rate_hz);
+            check_the_case(&c, &at);
+            if let Err(why) = leave_rule(&c, &leave_model(&c, Reference)) {
+                panic!("{at}: the rule rejects the reference model, so no engine can pass: {why}");
+            }
+            for model in wrong {
+                assert!(
+                    leave_rule(&c, &leave_model(&c, model)).is_err(),
+                    "N-oracle, {at}: the rule accepts the wrong model {model:?}"
+                );
+            }
+        }
+    }
+    println!(
+        "AT-04-05 N-oracles: in {CASES} cases for each seed the rule accepts the reference \
+         model and rejects {wrong:?}"
+    );
+
+    for seed in seeds() {
+        for case in 0..CASES {
+            let c = draw_case(seed, case);
+            let at = format!("seed {seed:#x}, case {case}, {} Hz", c.rate_hz);
+            let (mut world, bodies) = build_the_case(&c);
+            assert_eq!(base::h_of(&world), c.h, "{at}: the substep");
+            let mut seen = Seen::default();
+            for _ in 0..c.ticks {
+                let report = world.step().expect("World::step failed on a valid world");
+                seen.positions
+                    .push(bodies.iter().map(|b| position_of(&world, *b)).collect());
+                seen.counts.push(report.out_of_range_bodies);
+            }
+            if let Err(why) = leave_rule(&c, &seen) {
+                panic!("{at}: {why}");
+            }
+            for (k, (m, body)) in c.movers.iter().zip(&bodies).enumerate() {
+                let state = world.body_state(*body).expect("body_state");
+                assert!(!state.asleep, "{at}: mover {k} was put to sleep");
+                // A body that does not fall keeps the velocity it was given, bit for bit.
+                assert!(
+                    m.falls || same_bits(state.linear_velocity, m.v0),
+                    "{at}: mover {k} was given the velocity {:?} and has {:?}",
+                    m.v0,
+                    state.linear_velocity
+                );
+            }
+
+            // Between ticks. The three leavers are outside now.
+            let mut saved = RollbackSnapshot::new();
+            world.save_rollback(&mut saved).expect("save_rollback");
+            let saved_image = base::image_of(&world);
+            let plain = world.step().expect("World::step failed on a valid world");
+            let plain_image = base::image_of(&world);
+            world.restore_rollback(&saved).expect("restore_rollback");
+            assert!(base::image_of(&world) == saved_image, "{at}: the restore");
+
+            let [disabled, returned, destroyed] = LEAVERS.map(|k| bodies[k]);
+            world.set_enabled(disabled, false).expect("set_enabled");
+            step_and_count(&mut world, &bodies, &format!("{at}, one body disabled"));
+            assert!(
+                is_outside(position_of(&world, disabled)),
+                "{at}: the disabled body is no longer outside the bound"
+            );
+            let mut state = world.body_state(returned).expect("body_state");
+            state.position = base::vec3([0.0, 0.0, 0.0]);
+            state.linear_velocity = base::vec3([0.0, 0.0, 0.0]);
+            world
+                .set_body_state(returned, &state, WakeMode::Wake)
+                .expect("set_body_state refused to move a body back inside the bound");
+            let with_it = stored_outside(&world, &bodies);
+            let after = step_and_count(&mut world, &bodies, &format!("{at}, one body moved back"));
+            assert!(
+                !is_outside(position_of(&world, returned)) && with_it >= 1 && after >= 1,
+                "{at}: after the move back {with_it} bodies are outside, after the step {after}"
+            );
+            world.destroy_body(destroyed).expect("destroy_body");
+            let live: Vec<BodyHandle> =
+                bodies.iter().copied().filter(|b| *b != destroyed).collect();
+            step_and_count(&mut world, &live, &format!("{at}, one body destroyed"));
+
+            // The count belongs to the state: after a restore it is the count of that
+            // state, whatever was counted since.
+            world.restore_rollback(&saved).expect("restore_rollback");
+            assert_eq!(
+                world.out_of_range_bodies(),
+                stored_outside(&world, &bodies),
+                "{at}: the bodies counted right after the restore"
+            );
+            let again = world.step().expect("World::step failed on a valid world");
+            assert_eq!(again, plain, "{at}: the step after the restore");
+            assert!(
+                base::image_of(&world) == plain_image,
+                "{at}: the state after the restore and one step"
+            );
+        }
+    }
+}
+
+fn ball(kind: ModelKind, pos: V3, vel: V3, radius: f64) -> ModelBody {
+    ModelBody {
+        kind,
+        pos,
+        vel,
+        radius,
+    }
+}
+
+/// A hand-built scene in which three bodies leave the bound and go on, far:
+/// - 0 and 1: two dynamic balls 0.1 m apart that close at 0.1 m/s: inside the contact
+///   margin of 0.04 m from 0.6 s on, at both rates;
+/// - 2: a dynamic ball at 1e30 m/s that overlaps the static ball 3 at the start. After
+///   one tick it is 1.7e28 m away, and it is still a finite number after 120 ticks;
+/// - 4: a dynamic ball at 1e6 m/s, 17 km away after one tick at 60 Hz;
+/// - 5: a kinematic ball at 1e5 m/s: its motion box of the first tick covers 1.7 km of
+///   the x axis, with the balls 0, 1 and 6 in it; it is outside the bound after 3 ticks;
+/// - 6 and 7: a dynamic ball at rest that overlaps a static one, far from all of that.
+///   Their pair must be in the list of every tick.
+fn far_bodies() -> Vec<ModelBody> {
+    use ModelKind::{Dynamic, Kinematic, Static};
+    vec![
+        ball(Dynamic, [-0.55, 0.0, 0.0], [0.05, 0.0, 0.0], 0.5),
+        ball(Dynamic, [0.55, 0.0, 0.0], [-0.05, 0.0, 0.0], 0.5),
+        ball(Dynamic, [0.0, 10.0, 0.0], [1.0e30, 0.0, 0.0], 0.5),
+        ball(Static, [0.5, 10.0, 0.0], [0.0; 3], 0.5),
+        ball(Dynamic, [0.0, -10.0, 0.0], [0.0, -1.0e6, 0.0], 0.5),
+        ball(Kinematic, [-50.0, 0.0, 0.0], [1.0e5, 0.0, 0.0], 0.25),
+        ball(Dynamic, [100.0, 0.0, 0.0], [0.0; 3], 0.5),
+        ball(Static, [100.5, 0.0, 0.0], [0.0; 3], 0.5),
+    ]
+}
+
+/// A broad-phase that is right until a body is outside the bound and then finds nothing:
+/// what a tree does whose root box has stopped being a box.
+struct Blinded(ModelWorld);
+
+impl Subject for Blinded {
+    fn commands(&mut self, tick: u64) {
+        self.0.commands(tick);
+    }
+
+    fn observe(&self) -> Observation {
+        self.0.observe()
+    }
+
+    fn step(&mut self) -> (Vec<(u32, u32)>, u32) {
+        let blind = self.0.bodies.iter().any(|b| is_outside(b.pos));
+        let (pairs, count) = self.0.step();
+        if blind {
+            (Vec::new(), 0)
+        } else {
+            (pairs, count)
+        }
+    }
+}
+
+// AT-04-05, the broad-phase: with bodies far outside the bound (at the end of the run
+// 100 km, 1,000 km and 1e30 m or more) the pair list of every tick is still the
+// brute-force finder's, under all the
+// rules of AT-04-01 (`support/p04_bp.rs`), and every enlarged box is still a box.
+// Catches: a tree whose boxes overflow or turn into NaN when one body is far away and
+// that then misses the pairs of the bodies that stayed; a body that is taken out of the
+// broad-phase when it leaves, without a word; a refit that gives up on a box 1e28 m away.
+// Negative check (N-oracle, before the engine is called): the rules accept the reference
+// broad-phase on this scene at 60 and 120 Hz, and reject one that finds nothing once a
+// body is outside the bound.
+#[test]
+fn at_04_05_pairs_with_bodies_far_outside_the_bound() {
+    for rate in base::DEFAULT_RATES_HZ {
+        let tick = f64::from(base::tick_nanos(rate) as u32) * 1.0e-9;
+        let mut model = ModelWorld::new(ModelBroadPhase::Reference, tick, far_bodies());
+        let stats = match bp::drive(&mut model, FAR_TICKS, &mut |_, _| {}) {
+            Ok(stats) => stats,
+            Err(why) => panic!(
+                "the rules reject the reference model at {rate} Hz, so no engine can pass: {why}"
+            ),
+        };
+        assert!(
+            stats.must >= FAR_TICKS && stats.motion_only > 0 && stats.margin_only > 0,
+            "the scene at {rate} Hz does not hold a pair in every tick, a pair that only a \
+             motion box gives and a pair inside the contact margin: {stats:?}"
+        );
+        for k in [2, 4, 5] {
+            assert!(
+                max_abs(model.bodies[k].pos) > 10.0 * WORLD_BOUND,
+                "body {k} of the scene is not far outside the bound at the end"
+            );
+        }
+        let mut blinded = Blinded(ModelWorld::new(
+            ModelBroadPhase::Reference,
+            tick,
+            far_bodies(),
+        ));
+        match bp::drive(&mut blinded, FAR_TICKS, &mut |_, _| {}) {
+            Err(why) => assert!(
+                why.contains("is missing"),
+                "N-oracle, {rate} Hz: the blinded broad-phase is rejected for another fault: {why}"
+            ),
+            Ok(_) => panic!("N-oracle, {rate} Hz: the rules accept the blinded broad-phase"),
+        }
+    }
+    println!(
+        "AT-04-05 N-oracles: the rules accept the reference broad-phase with bodies far \
+         outside the bound at 60 and 120 Hz and reject one that then finds nothing"
+    );
+
+    for rate in base::DEFAULT_RATES_HZ {
+        let made = Scene::of_model(&far_bodies(), rate);
+        let (world, book) = made.build(made.pair_capacity());
+        let mut subject = EngineSubject {
+            scene: &made,
+            world,
+            book,
+        };
+        if let Err(why) = bp::drive(&mut subject, FAR_TICKS, &mut |_, _| {}) {
+            panic!("the scene with bodies far outside the bound at {rate} Hz: {why}");
+        }
+        // The three are counted, and the five that stayed are not.
+        let report = subject.world.step().expect("World::step failed");
+        assert_eq!(
+            report.out_of_range_bodies, 3,
+            "{rate} Hz: bodies reported outside the bound after {FAR_TICKS} ticks"
+        );
+    }
+}
diff --git a/acceptance/tests/p04_capacity.rs b/acceptance/tests/p04_capacity.rs
new file mode 100644
index 0000000..e2e1472
--- /dev/null
+++ b/acceptance/tests/p04_capacity.rs
@@ -0,0 +1,569 @@
+//! AT-04-04: body, shape and pair capacity (gate item G4.5).
+//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 4; `docs/spec/ARCHITECTURE.md` 8;
+//! `docs/BRIEF.md` 8.1: "never skip bodies, pairs, contacts or constraints without
+//! reporting it".
+//!
+//! Tolerance: none. "Reason: refused means unchanged, bit for bit."
+//!
+//! The part of AT-04-04 about requests above 2^24 says "allocates nothing". That needs a
+//! counting allocator, which counts for a whole process, so it is in `p04_reserve.rs`.
+//!
+//! `docs/spec/ACCEPTANCE.md` section 7: "the tests read the capacity through the API and
+//! fill to exactly one past it".
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::bp::{self, Need};
+use p04::scene::{self, BodySpec, Scene};
+use p04::stored;
+use phys_world::{
+    BodyDesc, BodyHandle, CapacityKind, PhysError, ShapeDesc, ShapeHandle, ShapeKind, Vec3, World,
+};
+
+/// AT-04-04: "body capacity 16 to 4,096, shape capacity 16 to 8,192 and pair capacity 16
+/// to 65,536; 3 seeds".
+const BODIES: (i64, i64) = (16, 4096);
+const SHAPES: (i64, i64) = (16, 8192);
+const PAIRS: (i64, i64) = (16, 65536);
+/// Cases for each seed and each of the three capacities (`ACCEPTANCE.md` section 1: "at
+/// least 100 cases per seed"), and for pairs as many again in which the last body adds many
+/// pairs at once. The first two take the two ends of the range.
+const CASES: usize = 100;
+/// Ticks both worlds are stepped on after the step that was refused and then allowed.
+const TICKS_AFTER: u64 = 5;
+
+/// The capacity of case `case`: the low end of the range in case 0, the high end in
+/// case 1, and a number between in the others, uniform in the logarithm.
+fn room_of(rng: &mut Rng, case: usize, range: (i64, i64)) -> u32 {
+    let drawn = rng.log_int(range.0, range.1);
+    match case {
+        0 => range.0 as u32,
+        1 => range.1 as u32,
+        _ => drawn as u32,
+    }
+}
+
+fn world_with(bodies: u32, shapes: u32, pairs: u32) -> World {
+    let mut caps = base::capacities(bodies, shapes, 1);
+    caps.pairs = pairs;
+    base::new_world(&base::config(base::tick_nanos(60), None, [0.0; 3], caps))
+}
+
+fn body_at(rng: &mut Rng) -> BodyDesc {
+    BodyDesc {
+        position: Vec3::new(
+            rng.range(-100.0, 100.0) as f32,
+            rng.range(-100.0, 100.0) as f32,
+            rng.range(-100.0, 100.0) as f32,
+        ),
+        ..BodyDesc::default()
+    }
+}
+
+fn small_shape(rng: &mut Rng) -> ShapeDesc {
+    ShapeDesc {
+        kind: ShapeKind::Sphere {
+            radius: rng.range(0.05, 0.5) as f32,
+        },
+        local_position: Vec3::new(rng.range(-1.0, 1.0) as f32, 0.0, 0.0),
+        ..base::default_shape()
+    }
+}
+
+// AT-04-04, bodies: "creating one body past the capacity returns `CapacityExceeded` and
+// changes nothing."
+// Catches: a hidden buffer larger than the capacity the API reports, a body that is made
+// and not counted, a refusal that still takes a slot or bumps a generation, a `needed`
+// that is not the count asked for, a `reserve` that changes the state.
+// Negative check (N-oracle): the same create after `reserve` must succeed and must change
+// the image, or "the image is unchanged" would hold for any call.
+#[test]
+fn at_04_04_body_capacity() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0404);
+        for case in 0..CASES {
+            let room = room_of(&mut rng, case, BODIES);
+            let at = format!("seed {seed:#x}, case {case}, room for {room} bodies");
+            let mut world = world_with(room, 16, 16);
+            assert_eq!(world.capacity(CapacityKind::Bodies), room, "{at}: capacity");
+            let mut held: Vec<BodyHandle> = Vec::new();
+            for k in 0..room {
+                assert_eq!(world.in_use(CapacityKind::Bodies), k, "{at}: bodies in use");
+                let made = world.create_body(&body_at(&mut rng));
+                held.push(made.unwrap_or_else(|why| {
+                    panic!("{at}: body {k} of {room} was refused with {why:?}")
+                }));
+                // Some leave again, so that the world is filled through its free list too.
+                if k % 7 == 3 {
+                    let gone = held.swap_remove(rng.int(0, held.len() as i64 - 1) as usize);
+                    world.destroy_body(gone).expect("destroy_body");
+                    held.push(world.create_body(&body_at(&mut rng)).expect("create_body"));
+                }
+            }
+            assert_eq!(
+                world.in_use(CapacityKind::Bodies),
+                room,
+                "{at}: bodies in use"
+            );
+            let (image, hash) = (base::image_of(&world), base::hash_of(&world));
+            let one_more = body_at(&mut rng);
+            assert_eq!(
+                world.create_body(&one_more),
+                Err(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Bodies,
+                    needed: room + 1
+                }),
+                "{at}: one body past the capacity"
+            );
+            assert!(
+                base::image_of(&world) == image && base::hash_of(&world) == hash,
+                "{at}: the refused body changed the world"
+            );
+            assert_eq!(
+                world.in_use(CapacityKind::Bodies),
+                room,
+                "{at}: bodies in use"
+            );
+
+            // A reserve at or below the capacity is Ok and changes nothing.
+            world.reserve(CapacityKind::Bodies, room).expect("reserve");
+            world.reserve(CapacityKind::Bodies, 0).expect("reserve");
+            assert_eq!(world.capacity(CapacityKind::Bodies), room, "{at}: capacity");
+            world
+                .reserve(CapacityKind::Bodies, room + 1)
+                .expect("reserve refused one more body");
+            assert!(
+                world.capacity(CapacityKind::Bodies) > room,
+                "{at}: the capacity after reserve"
+            );
+            assert!(
+                base::image_of(&world) == image && base::hash_of(&world) == hash,
+                "{at}: reserve changed the state: capacities are not state (DETERMINISM.md rule 17)"
+            );
+            for (k, body) in held.iter().enumerate() {
+                assert!(
+                    world.body_state(*body).is_ok(),
+                    "{at}: the handle of body {k} is not valid after reserve"
+                );
+            }
+            let last = world
+                .create_body(&one_more)
+                .expect("create_body refused the body there is room for after reserve");
+            assert!(
+                base::image_of(&world) != image,
+                "N-oracle, {at}: a body that is made leaves the image as it was"
+            );
+            // The new body took the next unused slot: nothing was kept from the refusal.
+            assert_eq!(
+                (last.index(), last.generation()),
+                (room, 1),
+                "{at}: the slot of the body made after reserve"
+            );
+            assert_eq!(world.in_use(CapacityKind::Bodies), room + 1, "{at}: in use");
+        }
+    }
+}
+
+// AT-04-04, shapes (review finding R20): "adding one shape past the shape capacity returns
+// `CapacityExceeded` with the kind and the number needed, the body it was meant for keeps
+// exactly the shapes it had, and the state hash is unchanged."
+// Catches: "a body left with half of its shapes"; a shape that is counted into the mass
+// and not stored; a success for a shape that was not stored (AT-04-04's second
+// N-mutation: the handle it returns is then used below and must be a live shape).
+// Negative check (N-oracle): the same shape after `reserve` must change the body's mass
+// and the image.
+#[test]
+fn at_04_04_shape_capacity() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x1404);
+        for case in 0..CASES {
+            let room = room_of(&mut rng, case, SHAPES);
+            let at = format!("seed {seed:#x}, case {case}, room for {room} shapes");
+            // One body for every four shapes, and the shapes dealt out at random.
+            let bodies = room / 4 + 1;
+            let mut world = world_with(bodies, room, 16);
+            assert_eq!(world.capacity(CapacityKind::Shapes), room, "{at}: capacity");
+            let held: Vec<BodyHandle> = (0..bodies)
+                .map(|_| world.create_body(&body_at(&mut rng)).expect("create_body"))
+                .collect();
+            let mut shapes: Vec<ShapeHandle> = Vec::new();
+            for k in 0..room {
+                assert_eq!(world.in_use(CapacityKind::Shapes), k, "{at}: shapes in use");
+                let body = held[rng.int(0, i64::from(bodies) - 1) as usize];
+                let made = world.create_shape(body, &small_shape(&mut rng));
+                shapes.push(made.unwrap_or_else(|why| {
+                    panic!("{at}: shape {k} of {room} was refused with {why:?}")
+                }));
+            }
+            let target = held[rng.int(0, i64::from(bodies) - 1) as usize];
+            let (image, hash) = (base::image_of(&world), base::hash_of(&world));
+            let mass = world.body_mass_properties(target);
+            let one_more = small_shape(&mut rng);
+            assert_eq!(
+                world.create_shape(target, &one_more),
+                Err(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Shapes,
+                    needed: room + 1
+                }),
+                "{at}: one shape past the capacity"
+            );
+            assert!(
+                base::image_of(&world) == image && base::hash_of(&world) == hash,
+                "{at}: the refused shape changed the world"
+            );
+            assert_eq!(
+                world.body_mass_properties(target),
+                mass,
+                "{at}: the mass of the body the refused shape was meant for"
+            );
+            assert_eq!(
+                world.in_use(CapacityKind::Shapes),
+                room,
+                "{at}: shapes in use"
+            );
+
+            world
+                .reserve(CapacityKind::Shapes, room + 1)
+                .expect("reserve refused one more shape");
+            assert!(
+                base::image_of(&world) == image && base::hash_of(&world) == hash,
+                "{at}: reserve changed the state"
+            );
+            let last = world
+                .create_shape(target, &one_more)
+                .expect("create_shape refused the shape there is room for after reserve");
+            assert!(
+                base::image_of(&world) != image && world.body_mass_properties(target) != mass,
+                "N-oracle, {at}: a shape that is stored leaves the image or the mass as it was"
+            );
+            assert_eq!(world.in_use(CapacityKind::Shapes), room + 1, "{at}: in use");
+            // Every handle is a live shape: destroying each must succeed exactly once.
+            shapes.push(last);
+            for shape in shapes {
+                world
+                    .destroy_shape(shape)
+                    .unwrap_or_else(|why| panic!("{at}: {shape:?} is not a live shape: {why:?}"));
+            }
+            assert_eq!(world.in_use(CapacityKind::Shapes), 0, "{at}: shapes in use");
+        }
+    }
+}
+
+/// The largest number of balls that give no more than `pairs` pairs when they all overlap
+/// each other: the largest `m` with `m (m - 1) / 2 <= pairs`.
+fn clump_of(pairs: u32) -> u32 {
+    let mut m = 2u32;
+    while (m + 1) * m / 2 <= pairs {
+        m += 1;
+    }
+    m
+}
+
+/// One case of the pair test.
+///
+/// The bodies are a clump of `m` balls that all overlap each other, `m (m - 1) / 2` pairs,
+/// and a chain of balls that each overlap only the one before, one pair for each link:
+/// together exactly `laid` pairs. Everything that does not overlap is at least 0.8 m
+/// apart, far more than the margins of two boxes (0.24 m), so the pairs a broad-phase may
+/// list are exactly the pairs it must list.
+#[derive(Clone, Copy, Debug)]
+struct PairCase {
+    /// The pair capacity.
+    room: u32,
+    /// The pairs of the clump and the chain.
+    laid: u32,
+    /// False: the last ball of the clump and the chain arrives last, and the buffer is one
+    /// short (AT-04-04). True: the clump and the chain fit, and one more ball arrives in
+    /// the clump. It adds a pair with each ball there, so the buffer is several short and
+    /// the number needed is not the capacity plus one.
+    many_at_once: bool,
+    /// How many ticks pass before the last body arrives.
+    ticks_before: u64,
+}
+
+impl PairCase {
+    /// The candidate pairs with every body in place.
+    fn needed(&self) -> u32 {
+        if self.many_at_once {
+            self.laid + clump_of(self.laid)
+        } else {
+            self.laid
+        }
+    }
+
+    /// The scene, with the last body of the list parked far away, and the place where it
+    /// arrives.
+    fn scene(&self) -> (Scene, Vec3) {
+        let ball = |x: f64, y: f64, radius: f32| BodySpec {
+            desc: BodyDesc {
+                position: base::vec3([x, y, 0.0]),
+                ..BodyDesc::default()
+            },
+            shapes: vec![ShapeDesc {
+                kind: ShapeKind::Sphere { radius },
+                ..base::default_shape()
+            }],
+            asleep: false,
+            size: 2.0 * f64::from(radius),
+        };
+        // The clump: balls of 1 m radius within a few centimetres of each other.
+        let in_clump = |k: u32| ball(0.001 * f64::from(k % 100), 0.001 * f64::from(k / 100), 1.0);
+        let m = clump_of(self.laid);
+        let mut bodies: Vec<BodySpec> = (0..m).map(in_clump).collect();
+        // The chain: balls of 0.5 m radius, 0.9 m apart, 10 m from the clump.
+        let links = self.laid - m * (m - 1) / 2;
+        if links > 0 {
+            bodies.extend((0..=links).map(|k| ball(10.0 + 0.9 * f64::from(k), 0.0, 0.5)));
+        }
+        if self.many_at_once {
+            bodies.push(in_clump(m));
+        }
+        let last = bodies.last_mut().expect("a scene has bodies");
+        let arrival = last.desc.position;
+        last.desc.position = Vec3::new(0.0, 500.0, 0.0);
+        (Scene::fixed(60, [0.0; 3], bodies), arrival)
+    }
+}
+
+/// What the brute-force finder asks of a world, from its stored state.
+fn required(world: &World) -> Vec<(u32, u32, Need)> {
+    let held = stored::read(&base::image_of(world));
+    bp::required_pairs(&scene::shape_views(&held, &[], Scene::tick_seconds(world)))
+}
+
+/// Moves the last body of the scene to its place, and pushes it, as a host does between
+/// two ticks. The push is a force sum: it must still be there after a refused step.
+fn arrive(world: &mut World, body: BodyHandle, arrival: Vec3) {
+    let mut state = world.body_state(body).expect("body_state");
+    state.position = arrival;
+    world
+        .set_body_state(body, &state, phys_world::WakeMode::Wake)
+        .expect("set_body_state refused a valid state");
+    world
+        .apply_force(body, Vec3::new(0.0, 0.0, 3.0), arrival)
+        .expect("apply_force refused a valid force");
+}
+
+/// The cases of one seed: `CASES` with the buffer one short, then `CASES` with the buffer
+/// several short.
+fn pair_cases(seed: u64) -> Vec<PairCase> {
+    let mut rng = Rng::new(seed, 0x2404);
+    let mut cases: Vec<PairCase> = (0..CASES)
+        .map(|case| {
+            let room = room_of(&mut rng, case, PAIRS);
+            PairCase {
+                room,
+                laid: room + 1,
+                many_at_once: false,
+                ticks_before: rng.int(1, 4) as u64,
+            }
+        })
+        .collect();
+    let mut rng = Rng::new(seed, 0x3404);
+    cases.extend((0..CASES).map(|case| {
+        let room = room_of(&mut rng, case, PAIRS);
+        // The room that is left before the last body arrives: from none to half of `m`,
+        // the largest clump that `room` pairs hold. The clump that `laid` pairs hold then
+        // has `m - 1` balls at the least, and the last body adds a pair with each of them:
+        // the step needs `room + m / 2 - 1` pairs or more, which is two more than there is
+        // room for at the smallest capacity (16 pairs: `m` is 6).
+        let left = rng.int(0, i64::from(clump_of(room)) / 2) as u32;
+        PairCase {
+            room,
+            laid: room - left,
+            many_at_once: true,
+            ticks_before: rng.int(1, 4) as u64,
+        }
+    }));
+    cases
+}
+
+/// The scene holds the case. Checked with the brute-force finder alone, on a world of its
+/// own and before the engine is asked anything about pairs: with the last body parked
+/// the scene fits in the pair capacity, and with it in place it needs exactly `needed`.
+/// Returns the pairs it needs before the last body arrives.
+fn check_the_scene(case: &PairCase, at: &str) -> u32 {
+    let (made, arrival) = case.scene();
+    let needed = case.needed();
+    let (mut world, book) = made.build(2 * needed);
+    let last = book.bodies.last().expect("a scene has bodies").handle;
+    let before = required(&world).len() as u32;
+    assert!(
+        before <= case.room && case.room < needed,
+        "N-oracle, {at}: before the last body arrives the scene needs {before} pairs, and \
+         {needed} after it"
+    );
+    arrive(&mut world, last, arrival);
+    let must = required(&world);
+    assert_eq!(
+        must.len() as u32,
+        needed,
+        "N-oracle, {at}: with the last body in place the brute-force finder counts another \
+         number of pairs than the scene was built for"
+    );
+    // Every pair is one that must be listed because the shapes' exact boxes overlap, and
+    // no pair is there only for a margin: what a broad-phase may list is what it must.
+    assert!(
+        must.iter().all(|p| p.2 == Need::Overlap),
+        "N-oracle, {at}: the scene has pairs that are there for a margin or a motion only"
+    );
+    before
+}
+
+// AT-04-04, pairs: "With the pair buffer one short, the step returns `CapacityExceeded`
+// with the kind and the number needed; the state hash is unchanged; after `reserve` with
+// that number the same step succeeds and equals a run that had the larger capacity from
+// the start." And the same with the buffer several short, because the last body adds many
+// pairs at once (D-043, point 1: with the buffer always one short, the number needed is
+// always the capacity plus one, and an engine that never counts is right every time).
+// The number needed is counted by the brute-force finder (`p04_bp.rs`) from the stored
+// state, never taken from the engine: the scene is built so that the pairs a broad-phase
+// may list are exactly the pairs it must list.
+// Catches: "silent dropping; a partial step": a list cut off at the capacity (AT-04-04's
+// first N-mutation), a step that moves the bodies or clears the force sums or counts the
+// tick before it finds that the pairs do not fit, a `needed` that is the capacity plus
+// one and not the count, a run that differs after `reserve`.
+// Negative checks (N-oracle): the brute-force count must be the number the scene was built
+// for, and within the capacity before the last body arrives: the scene holds the case. An
+// answer of "the capacity plus one" must be wrong in every case with many pairs at once.
+#[test]
+fn at_04_04_pair_capacity() {
+    // The scenes first, for every seed and case, with the brute-force finder alone.
+    for seed in seeds() {
+        let mut caught = 0;
+        for (number, case) in pair_cases(seed).into_iter().enumerate() {
+            let (room, needed) = (case.room, case.needed());
+            let at = format!("seed {seed:#x}, case {number}, room for {room} pairs");
+            let before = check_the_scene(&case, &at);
+            assert!(
+                !case.many_at_once || needed > room + 1,
+                "N-oracle, {at}: the step needs {needed} pairs, so an engine that reports the \
+                 capacity plus one without counting is right"
+            );
+            caught += usize::from(needed != room + 1);
+            println!(
+                "AT-04-04 N-oracle, {at}: {} bodies; the brute-force finder counts {before} \
+                 pairs before the last body arrives and {needed} with it in place",
+                case.scene().0.bodies.len()
+            );
+        }
+        assert_eq!(
+            caught, CASES,
+            "N-oracle, seed {seed:#x}: cases in which \"the capacity plus one\" is the wrong \
+             answer"
+        );
+    }
+    for seed in seeds() {
+        for (number, case) in pair_cases(seed).into_iter().enumerate() {
+            let (room, needed, ticks_before) = (case.room, case.needed(), case.ticks_before);
+            let at =
+                format!("seed {seed:#x}, case {number}, room for {room} pairs, {needed} needed");
+            let (made, arrival) = case.scene();
+
+            // The run "that had the larger capacity from the start".
+            let (mut large, book) = made.build(2 * needed);
+            let last = book.bodies.last().expect("a scene has bodies").handle;
+            let before = required(&large).len() as u32;
+            assert!(
+                before <= room,
+                "N-oracle, {at}: before the last body arrives the scene needs {before} pairs"
+            );
+            // The same scene with the pair buffer too short for the step to come.
+            let (mut small, _) = made.build(room);
+            assert_eq!(small.capacity(CapacityKind::Pairs), room, "{at}: capacity");
+            for tick in 1..=ticks_before {
+                let report = small
+                    .step()
+                    .unwrap_or_else(|why| panic!("{at}: tick {tick}, {before} pairs: {why:?}"));
+                assert_eq!(report.pairs, before, "{at}: tick {tick}: pairs reported");
+                assert_eq!(
+                    large.step().expect("step").pairs,
+                    before,
+                    "{at}: tick {tick}"
+                );
+            }
+            assert_eq!(
+                small.in_use(CapacityKind::Pairs),
+                before,
+                "{at}: pairs in use"
+            );
+
+            arrive(&mut large, last, arrival);
+            arrive(&mut small, last, arrival);
+            let must = required(&small);
+            assert_eq!(
+                must.len() as u32,
+                needed,
+                "N-oracle, {at}: with the last body in place the brute-force finder counts \
+                 another number of pairs than the scene was built for"
+            );
+            let (image, hash, tick) = (base::image_of(&small), base::hash_of(&small), small.tick());
+            assert_eq!(
+                small.step(),
+                Err(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Pairs,
+                    needed
+                }),
+                "{at}: the step with the pair buffer too short"
+            );
+            assert!(
+                base::image_of(&small) == image && base::hash_of(&small) == hash,
+                "{at}: the refused step changed the state"
+            );
+            assert_eq!(small.tick(), tick, "{at}: the refused step counted a tick");
+            // Refused again, the same way: nothing was half done.
+            assert_eq!(
+                small.step(),
+                Err(PhysError::CapacityExceeded {
+                    kind: CapacityKind::Pairs,
+                    needed
+                }),
+                "{at}: the same step a second time"
+            );
+            assert!(base::image_of(&small) == image, "{at}: the second refusal");
+
+            small
+                .reserve(CapacityKind::Pairs, needed)
+                .expect("reserve refused the number the step asked for");
+            assert!(
+                small.capacity(CapacityKind::Pairs) >= needed,
+                "{at}: the capacity after reserve"
+            );
+            assert!(
+                base::image_of(&small) == image && base::hash_of(&small) == hash,
+                "{at}: reserve changed the state"
+            );
+            let report = small
+                .step()
+                .unwrap_or_else(|why| panic!("{at}: the same step after reserve: {why:?}"));
+            assert_eq!(report.pairs, needed, "{at}: pairs reported after reserve");
+            assert_eq!(
+                large.step().expect("step").pairs,
+                needed,
+                "{at}: the large world"
+            );
+            // The list is the brute-force finder's, pair for pair.
+            let listed: Vec<(u32, u32)> = scene::pair_list(&small)
+                .iter()
+                .map(|p| (p.a.index(), p.b.index()))
+                .collect();
+            let wanted: Vec<(u32, u32)> = must.iter().map(|p| (p.0, p.1)).collect();
+            assert!(listed == wanted, "{at}: the pair list after reserve");
+            for tick in 0..=TICKS_AFTER {
+                assert!(
+                    base::image_of(&small) == base::image_of(&large)
+                        && scene::pair_list(&small) == scene::pair_list(&large),
+                    "{at}: {tick} ticks after the step that was refused and then allowed, the \
+                     world differs from the one that had the larger capacity from the start"
+                );
+                small.step().expect("step");
+                large.step().expect("step");
+            }
+        }
+    }
+}
diff --git a/acceptance/tests/p04_determinism.rs b/acceptance/tests/p04_determinism.rs
new file mode 100644
index 0000000..eca5482
--- /dev/null
+++ b/acceptance/tests/p04_determinism.rs
@@ -0,0 +1,425 @@
+//! Gate item E5 in Phase 4: "AT-03-09's CI hash comparison, with each phase's scenes
+//! added" (`docs/ROADMAP.md`, "Every gate"; `docs/spec/ACCEPTANCE.md` AT-03-09).
+//!
+//! What this test does on one platform, in one build profile:
+//! 1. runs the scenes of AT-04-01 (`support/p04_scene.rs`: 10 to 2,000 shapes, bodies
+//!    that come, go, move, sleep and wake between ticks) for 300 ticks, twice in the same
+//!    process, and compares the two runs after every tick: the state hash, the pair list
+//!    and the enlarged boxes; and at five moments the results of 200 ray casts and 200
+//!    overlap queries, bit for bit;
+//! 2. holds the pair list of every 60th tick to the brute-force finder
+//!    (`support/p04_bp.rs`), so that a wrong and repeatable result is not called
+//!    deterministic and left at that. The full check of every tick is AT-04-01, and the
+//!    queries are checked against brute force in AT-04-03;
+//! 3. writes the hashes as text lines to `target/tmp/p04-hashes-<os>-<arch>-<profile>.txt`
+//!    and, uncaptured, to standard output, so that the job's log shows them.
+//!
+//! What it cannot do alone: compare platforms. And **CI does not compare this file yet**:
+//! the job `hashes` of the locked workflow takes the files named `p03-hashes-*` only.
+//! The change the workflow needs is written in `docs/phases/phase-04/NOTES.md` for the
+//! user to apply. Until then gate item E5 holds for the scenes of Phase 3 only, and for
+//! Phase 4's on one computer (two runs, and debug against release by hand).
+//!
+//! The same limit as AT-03-09's: the generator of the scenes draws some numbers with
+//! `Rng::log_range`, which uses the platform's `f64` `ln` and `exp`. If two platforms
+//! rounded one of those differently, a scene would start from other numbers and its
+//! lines would differ for a reason that is the test's and not the engine's (INFERENCE).
+//! The rays and the query volumes of this file are drawn with `+`, `*`, `/` and `sqrt`
+//! only, which IEEE 754 rounds the same way everywhere.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use p03::num::{V3, fnv1a};
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, Subject};
+use p04::scene::{self, EngineSubject, Scene};
+use phys_world::{Quat, QueryFilter, Ray, ShapeHandle, ShapeKind, World};
+use std::io::Write;
+
+/// AT-04-01: "300 ticks".
+const TICKS: u64 = 300;
+/// A hash line is written for every 60th tick, and one more line holds the FNV-1a of the
+/// hashes of all ticks, so every tick counts and the log stays short. The pair list is
+/// held to the brute-force finder, and the queries are asked, at the same ticks.
+const LINE_EVERY: u64 = 60;
+/// Rays, and as many spheres, at each of those ticks.
+const QUERIES: usize = 200;
+/// Ticks and balls of the model runs of the N-oracle.
+const MODEL_TICKS: u64 = 120;
+const MODEL_BALLS: usize = 30;
+
+/// One run of one scene: a hash for every tick. `state` and `boxes` start at tick 0, the
+/// world as it was built; `pairs` starts at tick 1, the list of the first step.
+#[derive(Clone, Debug, Default, PartialEq, Eq)]
+struct Run {
+    state: Vec<u64>,
+    pairs: Vec<u64>,
+    boxes: Vec<u64>,
+    /// One hash for each tick at which queries are asked.
+    queries: Vec<u64>,
+}
+
+/// The lines of one sequence of hashes, in the form the CI job reads: a line with
+/// ` hash=` for every tick that is a multiple of `LINE_EVERY`, and one with ` all=`.
+fn hash_lines(name: &str, seed: u64, case: usize, ticks: &[u64], hashes: &[u64]) -> Vec<String> {
+    assert_eq!(ticks.len(), hashes.len(), "{name}: one hash for each tick");
+    let head = format!("{name} seed={seed:#018x} case={case}");
+    let mut lines: Vec<String> = ticks
+        .iter()
+        .zip(hashes)
+        .filter(|(tick, _)| **tick % LINE_EVERY == 0)
+        .map(|(tick, hash)| format!("{head} tick={tick} hash={hash:016x}"))
+        .collect();
+    let bytes: Vec<u8> = hashes.iter().flat_map(|hash| hash.to_le_bytes()).collect();
+    lines.push(format!(
+        "{head} ticks={}..={} all={:016x}",
+        ticks[0],
+        ticks[ticks.len() - 1],
+        fnv1a(&bytes)
+    ));
+    lines
+}
+
+fn run_lines(prefix: &str, seed: u64, case: usize, run: &Run) -> Vec<String> {
+    let from_0: Vec<u64> = (0..run.state.len() as u64).collect();
+    let from_1: Vec<u64> = (1..=run.pairs.len() as u64).collect();
+    let asked: Vec<u64> = (1..=run.queries.len() as u64)
+        .map(|k| k * LINE_EVERY)
+        .collect();
+    let mut lines = hash_lines(&format!("{prefix}-state"), seed, case, &from_0, &run.state);
+    lines.extend(hash_lines(
+        &format!("{prefix}-pairs"),
+        seed,
+        case,
+        &from_1,
+        &run.pairs,
+    ));
+    lines.extend(hash_lines(
+        &format!("{prefix}-boxes"),
+        seed,
+        case,
+        &from_0,
+        &run.boxes,
+    ));
+    if !asked.is_empty() {
+        lines.extend(hash_lines(
+            &format!("{prefix}-queries"),
+            seed,
+            case,
+            &asked,
+            &run.queries,
+        ));
+    }
+    lines
+}
+
+fn hash_of_pairs(pairs: &[(u32, u32, u32, u32)]) -> u64 {
+    let bytes: Vec<u8> = pairs
+        .iter()
+        .flat_map(|p| [p.0, p.1, p.2, p.3])
+        .flat_map(u32::to_le_bytes)
+        .collect();
+    fnv1a(&bytes)
+}
+
+fn hash_of_boxes(boxes: &[(u64, u32, p04::geom::Box3)]) -> u64 {
+    let mut bytes = Vec::new();
+    for (_, index, b) in boxes {
+        bytes.extend(index.to_le_bytes());
+        for x in b.min.iter().chain(&b.max) {
+            bytes.extend(x.to_bits().to_le_bytes());
+        }
+    }
+    fnv1a(&bytes)
+}
+
+/// A unit vector from three draws, with `+`, `*`, `/` and `sqrt` only.
+fn direction(rng: &mut Rng) -> V3 {
+    loop {
+        let v = [
+            rng.range(-1.0, 1.0),
+            rng.range(-1.0, 1.0),
+            rng.range(-1.0, 1.0),
+        ];
+        let squared = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
+        if squared > 0.01 && squared <= 1.0 {
+            let length = squared.sqrt();
+            return [v[0] / length, v[1] / length, v[2] / length];
+        }
+    }
+}
+
+fn point_in(rng: &mut Rng, made: &Scene) -> V3 {
+    [
+        made.center[0] + rng.range(-made.half, made.half),
+        made.center[1] + rng.range(-made.half, made.half),
+        made.center[2] + rng.range(-made.half, made.half),
+    ]
+}
+
+/// The results of `QUERIES` nearest-hit rays and as many overlap queries with a sphere,
+/// every bit of them: the shape, the distance, the point and the normal of a hit; the
+/// shapes of an overlap set in the order they are given.
+fn hash_of_queries(world: &World, made: &Scene, rng: &mut Rng) -> u64 {
+    let filter = QueryFilter::default();
+    let mut found = vec![ShapeHandle::NONE; made.shape_capacity() as usize];
+    let mut words: Vec<u32> = Vec::new();
+    for _ in 0..QUERIES {
+        let ray = Ray {
+            origin: base::vec3(point_in(rng, made)),
+            direction: base::vec3(direction(rng)),
+            max_distance: (4.0 * made.half) as f32,
+        };
+        match world
+            .ray_cast(&ray, &filter)
+            .expect("ray_cast refused a valid ray")
+        {
+            Some(hit) => words.extend([
+                hit.shape.index(),
+                hit.shape.generation(),
+                hit.distance.to_bits(),
+                hit.point.x.to_bits(),
+                hit.point.y.to_bits(),
+                hit.point.z.to_bits(),
+                hit.normal.x.to_bits(),
+                hit.normal.y.to_bits(),
+                hit.normal.z.to_bits(),
+            ]),
+            None => words.push(u32::MAX),
+        }
+        let ball = ShapeKind::Sphere {
+            radius: (rng.range(0.01, 0.2) * made.half) as f32,
+        };
+        let center = base::vec3(point_in(rng, made));
+        let count = world
+            .overlap(&ball, center, Quat::IDENTITY, &filter, &mut found)
+            .expect("overlap refused a valid sphere and a buffer for every shape");
+        words.push(count);
+        for shape in &found[..count as usize] {
+            words.extend([shape.index(), shape.generation()]);
+        }
+    }
+    let bytes: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
+    fnv1a(&bytes)
+}
+
+/// Runs one scene once. With `check`, the pair list of every 60th tick is held to the
+/// brute-force finder.
+fn run_once(made: &Scene, seed: u64, case: usize, check: bool) -> Run {
+    let at = format!("seed {seed:#x}, scene {case}");
+    let (world, book) = made.build(made.pair_capacity());
+    let mut subject = EngineSubject {
+        scene: made,
+        world,
+        book,
+    };
+    let mut rng = Rng::new(seed, 0x0309_0400 + case as u64);
+    let mut run = Run::default();
+    run.state.push(base::hash_of(&subject.world));
+    run.boxes
+        .push(hash_of_boxes(&scene::enlarged_boxes(&subject.world)));
+    for tick in 1..=TICKS {
+        subject.commands(tick);
+        let before = (check && tick % LINE_EVERY == 0).then(|| subject.observe());
+        let (pairs, reported) = subject.step();
+        if let Some(before) = before
+            && let Err(why) = bp::check_pairs(&before, &pairs, reported)
+        {
+            panic!("{at}, tick {tick}: the scene's own check fails: {why}");
+        }
+        run.state.push(base::hash_of(&subject.world));
+        let listed: Vec<(u32, u32, u32, u32)> = scene::pair_list(&subject.world)
+            .iter()
+            .map(|p| (p.a.index(), p.a.generation(), p.b.index(), p.b.generation()))
+            .collect();
+        run.pairs.push(hash_of_pairs(&listed));
+        run.boxes
+            .push(hash_of_boxes(&scene::enlarged_boxes(&subject.world)));
+        if tick % LINE_EVERY == 0 {
+            run.queries
+                .push(hash_of_queries(&subject.world, made, &mut rng));
+        }
+    }
+    run
+}
+
+/// Balls for the model runs: in a cube of 6 m, so that many of them touch.
+fn model_balls(seed: u64) -> Vec<ModelBody> {
+    let mut rng = Rng::new(seed, 0x0309_0401);
+    (0..MODEL_BALLS)
+        .map(|k| {
+            let kind = match k % 5 {
+                0 => ModelKind::Static,
+                1 => ModelKind::Kinematic,
+                _ => ModelKind::Dynamic,
+            };
+            ModelBody {
+                kind,
+                pos: [
+                    rng.range(-3.0, 3.0),
+                    rng.range(-3.0, 3.0),
+                    rng.range(-3.0, 3.0),
+                ],
+                vel: if kind == ModelKind::Static {
+                    [0.0; 3]
+                } else {
+                    [
+                        rng.range(-1.0, 1.0),
+                        rng.range(-1.0, 1.0),
+                        rng.range(-1.0, 1.0),
+                    ]
+                },
+                radius: rng.range(0.3, 0.6),
+            }
+        })
+        .collect()
+}
+
+/// The lines of a model broad-phase on the model balls.
+fn model_lines(which: ModelBroadPhase, seed: u64) -> Vec<String> {
+    let mut model = ModelWorld::new(which, 1.0 / 60.0, model_balls(seed));
+    let mut run = Run::default();
+    let positions = |model: &ModelWorld| -> u64 {
+        let bytes: Vec<u8> = model
+            .bodies
+            .iter()
+            .flat_map(|b| b.pos)
+            .flat_map(f64::to_le_bytes)
+            .collect();
+        fnv1a(&bytes)
+    };
+    run.state.push(positions(&model));
+    run.boxes.push(hash_of_boxes(&model.observe().boxes));
+    for _ in 0..MODEL_TICKS {
+        let (pairs, _) = model.step();
+        let listed: Vec<(u32, u32, u32, u32)> = pairs.iter().map(|p| (p.0, 1, p.1, 1)).collect();
+        run.state.push(positions(&model));
+        run.pairs.push(hash_of_pairs(&listed));
+        run.boxes.push(hash_of_boxes(&model.observe().boxes));
+    }
+    run_lines("model", seed, 0, &run)
+}
+
+fn differing<'a>(a: &'a [String], b: &[String]) -> Vec<&'a String> {
+    a.iter()
+        .zip(b)
+        .filter(|(x, y)| x != y)
+        .map(|(x, _)| x)
+        .collect()
+}
+
+/// Negative checks (N-oracle) of the lines, on models only: the same broad-phase gives
+/// the same lines twice; one that gives its pairs in another order changes the lines of
+/// the pairs and no other; one with other boxes changes the lines of the boxes.
+fn check_the_lines_tell_runs_apart(seed: u64) {
+    let reference = model_lines(ModelBroadPhase::Reference, seed);
+    for line in &reference {
+        assert!(
+            line.starts_with("model-") && (line.contains(" hash=") || line.contains(" all=")),
+            "a line is not in the form the CI job reads: {line}"
+        );
+    }
+    assert_eq!(
+        reference,
+        model_lines(ModelBroadPhase::Reference, seed),
+        "the same model gives other lines the second time"
+    );
+    let unsorted = model_lines(ModelBroadPhase::Unsorted, seed);
+    let changed = differing(&reference, &unsorted);
+    assert!(
+        !changed.is_empty() && changed.iter().all(|line| line.starts_with("model-pairs ")),
+        "N-oracle: a pair list in another order changes these lines: {changed:?}"
+    );
+    let huge = model_lines(ModelBroadPhase::HugeBoxes, seed);
+    let changed = differing(&reference, &huge);
+    assert!(
+        changed.iter().any(|line| line.starts_with("model-boxes "))
+            && changed.iter().all(|line| !line.starts_with("model-state ")),
+        "N-oracle: other enlarged boxes change these lines: {changed:?}"
+    );
+    println!(
+        "E5 in Phase 4, N-oracle, seed {seed:#x}: of the {} lines of a model run, a pair list \
+         in another order changes lines of the pairs only, and other boxes change lines of \
+         the boxes and none of the state",
+        reference.len()
+    );
+}
+
+// Catches: unseeded randomness, HashMap or address order, a pair order or a box that
+// depends on the tree's layout or on what an earlier run left in the process (the two
+// runs differ); a query result that depends on the order the tree is walked in; with the
+// CI job, once it reads this file: fused multiply-add or a library function in the refit
+// of a box or in a ray test, and differences between platforms and between debug and
+// release. The check against the brute-force finder catches a pair list that repeats and
+// is wrong.
+// Negative checks (N-oracle, on models, before the engine is called): a pair list in
+// another order and a broad-phase with other boxes each get other lines.
+#[test]
+fn at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4() {
+    for seed in seeds() {
+        check_the_lines_tell_runs_apart(seed);
+    }
+
+    let mut text = String::from("p04-hashes format 1\n");
+    for seed in seeds() {
+        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
+            let at = format!(
+                "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz)",
+                made.shape_count(),
+                made.rate_hz
+            );
+            let first = run_once(made, seed, case, true);
+            assert_eq!(
+                (first.state.len() as u64, first.pairs.len() as u64),
+                (TICKS + 1, TICKS),
+                "{at}: hashes for {TICKS} ticks"
+            );
+            let second = run_once(made, seed, case, false);
+            for (what, a, b) in [
+                ("the state hash", &first.state, &second.state),
+                ("the pair list", &first.pairs, &second.pairs),
+                ("the enlarged boxes", &first.boxes, &second.boxes),
+                ("the query results", &first.queries, &second.queries),
+            ] {
+                if let Some(k) = (0..a.len()).find(|&k| b.get(k) != Some(&a[k])) {
+                    panic!("{at}: two runs in one process differ in {what}, at entry {k}");
+                }
+            }
+            for line in run_lines("at-04-01", seed, case, &first) {
+                text.push_str(&line);
+                text.push('\n');
+            }
+        }
+    }
+
+    let profile = if cfg!(debug_assertions) {
+        "debug"
+    } else {
+        "release"
+    };
+    let platform = format!(
+        "{}-{}-{profile}",
+        std::env::consts::OS,
+        std::env::consts::ARCH
+    );
+    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
+        .join(format!("p04-hashes-{platform}.txt"));
+    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
+
+    // Written to the process's standard output directly: the test harness captures
+    // `println!` of a passing test, and the CI log must show these lines.
+    let note = format!(
+        "p04-hashes platform={platform} lines={} file={}\np04-hashes not run by this job: \
+         wasm32 (CI has no test runner for it)\n",
+        text.lines().count(),
+        path.display()
+    );
+    let mut out = std::io::stdout().lock();
+    out.write_all(note.as_bytes())
+        .and_then(|()| out.write_all(text.as_bytes()))
+        .expect("standard output");
+}
diff --git a/acceptance/tests/p04_image.rs b/acceptance/tests/p04_image.rs
new file mode 100644
index 0000000..4d82122
--- /dev/null
+++ b/acceptance/tests/p04_image.rs
@@ -0,0 +1,617 @@
+//! AT-03-08 for the state that Phase 4 adds: the enlarged box of every shape.
+//! `docs/spec/MATH.md` 5.2: "The enlarged boxes are simulation state (they depend on
+//! history) and are in snapshots." `docs/spec/NETCODE.md` 3, "Rule for later phases": "a run
+//! that adds simulation state adds it to this table, to both snapshot kinds and to the hash
+//! in the same run." The form is the user's decision of 2026-12-14 (`docs/DECISIONS.md`
+//! D-042, point 1, option B): image format version 2, with `aabb_min` at byte 80 and
+//! `aabb_max` at byte 92 of a shape's record of 104 bytes (`docs/spec/SNAPSHOT.md` 4).
+//!
+//! The locked tests of Phase 3 change every field the engine's schema names, and they hold
+//! the layout to version 1 **or** version 2. They cannot say that the boxes have to be
+//! there. This test does: it reads them from the bytes with offsets of its own, without the
+//! engine's schema.
+//!
+//! What a loader does with a box that does not hold its shape (PLAN.md, C3): it does not
+//! judge it, as it does not judge a mass that does not fit the shapes. It takes the image
+//! and keeps the bytes. The broad-phase then uses, in place of that box, the one a refit
+//! would give, so no pair is missed. The engine never writes such an image; the locked
+//! tests AT-03-08 and AT-03-12 do, by changing a position alone, and need it to be taken.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use p03::image;
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::bp::Subject;
+use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, Observation, ShapeView};
+use p04::geom::Box3;
+use p04::scene::{self, Book, EngineSubject, Scene};
+use phys_world::{AssetTable, Capacities, FieldKind, PhysError, World, image_schema};
+
+/// `SNAPSHOT.md` 4, section 6 of format version 2.
+const RECORD: usize = 104;
+const BOX_AT: usize = 80;
+const BOX_LEN: usize = 24;
+
+/// The number of shapes of the two scenes of a seed, and the numbers of the scenes: not
+/// among those of AT-04-01. One scene runs at 60 Hz and one at 120 Hz.
+const SCENES: [(u64, usize); 2] = [(10, 10), (11, 100)];
+/// Ticks of a run. The scenes get commands between ticks, so shapes come and go.
+const TICKS: u64 = 60;
+/// Shapes of a world whose boxes are changed in the image.
+const EDITED: usize = 8;
+
+/// The box of one shape slot as the image holds it.
+#[derive(Clone, Copy, Debug, PartialEq)]
+struct ImageBox {
+    slot: u32,
+    in_use: bool,
+    min: [f32; 3],
+    max: [f32; 3],
+    /// The offset of `aabb_min` in the image.
+    at: usize,
+}
+
+impl ImageBox {
+    fn as_box(&self) -> Box3 {
+        Box3 {
+            min: self.min.map(f64::from),
+            max: self.max.map(f64::from),
+        }
+    }
+}
+
+/// Reads the boxes of an image with the offsets of `SNAPSHOT.md` 2 and 4 and with nothing
+/// of the engine's: the version at byte 8, entry 6 of the section table, the count, and
+/// records of 104 bytes.
+fn read_boxes(bytes: &[u8]) -> Result<Vec<ImageBox>, String> {
+    let version = image::read_u32(bytes, 8);
+    if version != 2 {
+        return Err(format!(
+            "the image has format version {version}, expected 2: the enlarged boxes are state \
+             and are not in it"
+        ));
+    }
+    let entry = 40 + 24 * 5;
+    if image::read_u32(bytes, entry) != 6 {
+        return Err("entry 6 of the section table is not section 6".into());
+    }
+    let start = image::read_u64(bytes, entry + 8) as usize;
+    let length = image::read_u64(bytes, entry + 16) as usize;
+    let count = image::read_u32(bytes, start) as usize;
+    if length != 4 + count * RECORD {
+        return Err(format!(
+            "section 6 has {length} bytes for {count} shapes, expected {} with records of \
+             {RECORD}",
+            4 + count * RECORD
+        ));
+    }
+    Ok((0..count)
+        .map(|k| {
+            let record = start + 4 + k * RECORD;
+            let at = record + BOX_AT;
+            let float = |i: usize| image::read_f32(bytes, at + 4 * i);
+            ImageBox {
+                slot: k as u32,
+                in_use: image::read_u32(bytes, record + 4) == 1,
+                min: [float(0), float(1), float(2)],
+                max: [float(3), float(4), float(5)],
+                at,
+            }
+        })
+        .collect())
+}
+
+/// The pass rule for an image the engine wrote: the box of every shape in use is the box
+/// the engine lists for it, to the bit, and holds the shape's exact reach box; a free slot
+/// holds zeros. `seen` has the exact boxes and the engine's list.
+fn box_rule(bytes: &[u8], seen: &Observation) -> Result<(), String> {
+    let boxes = read_boxes(bytes)?;
+    let used: Vec<&ImageBox> = boxes.iter().filter(|b| b.in_use).collect();
+    if used.len() != seen.shapes.len() || used.len() != seen.boxes.len() {
+        return Err(format!(
+            "{} boxes in the image, {} shapes in use, {} boxes listed",
+            used.len(),
+            seen.shapes.len(),
+            seen.boxes.len()
+        ));
+    }
+    for ((b, shape), (_, index, listed)) in used.iter().zip(&seen.shapes).zip(&seen.boxes) {
+        if b.slot != shape.index || b.slot != *index {
+            return Err(format!(
+                "shape slot {} stands where {} is expected",
+                b.slot, shape.index
+            ));
+        }
+        let stored = b.as_box();
+        if stored != *listed {
+            return Err(format!(
+                "shape {index}: the image holds {stored:?}, the engine lists {listed:?}"
+            ));
+        }
+        if !stored.contains(&shape.reach) {
+            return Err(format!(
+                "shape {index}: the box {stored:?} of the image does not hold the reach box {:?}",
+                shape.reach
+            ));
+        }
+    }
+    for b in boxes.iter().filter(|b| !b.in_use) {
+        if b.min.iter().chain(&b.max).any(|x| x.to_bits() != 0) {
+            return Err(format!("free shape slot {} holds the box {b:?}", b.slot));
+        }
+    }
+    Ok(())
+}
+
+// ---------------------------------------------------------------- N-oracles
+
+/// Bytes with a header, the entry of section 6 and section 6: as much of an image as
+/// `read_boxes` reads.
+fn fake_image(boxes: &[ImageBox], version: u32, record: usize, box_at: usize) -> Vec<u8> {
+    let mut bytes = vec![0u8; image::HEADER_LEN];
+    let length = 4 + boxes.len() * record;
+    image::write_u32(&mut bytes, 8, version);
+    let entry = 40 + 24 * 5;
+    image::write_u32(&mut bytes, entry, 6);
+    image::write_u64(&mut bytes, entry + 8, image::HEADER_LEN as u64);
+    image::write_u64(&mut bytes, entry + 16, length as u64);
+    bytes.extend((boxes.len() as u32).to_le_bytes());
+    for b in boxes {
+        let mut one = vec![0u8; record.max(box_at + BOX_LEN)];
+        image::write_u32(&mut one, 0, 1);
+        image::write_u32(&mut one, 4, u32::from(b.in_use));
+        for (i, x) in b.min.iter().chain(&b.max).enumerate() {
+            image::write_f32(&mut one, box_at + 4 * i, *x);
+        }
+        one.truncate(record);
+        bytes.extend(one);
+    }
+    bytes
+}
+
+/// The rule accepts the boxes of the reference broad-phase (`p04_bp.rs`) written as
+/// `SNAPSHOT.md` says, and rejects eight images with one fault each. No engine is asked.
+fn check_the_rule() {
+    let bodies: Vec<ModelBody> = (0..6)
+        .map(|k| ModelBody {
+            kind: ModelKind::Dynamic,
+            pos: [3.0 * f64::from(k), 0.25, -1.5],
+            vel: [0.0; 3],
+            radius: 0.5 + 0.125 * f64::from(k),
+        })
+        .collect();
+    let mut seen = ModelWorld::new(ModelBroadPhase::Reference, 1.0 / 60.0, bodies).observe();
+    // A box in `f32`, rounded outwards, as an engine has to.
+    let outwards = |b: &Box3| {
+        (
+            b.min.map(|x| (x as f32).next_down()),
+            b.max.map(|x| (x as f32).next_up()),
+        )
+    };
+    let mut boxes: Vec<ImageBox> = Vec::new();
+    for (_, index, b) in &mut seen.boxes {
+        let (min, max) = outwards(b);
+        let one = ImageBox {
+            slot: *index,
+            in_use: true,
+            min,
+            max,
+            at: 0,
+        };
+        *b = one.as_box();
+        boxes.push(one);
+    }
+    // And a free slot after them.
+    boxes.push(ImageBox {
+        slot: boxes.len() as u32,
+        in_use: false,
+        min: [0.0; 3],
+        max: [0.0; 3],
+        at: 0,
+    });
+    let written = |boxes: &[ImageBox]| fake_image(boxes, 2, RECORD, BOX_AT);
+    if let Err(why) = box_rule(&written(&boxes), &seen) {
+        panic!("the rule rejects the reference model, so no engine can pass: {why}");
+    }
+
+    let changed = |change: &dyn Fn(&mut Vec<ImageBox>)| {
+        let mut copy = boxes.clone();
+        change(&mut copy);
+        written(&copy)
+    };
+    let last = boxes.len() - 1;
+    let wrong: [(&str, Vec<u8>); 8] = [
+        ("format version 1", fake_image(&boxes, 1, RECORD, BOX_AT)),
+        (
+            "the record of version 1, with no box",
+            fake_image(&boxes, 2, BOX_AT, BOX_AT),
+        ),
+        (
+            "the box one field too early",
+            fake_image(&boxes, 2, RECORD, BOX_AT - 4),
+        ),
+        (
+            "aabb_max before aabb_min",
+            changed(&|b| {
+                for x in b.iter_mut() {
+                    (x.min, x.max) = (x.max, x.min);
+                }
+            }),
+        ),
+        (
+            "every shape has the box of the next one",
+            changed(&|b| {
+                for k in 0..last {
+                    (b[k].min, b[k].max) = (boxes[(k + 1) % last].min, boxes[(k + 1) % last].max);
+                }
+            }),
+        ),
+        (
+            "one number one f32 step off",
+            changed(&|b| b[2].max[1] = b[2].max[1].next_up()),
+        ),
+        (
+            "a free slot that keeps its old box",
+            changed(&|b| (b[last].min, b[last].max) = (boxes[0].min, boxes[0].max)),
+        ),
+        (
+            "the exact box in place of the enlarged one",
+            changed(&|b| (b[1].min, b[1].max) = outwards(&seen.shapes[1].tight)),
+        ),
+    ];
+    for (what, bytes) in &wrong {
+        assert!(
+            box_rule(bytes, &seen).is_err(),
+            "N-oracle: the rule accepts an image with this fault: {what}"
+        );
+    }
+    println!(
+        "AT-03-08 boxes, N-oracles: the rule accepts the reference model and rejects {:?}",
+        wrong.iter().map(|w| w.0).collect::<Vec<_>>()
+    );
+}
+
+// ---------------------------------------------------------------- the engine
+
+/// The state the edits start from.
+struct Run<'a> {
+    scene: &'a Scene,
+    book: Book,
+    assets: AssetTable,
+    caps: Capacities,
+    image: Vec<u8>,
+    hash: u64,
+    at: String,
+}
+
+impl<'a> Run<'a> {
+    /// Loads a changed image. It must be taken, its bytes kept, and the hash must be
+    /// another one than that of the state it was made from: the hash of these bytes.
+    fn load(&self, changed: &[u8], what: &str) -> EngineSubject<'a> {
+        let at = &self.at;
+        let loaded = World::read_image(changed, &self.assets, &self.caps)
+            .unwrap_or_else(|why| panic!("{at}, {what}: the loader refused it with {why:?}"));
+        assert!(
+            base::image_of(&loaded) == changed,
+            "{at}, {what}: the loader did not keep the bytes"
+        );
+        let hash = base::hash_of(&loaded);
+        assert_ne!(
+            hash, self.hash,
+            "{at}, {what}: the state hash did not change"
+        );
+        assert_eq!(
+            Ok(hash),
+            image::independent_hash(changed),
+            "{at}, {what}: the state hash is not the hash of sections 2 to 10"
+        );
+        EngineSubject {
+            scene: self.scene,
+            world: loaded,
+            book: self.book.clone(),
+        }
+    }
+
+    /// The image with one box in place of another.
+    fn with_box(&self, b: &ImageBox, to: &Box3) -> Vec<u8> {
+        let mut changed = self.image.clone();
+        for (i, x) in to.min.iter().chain(&to.max).enumerate() {
+            image::write_f32(&mut changed, b.at + 4 * i, *x as f32);
+        }
+        changed
+    }
+
+    /// The image must be refused with `BadImage` inside `bytes`.
+    fn refused(&self, changed: &[u8], bytes: std::ops::Range<usize>, what: &str) {
+        match World::read_image(changed, &self.assets, &self.caps) {
+            Err(PhysError::BadImage { offset }) => assert!(
+                bytes.contains(&(offset as usize)),
+                "{}, {what}: refused at byte {offset}, expected one of {bytes:?}",
+                self.at
+            ),
+            other => panic!(
+                "{}, {what}: expected BadImage, got {:?}",
+                self.at,
+                other.map(|_| "a world")
+            ),
+        }
+    }
+}
+
+/// One step of a loaded world under the pair rules of AT-04-01, from what it shows before
+/// the step. The boxes the engine lists must hold the shapes, whatever the image held.
+/// Returns the pair list and the number of pairs the exact boxes ask for with `shape`.
+fn step_by_the_rules(
+    subject: &mut EngineSubject,
+    shape: u32,
+    at: &str,
+) -> (Vec<(u32, u32)>, usize) {
+    let seen = subject.observe();
+    assert_eq!(seen.boxes.len(), seen.shapes.len(), "{at}: boxes listed");
+    for (s, (_, index, b)) in seen.shapes.iter().zip(&seen.boxes) {
+        assert!(
+            s.index == *index && b.is_finite() && b.contains(&s.reach),
+            "{at}: the box {b:?} listed for shape {index} does not hold the reach box {:?}",
+            s.reach
+        );
+    }
+    let needed = bp::required_pairs(&seen.shapes)
+        .iter()
+        .filter(|(a, b, _)| *a == shape || *b == shape)
+        .count();
+    let (pairs, reported) = subject.step();
+    if let Err(why) = bp::check_pairs(&seen, &pairs, reported) {
+        panic!("{at}: {why}");
+    }
+    (pairs, needed)
+}
+
+/// Whether `MATH.md` 5.3 lets the two shapes be a pair, the boxes aside.
+fn may_pair(a: &ShapeView, b: &ShapeView) -> bool {
+    a.body != b.body && a.enabled && b.enabled && (a.active || b.active)
+}
+
+/// How often each kind of edit was tried, so that no loop can have been empty.
+#[derive(Debug, Default)]
+struct Tried {
+    larger: usize,
+    paired_by_the_box: usize,
+    collapsed: usize,
+    collapsed_with_a_pair: usize,
+    moved: usize,
+    moved_with_a_pair: usize,
+    free_slots: usize,
+}
+
+/// Every edit for one shape. `seen` is the state before any edit.
+fn edit_one(run: &Run, b: &ImageBox, seen: &Observation, rng: &mut Rng, tried: &mut Tried) {
+    let k = seen
+        .shapes
+        .iter()
+        .position(|s| s.index == b.slot)
+        .expect("a shape in use");
+    let own = b.as_box();
+
+    // 1. One number changed alone, so that the box is larger: taken, and the engine's
+    // list has the new box, not one of its own making.
+    for i in 0..6 {
+        let mut to = own;
+        let by = rng.range(0.25, 2.0);
+        if i < 3 {
+            to.min[i] = f64::from((own.min[i] - by) as f32);
+        } else {
+            to.max[i - 3] = f64::from((own.max[i - 3] + by) as f32);
+        }
+        let what = format!("shape {}, box number {i} from {own:?} to {to:?}", b.slot);
+        let mut loaded = run.load(&run.with_box(b, &to), &what);
+        assert_eq!(
+            scene::enlarged_boxes(&loaded.world)[k].2,
+            to,
+            "{}, {what}: the box the engine lists after the load",
+            run.at
+        );
+        step_by_the_rules(&mut loaded, b.slot, &format!("{}, {what}", run.at));
+        tried.larger += 1;
+    }
+
+    // 2. The box grown until it covers the box of a shape it has no pair with. "The
+    // enlarged boxes overlap" is what makes a pair (`MATH.md` 5.3), so now there is one.
+    let other = (1..seen.shapes.len())
+        .map(|n| (k + n) % seen.shapes.len())
+        .find(|&j| may_pair(&seen.shapes[k], &seen.shapes[j]) && !own.overlaps(&seen.boxes[j].2));
+    if let Some(j) = other {
+        let to = own.join(&seen.boxes[j].2);
+        let what = format!(
+            "shape {}, box grown over shape {}",
+            b.slot, seen.shapes[j].index
+        );
+        let mut loaded = run.load(&run.with_box(b, &to), &what);
+        let at = format!("{}, {what}", run.at);
+        let (pairs, _) = step_by_the_rules(&mut loaded, b.slot, &at);
+        let (a, c) = (b.slot, seen.shapes[j].index);
+        assert!(
+            pairs.contains(&(a.min(c), a.max(c))),
+            "{at}: the enlarged boxes overlap and the pair is not in the list: the box of the \
+             image is not the box the broad-phase uses"
+        );
+        tried.paired_by_the_box += 1;
+    }
+
+    // 3. The box collapsed to its middle: it holds nothing. Taken, bytes kept, and no
+    // pair is missed.
+    let middle: V3 = std::array::from_fn(|i| f64::from((0.5 * (own.min[i] + own.max[i])) as f32));
+    let what = format!("shape {}, box collapsed to {middle:?}", b.slot);
+    let to = Box3 {
+        min: middle,
+        max: middle,
+    };
+    let mut loaded = run.load(&run.with_box(b, &to), &what);
+    let at = format!("{}, {what}", run.at);
+    let (_, needed) = step_by_the_rules(&mut loaded, b.slot, &at);
+    tried.collapsed += 1;
+    tried.collapsed_with_a_pair += usize::from(needed > 0);
+
+    // 4. The body moved onto another body, its boxes left behind. The same must hold.
+    let target = (1..seen.shapes.len())
+        .map(|n| (k + n) % seen.shapes.len())
+        .find(|&j| {
+            may_pair(&seen.shapes[k], &seen.shapes[j])
+                && !own.overlaps(&Box3 {
+                    min: seen.shapes[j].body_pos,
+                    max: seen.shapes[j].body_pos,
+                })
+        });
+    if let Some(j) = target {
+        let to = seen.shapes[j].body_pos;
+        let mut changed = run.image.clone();
+        let body = &p04::stored::read(&run.image).bodies[seen.shapes[k].body as usize];
+        for (i, x) in to.iter().enumerate() {
+            image::write_f32(&mut changed, body.position_at + 4 * i, *x as f32);
+        }
+        let what = format!("the body of shape {} moved to {to:?}, boxes left", b.slot);
+        let mut loaded = run.load(&changed, &what);
+        let at = format!("{}, {what}", run.at);
+        let (_, needed) = step_by_the_rules(&mut loaded, b.slot, &at);
+        tried.moved += 1;
+        tried.moved_with_a_pair += usize::from(needed > 0);
+    }
+
+    // 5. What is no box is refused: a number that is not finite, and a side turned round.
+    for i in 0..6 {
+        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
+            let mut changed = run.image.clone();
+            image::write_f32(&mut changed, b.at + 4 * i, bad);
+            let field = b.at + 12 * (i / 3);
+            let what = format!("shape {}, box number {i} = {bad}", b.slot);
+            run.refused(&changed, field..field + 12, &what);
+        }
+    }
+    for i in 0..3 {
+        let mut changed = run.image.clone();
+        image::write_f32(&mut changed, b.at + 4 * i, b.max[i].next_up());
+        let what = format!("shape {}, aabb_min[{i}] above aabb_max[{i}]", b.slot);
+        run.refused(&changed, b.at..b.at + BOX_LEN, &what);
+    }
+}
+
+// AT-03-08 for the enlarged boxes ("Changing only that field changes the hash" and "Restore
+// must give the same bits, or replay diverges"), in image format version 2.
+// For worlds of 10 and 100 shapes with commands between ticks, at every tenth tick and at
+// the end: the image holds the box of every shape in use at bytes 80 to 103 of its record,
+// the same bits as the engine lists and large enough for the shape, and zeros in a free
+// slot. Then, with the image changed:
+// - each of the six numbers alone, outwards: taken, bytes kept, another hash, and the
+//   broad-phase uses that box;
+// - a box that does not hold its shape, because the box or the body was changed: taken,
+//   bytes kept, and no pair is missed;
+// - NaN, infinity, `min` above `max`, or a box in a free slot: `BadImage` at the place.
+// Catches: an engine that leaves the boxes out of the image (format version 1: the engine
+// of Phase 3) and whose restored world then has other pairs than the one that went on; one
+// that makes the boxes anew when it loads; one that saves them and does not hash them; a
+// loader that refuses a state because a box is old; one that trusts an old box and loses a
+// contact.
+// Negative checks (N-oracle, before the engine is called): the rule accepts the reference
+// broad-phase's boxes and rejects eight wrong images; and the edits must have met shapes
+// that have pairs, or "no pair is missed" would say nothing.
+#[test]
+fn at_03_08_the_image_holds_the_enlarged_boxes() {
+    check_the_rule();
+
+    let shapes = image_schema()
+        .iter()
+        .find(|s| s.name == "shapes")
+        .expect("image_schema() has no section shapes");
+    let mut tried = Tried::default();
+    for seed in seeds() {
+        for (number, count) in SCENES {
+            let scene = Scene::random(seed, number, count);
+            let at = format!("seed {seed:#x}, {count} shapes at {} Hz", scene.rate_hz);
+            let (world, book) = scene.build(scene.pair_capacity());
+            // Before any broad-phase call: the bytes alone.
+            if let Err(why) = read_boxes(&base::image_of(&world)) {
+                panic!("{at}, before the first step: {why}");
+            }
+            for (name, offset) in [("aabb_min", BOX_AT), ("aabb_max", BOX_AT + 12)] {
+                let field = shapes.parts[0].fields.iter().find(|f| f.name == name);
+                assert!(
+                    field.is_some_and(|f| f.kind == FieldKind::Vec3 && f.offset as usize == offset)
+                        && shapes.parts[0].record_len as usize == RECORD,
+                    "image_schema() does not have shapes.{name} as a Vec3 at byte {offset} of \
+                     {RECORD}: {field:?}"
+                );
+            }
+            let mut subject = EngineSubject {
+                scene: &scene,
+                world,
+                book,
+            };
+            let hold = |subject: &EngineSubject, when: &str| {
+                let seen = subject.observe();
+                if let Err(why) = box_rule(&base::image_of(&subject.world), &seen) {
+                    panic!("{at}, {when}: {why}");
+                }
+                seen
+            };
+            hold(&subject, "before the first step");
+            for tick in 1..=TICKS {
+                subject.commands(tick);
+                if tick % 10 == 0 {
+                    hold(&subject, &format!("after the commands before tick {tick}"));
+                }
+                subject.step();
+                if tick % 10 == 0 {
+                    hold(&subject, &format!("after tick {tick}"));
+                }
+            }
+            // A slot that had a box and is free.
+            let gone = subject.book.bodies.swap_remove(0);
+            subject
+                .world
+                .destroy_body(gone.handle)
+                .expect("destroy_body refused a live body");
+            let seen = hold(&subject, "after a body was destroyed");
+
+            let image = base::image_of(&subject.world);
+            let run = Run {
+                scene: &scene,
+                book: subject.book.clone(),
+                assets: scene.asset_table(),
+                caps: subject.world.config().capacities,
+                hash: base::hash_of(&subject.world),
+                image,
+                at: at.clone(),
+            };
+            let boxes = read_boxes(&run.image).expect("read above");
+            let mut rng = Rng::new(seed, 0x3408 + number);
+            let used: Vec<&ImageBox> = boxes.iter().filter(|b| b.in_use).collect();
+            for b in used.iter().step_by(used.len().div_ceil(EDITED)) {
+                edit_one(&run, b, &seen, &mut rng, &mut tried);
+            }
+            for b in boxes.iter().filter(|b| !b.in_use) {
+                let mut changed = run.image.clone();
+                image::write_f32(&mut changed, b.at + 4 * rng.int(0, 5) as usize, 1.0);
+                let record = b.at - BOX_AT;
+                run.refused(
+                    &changed,
+                    record..record + RECORD,
+                    &format!("a box in the free slot {}", b.slot),
+                );
+                tried.free_slots += 1;
+            }
+        }
+    }
+    println!("AT-03-08 boxes: edits tried: {tried:?}");
+    assert!(
+        tried.larger > 0
+            && tried.paired_by_the_box > 0
+            && tried.collapsed_with_a_pair > 0
+            && tried.moved_with_a_pair > 0
+            && tried.free_slots > 0,
+        "N-oracle: one of the edits was never tried on a shape it can matter for: {tried:?}"
+    );
+}
diff --git a/acceptance/tests/p04_owed.rs b/acceptance/tests/p04_owed.rs
new file mode 100644
index 0000000..b31cab8
--- /dev/null
+++ b/acceptance/tests/p04_owed.rs
@@ -0,0 +1,1204 @@
+//! Locked tests that the Phase 3 gate review found missing (`docs/STATUS.md`, "For the
+//! Phase 4 plan run"; `docs/DECISIONS.md` D-039 and D-040: "New locked tests owed from
+//! Phase 3 go into Phase 4's test files (no unlock)").
+//!
+//! Their lines for `docs/spec/ACCEPTANCE.md` are proposed in
+//! `docs/research/BRIEF_CHANGES.md` BC-49 as AT-03-14 to AT-03-17. Each test here quotes
+//! the document that states its rule.
+//!
+//! **These tests pass before the Phase 4 build run**, because the code they hold in place
+//! is Phase 3's and exists. Each one therefore runs wrong models of its rule first, every
+//! time, and fails if its own pass rule lets one of them through.
+
+#[path = "support/p03.rs"]
+mod p03;
+
+use p03::image;
+use p03::mass;
+use p03::num::*;
+use p03::rigid::{self, OrientationLimits};
+use p03::rng::{Draw, Rng, seeds};
+use p03::scenes as base;
+use phys_math::{Mat3, Quat, Vec3};
+use phys_world::{
+    AssetId, BodyDesc, BodyHandle, BodyType, PhysError, RollbackSnapshot, ShapeDesc, ShapeHandle,
+    ShapeKind, World, image_schema,
+};
+
+// ---------------------------------------------------------------- AT-03-14, kinematic motion
+
+/// Cases for each seed and tick rate. The first cases take the corners of every range
+/// (`p03_rng::Draw`).
+const KINEMATIC_CASES: usize = 100;
+/// AT-04-01: "kinematic bodies at up to 20 m/s". From 1 m/s, so that in the shortest run
+/// the smallest damping below moves the wrong model out of the bound: `v c t^2 / 2` is
+/// 3 mm for 1 m/s, 0.1 per second and a quarter of a second, and the bound is below
+/// 0.2 mm there.
+const KINEMATIC_SPEED: (f64, f64) = (1.0, 20.0);
+/// AT-03-01's ranges: "g 1 to 20", "up to 4 s", positions from -10 to 10 m.
+const GRAVITY: (f64, f64) = (1.0, 20.0);
+const SECONDS: (f64, f64) = (0.25, 4.0);
+const START: f64 = 10.0;
+/// Damping per second and gravity scale of the kinematic body: values that would show.
+const DAMPING: (f64, f64) = (0.1, 2.0);
+const GRAVITY_SCALE: (f64, f64) = (0.5, 2.0);
+/// Angular speed in rad/s.
+const SPIN: (f64, f64) = (0.0, 10.0);
+/// AT-03-06's limits, which hold for a body that turns at a constant rate: "angle error
+/// at most (w h)^2 / 10 of the angle turned, plus 1e-4 rad; length within 1e-6".
+const TURN: OrientationLimits = OrientationLimits {
+    length: 1.0e-6,
+    angle_share: 0.1,
+    angle_floor: 1.0e-4,
+};
+
+/// One case. Every number is the exact `f64` of the `f32` the engine is given.
+#[derive(Clone, Copy, Debug)]
+struct KinematicCase {
+    g: f64,
+    gravity_scale: f64,
+    linear_damping: f64,
+    angular_damping: f64,
+    x0: V3,
+    q0: Q4,
+    v: V3,
+    w: V3,
+    seconds: f64,
+}
+
+fn r32(x: f64) -> f64 {
+    f64::from(x as f32)
+}
+
+fn r32v(v: V3) -> V3 {
+    [r32(v[0]), r32(v[1]), r32(v[2])]
+}
+
+fn bits(v: Vec3) -> [u32; 3] {
+    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
+}
+
+fn kinematic_case(d: &mut Draw) -> KinematicCase {
+    let g = r32(d.range(GRAVITY.0, GRAVITY.1));
+    let speed = d.log_range(KINEMATIC_SPEED.0, KINEMATIC_SPEED.1);
+    let spin = d.range(SPIN.0, SPIN.1);
+    let linear_damping = r32(d.log_range(DAMPING.0, DAMPING.1));
+    let angular_damping = r32(d.log_range(DAMPING.0, DAMPING.1));
+    let gravity_scale = r32(d.range(GRAVITY_SCALE.0, GRAVITY_SCALE.1));
+    let seconds = d.range(SECONDS.0, SECONDS.1);
+    let rng = d.rng();
+    // At the top of the speed range the velocity lies along one axis, so that the speed
+    // the engine is given is the whole 20 m/s and not a rounded direction times it.
+    let direction = if speed == KINEMATIC_SPEED.1 {
+        [0.0, rng.sign(), 0.0]
+    } else {
+        rng.unit_vec()
+    };
+    KinematicCase {
+        g,
+        gravity_scale,
+        linear_damping,
+        angular_damping,
+        x0: r32v([
+            rng.range(-START, START),
+            rng.range(-START, START),
+            rng.range(-START, START),
+        ]),
+        q0: q4_of(q4_to_f32(rng.quat())),
+        v: r32v(scale(direction, speed)),
+        w: r32v(scale(rng.unit_vec(), spin)),
+        seconds,
+    }
+}
+
+/// What can be wrong with a kinematic body's motion: the review's mutation M16 and its
+/// two halves.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+enum KinematicModel {
+    /// `x += h v`, nothing else (`MATH.md` 3.2; `ARCHITECTURE.md` 5).
+    Reference,
+    /// Gravity acts on it as on a dynamic body.
+    Gravity,
+    /// Its linear damping acts on it.
+    Damping,
+}
+
+/// The origin after every tick, stepped in `f32` the way the engine stores it.
+fn kinematic_model(
+    c: &KinematicCase,
+    h: f64,
+    substeps: u32,
+    ticks: u32,
+    model: KinematicModel,
+) -> Vec<V3> {
+    let (mut x, mut v) = (c.x0, c.v);
+    let mut out = Vec::new();
+    for _ in 0..ticks {
+        for _ in 0..substeps {
+            if model == KinematicModel::Gravity {
+                v[1] = r32(v[1] - h * c.g * c.gravity_scale);
+            }
+            if model == KinematicModel::Damping {
+                v = r32v(scale(v, 1.0 / (1.0 + h * c.linear_damping)));
+            }
+            x = r32v(add(x, scale(v, h)));
+        }
+        out.push(x);
+    }
+    out
+}
+
+/// The bound of a kinematic body's position after `n` substeps, for one coordinate whose
+/// largest size on the path so far is `largest`: AT-03-01's bound, `(N + 1) ulp(Xmax) +
+/// h N^2 ulp(Vmax)`, without its second term. Reason: that term is the rounding of the
+/// velocity in every kick, and a kinematic body's velocity is never written; what is left
+/// is one rounding of the position in every substep, half a gap each.
+fn kinematic_bound(n: u64, largest: f64) -> f64 {
+    (n as f64 + 1.0) * ulp32(largest)
+}
+
+/// The pass rule: after every tick the origin is at `x0 + v t` within the bound, on every
+/// axis. The engine's path and every model's path go through this one function.
+fn kinematic_rule(c: &KinematicCase, h: f64, substeps: u32, path: &[V3]) -> Result<(), String> {
+    let mut largest = [c.x0[0].abs(), c.x0[1].abs(), c.x0[2].abs()];
+    for (k, x) in path.iter().enumerate() {
+        let n = (k as u64 + 1) * u64::from(substeps);
+        let exact = add(c.x0, scale(c.v, n as f64 * h));
+        for i in 0..3 {
+            largest[i] = largest[i].max(exact[i].abs());
+            let bound = kinematic_bound(n, largest[i]);
+            if !within((x[i] - exact[i]).abs(), bound) {
+                return Err(format!(
+                    "tick {}: coordinate {i} is {}, x0 + v t is {}, off by {:e} m, bound {:e} m",
+                    k + 1,
+                    x[i],
+                    exact[i],
+                    (x[i] - exact[i]).abs(),
+                    bound
+                ));
+            }
+        }
+    }
+    Ok(())
+}
+
+// AT-03-14 (proposed, BC-49): "A kinematic body is at `x0 + v t` after `t` seconds, within
+// AT-03-01's bound; its velocity is unchanged; gravity is on and a damping is set, and
+// neither acts on it. A static body in the same scene does not move." (`docs/STATUS.md`,
+// the Phase 3 gate review's finding m1.)
+// Catches: gravity on a kinematic body, damping on a kinematic body (the review's
+// mutation M16, which passed all 31 locked tests), a kinematic body that is not moved at
+// all, a velocity that is rounded or rewritten by the step, a static body that drifts.
+// Negative checks (N-oracle): a model with gravity on the kinematic body and a model with
+// its damping must each be rejected by the same rule, in every case.
+#[test]
+fn at_03_14_kinematic_motion() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0314);
+        for case_number in 0..KINEMATIC_CASES {
+            let case = kinematic_case(&mut Draw::new(&mut rng, case_number));
+            for rate in base::DEFAULT_RATES_HZ {
+                let at = format!("seed {seed:#x}, case {case_number}, {rate} Hz: {case:?}");
+                let ticks = ((case.seconds * f64::from(rate)).round() as u32).max(1);
+                let mut world = base::new_world(&base::config(
+                    base::tick_nanos(rate),
+                    None,
+                    [0.0, -case.g, 0.0],
+                    base::capacities(4, 4, 1),
+                ));
+                let (h, substeps) = (base::h_of(&world), world.config().substeps);
+
+                // The rule on the models, before the engine is asked anything.
+                let reference =
+                    kinematic_model(&case, h, substeps, ticks, KinematicModel::Reference);
+                if let Err(why) = kinematic_rule(&case, h, substeps, &reference) {
+                    panic!(
+                        "{at}: the rule rejects the reference model, so the bound cannot be met: {why}"
+                    );
+                }
+                for wrong in [KinematicModel::Gravity, KinematicModel::Damping] {
+                    let path = kinematic_model(&case, h, substeps, ticks, wrong);
+                    assert!(
+                        kinematic_rule(&case, h, substeps, &path).is_err(),
+                        "N-oracle, {at}: the rule accepts the model {wrong:?}"
+                    );
+                }
+
+                let shape = base::default_shape();
+                let make = |world: &mut World, body_type: BodyType, position: V3| {
+                    let body = world
+                        .create_body(&BodyDesc {
+                            body_type,
+                            position: base::vec3(position),
+                            rotation: base::quat(case.q0),
+                            linear_velocity: base::vec3(case.v),
+                            angular_velocity: base::vec3(case.w),
+                            gravity_scale: case.gravity_scale as f32,
+                            linear_damping: case.linear_damping as f32,
+                            angular_damping: case.angular_damping as f32,
+                            ..BodyDesc::default()
+                        })
+                        .expect("create_body refused a valid body");
+                    world
+                        .create_shape(body, &shape)
+                        .expect("create_shape refused a valid shape");
+                    body
+                };
+                let kinematic = make(&mut world, BodyType::Kinematic, case.x0);
+                let fixed = make(&mut world, BodyType::Static, add(case.x0, [3.0, 0.0, 0.0]));
+                // A dynamic body at rest with no damping: the witness that gravity is on.
+                // (With the kinematic body's own settings it would not do: at the top of
+                // every range, 20 m/s downwards is exactly the speed at which a damping of
+                // 2 per second balances a gravity of 40 m/s^2.)
+                let witness = world
+                    .create_body(&BodyDesc {
+                        position: base::vec3(add(case.x0, [-3.0, 0.0, 0.0])),
+                        ..BodyDesc::default()
+                    })
+                    .expect("create_body refused a valid body");
+                world
+                    .create_shape(witness, &shape)
+                    .expect("create_shape refused a valid shape");
+
+                let start = world.body_state(kinematic).expect("body_state");
+                assert_eq!(
+                    (
+                        bits(start.position),
+                        bits(start.linear_velocity),
+                        bits(start.angular_velocity)
+                    ),
+                    (
+                        bits(base::vec3(case.x0)),
+                        bits(base::vec3(case.v)),
+                        bits(base::vec3(case.w))
+                    ),
+                    "{at}: the kinematic body does not start with the state it was given"
+                );
+                let fixed_start = world.body_state(fixed).expect("body_state");
+                assert_eq!(
+                    bits(fixed_start.position),
+                    bits(base::vec3(add(case.x0, [3.0, 0.0, 0.0]))),
+                    "{at}: the static body is not where it was put"
+                );
+                let witness_start = world.body_state(witness).expect("body_state");
+
+                let (mut path, mut turns) = (Vec::new(), Vec::new());
+                for tick in 1..=ticks {
+                    world.step().expect("World::step failed on a valid world");
+                    let now = world.body_state(kinematic).expect("body_state");
+                    assert_eq!(
+                        (bits(now.linear_velocity), bits(now.angular_velocity)),
+                        (bits(start.linear_velocity), bits(start.angular_velocity)),
+                        "{at}: tick {tick}: the velocity of the kinematic body changed; it was {:?} and {:?}",
+                        start.linear_velocity,
+                        start.angular_velocity
+                    );
+                    path.push(base::v3(now.position));
+                    turns.push(base::q4(now.rotation));
+                    assert_eq!(
+                        world.body_state(fixed).expect("body_state"),
+                        fixed_start,
+                        "{at}: tick {tick}: the static body changed"
+                    );
+                }
+                if let Err(why) = kinematic_rule(&case, h, substeps, &path) {
+                    panic!("{at}: {why}");
+                }
+                if let Err(why) =
+                    rigid::orientation_rule(case.w, h, substeps, case.q0, &turns, &TURN)
+                {
+                    panic!("{at}: the rotation of the kinematic body: {why}");
+                }
+                // Gravity was on in this world: the dynamic body beside it was pulled.
+                let witness_end = world.body_state(witness).expect("body_state");
+                assert_ne!(
+                    witness_end.linear_velocity.y.to_bits(),
+                    witness_start.linear_velocity.y.to_bits(),
+                    "{at}: the dynamic body at rest beside the kinematic one kept its velocity, so the scene had no \
+                     gravity"
+                );
+            }
+        }
+        println!(
+            "AT-03-14: seed {seed:#x}: {KINEMATIC_CASES} cases at {:?} Hz; the reference model passes, gravity and \
+             damping on the kinematic body are each rejected in every case",
+            base::DEFAULT_RATES_HZ
+        );
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-15, sums in f64
+
+/// Cases for each seed and helper.
+const SUM_CASES: usize = 2000;
+/// Of the cases whose big products cancel, the share in which a sum in `f32` must give
+/// another result than the exact one, or the cases could not tell the two rules apart.
+/// Reason for one in four: the products of such a case have 23 to 26 bits, so about half
+/// of them lose a bit in `f32`, and the lost bits rarely cancel.
+const SUM_SHARE: f64 = 0.25;
+
+/// Two rows of small whole numbers whose products with each other nearly cancel:
+/// `x[0] * y[0]` and `x[1] * y[1]` are near `2^24` with opposite signs, and the other
+/// products are small. Each number has at most 13 bits, so each product is exact in `f64`
+/// and so is any sum of them.
+fn cancelling_rows<const N: usize>(rng: &mut Rng) -> ([i64; N], [i64; N]) {
+    let big = |rng: &mut Rng| rng.sign() as i64 * rng.int(1 << 11, (1 << 13) - 1);
+    let (mut x, mut y) = ([0i64; N], [0i64; N]);
+    x[0] = big(rng);
+    y[0] = big(rng);
+    x[1] = -x[0] + rng.int(-3, 3);
+    y[1] = y[0] + rng.int(-3, 3);
+    for k in 2..N {
+        x[k] = rng.int(-16, 16);
+        y[k] = rng.int(-16, 16);
+    }
+    // The cancelling pair is not always in the first two places.
+    let turn = rng.int(0, N as i64 - 1) as usize;
+    x.rotate_left(turn);
+    y.rotate_left(turn);
+    (x, y)
+}
+
+/// Rows with no plan: every number up to 13 bits. The sum of the products is then a
+/// whole number of up to 28 bits, which an `f32` cannot always hold: the result is the
+/// exact sum rounded once.
+fn plain_rows<const N: usize>(rng: &mut Rng) -> ([i64; N], [i64; N]) {
+    let any = |rng: &mut Rng| rng.int(-(1 << 13) + 1, (1 << 13) - 1);
+    (
+        std::array::from_fn(|_| any(rng)),
+        std::array::from_fn(|_| any(rng)),
+    )
+}
+
+fn rows<const N: usize>(rng: &mut Rng, case: usize) -> ([i64; N], [i64; N], bool) {
+    if case % 4 == 3 {
+        let (x, y) = plain_rows(rng);
+        (x, y, false)
+    } else {
+        let (x, y) = cancelling_rows(rng);
+        (x, y, true)
+    }
+}
+
+/// A whole number times `2^e` as an `f32`. Exact: the number has at most 13 bits.
+fn scaled(n: i64, e: i32) -> f32 {
+    (n as f64 * pow2(e)) as f32
+}
+
+/// The exact value of a whole number times `2^e`, rounded once to `f32`. The whole number
+/// is below `2^53`, so the `f64` is exact and the cast is the one rounding.
+fn once(n: i64, e: i32) -> f32 {
+    (n as f64 * pow2(e)) as f32
+}
+
+fn dot_i(x: &[i64], y: &[i64]) -> i64 {
+    x.iter().zip(y).map(|(a, b)| a * b).sum()
+}
+
+/// What a helper returned, what the exact rule gives, and what the same formula gives
+/// with every product and sum in `f32`.
+struct SumCount {
+    name: &'static str,
+    cancelling: usize,
+    told_apart: usize,
+}
+
+impl SumCount {
+    fn check(
+        &mut self,
+        at: &str,
+        cancelling: bool,
+        engine: &[f32],
+        exact: &[f32],
+        plain_f32: &[f32],
+    ) {
+        // Bit for bit, but for the sign of a zero: the exact sum is worked out in whole
+        // numbers, which have one zero, and no document gives a sum of products a sign
+        // when it is exactly zero.
+        let same = |a: &[f32], b: &[f32]| {
+            a.iter()
+                .zip(b)
+                .all(|(x, y)| x.to_bits() == y.to_bits() || (*x == 0.0 && *y == 0.0))
+        };
+        assert!(
+            same(engine, exact),
+            "{}: {at}: the engine gives {engine:?}; the exact sum of the products, rounded once, is {exact:?} \
+             (a sum in f32 gives {plain_f32:?})",
+            self.name
+        );
+        if cancelling {
+            self.cancelling += 1;
+            self.told_apart += usize::from(!same(plain_f32, exact));
+        }
+    }
+
+    fn finish(&self, seed: u64) {
+        assert!(
+            self.told_apart as f64 >= SUM_SHARE * self.cancelling as f64,
+            "N-oracle, {}: seed {seed:#x}: a sum in f32 differs from the exact result in only {} of {} cancelling \
+             cases; the cases cannot tell the rule from the plain formula",
+            self.name,
+            self.told_apart,
+            self.cancelling
+        );
+        println!(
+            "AT-03-15 {}: seed {seed:#x}: the engine is exact in all cases; a sum in f32 is wrong in {} of the {} \
+             cases made to show it",
+            self.name, self.told_apart, self.cancelling
+        );
+    }
+}
+
+// AT-03-15 (proposed, BC-49): `docs/DECISIONS.md` D-033, point 10 d: "Sums of products are
+// computed in `f64` and rounded once (quaternion and matrix products, `dot`, `cross`,
+// `rotate`)." The inputs are whole numbers times a power of two, so every product and
+// every sum is exact in `f64` and the expected value needs no tolerance.
+// Catches: `dot`, `cross`, `length`, `Mat3 * Vec3` or `Quat * Quat` summed in `f32` (the
+// review's mutation M08b passed all 31 locked tests: AT-03-03 measures in gaps of the
+// largest term, and these sums cancel far below it).
+// Not covered: `Quat::rotate` and `Quat::to_mat3`, whose results are not one sum of
+// products of the inputs; AT-03-03 holds them to its own bound.
+// Negative check (N-oracle): the same formulas with every product and sum in `f32` must
+// give another result in at least a quarter of the cancelling cases.
+#[test]
+fn at_03_15_sums_of_products_are_rounded_once() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0315);
+        let count = |name| SumCount {
+            name,
+            cancelling: 0,
+            told_apart: 0,
+        };
+        let (mut dots, mut crosses, mut lengths, mut products, mut hamiltons) = (
+            count("Vec3::dot"),
+            count("Vec3::cross"),
+            count("Vec3::length"),
+            count("Mat3 * Vec3"),
+            count("Quat * Quat"),
+        );
+        for case in 0..SUM_CASES {
+            let (ea, eb) = (rng.int(-20, 20) as i32, rng.int(-20, 20) as i32);
+            let v3 =
+                |n: &[i64], e: i32| Vec3::new(scaled(n[0], e), scaled(n[1], e), scaled(n[2], e));
+
+            // dot: three products.
+            let (x, y, cancelling) = rows::<3>(&mut rng, case);
+            let (a, b) = (v3(&x, ea), v3(&y, eb));
+            dots.check(
+                &format!("seed {seed:#x}, case {case}: {a:?} . {b:?}"),
+                cancelling,
+                &[a.dot(b)],
+                &[once(dot_i(&x, &y), ea + eb)],
+                &[(a.x * b.x + a.y * b.y) + a.z * b.z],
+            );
+
+            // cross: a_y b_z - a_z b_y nearly cancels when (a_y, a_z) and (b_y, b_z) are
+            // nearly parallel; the other two parts are plain differences of two products.
+            let (p, q, cancelling) = rows::<2>(&mut rng, case);
+            let (free_a, free_b) = (rng.int(-4095, 4095), rng.int(-4095, 4095));
+            // (a_y, a_z) = (p0, -p1) and (b_y, b_z) = (q1, q0): a_y b_z - a_z b_y = p0 q0 + p1 q1.
+            let (xa, xb) = ([free_a, p[0], -p[1]], [free_b, q[1], q[0]]);
+            let (a, b) = (v3(&xa, ea), v3(&xb, eb));
+            let exact = [
+                xa[1] * xb[2] - xa[2] * xb[1],
+                xa[2] * xb[0] - xa[0] * xb[2],
+                xa[0] * xb[1] - xa[1] * xb[0],
+            ];
+            let got = a.cross(b);
+            crosses.check(
+                &format!("seed {seed:#x}, case {case}: {a:?} x {b:?}"),
+                cancelling,
+                &[got.x, got.y, got.z],
+                &[
+                    once(exact[0], ea + eb),
+                    once(exact[1], ea + eb),
+                    once(exact[2], ea + eb),
+                ],
+                &[
+                    a.y * b.z - a.z * b.y,
+                    a.z * b.x - a.x * b.z,
+                    a.x * b.y - a.y * b.x,
+                ],
+            );
+
+            // length: a whole-number vector whose length is a whole number (the identity
+            // of Lebesgue: (m^2+n^2-p^2-q^2)^2 + (2(mq+np))^2 + (2(nq-mp))^2 =
+            // (m^2+n^2+p^2+q^2)^2). The squares have up to 28 bits; the length has 14.
+            // A sum of squares does not cancel, and the root hides a lost bit. What the
+            // rule gives `length` is its range: "the squares are summed in `f64`, where
+            // they cannot overflow for any finite `f32`" (`phys_math`), nor vanish. So the
+            // vector is scaled by `2^-110` to `2^100`: in `f32` the squares of the large
+            // ones are infinite and those of the small ones are zero.
+            let ea = rng.int(-110, 100) as i32;
+            let [m, n, p, q]: [i64; 4] = std::array::from_fn(|_| rng.int(1, 63));
+            let parts = [
+                m * m + n * n - p * p - q * q,
+                2 * (m * q + n * p),
+                2 * (n * q - m * p),
+            ];
+            let whole = m * m + n * n + p * p + q * q;
+            assert_eq!(
+                dot_i(&parts, &parts),
+                whole * whole,
+                "the test's own identity"
+            );
+            let a = v3(&parts, ea);
+            lengths.check(
+                &format!("seed {seed:#x}, case {case}: |{a:?}|"),
+                true,
+                &[a.length()],
+                &[once(whole, ea)],
+                &[((a.x * a.x + a.y * a.y) + a.z * a.z).sqrt()],
+            );
+
+            // Mat3 * Vec3: three rows against one vector. Each row is made to cancel
+            // against the vector where the case says so.
+            let (first, v, cancelling) = rows::<3>(&mut rng, case);
+            let mut matrix = [first, [0; 3], [0; 3]];
+            for row in matrix.iter_mut().skip(1) {
+                // Another row that cancels against the same vector: a multiple of the
+                // first with one small change. Whole numbers of at most 15 bits.
+                let k = rng.int(-3, 3);
+                *row = [first[0] * k, first[1] * k, first[2] * k + rng.int(-8, 8)];
+            }
+            let column = |j: usize| v3(&[matrix[0][j], matrix[1][j], matrix[2][j]], ea);
+            let m3 = Mat3 {
+                cols: [column(0), column(1), column(2)],
+            };
+            let vector = v3(&v, eb);
+            let got = m3.mul_vec3(vector);
+            let entry = |i: usize, j: usize| scaled(matrix[i][j], ea);
+            let plain = |i: usize| {
+                (entry(i, 0) * vector.x + entry(i, 1) * vector.y) + entry(i, 2) * vector.z
+            };
+            products.check(
+                &format!("seed {seed:#x}, case {case}: {m3:?} * {vector:?}"),
+                cancelling,
+                &[got.x, got.y, got.z],
+                &[
+                    once(dot_i(&matrix[0], &v), ea + eb),
+                    once(dot_i(&matrix[1], &v), ea + eb),
+                    once(dot_i(&matrix[2], &v), ea + eb),
+                ],
+                &[plain(0), plain(1), plain(2)],
+            );
+
+            // Quat * Quat, the Hamilton product: four products in each part. The `w` part
+            // is p_w q_w - p_x q_x - p_y q_y - p_z q_z, which the rows make cancel.
+            let (x, y, cancelling) = rows::<4>(&mut rng, case);
+            // p = (x, y, z, w) = (-x[1], -x[2], -x[3], x[0]) and q = (y[1], y[2], y[3], y[0]).
+            let (pi, qi) = ([-x[1], -x[2], -x[3], x[0]], [y[1], y[2], y[3], y[0]]);
+            let quat = |n: &[i64; 4], e: i32| Quat {
+                x: scaled(n[0], e),
+                y: scaled(n[1], e),
+                z: scaled(n[2], e),
+                w: scaled(n[3], e),
+            };
+            let (p, q) = (quat(&pi, ea), quat(&qi, eb));
+            let exact = [
+                pi[3] * qi[0] + pi[0] * qi[3] + pi[1] * qi[2] - pi[2] * qi[1],
+                pi[3] * qi[1] - pi[0] * qi[2] + pi[1] * qi[3] + pi[2] * qi[0],
+                pi[3] * qi[2] + pi[0] * qi[1] - pi[1] * qi[0] + pi[2] * qi[3],
+                pi[3] * qi[3] - pi[0] * qi[0] - pi[1] * qi[1] - pi[2] * qi[2],
+            ];
+            let got = p * q;
+            hamiltons.check(
+                &format!("seed {seed:#x}, case {case}: {p:?} * {q:?}"),
+                cancelling,
+                &[got.x, got.y, got.z, got.w],
+                &[
+                    once(exact[0], ea + eb),
+                    once(exact[1], ea + eb),
+                    once(exact[2], ea + eb),
+                    once(exact[3], ea + eb),
+                ],
+                &[
+                    ((p.w * q.x + p.x * q.w) + p.y * q.z) - p.z * q.y,
+                    ((p.w * q.y - p.x * q.z) + p.y * q.w) + p.z * q.x,
+                    ((p.w * q.z + p.x * q.y) - p.y * q.x) + p.z * q.w,
+                    ((p.w * q.w - p.x * q.x) - p.y * q.y) - p.z * q.z,
+                ],
+            );
+        }
+        for counted in [&dots, &crosses, &lengths, &products, &hamiltons] {
+            counted.finish(seed);
+        }
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-16, free lists
+
+/// Creates and destroys of one plan.
+const SLOT_STEPS: usize = 600;
+const SLOT_ROOM: u32 = 24;
+
+/// The slots of one kind as `docs/spec/ARCHITECTURE.md` 3 describes them: "Destroying an
+/// object bumps the slot's generation and pushes the index on that kind's free list (last
+/// in, first out). Creating pops the free list, or takes the next unused index."
+/// "Generation 0 is never issued."
+#[derive(Clone, Debug)]
+struct SlotModel {
+    generations: Vec<u32>,
+    free: Vec<u32>,
+    /// The wrong model: the slot that was freed first is used first.
+    first_in_first_out: bool,
+}
+
+impl SlotModel {
+    fn new(first_in_first_out: bool) -> SlotModel {
+        SlotModel {
+            generations: Vec::new(),
+            free: Vec::new(),
+            first_in_first_out,
+        }
+    }
+
+    /// The index and generation of the next object.
+    fn create(&mut self) -> (u32, u32) {
+        let index = if self.free.is_empty() {
+            self.generations.push(1);
+            self.generations.len() as u32 - 1
+        } else if self.first_in_first_out {
+            self.free.remove(0)
+        } else {
+            self.free.pop().expect("a free slot")
+        };
+        (index, self.generations[index as usize])
+    }
+
+    fn destroy(&mut self, index: u32) {
+        self.generations[index as usize] += 1;
+        self.free.push(index);
+    }
+}
+
+/// One live body of the plan: its handle and its shape, if it has one.
+#[derive(Clone, Copy, Debug)]
+struct Held {
+    body: BodyHandle,
+    shape: Option<ShapeHandle>,
+}
+
+/// The models of the two kinds, and what the host holds: restored together.
+#[derive(Clone, Debug)]
+struct SlotBook {
+    bodies: SlotModel,
+    shapes: SlotModel,
+    held: Vec<Held>,
+}
+
+/// Runs one plan of creates and destroys on a world and on the models of its two free
+/// lists. Every body has one shape or none, so that no step frees two slots of a kind at
+/// once (the order of those is not written anywhere). At two ticks of the plan the world
+/// is saved and later restored, and the models with it: "The free lists and generations
+/// are in the snapshot."
+///
+/// Returns the handles created, as `(kind, index, generation)`, or the first step at which
+/// the world and the model disagree.
+fn slot_plan(seed: u64, first_in_first_out: bool) -> Result<Vec<(u8, u32, u32)>, String> {
+    let mut rng = Rng::new(seed, 0x0316);
+    let mut world = base::new_world(&base::config(
+        base::tick_nanos(60),
+        None,
+        [0.0; 3],
+        base::capacities(SLOT_ROOM, SLOT_ROOM, 1),
+    ));
+    let mut book = SlotBook {
+        bodies: SlotModel::new(first_in_first_out),
+        shapes: SlotModel::new(first_in_first_out),
+        held: Vec::new(),
+    };
+    let mut saved: Option<(RollbackSnapshot, SlotBook, usize)> = None;
+    let mut created = Vec::new();
+    let shape = base::default_shape();
+    for step in 0..SLOT_STEPS {
+        let check = |kind: u8, got: (u32, u32), want: (u32, u32)| {
+            if got == want {
+                Ok(())
+            } else {
+                Err(format!(
+                    "step {step}: the new {} has index {} and generation {}; the model has index {} and \
+                     generation {}",
+                    if kind == 0 { "body" } else { "shape" },
+                    got.0,
+                    got.1,
+                    want.0,
+                    want.1
+                ))
+            }
+        };
+        let roll = rng.int(0, 99);
+        let pick = |rng: &mut Rng, held: &[Held]| rng.int(0, held.len() as i64 - 1) as usize;
+        match roll {
+            // A new body, with a shape two times in three.
+            0..=39 if (book.held.len() as u32) < SLOT_ROOM => {
+                let body = world
+                    .create_body(&BodyDesc::default())
+                    .expect("create_body refused a valid body");
+                let got = (body.index(), body.generation());
+                created.push((0, got.0, got.1));
+                check(0, got, book.bodies.create())?;
+                let mut held = Held { body, shape: None };
+                if rng.int(0, 2) > 0 {
+                    let handle = world
+                        .create_shape(body, &shape)
+                        .expect("create_shape refused a valid shape");
+                    let got = (handle.index(), handle.generation());
+                    created.push((1, got.0, got.1));
+                    check(1, got, book.shapes.create())?;
+                    held.shape = Some(handle);
+                }
+                book.held.push(held);
+            }
+            // A body goes, with its one shape if it has one.
+            40..=69 if !book.held.is_empty() => {
+                let k = pick(&mut rng, &book.held);
+                let gone = book.held.swap_remove(k);
+                world
+                    .destroy_body(gone.body)
+                    .expect("destroy_body refused a live body");
+                book.bodies.destroy(gone.body.index());
+                if let Some(shape) = gone.shape {
+                    book.shapes.destroy(shape.index());
+                }
+            }
+            // A shape goes, or a body without one gets one.
+            70..=89 if !book.held.is_empty() => {
+                let k = pick(&mut rng, &book.held);
+                match book.held[k].shape.take() {
+                    Some(gone) => {
+                        world
+                            .destroy_shape(gone)
+                            .expect("destroy_shape refused a live shape");
+                        book.shapes.destroy(gone.index());
+                    }
+                    None => {
+                        let handle = world
+                            .create_shape(book.held[k].body, &shape)
+                            .expect("create_shape refused a valid shape");
+                        let got = (handle.index(), handle.generation());
+                        created.push((1, got.0, got.1));
+                        check(1, got, book.shapes.create())?;
+                        book.held[k].shape = Some(handle);
+                    }
+                }
+            }
+            // Save, or go back to the save: the free lists come back with the state.
+            90..=94 => {
+                let mut snapshot = RollbackSnapshot::new();
+                world.save_rollback(&mut snapshot).expect("save_rollback");
+                saved = Some((snapshot, book.clone(), step));
+            }
+            95..=99 => {
+                if let Some((snapshot, then, _)) = &saved {
+                    world.restore_rollback(snapshot).expect("restore_rollback");
+                    book = then.clone();
+                }
+            }
+            _ => {}
+        }
+    }
+    Ok(created)
+}
+
+// AT-03-16 (proposed, BC-49): `docs/spec/ARCHITECTURE.md` 3: "Destroying an object bumps
+// the slot's generation and pushes the index on that kind's free list (last in, first
+// out). Creating pops the free list, or takes the next unused index." "The free lists and
+// generations are in the snapshot."
+// Catches: a free list used first in, first out (the review's mutation M13, which passed
+// all 31 locked tests), a lowest-free-index rule, a generation that is not bumped, a free
+// list that a restore does not bring back.
+// Negative check (N-oracle): on the same plan a first-in-first-out model must disagree
+// with the engine at some step, or the plan could not tell the two apart.
+#[test]
+fn at_03_16_free_lists_are_stacks() {
+    for seed in seeds() {
+        let created = match slot_plan(seed, false) {
+            Ok(created) => created,
+            Err(why) => panic!("seed {seed:#x}: {why}"),
+        };
+        let reused = created.iter().filter(|c| c.2 > 1).count();
+        assert!(
+            reused >= 50,
+            "seed {seed:#x}: only {reused} of {} handles reuse a slot; the plan does not exercise the free lists",
+            created.len()
+        );
+        let wrong = slot_plan(seed, true);
+        assert!(
+            wrong.is_err(),
+            "N-oracle, seed {seed:#x}: a first-in-first-out model of the free lists agrees with the engine on the \
+             whole plan"
+        );
+        println!(
+            "AT-03-16: seed {seed:#x}: {} handles, {reused} of them in a reused slot, all as the stack model says; \
+             the first-in-first-out model fails: {}",
+            created.len(),
+            wrong.expect_err("checked above")
+        );
+    }
+}
+
+// ---------------------------------------------------------------- AT-03-17, the rules of D-039
+
+/// Cases for each seed and rule (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
+const D039_CASES: usize = 100;
+
+fn register(world: &mut World, id: AssetId, points: &[V3]) -> phys_world::AssetHash {
+    let points: Vec<Vec3> = points.iter().map(|p| base::vec3(*p)).collect();
+    world
+        .register_hull(id, &points)
+        .expect("register_hull refused a valid hull")
+}
+
+fn hull_points(d: &mut Draw) -> Vec<V3> {
+    match mass::gen_hull(d, 0.0) {
+        mass::Geom::Hull { points } => points,
+        other => panic!("gen_hull gave {other:?}"),
+    }
+}
+
+/// One of the three calls that push a body, with the vector it is given.
+type Push<'a> = &'a dyn Fn(&mut World, Vec3) -> Result<(), PhysError>;
+
+fn hull_shape(asset: AssetId) -> ShapeDesc {
+    ShapeDesc {
+        kind: ShapeKind::Hull { asset },
+        ..base::default_shape()
+    }
+}
+
+// AT-03-17, part 1 (proposed, BC-49): `docs/DECISIONS.md` D-039: "A restore gives back
+// exactly the saved state, the asset table included: an asset registered after the save
+// is removed", "so the state hash after a restore is the hash at the save".
+// Catches: a restore that keeps a later asset (the hash then differs from a peer's that
+// never registered it), one that keeps its slot in use, one that forgets an asset of the
+// save.
+// Negative check (N-oracle): the image taken with the later asset registered must differ
+// from the saved image and hash differently, or "the hash is the saved one" would say
+// nothing about the asset table.
+#[test]
+fn at_03_17_restore_removes_later_assets() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0317);
+        for case in 0..D039_CASES {
+            let at = format!("seed {seed:#x}, case {case}");
+            let mut d = Draw::new(&mut rng, case);
+            let (first, later) = (hull_points(&mut d), hull_points(&mut d));
+            let (first_id, later_id) = (d.rng().next_u64() | 1, d.rng().next_u64() & !1);
+            let ticks_before = d.rng().int(0, 5);
+            // Room for exactly two assets: the later one fills the table.
+            let mut world = base::new_world(&base::config(
+                base::tick_nanos(60),
+                None,
+                [0.0, -9.81, 0.0],
+                base::capacities(8, 8, 2),
+            ));
+            register(&mut world, first_id, &first);
+            let body = world
+                .create_body(&BodyDesc::default())
+                .expect("create_body refused a valid body");
+            world
+                .create_shape(body, &hull_shape(first_id))
+                .expect("create_shape refused a registered hull");
+            for _ in 0..ticks_before {
+                world.step().expect("World::step failed on a valid world");
+            }
+            let mut snapshot = RollbackSnapshot::new();
+            world.save_rollback(&mut snapshot).expect("save_rollback");
+            let (saved_image, saved_hash) = (base::image_of(&world), base::hash_of(&world));
+
+            let later_hash = register(&mut world, later_id, &later);
+            let with_later = base::image_of(&world);
+            assert!(
+                with_later != saved_image && base::hash_of(&world) != saved_hash,
+                "N-oracle, {at}: an asset registered after the save changes neither the image nor the hash, so \
+                 the hash cannot show whether a restore removes it"
+            );
+            // The later asset is used, and time passes, before the host goes back.
+            let other = world
+                .create_body(&BodyDesc::default())
+                .expect("create_body refused a valid body");
+            world
+                .create_shape(other, &hull_shape(later_id))
+                .expect("create_shape refused a registered hull");
+            world.step().expect("World::step failed on a valid world");
+
+            world.restore_rollback(&snapshot).expect("restore_rollback");
+            assert_eq!(
+                base::hash_of(&world),
+                saved_hash,
+                "{at}: the state hash after the restore is not the hash at the save"
+            );
+            assert!(
+                base::image_of(&world) == saved_image,
+                "{at}: the image after the restore is not the image at the save"
+            );
+            // The asset is gone: a hull shape that names it is refused, and nothing changes.
+            assert_eq!(
+                world.create_shape(body, &hull_shape(later_id)),
+                Err(PhysError::AssetMissing),
+                "{at}: a hull shape of the asset registered after the save, after the restore"
+            );
+            assert!(
+                base::image_of(&world) == saved_image,
+                "{at}: the refused shape changed the world"
+            );
+            // Its slot is free again: the host registers it once more and uses it.
+            assert_eq!(
+                register(&mut world, later_id, &later),
+                later_hash,
+                "{at}: the asset registered again has another content hash"
+            );
+            world
+                .create_shape(body, &hull_shape(later_id))
+                .expect("create_shape refused an asset registered again after the restore");
+            // And the asset of the save is still there.
+            world
+                .create_shape(body, &hull_shape(first_id))
+                .expect("create_shape refused the asset that was registered before the save");
+        }
+    }
+}
+
+// AT-03-17, part 2 (proposed, BC-49): `docs/DECISIONS.md` D-039: a force, a torque or an
+// impulse on a dynamic, enabled body with no mass "is `Unsupported`, and nothing is
+// stored"; "the order is: a poisoned world, the handle, the numbers, a body that takes no
+// pushes, a body with no mass".
+// Catches: a push on a body with no mass that reports success, one that wakes the body or
+// stores a force sum, a check of the mass before the check of the numbers.
+// Negative check (N-oracle): the same push on the same body once it has a shape must
+// change the image, or "nothing changes" would hold for any call.
+#[test]
+fn at_03_17_push_on_a_body_with_no_mass() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x1317);
+        for case in 0..D039_CASES {
+            let at = format!("seed {seed:#x}, case {case}");
+            let mut d = Draw::new(&mut rng, case);
+            let size = d.log_range(1.0e-3, 1.0e3);
+            let rng = d.rng();
+            let push = base::vec3(scale(rng.unit_vec(), size));
+            let point = base::vec3([
+                rng.range(-10.0, 10.0),
+                rng.range(-10.0, 10.0),
+                rng.range(-10.0, 10.0),
+            ]);
+            let asleep = case % 2 == 1;
+            let mut world = base::new_world(&base::config(
+                base::tick_nanos(60),
+                None,
+                [0.0, -9.81, 0.0],
+                base::capacities(4, 4, 1),
+            ));
+            let body = world
+                .create_body(&BodyDesc::default())
+                .expect("create_body refused a dynamic body with no shape");
+            if asleep {
+                world.set_asleep(body, true).expect("set_asleep");
+            }
+            let before = base::image_of(&world);
+            let calls: [(&str, Push); 3] = [
+                ("apply_force", &|w, v| w.apply_force(body, v, point)),
+                ("apply_impulse", &|w, v| w.apply_impulse(body, v, point)),
+                ("apply_torque", &|w, v| w.apply_torque(body, v)),
+            ];
+            for (name, call) in calls {
+                assert_eq!(
+                    call(&mut world, push),
+                    Err(PhysError::Unsupported),
+                    "{at}: {name} on a dynamic body with no mass"
+                );
+                // The numbers are checked before the mass.
+                assert_eq!(
+                    call(&mut world, Vec3::new(f32::NAN, 0.0, 0.0)),
+                    Err(PhysError::InvalidArgument),
+                    "{at}: {name} with a NaN on a dynamic body with no mass"
+                );
+                assert!(
+                    base::image_of(&world) == before,
+                    "{at}: {name} on a body with no mass changed the world (asleep before: {asleep})"
+                );
+            }
+            // A disabled body takes no pushes: the call is ignored before the mass is asked.
+            world.set_enabled(body, false).expect("set_enabled");
+            let disabled = base::image_of(&world);
+            for (name, call) in calls {
+                assert_eq!(
+                    call(&mut world, push),
+                    Ok(()),
+                    "{at}: {name} on a disabled body with no mass"
+                );
+                assert!(
+                    base::image_of(&world) == disabled,
+                    "{at}: {name} on a disabled body changed the world"
+                );
+            }
+            world.set_enabled(body, true).expect("set_enabled");
+            // With a shape the body has a mass, and each push is stored.
+            world
+                .create_shape(body, &base::default_shape())
+                .expect("create_shape refused a valid shape");
+            for (name, call) in calls {
+                let with_mass = base::image_of(&world);
+                assert_eq!(
+                    call(&mut world, push),
+                    Ok(()),
+                    "{at}: {name} on a body with a mass"
+                );
+                assert!(
+                    base::image_of(&world) != with_mass,
+                    "N-oracle, {at}: {name} on a body with a mass leaves the image as it was, so an unchanged \
+                     image says nothing"
+                );
+            }
+        }
+    }
+}
+
+// AT-03-17, part 3 (proposed, BC-49): `docs/DECISIONS.md` D-039: "`create_shape` with a
+// hull whose asset is not registered returns `AssetMissing`."
+// Catches: a shape stored with an asset slot that does not exist, another error code, a
+// body left with a half-made shape.
+// Negative check (N-oracle): the same call with the asset registered must succeed and
+// change the image.
+#[test]
+fn at_03_17_hull_shape_of_a_missing_asset() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x2317);
+        for case in 0..D039_CASES {
+            let at = format!("seed {seed:#x}, case {case}");
+            let mut d = Draw::new(&mut rng, case);
+            let points = hull_points(&mut d);
+            let rng = d.rng();
+            let (known, unknown) = (rng.next_u64() | 1, rng.next_u64() & !1);
+            let mut world = base::new_world(&base::config(
+                base::tick_nanos(60),
+                None,
+                [0.0; 3],
+                base::capacities(4, 4, 2),
+            ));
+            let body = world
+                .create_body(&BodyDesc::default())
+                .expect("create_body refused a valid body");
+            // With no asset at all, and with another asset registered.
+            for registered in [false, true] {
+                if registered {
+                    register(&mut world, known, &points);
+                }
+                let before = base::image_of(&world);
+                assert_eq!(
+                    world.create_shape(body, &hull_shape(unknown)),
+                    Err(PhysError::AssetMissing),
+                    "{at}: a hull shape of asset {unknown:#x}, which is not registered (another asset is: \
+                     {registered})"
+                );
+                assert!(
+                    base::image_of(&world) == before,
+                    "{at}: the refused shape changed the world"
+                );
+            }
+            let before = base::image_of(&world);
+            world
+                .create_shape(body, &hull_shape(known))
+                .expect("create_shape refused a registered hull");
+            assert!(
+                base::image_of(&world) != before,
+                "N-oracle, {at}: a hull shape that is accepted leaves the image as it was"
+            );
+        }
+    }
+}
+
+/// The three numbers of a `Vec3` field of the image.
+fn field_of(bytes: &[u8], name: &str, record: usize) -> image::FieldAt {
+    *image::walk(bytes, image_schema())
+        .expect("the image of a healthy world")
+        .iter()
+        .find(|f| f.part == "bodies" && f.name == name && f.record == record)
+        .unwrap_or_else(|| panic!("the image has no field bodies.{name} of record {record}"))
+}
+
+// AT-03-17, part 4 (proposed, BC-49): `docs/spec/ARCHITECTURE.md` 6: the loader "refuses a
+// force or a torque sum on a static or a kinematic body (`BadImage` at the field), as it
+// refuses a velocity on a static body" (`docs/DECISIONS.md` D-039).
+// Catches: a loader that takes such an image (the body would then carry a sum that no
+// call can give it, and two peers would hash differently), a refusal with another code or
+// at another place.
+// Negative check (N-oracle): the same number in the same field of the dynamic body must
+// be accepted, or the loader could be refusing every changed image.
+#[test]
+fn at_03_17_loader_refuses_a_push_on_a_body_that_takes_none() {
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x3317);
+        for case in 0..D039_CASES {
+            let mut d = Draw::new(&mut rng, case);
+            let size = d.log_range(1.0e-3, 1.0e3);
+            let rng = d.rng();
+            let caps = base::capacities(4, 4, 1);
+            let mut world = base::new_world(&base::config(
+                base::tick_nanos(60),
+                None,
+                [0.0, -9.81, 0.0],
+                caps,
+            ));
+            let mut slots = Vec::new();
+            for body_type in [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic] {
+                let body = world
+                    .create_body(&BodyDesc {
+                        body_type,
+                        position: base::vec3([rng.range(-5.0, 5.0), rng.range(-5.0, 5.0), 0.0]),
+                        ..BodyDesc::default()
+                    })
+                    .expect("create_body refused a valid body");
+                world
+                    .create_shape(body, &base::default_shape())
+                    .expect("create_shape refused a valid shape");
+                slots.push((body_type, body.index() as usize));
+            }
+            let original = base::image_of(&world);
+            let assets = phys_world::AssetTable::new(1).expect("an asset table");
+            World::read_image(&original, &assets, &caps)
+                .expect("the loader refused the engine's own image");
+            for (body_type, slot) in &slots {
+                for name in ["force", "torque"] {
+                    for axis in 0..3 {
+                        let at = format!(
+                            "seed {seed:#x}, case {case}: bodies.{name}[{axis}] of the {body_type:?} body set to \
+                             {size}"
+                        );
+                        let field = field_of(&original, name, *slot);
+                        let mut changed = original.clone();
+                        image::write_f32(
+                            &mut changed,
+                            field.at + 4 * axis,
+                            (rng.sign() * size) as f32,
+                        );
+                        let loaded = World::read_image(&changed, &assets, &caps);
+                        if *body_type == BodyType::Dynamic {
+                            let loaded = loaded.unwrap_or_else(|why| {
+                                panic!("N-oracle, {at}: the loader refused it with {why:?}; a dynamic body may carry one")
+                            });
+                            assert!(
+                                base::image_of(&loaded) == changed,
+                                "{at}: the loader did not keep the bytes it read"
+                            );
+                            continue;
+                        }
+                        match loaded {
+                            Err(PhysError::BadImage { offset }) => assert!(
+                                (field.at..field.at + 12).contains(&(offset as usize)),
+                                "{at}: refused at byte {offset}; the field is at bytes {} to {}",
+                                field.at,
+                                field.at + 11
+                            ),
+                            Err(other) => panic!(
+                                "{at}: refused with {other:?}, expected BadImage at the field"
+                            ),
+                            Ok(_) => panic!("{at}: the loader took the image"),
+                        }
+                    }
+                }
+            }
+        }
+    }
+}
diff --git a/acceptance/tests/p04_pairs.rs b/acceptance/tests/p04_pairs.rs
new file mode 100644
index 0000000..3ee0f85
--- /dev/null
+++ b/acceptance/tests/p04_pairs.rs
@@ -0,0 +1,513 @@
+//! AT-04-01 and AT-04-02: the candidate pairs of a step (gate items G4.1 and G4.2).
+//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 4; `docs/spec/MATH.md` 5.2 and 5.3.
+//!
+//! The oracle is `support/p04_bp.rs`: every pair of shapes, the exact box of each shape in
+//! `f64` (`support/p04_geom.rs`), no tree. The engine and the model broad-phases go
+//! through the same rules (`bp::drive`).
+//!
+//! Tolerance: none for the pairs. "Reason: it is a comparison of sets." The one tolerance
+//! is `bp::BOX_SLACK_*`, on how much larger than asked a new enlarged box may be; its
+//! reason is written there.
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use p03::num::fnv1a;
+use p03::rng::{Draw, Rng, seeds};
+use p03::scenes as base;
+use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, PairStats, Subject};
+use p04::scene::{self, Book, EngineSubject, Scene};
+use phys_world::{BodyType, RollbackSnapshot, ShapeKind, World};
+
+/// AT-04-01: "300 ticks".
+const TICKS: u64 = 300;
+/// Ticks of the scene that is built by hand (`probe_bodies`): the slow pair in it needs
+/// 2.0 s to come within 15 mm, which is 120 ticks at 60 Hz and 240 at 120 Hz.
+const PROBE_TICKS: u64 = 260;
+
+fn ball(kind: ModelKind, pos: [f64; 3], vel: [f64; 3], radius: f64) -> ModelBody {
+    ModelBody {
+        kind,
+        pos,
+        vel,
+        radius,
+    }
+}
+
+/// A scene of balls built by hand, so that every case AT-04-01 names is in it for certain.
+/// The same bodies go to the model broad-phases and to the engine.
+///
+/// - 0 and 1: two dynamic balls that creep towards each other at 0.05 m/s each, from
+///   215 mm apart. After 2.0 s they are 15 mm apart and each has moved 0.1 m, which is
+///   `AABB_MARGIN`: a box that was enlarged from the tight box, and is kept while the
+///   tight box is inside it, still ends 15 mm short of the other. AT-04-01: "two shapes
+///   15 mm apart must then be missing from the list in some tick."
+/// - 2: a kinematic ball at 20 m/s that passes a small static ball (3) and a small
+///   dynamic ball (4): "a fast kinematic body whose pairs come a tick late".
+/// - 5, 6 and 7: two sleeping balls and a static one that overlap: no pair (`MATH.md`
+///   5.3: "at least one body is dynamic and awake (or a moving kinematic one)").
+/// - 8 and 9: a dynamic ball that travels 2.5 m to a static one: "a stale enlarged box".
+fn probe_bodies() -> Vec<ModelBody> {
+    use ModelKind::{Asleep, Dynamic, Kinematic, Static};
+    vec![
+        ball(Dynamic, [-0.6075, 0.0, 0.0], [0.05, 0.0, 0.0], 0.5),
+        ball(Dynamic, [0.6075, 0.0, 0.0], [-0.05, 0.0, 0.0], 0.5),
+        ball(Kinematic, [-10.0, 5.0, 0.0], [20.0, 0.0, 0.0], 0.25),
+        ball(Static, [-4.75, 5.0, 0.0], [0.0; 3], 0.05),
+        ball(Dynamic, [-2.75, 5.0, 0.0], [0.0; 3], 0.05),
+        ball(Asleep, [0.0, -5.0, 0.0], [0.0; 3], 0.5),
+        ball(Asleep, [0.6, -5.0, 0.0], [0.0; 3], 0.5),
+        ball(Static, [-0.6, -5.0, 0.0], [0.0; 3], 0.5),
+        ball(Dynamic, [20.0, 0.0, 0.0], [2.0, 0.0, 0.0], 0.5),
+        ball(Static, [23.5, 0.0, 0.0], [0.0; 3], 0.5),
+    ]
+}
+
+/// One tick of `1 / rate` seconds, as a model takes it.
+fn model_tick(rate_hz: u32) -> f64 {
+    base::tick_nanos(rate_hz) as f64 * 1.0e-9
+}
+
+/// Runs a model broad-phase on the hand-built scene under all the rules.
+fn run_model(which: ModelBroadPhase, rate_hz: u32) -> Result<PairStats, String> {
+    let mut model = ModelWorld::new(which, model_tick(rate_hz), probe_bodies());
+    bp::drive(&mut model, PROBE_TICKS, &mut |_, _| {})
+}
+
+/// Runs a model under the pair rule alone, without the rules for the boxes: the first
+/// fault of its lists.
+fn first_pair_fault(which: ModelBroadPhase, rate_hz: u32) -> Option<String> {
+    let mut model = ModelWorld::new(which, model_tick(rate_hz), probe_bodies());
+    for tick in 1..=PROBE_TICKS {
+        let before = model.observe();
+        let (pairs, reported) = model.step();
+        if let Err(why) = bp::check_pairs(&before, &pairs, reported) {
+            return Some(format!("tick {tick}: {why}"));
+        }
+    }
+    None
+}
+
+/// The N-oracles of AT-04-01 and AT-04-02, run before the engine is asked anything: the
+/// rules accept `MATH.md` 5.2 and 5.3 as written and reject each wrong broad-phase.
+fn check_the_rules_on_the_models() {
+    for rate in base::DEFAULT_RATES_HZ {
+        let stats = match run_model(ModelBroadPhase::Reference, rate) {
+            Ok(stats) => stats,
+            Err(why) => panic!(
+                "the rules reject the reference model at {rate} Hz, so no engine can pass: {why}"
+            ),
+        };
+        assert!(
+            stats.margin_only > 0 && stats.motion_only > 0,
+            "the hand-built scene at {rate} Hz holds no pair inside the contact margin, or no \
+             pair that only a motion box gives: {stats:?}"
+        );
+    }
+    // The wrong models are run at 60 Hz. Reason: at 120 Hz a body at 20 m/s moves 0.167 m
+    // in a tick, less than the margins of two fresh boxes together (0.2 m), so there a
+    // broad-phase without motion boxes misses nothing in this scene; at 60 Hz the body
+    // moves 0.333 m.
+    let rate = 60;
+    for (wrong, word) in [
+        (
+            ModelBroadPhase::TightBoxEnlarged,
+            "does not contain the reach box",
+        ),
+        (ModelBroadPhase::NoRefit, "does not contain the reach box"),
+        (ModelBroadPhase::NoMotionBox, "is missing: the motion box"),
+        (ModelBroadPhase::Unsorted, "not in ascending key order"),
+        (
+            ModelBroadPhase::EveryPair,
+            "the enlarged boxes do not overlap",
+        ),
+        (ModelBroadPhase::HugeBoxes, "is larger than the reach box"),
+        (ModelBroadPhase::IgnoresSleep, "not allowed by MATH.md 5.3"),
+    ] {
+        match run_model(wrong, rate) {
+            Ok(_) => panic!("N-oracle: the rules accept the model {wrong:?}"),
+            Err(why) => assert!(
+                why.contains(word),
+                "N-oracle: the model {wrong:?} is rejected for another reason than its fault: {why}"
+            ),
+        }
+    }
+    // AT-04-01's own words for the second mutation: with the pair rule alone, "two shapes
+    // 15 mm apart must then be missing from the list in some tick".
+    let fault = first_pair_fault(ModelBroadPhase::TightBoxEnlarged, rate);
+    assert!(
+        fault
+            .as_ref()
+            .is_some_and(|why| why.contains("the pair (0, 1) is missing")),
+        "N-oracle: with the tight box enlarged in place of the reach box, the pair of the two \
+         balls that come within 15 mm is not found missing; the pair rule says: {fault:?}"
+    );
+    assert_eq!(
+        first_pair_fault(ModelBroadPhase::Reference, rate),
+        None,
+        "the pair rule rejects the reference model"
+    );
+    println!(
+        "AT-04-01 and AT-04-02 N-oracles: the rules accept the reference broad-phase at 60 and \
+         120 Hz and reject, each for its own fault: the tight box enlarged, no refit, no motion \
+         box, an unsorted list, every pair, huge boxes, sleeping pairs"
+    );
+}
+
+/// The random scenes of one seed, with what AT-04-01's ranges ask of each.
+fn scenes_of(seed: u64) -> Vec<Scene> {
+    scene::scenes_of(seed)
+        .into_iter()
+        .enumerate()
+        .map(|(case, made)| {
+            let at = format!("seed {seed:#x}, scene {case}");
+            // "10 to 2,000 shapes": both ends are among the scenes of every seed.
+            if case < 2 {
+                assert_eq!(
+                    made.shape_count() as i64,
+                    [scene::SHAPES_MIN, scene::SHAPES_MAX][case],
+                    "{at}: the number of shapes"
+                );
+            }
+            // "sizes from 0.01 to 100 m in one scene (ratio 1e4)": a sphere at each end.
+            for (k, size) in [(0, scene::SIZE_MIN), (1, scene::SIZE_MAX)] {
+                assert_eq!(
+                    made.bodies[k].shapes[0].kind,
+                    ShapeKind::Sphere {
+                        radius: (size / 2.0) as f32
+                    },
+                    "{at}: the shape at the end {size} m of the size range"
+                );
+            }
+            // "kinematic bodies at up to 20 m/s": one at 20 m/s.
+            let fastest = &made.bodies[2].desc;
+            assert!(
+                fastest.body_type == BodyType::Kinematic
+                    && fastest.linear_velocity.x.abs() == scene::KINEMATIC_SPEED_MAX as f32,
+                "{at}: no kinematic body at 20 m/s"
+            );
+            made
+        })
+        .collect()
+}
+
+// AT-04-01: "at every tick the engine's pair list, as a set, contains every pair whose
+// reach boxes overlap (the exact AABBs grown by `SPECULATIVE_MARGIN`; brute-force oracle),
+// and every pair that a moving kinematic shape's motion box makes with a reach box
+// (`MATH.md` 5.3). It contains nothing else than pairs whose enlarged AABBs overlap or
+// that a motion box gives."
+// Catches: "a missed pair after a fast move, a stale enlarged box, a tree that loses
+// leaves, a pair inside the contact margin that is not reported, a fast kinematic body
+// whose pairs come a tick late"; and: a finder that gives up on two shapes of very
+// different sizes (the count of such pairs has a floor, for every seed), a list that holds every pair, boxes far larger than
+// the shapes, pairs of two sleeping bodies, a pair of a disabled body, a wrong count in
+// the step's report.
+// Negative checks (N-oracle, in this test): model broad-phases with the tight box
+// enlarged, with no refit, with no motion box, with every pair, with huge boxes and with
+// sleeping pairs are each rejected by the rules the engine is judged by.
+// N-mutation (gate review): skip the refit of moved shapes; enlarge the tight box where
+// the reach box is asked for.
+#[test]
+fn at_04_01_pairs_equal_brute_force() {
+    check_the_rules_on_the_models();
+
+    // The hand-built scene on the engine, at both rates.
+    for rate in base::DEFAULT_RATES_HZ {
+        let probe = Scene::of_model(&probe_bodies(), rate);
+        let (world, book) = probe.build(probe.pair_capacity());
+        let mut subject = EngineSubject {
+            scene: &probe,
+            world,
+            book,
+        };
+        match bp::drive(&mut subject, PROBE_TICKS, &mut |_, _| {}) {
+            Ok(stats) => assert!(
+                stats.margin_only > 0 && stats.motion_only > 0,
+                "the hand-built scene at {rate} Hz: {stats:?}"
+            ),
+            Err(why) => panic!("the hand-built scene at {rate} Hz: {why}"),
+        }
+    }
+
+    for seed in seeds() {
+        let mut total = PairStats::default();
+        for (case, made) in scenes_of(seed).iter().enumerate() {
+            let (world, book) = made.build(made.pair_capacity());
+            let mut subject = EngineSubject {
+                scene: made,
+                world,
+                book,
+            };
+            let stats = match bp::drive(&mut subject, TICKS, &mut |_, _| {}) {
+                Ok(stats) => stats,
+                Err(why) => panic!(
+                    "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz): {why}",
+                    made.shape_count(),
+                    made.rate_hz
+                ),
+            };
+            println!(
+                "AT-04-01: seed {seed:#x}, scene {case}: {} shapes at the start, {} Hz, {TICKS} \
+                 ticks: {stats:?}",
+                made.shape_count(),
+                made.rate_hz
+            );
+            total.add(&stats);
+        }
+        assert!(
+            total.margin_only > 0 && total.motion_only > 0 && total.listed >= total.must,
+            "seed {seed:#x}: the scenes hold no pair inside the contact margin, or no pair \
+             that only a motion box gives: {total:?}"
+        );
+        // "sizes from 0.01 to 100 m in one scene (ratio 1e4)": the spheres at the two ends
+        // may be destroyed between ticks, so pairs of a very large and a very small shape
+        // are counted, over the whole run. Ten a tick at the least, in five scenes together;
+        // counted in the plan fix run 2 for the three fixed seeds: 350 a tick and more.
+        assert!(
+            total.large_ratio >= 10 * TICKS,
+            "seed {seed:#x}: the scenes hold only {} pairs of two shapes of which one is \
+             {} times as large as the other: {total:?}",
+            total.large_ratio,
+            bp::LARGE_RATIO
+        );
+    }
+}
+
+/// What one tick left behind, for the comparison of two runs: the state hash, the pair
+/// list (its length and the hash of its handles) and the hash of the enlarged boxes.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+struct Mark {
+    state: u64,
+    pairs: u32,
+    pair_hash: u64,
+    box_hash: u64,
+}
+
+fn mark(world: &World) -> Mark {
+    let pairs = scene::pair_list(world);
+    // AT-04-02: "the list is in ascending key order (`MATH.md` 5.3) at every tick".
+    for w in pairs.windows(2) {
+        let key = |p: &phys_world::ShapePair| (p.a.index(), p.b.index());
+        assert!(
+            key(&w[0]) < key(&w[1]),
+            "tick {}: the pair list is not in ascending key order: {:?} before {:?}",
+            world.tick(),
+            key(&w[0]),
+            key(&w[1])
+        );
+    }
+    let mut bytes = Vec::with_capacity(16 * pairs.len());
+    for p in &pairs {
+        assert!(p.a.index() < p.b.index(), "a pair without A < B: {p:?}");
+        bytes.extend_from_slice(&scene::shape_id(p.a).to_le_bytes());
+        bytes.extend_from_slice(&scene::shape_id(p.b).to_le_bytes());
+    }
+    let mut boxes = Vec::new();
+    for (id, _, b) in scene::enlarged_boxes(world) {
+        boxes.extend_from_slice(&id.to_le_bytes());
+        for x in b.min.iter().chain(&b.max) {
+            boxes.extend_from_slice(&(*x as f32).to_bits().to_le_bytes());
+        }
+    }
+    Mark {
+        state: base::hash_of(world),
+        pairs: pairs.len() as u32,
+        pair_hash: fnv1a(&bytes),
+        box_hash: fnv1a(&boxes),
+    }
+}
+
+/// Steps the world from its tick to `until`, with the host's commands before each tick,
+/// and returns the mark of each of those ticks.
+fn run(made: &Scene, world: &mut World, book: &mut Book, until: u64) -> Vec<Mark> {
+    let mut marks = Vec::new();
+    while world.tick() < until {
+        scene::commands(made, world, book, world.tick() + 1);
+        world.step().expect("World::step failed on a valid world");
+        marks.push(mark(world));
+    }
+    marks
+}
+
+/// Compares the marks of a run with the uninterrupted one's, tick by tick. `first` is the
+/// tick of `got[0]`. This is the whole pass rule of the restore and rebuild parts.
+fn same_run(reference: &[Mark], got: &[Mark], first: u64) -> Result<(), String> {
+    for (k, m) in got.iter().enumerate() {
+        let tick = first + k as u64;
+        let want = reference[tick as usize - 1];
+        if *m == want {
+            continue;
+        }
+        return Err(format!(
+            "tick {tick}: {}",
+            if m.state != want.state {
+                "the state hashes differ"
+            } else if (m.pairs, m.pair_hash) != (want.pairs, want.pair_hash) {
+                "the pair lists differ (the state hashes are equal)"
+            } else {
+                "the enlarged boxes differ (the state hashes and the pair lists are equal)"
+            }
+        ));
+    }
+    Ok(())
+}
+
+/// The N-oracle of AT-04-02's rebuild part, on the models: a broad-phase that lists its
+/// pairs in an order that depends on its history. "Uninterrupted" it lists them in one
+/// order for the whole run; "rebuilt" at tick `at` it lists them in another from then
+/// on. The bodies move the same way in both, so a comparison of state hashes alone could
+/// not tell the two runs apart; `same_run` must.
+fn check_the_comparison_on_the_models() {
+    let rate = 60;
+    let marks = |rebuild_at: Option<u64>| -> Vec<Mark> {
+        let mut model =
+            ModelWorld::new(ModelBroadPhase::Unsorted, model_tick(rate), probe_bodies());
+        (1..=PROBE_TICKS)
+            .map(|tick| {
+                if rebuild_at == Some(tick) {
+                    model.which = ModelBroadPhase::Reference;
+                }
+                let (pairs, count) = model.step();
+                let positions: Vec<u8> = model
+                    .bodies
+                    .iter()
+                    .flat_map(|b| b.pos)
+                    .flat_map(f64::to_le_bytes)
+                    .collect();
+                let listed: Vec<u8> = pairs
+                    .iter()
+                    .flat_map(|p| [p.0, p.1])
+                    .flat_map(u32::to_le_bytes)
+                    .collect();
+                Mark {
+                    state: fnv1a(&positions),
+                    pairs: count,
+                    pair_hash: fnv1a(&listed),
+                    box_hash: 0,
+                }
+            })
+            .collect()
+    };
+    let uninterrupted = marks(None);
+    assert_eq!(
+        same_run(&uninterrupted, &marks(None), 1),
+        Ok(()),
+        "the comparison rejects a run that is the same"
+    );
+    let rebuilt = marks(Some(40));
+    assert!(
+        uninterrupted
+            .iter()
+            .zip(&rebuilt)
+            .all(|(a, b)| a.state == b.state),
+        "the two model runs move their bodies differently"
+    );
+    match same_run(&uninterrupted, &rebuilt, 1) {
+        Err(why) => assert!(
+            why.contains("the pair lists differ"),
+            "N-oracle: the model whose pair order depends on its history is rejected for \
+             another reason: {why}"
+        ),
+        Ok(()) => panic!(
+            "N-oracle: a model whose pair order changes when its tree is rebuilt passes the \
+             comparison of the two runs"
+        ),
+    }
+}
+
+// AT-04-02: "the list is in ascending key order (`MATH.md` 5.3) at every tick. Restore at
+// tick T (both snapshot kinds) and continue: the lists and hashes equal the uninterrupted
+// run. Rebuild the tree from scratch at a random tick (a public `rebuild_broadphase()`
+// call; this part was found missing): hashes for the next 300 ticks do not change."
+// The lists and the enlarged boxes are compared as well as the hashes: in Phase 4 the
+// pairs do not act on the bodies yet, so a state hash alone could not show the order of
+// the list (`MATH.md` 5.2: "the enlarged boxes are simulation state").
+// Catches: "results that depend on tree history or insertion order"; enlarged boxes that
+// a restore makes anew (the lists after it then differ from the uninterrupted run's); a
+// restore that leaves the old trees in place; a rebuild that changes a box.
+// Negative checks (N-oracle, in this test): an unsorted list is rejected by the order
+// rule (`check_the_rules_on_the_models`); a model whose pair order changes when it is
+// rebuilt is rejected by the comparison, which a comparison of hashes alone would pass.
+// N-mutation (gate review): "emit pairs in tree order (skip the sort); the rebuild part
+// must fail."
+#[test]
+fn at_04_02_pair_order_restore_and_rebuild() {
+    check_the_rules_on_the_models();
+    check_the_comparison_on_the_models();
+
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x0402);
+        for (case, made) in scenes_of(seed).iter().enumerate() {
+            // "restore tick and rebuild tick random in 1 to 300", with both ends in the
+            // first scenes of every seed.
+            let mut d = Draw::new(&mut rng, case);
+            let (restore_at, rebuild_at) = (d.int(1, TICKS as i64), d.int(1, TICKS as i64));
+            let (restore_at, rebuild_at) = (restore_at as u64, rebuild_at as u64);
+            let overshoot = d.rng().int(1, 20) as u64;
+            let last = rebuild_at + TICKS;
+            let at = format!(
+                "seed {seed:#x}, scene {case} ({} shapes at the start, {} Hz), restore at tick \
+                 {restore_at}, rebuild at tick {rebuild_at}",
+                made.shape_count(),
+                made.rate_hz
+            );
+            let pairs = made.pair_capacity();
+
+            // The uninterrupted run, with both kinds of snapshot taken at the restore tick.
+            let (mut world, mut book) = made.build(pairs);
+            let mut reference = run(made, &mut world, &mut book, restore_at);
+            let mut snapshot = RollbackSnapshot::new();
+            world.save_rollback(&mut snapshot).expect("save_rollback");
+            let (image, saved_book) = (base::image_of(&world), book.clone());
+            reference.extend(run(made, &mut world, &mut book, last));
+            drop(world);
+
+            // A rollback snapshot, restored into a world that has gone further, so that
+            // its trees have another history.
+            let (mut world, mut book) = made.build(pairs);
+            run(made, &mut world, &mut book, restore_at + overshoot);
+            world.restore_rollback(&snapshot).expect("restore_rollback");
+            let mut book = saved_book.clone();
+            let got = run(made, &mut world, &mut book, last);
+            if let Err(why) = same_run(&reference, &got, restore_at + 1) {
+                panic!("{at}: after the restore of a rollback snapshot: {why}");
+            }
+            drop(world);
+
+            // A portable image, read into a new world.
+            let mut world = World::read_image(&image, &made.asset_table(), &made.capacities(pairs))
+                .expect("read_image refused the engine's own image");
+            let mut book = saved_book;
+            let got = run(made, &mut world, &mut book, last);
+            if let Err(why) = same_run(&reference, &got, restore_at + 1) {
+                panic!("{at}: after the load of a portable image: {why}");
+            }
+            drop(world);
+
+            // The trees built again from scratch.
+            let (mut world, mut book) = made.build(pairs);
+            run(made, &mut world, &mut book, rebuild_at);
+            let (hash, boxes) = (base::hash_of(&world), scene::enlarged_boxes(&world));
+            world
+                .rebuild_broadphase()
+                .expect("rebuild_broadphase failed on a valid world");
+            assert_eq!(
+                base::hash_of(&world),
+                hash,
+                "{at}: rebuild_broadphase changed the state hash"
+            );
+            assert!(
+                scene::enlarged_boxes(&world) == boxes,
+                "{at}: rebuild_broadphase changed an enlarged box"
+            );
+            let got = run(made, &mut world, &mut book, last);
+            assert_eq!(got.len() as u64, TICKS, "{at}: ticks after the rebuild");
+            if let Err(why) = same_run(&reference, &got, rebuild_at + 1) {
+                panic!("{at}: after rebuild_broadphase: {why}");
+            }
+            println!("AT-04-02: {at}: {last} ticks, three runs equal the uninterrupted one");
+        }
+    }
+}
diff --git a/acceptance/tests/p04_queries.rs b/acceptance/tests/p04_queries.rs
new file mode 100644
index 0000000..8ec4e17
--- /dev/null
+++ b/acceptance/tests/p04_queries.rs
@@ -0,0 +1,958 @@
+//! AT-04-03: ray casts and overlap queries against a brute-force test of every shape
+//! (gate item G4.3). `docs/spec/ACCEPTANCE.md`, section 3, Phase 4; `docs/spec/MATH.md`
+//! 5.4 and 14. And AT-04-06 (`docs/research/BRIEF_CHANGES.md` BC-50; the rules are accepted,
+//! `docs/DECISIONS.md` D-042, point 4): what a query does with arguments it cannot take.
+//!
+//! The oracle is `support/p04_query.rs`: every query against every shape, with the real
+//! shapes in `f64` (`support/p04_geom.rs`), no tree and no boxes.
+//!
+//! Tolerance (AT-04-03): "distance within 1e-4 relative + 1e-5 m. Reason: the engine works
+//! in `f32` and the oracle in `f64`." A ray that passes a surface within that band may be
+//! reported either way; `p04_query.rs` says how the band is taken. The normal of a hit is
+//! the shape's outward surface normal at the hit point, within `query::NORMAL_TOLERANCE`
+//! (`docs/DECISIONS.md` D-043, point 2).
+
+#[path = "support/p03.rs"]
+mod p03;
+#[path = "support/p04.rs"]
+mod p04;
+
+use p03::num::*;
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use p04::geom::{Placed, Solid};
+use p04::query::{self, Filter, NormalModel, QueryModel, QueryShape, RayCase, Volume};
+use p04::scene::{self, Book, Scene};
+use p04::stored;
+use phys_world::{
+    BodyDesc, BodyHandle, BodyType, PhysError, Quat, QueryFilter, Ray, RayHit, ShapeDesc,
+    ShapeHandle, ShapeKind, Vec3, World,
+};
+
+/// AT-04-01: "300 ticks"; AT-04-03: "the scenes of AT-04-01, queried between ticks".
+const TICKS: u64 = 300;
+/// AT-04-03: "1e4 random rays and 1e4 random query boxes and spheres per scene".
+const QUERIES: usize = 10_000;
+/// The queries of a scene are asked at this many moments of its run, evenly spread.
+const MOMENTS: usize = 20;
+/// Queries for each seed on which the rules are tried with models, before the engine.
+const MODEL_QUERIES: usize = 2_000;
+/// Rays for each seed that only graze a ball, for the rule of a hit that may be reported
+/// and need not be.
+const MODEL_GRAZES: usize = 200;
+/// The normals a wrong engine may report; `query::check_normal` must reject each.
+const WRONG_NORMALS: [NormalModel; 4] = [
+    NormalModel::AgainstTheRay,
+    NormalModel::Inward,
+    NormalModel::NotTurned,
+    NormalModel::FromTheMiddle,
+];
+/// Every hit's normal has length 1 within this, the engine's own rule for a unit vector it
+/// is given (`BodyDesc::rotation`: "unit length within 1e-3"), also where the ray only may
+/// hit the shape and the rule for the surface normal says nothing.
+const NORMAL_LENGTH: f64 = 1.0e-3;
+/// A ray enters a solid against the surface's outward normal: `normal . direction` is
+/// not above this. Reason: it is negative or zero in exact numbers; the bound is the
+/// length rule above.
+const NORMAL_AGAINST: f64 = 1.0e-3;
+
+const NO_HIT: RayHit = RayHit {
+    shape: ShapeHandle::NONE,
+    body: BodyHandle::NONE,
+    distance: 0.0,
+    point: Vec3::ZERO,
+    normal: Vec3::ZERO,
+};
+
+// The engine's default, changed field by field, so that this file keeps compiling when a
+// later phase adds a field to the filter.
+fn every_body() -> QueryFilter {
+    QueryFilter::default()
+}
+
+fn engine_filter(filter: &Filter, book: &Book) -> QueryFilter {
+    let mut out = every_body();
+    out.statics = filter.statics;
+    out.kinematics = filter.kinematics;
+    out.dynamics = filter.dynamics;
+    if filter.exclude_body != 0 {
+        out.exclude_body = book
+            .bodies
+            .iter()
+            .map(|b| b.handle)
+            .find(|h| scene::body_id(*h) == filter.exclude_body)
+            .expect("the filter names a body the host does not hold");
+    }
+    out
+}
+
+fn engine_ray(ray: &RayCase) -> Ray {
+    Ray {
+        origin: base::vec3(ray.origin),
+        direction: base::vec3(ray.direction),
+        max_distance: ray.max_distance as f32,
+    }
+}
+
+/// Every hit of a ray, through the two calls a host makes: one with no room, which must
+/// say how many hits there are, and one with exactly that much room.
+fn ray_all(world: &World, ray: &Ray, filter: &QueryFilter) -> Vec<RayHit> {
+    let needed = match world.ray_cast_all(ray, filter, &mut []) {
+        Ok(0) => return Vec::new(),
+        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
+        other => panic!("ray_cast_all with no room gave {other:?}"),
+    };
+    assert!(needed > 0, "BufferTooSmall for no hits");
+    let mut hits = vec![NO_HIT; needed];
+    let written = world
+        .ray_cast_all(ray, filter, &mut hits)
+        .expect("ray_cast_all refused a buffer of the size it asked for");
+    assert_eq!(written as usize, needed, "ray_cast_all wrote another count");
+    hits
+}
+
+/// Every shape a volume overlaps, through the same two calls.
+fn overlap_all(
+    world: &World,
+    kind: &ShapeKind,
+    position: Vec3,
+    rotation: Quat,
+    filter: &QueryFilter,
+) -> Vec<ShapeHandle> {
+    let needed = match world.overlap(kind, position, rotation, filter, &mut []) {
+        Ok(0) => return Vec::new(),
+        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
+        other => panic!("overlap with no room gave {other:?}"),
+    };
+    assert!(needed > 0, "BufferTooSmall for no shapes");
+    let mut found = vec![ShapeHandle::NONE; needed];
+    let written = world
+        .overlap(kind, position, rotation, filter, &mut found)
+        .expect("overlap refused a buffer of the size it asked for");
+    assert_eq!(written as usize, needed, "overlap wrote another count");
+    found
+}
+
+fn engine_volume(volume: &Volume, q: Q4) -> (ShapeKind, Vec3, Quat) {
+    match volume {
+        Volume::Sphere { center, radius } => (
+            ShapeKind::Sphere {
+                radius: *radius as f32,
+            },
+            base::vec3(*center),
+            base::quat(q),
+        ),
+        Volume::Box(placed) => {
+            let Solid::Box { half } = &placed.solid else {
+                panic!("a box volume holds a box");
+            };
+            (
+                ShapeKind::Box {
+                    half_extents: base::vec3(*half),
+                },
+                base::vec3(placed.pos),
+                base::quat(q),
+            )
+        }
+    }
+}
+
+/// How often a model is rejected, for the N-oracles.
+#[derive(Default)]
+struct Rejected {
+    first_found: usize,
+    found_order: usize,
+    boxes_ray: usize,
+    boxes_overlap: usize,
+    /// By model of `WRONG_NORMALS`, in hits.
+    normals: [usize; 4],
+}
+
+/// The rules on the models, with the shapes of a scene as it is planned (no engine): the
+/// reference query passes every time; each wrong query is rejected often enough.
+fn check_the_rules_on_the_models(seed: u64) {
+    let made = Scene::random(seed, 100, 300);
+    // The shapes are pulled together to a third of their distances from the middle of the
+    // scene, so that a ray that hits anything mostly hits several shapes: a wrong order
+    // can only show on those.
+    let near = 1.0 / 3.0;
+    let mut shapes = made.planned_shapes();
+    for s in &mut shapes {
+        s.placed.pos = add(made.center, scale(sub(s.placed.pos, made.center), near));
+    }
+    let made = Scene {
+        half: made.half * near,
+        ..made
+    };
+    check_the_rule_on_grazing_rays(seed);
+    let mut rng = Rng::new(seed, 0x0403);
+    let mut rejected = Rejected::default();
+    let mut normals_judged = 0;
+    for k in 0..MODEL_QUERIES {
+        let at = format!("the rules on the models, seed {seed:#x}, query {k}");
+        let filter = query::draw_filter(&mut rng, &shapes);
+        let ray = query::draw_ray(&mut rng, &shapes, made.center, made.half);
+        let truth = query::ray_truth(&shapes, &filter, &ray);
+        let all = |model| query::model_ray_all(&shapes, &filter, &ray, model);
+        let nearest = |model| query::model_ray_nearest(&shapes, &filter, &ray, model);
+        if let Err(why) = query::check_ray_all(&truth, &ray, &all(QueryModel::Reference)) {
+            panic!("{at}: the rule rejects the reference list of hits: {why}; {ray:?}");
+        }
+        if let Err(why) = query::check_ray_nearest(&truth, &ray, nearest(QueryModel::Reference)) {
+            panic!("{at}: the rule rejects the reference nearest hit: {why}; {ray:?}");
+        }
+        let wrong = nearest(QueryModel::FirstFound);
+        rejected.first_found += usize::from(query::check_ray_nearest(&truth, &ray, wrong).is_err());
+        let wrong = all(QueryModel::FoundOrder);
+        rejected.found_order += usize::from(query::check_ray_all(&truth, &ray, &wrong).is_err());
+        let wrong = all(QueryModel::BoxesForShapes);
+        rejected.boxes_ray += usize::from(query::check_ray_all(&truth, &ray, &wrong).is_err());
+        for t in truth.iter().filter(|t| t.must) {
+            let s = &shapes[t.index as usize];
+            assert_eq!(s.index, t.index, "planned shapes are numbered in order");
+            let right = query::model_normal(s, t, &ray, NormalModel::Reference);
+            match query::check_normal(s, t, &ray, right) {
+                Ok(judged) => assert!(judged, "{at}: a hit that must be reported is not judged"),
+                Err(why) => panic!("{at}: the rule rejects the reference normal: {why}; {ray:?}"),
+            }
+            normals_judged += 1;
+            for (count, model) in rejected.normals.iter_mut().zip(WRONG_NORMALS) {
+                let wrong = query::model_normal(s, t, &ray, model);
+                *count += usize::from(query::check_normal(s, t, &ray, wrong).is_err());
+            }
+        }
+
+        let (volume, _) = query::draw_volume(&mut rng, &shapes, made.center, made.half, k % 2 == 0);
+        let truth = query::overlap_truth(&shapes, &filter, &volume);
+        let found = |model| query::model_overlap(&shapes, &filter, &volume, model);
+        if let Err(why) = query::check_overlap(&truth, &found(QueryModel::Reference)) {
+            panic!("{at}: the rule rejects the reference overlap set: {why}; {volume:?}");
+        }
+        let wrong = found(QueryModel::BoxesForShapes);
+        rejected.boxes_overlap += usize::from(query::check_overlap(&truth, &wrong).is_err());
+    }
+    // One query in a hundred at the least. Reason: a wrong query is right whenever a ray
+    // hits one shape or none, and "the first hit found" is right whenever the shape with
+    // the lowest index is also the nearest, so neither can fail every time. Counted in
+    // the plan run, of 2,000 queries for each of the three fixed seeds: the first hit
+    // found 70 to 325, hits in the order found 293 to 475, boxes for shapes above 1,800.
+    let least = MODEL_QUERIES / 100;
+    for (name, count) in [
+        ("the first hit found", rejected.first_found),
+        ("hits in the order found", rejected.found_order),
+        ("rays against the boxes of the shapes", rejected.boxes_ray),
+        (
+            "volumes against the boxes of the shapes",
+            rejected.boxes_overlap,
+        ),
+    ] {
+        assert!(
+            count >= least,
+            "N-oracle, seed {seed:#x}: the model \"{name}\" is rejected in only {count} of \
+             {MODEL_QUERIES} queries"
+        );
+    }
+    // One hit for every ten queries at the least. Reason: a ray that starts inside a shape
+    // has its normal against the ray with every model, and these shapes are pulled so close
+    // together that most hits are of that kind. Counted in the plan fix run 2, for the three
+    // fixed seeds: 583 to 1,033 hits.
+    for (model, count) in WRONG_NORMALS.iter().zip(rejected.normals) {
+        assert!(
+            count >= MODEL_QUERIES / 10,
+            "N-oracle, seed {seed:#x}: the normal \"{model:?}\" is rejected in only {count} of \
+             {normals_judged} hits"
+        );
+    }
+    println!(
+        "AT-04-03 N-oracles, seed {seed:#x}: of {normals_judged} hits that must be reported the \
+         rule for the normal accepts the reference in all and rejects {WRONG_NORMALS:?} in {:?}",
+        rejected.normals
+    );
+    println!(
+        "AT-04-03 N-oracles, seed {seed:#x}: {MODEL_QUERIES} rays and volumes on {} planned \
+         shapes: the reference passes all; rejected: the first hit found {}, hits in the order \
+         found {}, boxes for shapes {} (rays) and {} (volumes)",
+        shapes.len(),
+        rejected.first_found,
+        rejected.found_order,
+        rejected.boxes_ray,
+        rejected.boxes_overlap
+    );
+}
+
+/// The rule for a hit that may be reported and need not be, on balls that a ray passes
+/// within half the band: a miss is accepted, and a hit where the ray touches; a hit one
+/// size of the ball before that, or one size after it, is not (the test review's m2).
+fn check_the_rule_on_grazing_rays(seed: u64) {
+    let mut rng = Rng::new(seed, 0x3403);
+    for k in 0..MODEL_GRAZES {
+        let size = rng.log_range(scene::SIZE_MIN, scene::SIZE_MAX);
+        let radius = f64::from((size / 2.0) as f32);
+        let placed = Placed {
+            solid: Solid::Sphere { radius },
+            pos: [0.0; 3],
+            rot: qmat(IDENTITY_Q),
+        };
+        let ball = QueryShape {
+            index: 0,
+            id: 1 << 32,
+            body_id: 1 << 32,
+            kind: query::Kind::Static,
+            enabled: true,
+            radius,
+            placed,
+        };
+        let direction = rng.unit_vec();
+        let aside = unit(cross(direction, rng.unit_vec()));
+        let passes = radius + rng.range(-0.5, 0.5) * query::tolerance(size);
+        let before = size * rng.range(1.5, 3.0);
+        let origin = add(scale(aside, passes), scale(direction, -before));
+        let ray = RayCase {
+            origin: base::v3(base::vec3(origin)),
+            direction: base::v3(base::vec3(direction)),
+            max_distance: 10.0 * size,
+        };
+        let at = format!("the rules on the models, seed {seed:#x}, grazing ray {k}");
+        let truth = query::ray_truth(&[ball], &Filter::ALL, &ray);
+        assert!(
+            truth.len() == 1 && !truth[0].must,
+            "{at}: the ball is not one the ray may hit and need not: {truth:?}"
+        );
+        let says = |hits: &[(u32, f64)]| query::check_ray_all(&truth, &ray, hits);
+        for right in [vec![], vec![(0, before)]] {
+            if let Err(why) = says(&right) {
+                panic!("{at}: the rule rejects {right:?}: {why}; {ray:?}");
+            }
+        }
+        for wrong in [before - size, before + size] {
+            assert!(
+                says(&[(0, wrong)]).is_err(),
+                "N-oracle, {at}: a hit at {wrong} m is accepted; the ray touches the ball of \
+                 {size} m at {before} m; {ray:?}"
+            );
+        }
+    }
+}
+
+/// What a test asks at one moment: it gets the world, the host's list, the shapes as the
+/// oracle sees them and how many queries to ask there.
+type Ask<'a> = &'a mut dyn FnMut(&World, &Book, &[QueryShape], usize);
+
+/// Runs a scene for `TICKS` ticks and calls `ask` at `MOMENTS` moments between ticks.
+fn at_moments(made: &Scene, ask: Ask) {
+    let (mut world, mut book) = made.build(made.pair_capacity());
+    let every = TICKS / MOMENTS as u64;
+    for tick in 1..=TICKS {
+        scene::commands(made, &mut world, &mut book, tick);
+        if tick % every == 0 {
+            let held = stored::read(&base::image_of(&world));
+            let shapes = scene::query_shapes(&held, &made.hulls);
+            let hash = base::hash_of(&world);
+            ask(&world, &book, &shapes, QUERIES / MOMENTS);
+            assert_eq!(
+                base::hash_of(&world),
+                hash,
+                "tick {tick}: the queries changed the state hash"
+            );
+        }
+        world.step().expect("World::step failed on a valid world");
+    }
+}
+
+// AT-04-03, rays: "the same hit shape and distance as a brute-force test of every shape";
+// "results in the documented order (distance, then shape index)"; and the normal of a hit:
+// the shape's outward surface normal at the hit point, or, for a ray that starts inside
+// the shape, the direction against the ray (D-043, points 2 and 4).
+// Catches: "early exit that skips the nearest hit; order from tree layout"; a shape that
+// is tested as its box; a hit of a disabled or filtered body; a ray that starts inside a
+// shape and reports its far side; a hit beyond the ray's length; a count that is not the
+// number of hits; a nearest hit that is not the first of all hits; a normal that is always
+// the direction against the ray, that points into the shape, that is not turned with the
+// body, or that is a ball's on every shape.
+// Negative checks (N-oracle, in this test): "a query that returns the first hit it finds
+// must be rejected"; so must all hits in the order found, rays against boxes, each of the
+// four wrong normals, and a grazing hit reported before or after the ray is near the ball.
+#[test]
+fn at_04_03_rays_equal_brute_force() {
+    for seed in seeds() {
+        check_the_rules_on_the_models(seed);
+        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
+            let mut rng = Rng::new(seed, 0x1403 + case as u64);
+            let (mut asked, mut hit, mut several) = (0usize, 0usize, 0usize);
+            // Normals judged, and those of them that a normal against the ray would fail.
+            let (mut judged, mut telling) = (0usize, 0usize);
+            at_moments(made, &mut |world, book, shapes, count| {
+                for _ in 0..count {
+                    let filter = query::draw_filter(&mut rng, shapes);
+                    let ray = query::draw_ray(&mut rng, shapes, made.center, made.half);
+                    let at = format!(
+                        "seed {seed:#x}, scene {case}, tick {}, ray {asked}: {ray:?}, {filter:?}",
+                        world.tick()
+                    );
+                    let truth = query::ray_truth(shapes, &filter, &ray);
+                    let (given, by) = (engine_ray(&ray), engine_filter(&filter, book));
+                    let hits = ray_all(world, &given, &by);
+                    let listed: Vec<(u32, f64)> = hits
+                        .iter()
+                        .map(|h| (h.shape.index(), f64::from(h.distance)))
+                        .collect();
+                    if let Err(why) = query::check_ray_all(&truth, &ray, &listed) {
+                        panic!("{at}: all hits: {why}");
+                    }
+                    let direction = unit(ray.direction);
+                    for h in &hits {
+                        let shape = shapes
+                            .iter()
+                            .find(|s| s.index == h.shape.index())
+                            .expect("checked by the rule above");
+                        assert!(
+                            scene::shape_id(h.shape) == shape.id
+                                && scene::body_id(h.body) == shape.body_id,
+                            "{at}: the hit names {:?} of {:?}; shape {} is another, or of \
+                             another body",
+                            h.shape,
+                            h.body,
+                            shape.index
+                        );
+                        let d = f64::from(h.distance);
+                        let (point, normal) = (base::v3(h.point), base::v3(h.normal));
+                        let off = norm(sub(point, add(ray.origin, scale(direction, d))));
+                        let allowed =
+                            query::tolerance(d) + query::POINT_GAPS * ulp32(max_abs(point));
+                        assert!(
+                            within(off, allowed),
+                            "{at}: the point {point:?} of the hit on shape {} is {off:e} m from \
+                             origin + distance * direction (allowed {allowed:e})",
+                            shape.index
+                        );
+                        assert!(
+                            within((norm(normal) - 1.0).abs(), NORMAL_LENGTH)
+                                && dot(normal, direction) <= NORMAL_AGAINST,
+                            "{at}: the normal {normal:?} of the hit on shape {} is not a unit \
+                             vector against the ray",
+                            shape.index
+                        );
+                        let t = truth
+                            .iter()
+                            .find(|t| t.index == shape.index)
+                            .expect("checked by the rule above");
+                        match query::check_normal(shape, t, &ray, normal) {
+                            Ok(false) => {}
+                            Ok(true) => {
+                                judged += 1;
+                                let against = scale(direction, -1.0);
+                                telling += usize::from(
+                                    query::check_normal(shape, t, &ray, against).is_err(),
+                                );
+                            }
+                            Err(why) => panic!("{at}: {why}"),
+                        }
+                    }
+                    // The nearest hit is the first of all hits, bit for bit.
+                    let nearest = world
+                        .ray_cast(&given, &by)
+                        .expect("ray_cast refused a valid ray");
+                    assert_eq!(
+                        nearest,
+                        hits.first().copied(),
+                        "{at}: ray_cast and the first hit of ray_cast_all"
+                    );
+                    let one = nearest.map(|h| (h.shape.index(), f64::from(h.distance)));
+                    if let Err(why) = query::check_ray_nearest(&truth, &ray, one) {
+                        panic!("{at}: the nearest hit: {why}");
+                    }
+                    // Counted with the oracle, not with what the engine reported.
+                    let must = truth.iter().filter(|t| t.must).count();
+                    asked += 1;
+                    hit += usize::from(must > 0);
+                    several += usize::from(must > 1);
+                }
+            });
+            assert_eq!(asked, QUERIES, "seed {seed:#x}, scene {case}: rays asked");
+            // The rays must be worth asking. A scene of 10 shapes may have no ray that
+            // hits two of them, so that part is asked of the larger scenes only.
+            assert!(
+                hit >= QUERIES / 10 && (several >= QUERIES / 100 || made.shape_count() < 100),
+                "seed {seed:#x}, scene {case}: of {QUERIES} rays, {hit} hit a shape and \
+                 {several} hit more than one"
+            );
+            // And the normals worth judging: a wrong one must be able to show. Counted in the
+            // plan fix run 2, for the 15 scenes of the three fixed seeds: 867 to 1,864.
+            assert!(
+                telling >= QUERIES / 50,
+                "seed {seed:#x}, scene {case}: of {judged} normals judged, a normal that is \
+                 always against the ray is wrong in only {telling}"
+            );
+            println!(
+                "AT-04-03: seed {seed:#x}, scene {case} ({} shapes at the start): {QUERIES} \
+                 rays, {hit} with a hit, {several} with more than one; {judged} normals judged, \
+                 {telling} of them where a normal against the ray is wrong",
+                made.shape_count()
+            );
+        }
+    }
+}
+
+// AT-04-03, volumes: "the same set for overlap queries" as "a brute-force test of every
+// shape", in ascending shape index.
+// Catches: a query that tests the shapes' boxes (CLAUDE.md, never 1), a tree walk that
+// stops early, a set in tree order, a shape of a disabled or filtered body, a count that
+// is not the size of the set.
+// Negative check (N-oracle, in this test): volumes tested against the boxes of the shapes
+// must be rejected.
+#[test]
+fn at_04_03_overlaps_equal_brute_force() {
+    for seed in seeds() {
+        check_the_rules_on_the_models(seed);
+        for (case, made) in scene::scenes_of(seed).iter().enumerate() {
+            let mut rng = Rng::new(seed, 0x2403 + case as u64);
+            let (mut asked, mut some) = (0usize, 0usize);
+            at_moments(made, &mut |world, book, shapes, count| {
+                for _ in 0..count {
+                    let filter = query::draw_filter(&mut rng, shapes);
+                    let (volume, q) = query::draw_volume(
+                        &mut rng,
+                        shapes,
+                        made.center,
+                        made.half,
+                        asked % 2 == 0,
+                    );
+                    let at = format!(
+                        "seed {seed:#x}, scene {case}, tick {}, volume {asked}: {volume:?}, \
+                         {filter:?}",
+                        world.tick()
+                    );
+                    let truth = query::overlap_truth(shapes, &filter, &volume);
+                    let (kind, position, rotation) = engine_volume(&volume, q);
+                    let by = engine_filter(&filter, book);
+                    let found = overlap_all(world, &kind, position, rotation, &by);
+                    let listed: Vec<u32> = found.iter().map(|h| h.index()).collect();
+                    if let Err(why) = query::check_overlap(&truth, &listed) {
+                        panic!("{at}: {why}");
+                    }
+                    for h in &found {
+                        assert!(
+                            shapes.iter().any(|s| s.id == scene::shape_id(*h)),
+                            "{at}: the set names {h:?}, which is not a shape in use"
+                        );
+                    }
+                    // Counted with the oracle, not with what the engine reported.
+                    asked += 1;
+                    some += usize::from(truth.iter().any(|t| t.must));
+                }
+            });
+            assert_eq!(
+                asked, QUERIES,
+                "seed {seed:#x}, scene {case}: volumes asked"
+            );
+            assert!(
+                some >= QUERIES / 10,
+                "seed {seed:#x}, scene {case}: of {QUERIES} volumes only {some} overlap a shape"
+            );
+            println!(
+                "AT-04-03: seed {seed:#x}, scene {case} ({} shapes at the start): {QUERIES} \
+                 boxes and spheres, {some} that overlap a shape",
+                made.shape_count()
+            );
+        }
+    }
+}
+
+/// A world with one body of each type at known places, for the argument rules: a static
+/// box at the origin, a kinematic sphere at x = 10, a dynamic sphere at x = 20, each 1 m
+/// across; a sleeping dynamic sphere at x = 30 and a disabled one at x = 40.
+fn row_of_bodies() -> (World, Vec<BodyHandle>) {
+    let mut world = base::new_world(&base::config(
+        base::tick_nanos(60),
+        None,
+        [0.0; 3],
+        base::capacities(8, 8, 1),
+    ));
+    let sphere = base::default_shape();
+    let cube = ShapeDesc {
+        kind: ShapeKind::Box {
+            half_extents: Vec3::new(0.5, 0.5, 0.5),
+        },
+        ..sphere
+    };
+    let mut bodies = Vec::new();
+    for (k, (body_type, shape)) in [
+        (BodyType::Static, cube),
+        (BodyType::Kinematic, sphere),
+        (BodyType::Dynamic, sphere),
+        (BodyType::Dynamic, sphere),
+        (BodyType::Dynamic, sphere),
+    ]
+    .into_iter()
+    .enumerate()
+    {
+        let body = world
+            .create_body(&BodyDesc {
+                body_type,
+                position: Vec3::new(10.0 * k as f32, 0.0, 0.0),
+                ..BodyDesc::default()
+            })
+            .expect("create_body refused a valid body");
+        world
+            .create_shape(body, &shape)
+            .expect("create_shape refused a valid shape");
+        bodies.push(body);
+    }
+    world.set_asleep(bodies[3], true).expect("set_asleep");
+    world.set_enabled(bodies[4], false).expect("set_enabled");
+    (world, bodies)
+}
+
+// AT-04-06 (BC-50; the rules: `docs/DECISIONS.md` D-042, point 4): a ray
+// whose direction is not a unit vector within 1e-3, or with a number that is not finite,
+// or with a negative length, is `InvalidArgument`; so is a query volume with a size that
+// is not positive or a rotation that is not a unit quaternion. A capsule or a hull as a
+// query volume is `Unsupported` until Phase 6. A disabled body is never found; a sleeping
+// one is. No query changes the world.
+// A ray that starts inside a shape hits it at distance 0 with the normal against the ray.
+// Catches: a NaN that reaches the tree walk, a direction that is used without being
+// normalised (the distances are then in other units), a query volume that is silently
+// replaced by its box or its ball, a disabled body that still answers queries, a ray from
+// inside a shape that misses it, finds its far side or has the normal of a face.
+// Negative check (N-oracle): each refused query is asked again with the one bad number
+// made good, and must then succeed with the hits written here. Every ray from inside is
+// one for which no surface normal of its shape is near the direction against the ray.
+#[test]
+fn at_04_06_query_arguments() {
+    check_the_row_with_the_oracle();
+    let (world, bodies) = row_of_bodies();
+    let before = base::image_of(&world);
+    let all = every_body();
+    // A ray along +x from x = -5, 100 m long: it meets the static box at 4.5 m, the
+    // kinematic sphere at 14.5, the dynamic one at 24.5 and the sleeping one at 34.5. The
+    // disabled body at x = 40 is not found.
+    let good = Ray {
+        origin: Vec3::new(-5.0, 0.0, 0.0),
+        direction: Vec3::new(1.0, 0.0, 0.0),
+        max_distance: 100.0,
+    };
+    let hits = ray_all(&world, &good, &all);
+    let found: Vec<(BodyHandle, f32)> = hits.iter().map(|h| (h.body, h.distance)).collect();
+    assert_eq!(found.len(), 4, "the hits of the good ray: {found:?}");
+    for (k, (body, distance)) in found.iter().enumerate() {
+        let want = 4.5 + 10.0 * k as f64;
+        assert!(
+            *body == bodies[k]
+                && within((f64::from(*distance) - want).abs(), query::tolerance(want)),
+            "hit {k} of the good ray is {body:?} at {distance}; body {k} is at {want} m"
+        );
+    }
+    // A direction of length 1 within 1e-3 is taken and normalised: the distances are
+    // metres, not multiples of the direction's length.
+    for length in [0.9995f32, 1.0005] {
+        let mut ray = good;
+        ray.direction = Vec3::new(length, 0.0, 0.0);
+        let hit = world
+            .ray_cast(&ray, &all)
+            .expect("ray_cast refused a direction of length 1 within 1e-3")
+            .expect("the ray along +x hits the static box");
+        assert!(
+            within((f64::from(hit.distance) - 4.5).abs(), query::tolerance(4.5)),
+            "with a direction of length {length} the box is at {} m, not at 4.5",
+            hit.distance
+        );
+    }
+    // A ray of length zero is a point: it finds what the point is inside, at distance 0.
+    let mut point = good;
+    point.origin = Vec3::new(10.0, 0.25, 0.0);
+    point.max_distance = 0.0;
+    let hit = world
+        .ray_cast(&point, &all)
+        .expect("ray_cast refused a ray of length 0")
+        .expect("a ray of length 0 from inside the kinematic sphere");
+    assert!(
+        hit.body == bodies[1] && hit.distance == 0.0,
+        "a ray of length 0 from inside the kinematic sphere gave {hit:?}"
+    );
+    // A ray that starts inside a shape hits it at distance 0, at its origin, with the
+    // normal against the ray (D-043, point 4): not the normal of the nearest face, not the
+    // face where the ray leaves, and no miss. For the box, the two spheres and the ray of
+    // length 0 above.
+    for (k, start, direction) in STARTS_INSIDE {
+        let ray = Ray {
+            origin: base::vec3(start),
+            direction: base::vec3(direction),
+            max_distance: 100.0,
+        };
+        check_the_hit_of_a_start_inside(&ray, &ray_all(&world, &ray, &all), bodies[k]);
+        let nearest = world.ray_cast(&ray, &all).expect("ray_cast");
+        check_the_hit_of_a_start_inside(&ray, nearest.as_slice(), bodies[k]);
+    }
+    check_the_hit_of_a_start_inside(&point, &[hit], bodies[1]);
+
+    let bad_rays: [(&str, Ray); 8] = [
+        (
+            "a direction of length 0",
+            Ray {
+                direction: Vec3::ZERO,
+                ..good
+            },
+        ),
+        (
+            "a direction of length 1.01",
+            Ray {
+                direction: Vec3::new(1.01, 0.0, 0.0),
+                ..good
+            },
+        ),
+        (
+            "a direction of length 0.99",
+            Ray {
+                direction: Vec3::new(0.0, 0.99, 0.0),
+                ..good
+            },
+        ),
+        (
+            "a NaN in the direction",
+            Ray {
+                direction: Vec3::new(1.0, f32::NAN, 0.0),
+                ..good
+            },
+        ),
+        (
+            "an infinite origin",
+            Ray {
+                origin: Vec3::new(f32::NEG_INFINITY, 0.0, 0.0),
+                ..good
+            },
+        ),
+        (
+            "a negative length",
+            Ray {
+                max_distance: -1.0,
+                ..good
+            },
+        ),
+        (
+            "an infinite length",
+            Ray {
+                max_distance: f32::INFINITY,
+                ..good
+            },
+        ),
+        (
+            "a length that is NaN",
+            Ray {
+                max_distance: f32::NAN,
+                ..good
+            },
+        ),
+    ];
+    for (what, ray) in bad_rays {
+        assert_eq!(
+            world.ray_cast(&ray, &all),
+            Err(PhysError::InvalidArgument),
+            "ray_cast with {what}"
+        );
+        assert_eq!(
+            world.ray_cast_all(&ray, &all, &mut [NO_HIT; 8]),
+            Err(PhysError::InvalidArgument),
+            "ray_cast_all with {what}"
+        );
+    }
+
+    // The filter: by type of body, and one body left out.
+    for (statics, kinematics, dynamics, want) in [
+        (true, false, false, vec![0]),
+        (false, true, false, vec![1]),
+        (false, false, true, vec![2, 3]),
+        (false, false, false, vec![]),
+    ] {
+        let mut by = every_body();
+        (by.statics, by.kinematics, by.dynamics) = (statics, kinematics, dynamics);
+        let got: Vec<BodyHandle> = ray_all(&world, &good, &by).iter().map(|h| h.body).collect();
+        let want: Vec<BodyHandle> = want.into_iter().map(|k: usize| bodies[k]).collect();
+        assert_eq!(
+            got, want,
+            "the ray with statics {statics}, kinematics {kinematics}, dynamics {dynamics}"
+        );
+    }
+    let mut by = every_body();
+    by.exclude_body = bodies[0];
+    let nearest = world
+        .ray_cast(&good, &by)
+        .expect("ray_cast")
+        .map(|h| h.body);
+    assert_eq!(
+        nearest,
+        Some(bodies[1]),
+        "the nearest hit with the static body left out"
+    );
+
+    // Volumes. A sphere of radius 1 at x = 10.9 touches the kinematic sphere only; one of
+    // radius 30 at x = 20 holds every enabled body.
+    let unit = Quat::IDENTITY;
+    let ball = ShapeKind::Sphere { radius: 1.0 };
+    let near = overlap_all(&world, &ball, Vec3::new(10.9, 0.0, 0.0), unit, &all);
+    assert_eq!(near.len(), 1, "a ball of 1 m at x = 10.9: {near:?}");
+    let wide = ShapeKind::Sphere { radius: 30.0 };
+    let every = overlap_all(&world, &wide, Vec3::new(20.0, 0.0, 0.0), unit, &all);
+    assert_eq!(
+        every.len(),
+        4,
+        "a ball of 30 m at x = 20 finds the four enabled bodies, not the disabled one: {every:?}"
+    );
+    assert!(
+        every.windows(2).all(|w| w[0].index() < w[1].index()),
+        "the set is not in ascending shape index: {every:?}"
+    );
+    // One room short: refused with the count, never a shorter set.
+    assert_eq!(
+        world.overlap(
+            &wide,
+            Vec3::new(20.0, 0.0, 0.0),
+            unit,
+            &all,
+            &mut [ShapeHandle::NONE; 3]
+        ),
+        Err(PhysError::BufferTooSmall { needed: 4 }),
+        "overlap with room for 3 of 4 shapes"
+    );
+    assert_eq!(
+        world.ray_cast_all(&good, &all, &mut [NO_HIT; 3]),
+        Err(PhysError::BufferTooSmall { needed: 4 }),
+        "ray_cast_all with room for 3 of 4 hits"
+    );
+
+    let at = Vec3::new(10.0, 0.0, 0.0);
+    let cube = |half: f32| ShapeKind::Box {
+        half_extents: Vec3::new(half, 1.0, 1.0),
+    };
+    let bad_volumes: [(&str, ShapeKind, Vec3, Quat); 6] = [
+        ("a radius of 0", ShapeKind::Sphere { radius: 0.0 }, at, unit),
+        (
+            "a negative radius",
+            ShapeKind::Sphere { radius: -1.0 },
+            at,
+            unit,
+        ),
+        (
+            "a radius that is NaN",
+            ShapeKind::Sphere { radius: f32::NAN },
+            at,
+            unit,
+        ),
+        ("a box with a side of 0", cube(0.0), at, unit),
+        (
+            "a position that is not finite",
+            ball,
+            Vec3::new(f32::INFINITY, 0.0, 0.0),
+            unit,
+        ),
+        (
+            "a rotation of length 2",
+            cube(1.0),
+            at,
+            Quat {
+                x: 0.0,
+                y: 0.0,
+                z: 0.0,
+                w: 2.0,
+            },
+        ),
+    ];
+    for (what, kind, position, rotation) in bad_volumes {
+        assert_eq!(
+            world.overlap(&kind, position, rotation, &all, &mut [ShapeHandle::NONE; 8]),
+            Err(PhysError::InvalidArgument),
+            "overlap with {what}"
+        );
+    }
+    // The same box with a side that is not zero is taken.
+    assert_eq!(
+        overlap_all(&world, &cube(1.0), at, unit, &all).len(),
+        1,
+        "a box of 2 m at x = 10"
+    );
+    // A capsule or a hull as the query volume needs the narrow-phase of Phase 6. It is
+    // refused, and never answered with its box or its ball.
+    let capsule = ShapeKind::Capsule {
+        half_height: 0.5,
+        radius: 0.5,
+    };
+    for kind in [capsule, ShapeKind::Hull { asset: 1 }] {
+        assert_eq!(
+            world.overlap(&kind, at, unit, &all, &mut [ShapeHandle::NONE; 8]),
+            Err(PhysError::Unsupported),
+            "overlap with the query volume {kind:?}"
+        );
+    }
+    assert!(
+        base::image_of(&world) == before,
+        "the queries of this test changed the world"
+    );
+}
+
+/// Rays that start inside a body of the row: the body's place in the row, the origin and
+/// the direction, which meets no other body.
+const STARTS_INSIDE: [(usize, V3, V3); 4] = [
+    (0, [0.1, 0.4, 0.0], [0.6, 0.8, 0.0]),
+    (0, [-0.45, 0.0, 0.1], [0.0, -0.6, 0.8]),
+    (1, [10.0, 0.25, 0.0], [0.6, 0.0, 0.8]),
+    (2, [20.0, 0.3, 0.2], [0.0, 0.6, -0.8]),
+];
+
+fn check_the_hit_of_a_start_inside(ray: &Ray, hits: &[RayHit], body: BodyHandle) {
+    let [hit] = hits else {
+        panic!("{ray:?} starts inside one body and meets no other; its hits: {hits:?}");
+    };
+    let (normal, against) = (base::v3(hit.normal), scale(base::v3(ray.direction), -1.0));
+    assert!(
+        hit.body == body && hit.distance == 0.0 && hit.point == ray.origin,
+        "{ray:?} starts inside {body:?} and must hit it at distance 0, at its origin: {hit:?}"
+    );
+    assert!(
+        within(norm(sub(normal, against)), query::NORMAL_TOLERANCE),
+        "{ray:?} starts inside {body:?}: the normal is {normal:?} and not against the ray"
+    );
+}
+
+/// The oracle's own geometry on the row of bodies, so that the numbers written in
+/// `at_04_06_query_arguments` (4.5 m, 14.5 m and so on) are not taken on trust.
+fn check_the_row_with_the_oracle() {
+    let at = |x: f64, solid: Solid| Placed {
+        solid,
+        pos: [x, 0.0, 0.0],
+        rot: qmat(IDENTITY_Q),
+    };
+    let row = [
+        at(0.0, Solid::Box { half: [0.5; 3] }),
+        at(10.0, Solid::Sphere { radius: 0.5 }),
+        at(20.0, Solid::Sphere { radius: 0.5 }),
+        at(30.0, Solid::Sphere { radius: 0.5 }),
+    ];
+    for (k, placed) in row.iter().enumerate() {
+        let entry = p04::geom::ray_entry(placed, [-5.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.0);
+        assert_eq!(entry, Some(4.5 + 10.0 * k as f64), "body {k} of the row");
+    }
+    // A ray from inside starts in its body and meets no other. The surface normals where
+    // it leaves, and on its way back where it would have come in, are far from the answer.
+    for (k, start, direction) in STARTS_INSIDE {
+        for (other, placed) in row.iter().enumerate() {
+            assert_eq!(
+                p04::geom::ray_entry(placed, start, direction, 0.0),
+                (other == k).then_some(0.0),
+                "the ray from {start:?} and body {other}"
+            );
+        }
+        let against = scale(direction, -1.0);
+        for way in [direction, against] {
+            let out = p04::geom::ray_exit(&row[k], start, way, 0.0).expect("a way out");
+            let x = add(start, scale(way, out));
+            let normals = p04::geom::surface_normals(&row[k], x, 1.0e-9);
+            assert!(
+                !normals.is_empty() && normals.iter().all(|(n, _)| norm(sub(*n, against)) > 0.2),
+                "the ray from {start:?}: a surface normal of body {k} is the answer: {normals:?}"
+            );
+        }
+    }
+    let touches =
+        |k: usize, x: f64, radius: f64| p04::geom::sphere_overlaps(&row[k], [x, 0.0, 0.0], radius);
+    assert!(touches(1, 10.9, 1.0) && !touches(0, 10.9, 1.0) && !touches(2, 10.9, 1.0));
+    assert!((0..4).all(|k| touches(k, 20.0, 30.0)));
+}
diff --git a/acceptance/tests/p04_reserve.rs b/acceptance/tests/p04_reserve.rs
new file mode 100644
index 0000000..47b996a
--- /dev/null
+++ b/acceptance/tests/p04_reserve.rs
@@ -0,0 +1,143 @@
+//! AT-04-04, the part that needs a counting allocator (gate item G4.5): "A `WorldConfig`,
+//! or a `reserve`, that asks for more than 2^24 bodies or more than 2^24 shapes returns
+//! `InvalidArgument`, allocates nothing and changes nothing (`ARCHITECTURE.md` 8: no
+//! `reserve` can ever meet such a request)." `docs/spec/ACCEPTANCE.md`, section 3, Phase 4.
+//! The same for more than 2^24 pairs: "a fixed upper limit of 2^24 like bodies, with the
+//! documented status when exceeded" (the user's decision of 2026-12-14,
+//! `docs/DECISIONS.md` D-042, point 5; `docs/research/BRIEF_CHANGES.md` BC-52).
+//!
+//! This file is a test binary of its own with one test in it: `support/p04_counting.rs`
+//! replaces the global allocator and counts every thread of the process but the test
+//! harness's own.
+//!
+//! Tolerance: none. "Reason: refused means unchanged, bit for bit."
+//!
+//! Not tested: a request for exactly 2^24, which is allowed. It needs the memory of 2^24
+//! records, and the test computers and CI are not asked for that.
+
+#[path = "support/p04_counting.rs"]
+mod counting;
+#[path = "support/p03.rs"]
+mod p03;
+
+use counting::{NOTHING, watch};
+use p03::rng::{Rng, seeds};
+use p03::scenes as base;
+use phys_world::{BodyDesc, CapacityKind, PhysError, World};
+
+/// The limit of the formats (`ARCHITECTURE.md` 8): an index has 24 bits. For pairs the
+/// limit is a decision (D-042, point 5).
+const LIMIT: u32 = 1 << 24;
+const LIMITED: [CapacityKind; 3] = [
+    CapacityKind::Bodies,
+    CapacityKind::Shapes,
+    CapacityKind::Pairs,
+];
+/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
+const CASES: usize = 100;
+
+fn config_with(kind: CapacityKind, count: u32) -> phys_world::WorldConfig {
+    let mut caps = base::capacities(16, 16, 1);
+    caps.pairs = 16;
+    match kind {
+        CapacityKind::Bodies => caps.bodies = count,
+        CapacityKind::Shapes => caps.shapes = count,
+        CapacityKind::Pairs => caps.pairs = count,
+        other => panic!("no limit is tested for {other:?}"),
+    }
+    base::config(base::tick_nanos(60), None, [0.0, -9.81, 0.0], caps)
+}
+
+// Catches: "an index that wraps at 24 bits"; a `reserve` that allocates first and checks
+// afterwards, or that allocates and then fails; a request that is cut down to the limit
+// without a word; a refusal that changes the capacity or the state.
+// Negative checks (N-oracle): the counter counts an allocation, a free and a
+// reallocation; making a world is counted; a `reserve` that the world can meet is counted
+// and raises the capacity.
+#[test]
+fn at_04_04_a_request_above_the_limit_allocates_nothing() {
+    counting::check_the_counter();
+    for seed in seeds() {
+        let mut rng = Rng::new(seed, 0x3404);
+        for case in 0..CASES {
+            let at = format!("seed {seed:#x}, case {case}");
+            let above = [
+                LIMIT + 1,
+                rng.int(i64::from(LIMIT) + 1, i64::from(u32::MAX)) as u32,
+                u32::MAX,
+            ];
+            // A `WorldConfig` above the limit.
+            for kind in LIMITED {
+                for count in above {
+                    let config = config_with(kind, count);
+                    let (refused, counts) = watch(|| World::new(&config).err());
+                    assert_eq!(
+                        refused,
+                        Some(PhysError::InvalidArgument),
+                        "{at}: World::new with room for {count} {kind:?}"
+                    );
+                    assert_eq!(
+                        counts, NOTHING,
+                        "{at}: [allocations, frees, reallocations] of World::new with room \
+                         for {count} {kind:?}"
+                    );
+                }
+            }
+            let config = config_with(CapacityKind::Bodies, 16);
+            let (world, counts) = watch(|| World::new(&config));
+            let mut world = world.expect("World::new refused a valid configuration");
+            assert!(
+                counts[0] > 0,
+                "N-oracle, {at}: making a world is not counted as allocating"
+            );
+            for _ in 0..rng.int(1, 16) {
+                world
+                    .create_body(&BodyDesc::default())
+                    .expect("create_body refused a valid body");
+            }
+
+            // A `reserve` above the limit.
+            for kind in LIMITED {
+                let room = world.capacity(kind);
+                assert_eq!(room, 16, "{at}: the capacity for {kind:?}");
+                for count in above {
+                    let (image, hash) = (base::image_of(&world), base::hash_of(&world));
+                    let (result, counts) = watch(|| world.reserve(kind, count));
+                    assert_eq!(
+                        result,
+                        Err(PhysError::InvalidArgument),
+                        "{at}: reserve of {count} {kind:?}, above the limit of 2^24"
+                    );
+                    assert_eq!(
+                        counts, NOTHING,
+                        "{at}: [allocations, frees, reallocations] of the refused reserve of \
+                         {count} {kind:?}"
+                    );
+                    assert!(
+                        base::image_of(&world) == image && base::hash_of(&world) == hash,
+                        "{at}: the refused reserve of {count} {kind:?} changed the state"
+                    );
+                    assert_eq!(
+                        world.capacity(kind),
+                        room,
+                        "{at}: the capacity after the refused reserve of {count} {kind:?}"
+                    );
+                }
+                let more = room + rng.int(1, 1000) as u32;
+                let (result, counts) = watch(|| world.reserve(kind, more));
+                result.unwrap_or_else(|why| {
+                    panic!("{at}: reserve of {more} {kind:?} was refused: {why:?}")
+                });
+                assert!(
+                    counts[0] + counts[2] > 0,
+                    "N-oracle, {at}: a reserve from {room} to {more} {kind:?} is not counted \
+                     as allocating"
+                );
+                assert!(
+                    world.capacity(kind) >= more,
+                    "{at}: the capacity after the reserve of {more} {kind:?}"
+                );
+            }
+        }
+    }
+}
diff --git a/acceptance/tests/support/p03_image.rs b/acceptance/tests/support/p03_image.rs
index 87b210c..96a21d6 100644
--- a/acceptance/tests/support/p03_image.rs
+++ b/acceptance/tests/support/p03_image.rs
@@ -4,10 +4,31 @@
 //!
 //! This is a helper, not an oracle: it computes no physical value. The hash it gives is
 //! the FNV-1a of `p03_num.rs` over bytes the engine wrote.
+//!
+//! It reads image format versions 1 and 2 (the user's decision of 2026-12-14,
+//! `docs/DECISIONS.md` D-042, point 1). The frame is the same in both. Version 2 adds the
+//! enlarged box to a shape's record; the two tables are in `p03_layout.rs`.
 
 use super::num::fnv1a;
 use phys_world::{FieldKind, SectionSchema};
 
+/// The image format versions of `SNAPSHOT.md`. An image of any other version is refused.
+pub const FORMAT_VERSIONS: [u32; 2] = [1, 2];
+
+/// A description of sections 2 to 10, for `walk`.
+pub trait Tables {
+    /// The sections of an image of this format version.
+    fn of_version(&self, version: u32) -> &[SectionSchema];
+}
+
+/// One list of sections describes one format: the engine's `image_schema()` is the layout
+/// of the images the engine writes, so it is held against them whatever version they say.
+impl Tables for [SectionSchema] {
+    fn of_version(&self, _version: u32) -> &[SectionSchema] {
+        self
+    }
+}
+
 pub const HEADER_LEN: usize = 304;
 pub const MAGIC: [u8; 8] = *b"PHYSIMG\0";
 pub const END_MAGIC: [u8; 8] = *b"PHYSEND\0";
@@ -37,6 +58,11 @@ pub fn write_f32(bytes: &mut [u8], at: usize, value: f32) {
     write_u32(bytes, at, value.to_bits());
 }
 
+/// The image format version the header names (`SNAPSHOT.md` 2: 4 bytes at offset 8).
+pub fn format_version(bytes: &[u8]) -> u32 {
+    read_u32(bytes, 8)
+}
+
 /// Offset and length of sections 1 to 11 (index 0 is section 1).
 #[derive(Clone, Copy, Debug)]
 pub struct Frame {
@@ -54,10 +80,10 @@ pub fn parse_frame(bytes: &[u8]) -> Result<Frame, String> {
     if bytes[0..8] != MAGIC {
         return Err("the magic is wrong".into());
     }
-    if read_u32(bytes, 8) != 1 {
+    if !FORMAT_VERSIONS.contains(&format_version(bytes)) {
         return Err(format!(
-            "image format version {}, expected 1",
-            read_u32(bytes, 8)
+            "image format version {}, expected one of {FORMAT_VERSIONS:?}",
+            format_version(bytes)
         ));
     }
     if read_u32(bytes, 20) != 0 || read_u32(bytes, 36) != 0 {
@@ -145,8 +171,9 @@ pub struct FieldAt {
 /// parts of a section end where the section ends; the fields of a part start at 0, follow
 /// each other with no gap and end at the record length; a part with no fields has record
 /// length 0 and count 0 (`SNAPSHOT.md` section 3).
-pub fn walk(bytes: &[u8], schema: &[SectionSchema]) -> Result<Vec<FieldAt>, String> {
+pub fn walk<T: Tables + ?Sized>(bytes: &[u8], tables: &T) -> Result<Vec<FieldAt>, String> {
     let frame = parse_frame(bytes)?;
+    let schema = tables.of_version(format_version(bytes));
     if schema.len() != 9 {
         return Err(format!(
             "the schema has {} sections, expected 9 (sections 2 to 10)",
@@ -348,6 +375,12 @@ pub fn mutate(bytes: &mut [u8], field: &FieldAt, variant: usize) -> bool {
 /// Every other field is a link, a count-like value or an asset reference; a change to one
 /// of those may be refused, and a refusal counts (`SNAPSHOT.md` section 5, check 4): the
 /// loader did not drop the field. What never passes is a loaded world with the old hash.
+///
+/// The list holds the fields of format version 1, which version 2 has too. `p03_state.rs`
+/// changes every field the engine's schema names, so it changes the two box fields of
+/// version 2 as well; that at least one change of each is accepted is asserted by the
+/// Phase 4 test of the boxes in the image (`acceptance/tests/p04_image.rs`), because this
+/// list must hold for an engine that still writes version 1.
 pub const VALUE_FIELDS: [(&str, &str); 28] = [
     ("world", "tick"),
     ("world", "tick_nanos"),
diff --git a/acceptance/tests/support/p03_layout.rs b/acceptance/tests/support/p03_layout.rs
index b7fda73..56bcb45 100644
--- a/acceptance/tests/support/p03_layout.rs
+++ b/acceptance/tests/support/p03_layout.rs
@@ -1,8 +1,17 @@
-//! The byte layout of the portable image, format version 1, as the test's own table: written
-//! from `docs/spec/SNAPSHOT.md` sections 1, 2 and 4 and from nothing else. Review finding
-//! m12 of `docs/phases/phase-03/P03-test-REVIEW.md`: without it an engine with another
-//! layout under format version 1, or with the body's origin where the document says "the
-//! centre of mass", passed every test.
+//! The byte layout of the portable image, format versions 1 and 2, as the test's own tables:
+//! written from `docs/spec/SNAPSHOT.md` sections 1, 2 and 4 and from nothing else. Review
+//! finding m12 of `docs/phases/phase-03/P03-test-REVIEW.md`: without it an engine with
+//! another layout under format version 1, or with the body's origin where the document says
+//! "the centre of mass", passed every test.
+//!
+//! **Two versions** (the user's decision of 2026-12-14, `docs/DECISIONS.md` D-042, point 1).
+//! Version 2 is version 1 with the enlarged box of `docs/spec/MATH.md` 5.2 at the end of a
+//! shape's record, 104 bytes in place of 80; nothing else differs. The version an image
+//! names in its header chooses the table it is held against, and the table the engine's
+//! schema is compared with is chosen by the length of its shape record. So an engine that
+//! writes version 1 is held to the table of version 1 as before, and no mixture of the two
+//! passes. `write_model` still writes version 1: the images it makes are wrong, or right, in
+//! what the two versions share.
 //!
 //! Three things live here, and none of them uses the engine:
 //! - `SECTIONS`: offsets, kinds and record lengths, to compare with `image_schema()`;
@@ -15,7 +24,7 @@
 //!
 //! This is a helper, not an oracle: it computes no physical value.
 
-use super::image::{self, END_MAGIC, FieldAt, MAGIC};
+use super::image::{self, END_MAGIC, FieldAt, MAGIC, Tables};
 use phys_world::{FieldKind as K, FieldSchema, PartSchema, SectionSchema};
 
 const fn field(name: &'static str, kind: K, offset: u32) -> FieldSchema {
@@ -84,18 +93,38 @@ const SHAPES: &[FieldSchema] = &[
     field("body", K::U32, 72),
     field("next_shape", K::U32, 76),
 ];
+/// Format version 2: the record of version 1 and then the enlarged box.
+const SHAPES_2: &[FieldSchema] = &[
+    field("generation", K::U32, 0),
+    field("in_use", K::U32, 4),
+    field("kind", K::U32, 8),
+    field("asset_slot", K::U32, 12),
+    field("size", K::Vec3, 16),
+    field("local_position", K::Vec3, 28),
+    field("local_rotation", K::Quat, 40),
+    field("density", K::F32, 56),
+    field("static_friction", K::F32, 60),
+    field("kinetic_friction", K::F32, 64),
+    field("restitution", K::F32, 68),
+    field("body", K::U32, 72),
+    field("next_shape", K::U32, 76),
+    field("aabb_min", K::Vec3, 80),
+    field("aabb_max", K::Vec3, 92),
+];
 
 /// Record lengths of SNAPSHOT.md section 4.
 pub const WORLD_LEN: u32 = 32;
 pub const ASSET_LEN: u32 = 20;
 pub const BODY_LEN: u32 = 156;
 pub const SHAPE_LEN: u32 = 80;
+/// The shape record of format version 2.
+pub const SHAPE_LEN_2: u32 = 104;
 pub const SLOT_LEN: u32 = 4;
 /// "or `0xFFFFFFFF` for none".
 pub const NONE: u32 = 0xFFFF_FFFF;
 
 /// Sections 2 to 10 of image format version 1.
-pub const SECTIONS: [SectionSchema; 9] = [
+const SECTIONS_1: [SectionSchema; 9] = [
     SectionSchema {
         id: 2,
         name: "world",
@@ -146,6 +175,37 @@ pub const SECTIONS: [SectionSchema; 9] = [
     },
 ];
 
+/// Section 6 of image format version 2.
+const SHAPES_SECTION_2: SectionSchema = SectionSchema {
+    id: 6,
+    name: "shapes",
+    parts: &[part("shapes", true, SHAPE_LEN_2, SHAPES_2)],
+};
+/// Sections 2 to 10 of image format version 2: version 1 with another section 6.
+const SECTIONS_2: [SectionSchema; 9] = {
+    let mut sections = SECTIONS_1;
+    assert!(sections[4].id == SHAPES_SECTION_2.id);
+    sections[4] = SHAPES_SECTION_2;
+    sections
+};
+
+/// The test's own tables of `SNAPSHOT.md` section 4, one for each format version.
+pub struct Versions {
+    one: [SectionSchema; 9],
+    two: [SectionSchema; 9],
+}
+
+pub const SECTIONS: Versions = Versions {
+    one: SECTIONS_1,
+    two: SECTIONS_2,
+};
+
+impl Tables for Versions {
+    fn of_version(&self, version: u32) -> &[SectionSchema] {
+        if version == 2 { &self.two } else { &self.one }
+    }
+}
+
 // ---------------------------------------------------------------- comparing two schemas
 
 /// One part of a schema as owned data, so that a test can make wrong copies of it. The
@@ -160,9 +220,11 @@ pub struct PartLayout {
     pub fields: Vec<(String, K, u32)>,
 }
 
-pub fn describe(schema: &[SectionSchema]) -> Vec<PartLayout> {
+/// The sections as owned data. Of the test's own tables it is version 1; `compare` turns
+/// that into version 2 where the other side has the shape record of version 2.
+pub fn describe<T: Tables + ?Sized>(tables: &T) -> Vec<PartLayout> {
     let mut out = Vec::new();
-    for section in schema {
+    for section in tables.of_version(1) {
         for part in section.parts {
             let mut fields: Vec<(String, K, u32)> = part
                 .fields
@@ -207,10 +269,39 @@ pub fn tiles(parts: &[PartLayout]) -> Result<(), String> {
     Ok(())
 }
 
+/// The length of the shape record, which is what tells the two format versions apart.
+fn shape_len(parts: &[PartLayout]) -> Option<u32> {
+    parts
+        .iter()
+        .find(|p| p.name == "shapes")
+        .map(|p| p.record_len)
+}
+
+/// `own` with the shape record of format version 2. Every other part stays as it is.
+fn with_boxes(own: &[PartLayout]) -> Vec<PartLayout> {
+    let mut parts = own.to_vec();
+    for part in parts.iter_mut().filter(|p| p.name == "shapes") {
+        part.record_len = SHAPE_LEN_2;
+        part.fields = SHAPES_2
+            .iter()
+            .map(|f| (f.name.to_string(), f.kind, f.offset))
+            .collect();
+    }
+    parts
+}
+
 /// The pass rule of the layout test for a schema: `other` is `own`, part for part and
 /// field for field: section number and name, part name, counted or not, record length, and
-/// every field's name, kind and offset.
+/// every field's name, kind and offset. `own` is version 1; if `other` has a shape record
+/// of 104 bytes it is held to version 2, every other part included.
 pub fn compare(own: &[PartLayout], other: &[PartLayout]) -> Result<(), String> {
+    if shape_len(own) == Some(SHAPE_LEN) && shape_len(other) == Some(SHAPE_LEN_2) {
+        return compare_parts(&with_boxes(own), other);
+    }
+    compare_parts(own, other)
+}
+
+fn compare_parts(own: &[PartLayout], other: &[PartLayout]) -> Result<(), String> {
     if own.len() != other.len() {
         return Err(format!(
             "{} parts, SNAPSHOT.md has {}",
@@ -695,10 +786,15 @@ fn close(what: &str, got: f64, want: f64, allowed: f64) -> Result<(), String> {
 /// The pass rule of the layout test for an image: the test's own table tiles it, and every
 /// value the test put into the world is at the offset, of the size and in the byte order
 /// that `SNAPSHOT.md` gives, with the meaning it gives (the centre of mass in `position`,
-/// links as slot numbers, free slots as zeros).
+/// links as slot numbers, free slots as zeros). In format version 2 every shape in use also
+/// has a box by the rule of `NETCODE.md` 6: six finite numbers, no minimum above its
+/// maximum. That the box is the right one is not judged here: the Phase 4 test of the boxes
+/// in the image compares it with the shape's exact box (`acceptance/tests/p04_image.rs`).
 pub fn check(bytes: &[u8], want: &ExpectImage, limits: &Limits) -> Result<(), String> {
     let fields = image::walk(bytes, &SECTIONS)
         .map_err(|why| format!("the layout of SNAPSHOT.md does not fit the image: {why}"))?;
+    let boxes = image::format_version(bytes) == 2;
+    let shape_len = if boxes { SHAPE_LEN_2 } else { SHAPE_LEN };
     let r = Reader { bytes, fields };
 
     // Section 2.
@@ -790,11 +886,21 @@ pub fn check(bytes: &[u8], want: &ExpectImage, limits: &Limits) -> Result<(), St
         }
         if r.u32("shapes", k, "in_use")? == 0 {
             let start = r.at("shapes", k, "in_use")? + 4;
-            let end = r.at("shapes", k, "generation")? + SHAPE_LEN as usize;
+            let end = r.at("shapes", k, "generation")? + shape_len as usize;
             if bytes[start..end].iter().any(|&b| b != 0) {
                 return Err(format!("free shape slot {k} is not zero after in_use"));
             }
             shapes_free_found.push(k as u32);
+        } else if boxes {
+            let min = r.floats("shapes", k, "aabb_min", 3)?;
+            let max = r.floats("shapes", k, "aabb_max", 3)?;
+            let is_box =
+                (0..3).all(|i| min[i].is_finite() && max[i].is_finite() && min[i] <= max[i]);
+            if !is_box {
+                return Err(format!(
+                    "shape slot {k} is in use and its box is {min:?} to {max:?}"
+                ));
+            }
         }
     }
     let mut listed = shape_free.clone();
diff --git a/acceptance/tests/support/p04.rs b/acceptance/tests/support/p04.rs
new file mode 100644
index 0000000..ff63533
--- /dev/null
+++ b/acceptance/tests/support/p04.rs
@@ -0,0 +1,34 @@
+//! Helpers and oracles of the Phase 4 acceptance tests (`docs/spec/ACCEPTANCE.md`
+//! section 1). A test file includes this file once, after the Phase 3 one, which the
+//! files here use (`crate::p03`):
+//!
+//! ```text
+//! #[path = "support/p03.rs"]
+//! mod p03;
+//! #[path = "support/p04.rs"]
+//! mod p04;
+//! ```
+//!
+//! **Oracles** (`geom`, `bp`, `query`) are written from the mathematics and import nothing
+//! from the engine: the exact box of a shape, the brute-force pair finder, the brute-force
+//! ray and overlap tests, and the wrong models that the pass rules must reject.
+//! **Helpers** (`stored`, `scene`) build worlds through the engine's public API and read
+//! the bytes it wrote; they compute no expected value.
+//!
+//! Each test binary uses only part of this folder, so unused items are allowed here.
+
+#[allow(dead_code)]
+#[path = "p04_bp.rs"]
+pub mod bp;
+#[allow(dead_code)]
+#[path = "p04_geom.rs"]
+pub mod geom;
+#[allow(dead_code)]
+#[path = "p04_query.rs"]
+pub mod query;
+#[allow(dead_code)]
+#[path = "p04_scene.rs"]
+pub mod scene;
+#[allow(dead_code)]
+#[path = "p04_stored.rs"]
+pub mod stored;
diff --git a/acceptance/tests/support/p04_bp.rs b/acceptance/tests/support/p04_bp.rs
new file mode 100644
index 0000000..e21c387
--- /dev/null
+++ b/acceptance/tests/support/p04_bp.rs
@@ -0,0 +1,563 @@
+//! The brute-force pair finder and the pass rules of AT-04-01 and AT-04-02
+//! (`docs/spec/ACCEPTANCE.md`, Phase 4; `docs/spec/MATH.md` 5.2 and 5.3), and the model
+//! broad-phases that the rules must accept or reject (the N-oracles).
+//!
+//! **The oracle is independent of any broad-phase.** It gets, for every shape, a box that
+//! was computed from the shape's exact geometry in `f64` (`p04_geom.rs`), and it tests
+//! every pair of shapes: `ACCEPTANCE.md` section 1, "Brute-force pair finder. All pairs,
+//! exact AABB test." No tree, no grid, no sorting by an axis.
+//!
+//! The rules look at plain data, so the engine and the models are judged by the same
+//! code (`drive`). Nothing here imports the engine.
+
+use super::geom::{Box3, motion_box};
+use crate::p03::num::*;
+
+/// `MATH.md` 1: "contacts are made when closer than this". The reach box is the tight box
+/// grown by it (`MATH.md` 5.2).
+pub const SPECULATIVE_MARGIN: f64 = 0.02;
+/// `MATH.md` 1: "enlarged boxes in the broad-phase".
+pub const AABB_MARGIN: f64 = 0.1;
+
+/// How much larger than "its reach box plus `AABB_MARGIN`" a new enlarged box may be:
+/// 1e-5 m plus 1e-5 of the box's size and distance from the origin. Reason: the engine
+/// computes the box in `f32` and must round it outwards (the first rule below has no
+/// tolerance at all, so the engine needs room on this side). One `f32` step is 6e-8 of a
+/// number; 1e-5 is about 170 steps, and a ten-thousandth of `AABB_MARGIN`. A box that is
+/// "everything" or "twice the margin" is far outside it.
+pub const BOX_SLACK_ABS: f64 = 1.0e-5;
+pub const BOX_SLACK_REL: f64 = 1.0e-5;
+
+pub fn slack(b: &Box3) -> f64 {
+    BOX_SLACK_ABS + BOX_SLACK_REL * (b.reach() + b.extent())
+}
+
+/// One shape as the oracle sees it at one moment.
+#[derive(Clone, Debug)]
+pub struct ShapeView {
+    /// The same number for the same shape at every moment; another number for a new
+    /// shape in the same slot.
+    pub id: u64,
+    /// The shape index of `MATH.md` 5.3.
+    pub index: u32,
+    pub body: u32,
+    pub enabled: bool,
+    /// The body is dynamic and awake, or kinematic and moving (`MATH.md` 5.3).
+    pub active: bool,
+    pub moving_kinematic: bool,
+    /// The exact box of the shape.
+    pub tight: Box3,
+    /// `tight` grown by `SPECULATIVE_MARGIN`.
+    pub reach: Box3,
+    /// For a moving kinematic shape: the box of its motion over the next tick
+    /// (`MATH.md` 5.2), with the smallest `r_max` that is true (the shape's own).
+    pub motion: Option<Box3>,
+    /// The same box with the largest `r_max` an engine may take (the whole body's), grown
+    /// by the slack: the most an engine's motion box may cover.
+    pub motion_loose: Option<Box3>,
+    /// The stored pose of the body, for the box of the motion between two moments.
+    pub body_pos: V3,
+    pub body_rot: Q4,
+    /// The largest distance from `body_pos` to a point of the shape.
+    pub r_max: f64,
+}
+
+/// The shapes of a world at one moment, in ascending shape index, and the enlarged boxes
+/// the subject reports for them: `(id, index, box)` in the order it gave them.
+#[derive(Clone, Debug, Default)]
+pub struct Observation {
+    pub shapes: Vec<ShapeView>,
+    pub boxes: Vec<(u64, u32, Box3)>,
+}
+
+impl Observation {
+    fn find(&self, index: u32) -> Option<usize> {
+        self.shapes.binary_search_by_key(&index, |s| s.index).ok()
+    }
+}
+
+/// What made the boxes change since the observation before.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Since {
+    /// Commands between two ticks (or the start of the world).
+    Commands,
+    /// One step.
+    Step,
+}
+
+/// The rules for the enlarged boxes. They are what gives AT-04-01's second sentence a
+/// meaning: "nothing else than pairs whose enlarged AABBs overlap" says nothing if the
+/// enlarged boxes may be anything.
+/// 1. One box for each shape in use, in ascending shape index.
+/// 2. No tolerance: the box contains the shape's exact reach box.
+/// 3. A box that is new or has changed since `before` is not larger than the reach box
+///    grown by `AABB_MARGIN` and the slack. After a step, the reach box is the box of the
+///    shape's motion in that step (`MATH.md` 5.2; `ARCHITECTURE.md` 5, stage 6), so a
+///    refit to the end pose and a refit to the whole motion both pass.
+///
+/// A box that has not changed is only held to rule 2: it may be old (`MATH.md` 5.2: "it
+/// changes only when the reach box leaves it").
+pub fn check_boxes(
+    before: Option<&Observation>,
+    now: &Observation,
+    since: Since,
+) -> Result<(), String> {
+    if now.boxes.len() != now.shapes.len() {
+        return Err(format!(
+            "{} enlarged boxes for {} shapes in use",
+            now.boxes.len(),
+            now.shapes.len()
+        ));
+    }
+    for (s, &(id, index, b)) in now.shapes.iter().zip(&now.boxes) {
+        if id != s.id || index != s.index {
+            return Err(format!(
+                "the enlarged boxes are not one for each shape in ascending shape index: \
+                 box of shape {index} where shape {} is expected",
+                s.index
+            ));
+        }
+        if !b.is_finite() || (0..3).any(|i| b.min[i] > b.max[i]) {
+            return Err(format!("shape {index}: the enlarged box {b:?} is no box"));
+        }
+        if !b.contains(&s.reach) {
+            return Err(format!(
+                "shape {index}: the enlarged box {b:?} does not contain the reach box {:?} \
+                 (the exact box grown by SPECULATIVE_MARGIN)",
+                s.reach
+            ));
+        }
+        let old = before.and_then(|o| {
+            o.find(index)
+                .filter(|&k| o.shapes[k].id == id)
+                .map(|k| (o, k))
+        });
+        if let Some((o, k)) = old
+            && o.boxes[k].2 == b
+        {
+            continue;
+        }
+        let around = match (since, old) {
+            (Since::Step, Some((o, k))) => {
+                let was = &o.shapes[k];
+                motion_box(
+                    &was.reach,
+                    sub(s.body_pos, was.body_pos),
+                    was.r_max,
+                    qangle(qnormalize(was.body_rot), qnormalize(s.body_rot)),
+                )
+                .join(&s.reach)
+            }
+            _ => s.reach,
+        };
+        let allowed = around.grown(AABB_MARGIN + slack(&around));
+        if !allowed.contains(&b) {
+            return Err(format!(
+                "shape {index}: the new enlarged box {b:?} is larger than the reach box \
+                 {around:?} grown by AABB_MARGIN"
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// What a run of the pair rule saw, so that a test can say its scene held the cases it
+/// is about.
+#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
+pub struct PairStats {
+    /// Pairs the list must hold, over all ticks.
+    pub must: u64,
+    /// Of those: the exact boxes do not touch, the reach boxes do (inside the contact
+    /// margin).
+    pub margin_only: u64,
+    /// Of those: only a kinematic shape's motion box gives the pair.
+    pub motion_only: u64,
+    /// Of those: one shape is `LARGE_RATIO` times as large as the other, or more.
+    pub large_ratio: u64,
+    /// Pairs listed, over all ticks.
+    pub listed: u64,
+}
+
+/// The size ratio from which a pair counts as `PairStats::large_ratio`. AT-04-01: "sizes
+/// from 0.01 to 100 m in one scene (ratio 1e4)". A tenth of that: a shape of at most about
+/// 10 cm with one of at least about 10 m.
+pub const LARGE_RATIO: f64 = 1000.0;
+
+/// How many times as large the larger of the two shapes is, by the longest side of its
+/// exact box.
+fn size_ratio(a: &ShapeView, b: &ShapeView) -> f64 {
+    let (a, b) = (a.tight.extent(), b.tight.extent());
+    a.max(b) / a.min(b)
+}
+
+impl PairStats {
+    pub fn add(&mut self, o: &PairStats) {
+        self.must += o.must;
+        self.margin_only += o.margin_only;
+        self.motion_only += o.motion_only;
+        self.large_ratio += o.large_ratio;
+        self.listed += o.listed;
+    }
+}
+
+/// `MATH.md` 5.3, without the filter and the joints, which Phase 4 does not have: "the
+/// shapes are on different bodies; at least one body is dynamic and awake (or a moving
+/// kinematic one)". A disabled body has no pairs (`docs/DECISIONS.md` D-042).
+fn eligible(a: &ShapeView, b: &ShapeView) -> bool {
+    a.body != b.body && a.enabled && b.enabled && (a.active || b.active)
+}
+
+/// The pass rule of AT-04-01 for one tick. `obs` is the world before the step, `pairs`
+/// the list of shape indices the step produced, `reported` the count the step reported.
+///
+/// 1. The count reported is the length of the list.
+/// 2. AT-04-02: the list is in strictly ascending order of the key `(A << 32) | B`, with
+///    `A < B`.
+/// 3. No tolerance: the list holds every pair that `MATH.md` 5.3 allows and whose reach
+///    boxes overlap, and every such pair that a moving kinematic shape's motion box makes
+///    with a reach box. Brute force over all pairs.
+/// 4. It holds nothing else than pairs that 5.3 allows and whose enlarged boxes overlap,
+///    or that a motion box gives.
+pub fn check_pairs(
+    obs: &Observation,
+    pairs: &[(u32, u32)],
+    reported: u32,
+) -> Result<PairStats, String> {
+    if reported as usize != pairs.len() {
+        return Err(format!(
+            "the step reported {reported} pairs and listed {}",
+            pairs.len()
+        ));
+    }
+    for w in pairs.windows(2) {
+        if w[0] >= w[1] {
+            return Err(format!(
+                "the list is not in ascending key order: {:?} comes before {:?}",
+                w[0], w[1]
+            ));
+        }
+    }
+    let shapes = &obs.shapes;
+    for &(a, b) in pairs {
+        if a >= b {
+            return Err(format!("the pair ({a}, {b}) does not have A < B"));
+        }
+        let (Some(i), Some(j)) = (obs.find(a), obs.find(b)) else {
+            return Err(format!(
+                "the pair ({a}, {b}) names a shape that is not in use"
+            ));
+        };
+        let (sa, sb) = (&shapes[i], &shapes[j]);
+        if !eligible(sa, sb) {
+            return Err(format!(
+                "the pair ({a}, {b}) is not allowed by MATH.md 5.3: same body, a disabled \
+                 body, or neither body awake and dynamic nor a moving kinematic one"
+            ));
+        }
+        let (ea, eb) = (&obs.boxes[i].2, &obs.boxes[j].2);
+        let by_motion =
+            |m: &Option<Box3>, other: &Box3| m.as_ref().is_some_and(|m| m.overlaps(other));
+        if !(ea.overlaps(eb) || by_motion(&sa.motion_loose, eb) || by_motion(&sb.motion_loose, ea))
+        {
+            return Err(format!(
+                "the pair ({a}, {b}) is listed, but the enlarged boxes do not overlap and no \
+                 motion box gives it"
+            ));
+        }
+    }
+
+    let required = required_pairs(shapes);
+    let stats = PairStats {
+        listed: pairs.len() as u64,
+        ..PairStats::of_pairs(shapes, &required)
+    };
+    for (a, b, need) in required {
+        if pairs.binary_search(&(a, b)).is_err() {
+            return Err(format!(
+                "the pair ({a}, {b}) is missing: {}",
+                match need {
+                    Need::Motion =>
+                        "the motion box of a moving kinematic shape overlaps the other's reach box",
+                    Need::Overlap => "the exact boxes overlap",
+                    Need::Margin =>
+                        "the reach boxes overlap (the shapes are inside the contact margin)",
+                }
+            ));
+        }
+    }
+    Ok(stats)
+}
+
+/// Why a pair must be in the list.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Need {
+    /// The exact boxes overlap.
+    Overlap,
+    /// Only the reach boxes do: the shapes are inside the contact margin.
+    Margin,
+    /// Only a moving kinematic shape's motion box gives the pair.
+    Motion,
+}
+
+impl PairStats {
+    /// The counts of these required pairs, with nothing listed.
+    fn of_pairs(shapes: &[ShapeView], required: &[(u32, u32, Need)]) -> PairStats {
+        let view = |index: u32| {
+            let k = shapes.binary_search_by_key(&index, |s| s.index);
+            &shapes[k.expect("a required pair names a shape in use")]
+        };
+        let mut stats = PairStats::default();
+        for &(a, b, need) in required {
+            stats.must += 1;
+            match need {
+                Need::Overlap => {}
+                Need::Margin => stats.margin_only += 1,
+                Need::Motion => stats.motion_only += 1,
+            }
+            stats.large_ratio += u64::from(size_ratio(view(a), view(b)) >= LARGE_RATIO);
+        }
+        stats
+    }
+
+    /// What a list must hold for these shapes, with nothing listed: for a test that asks
+    /// what its scene contains before any broad-phase is asked.
+    pub fn of_required(shapes: &[ShapeView]) -> PairStats {
+        PairStats::of_pairs(shapes, &required_pairs(shapes))
+    }
+}
+
+/// The brute-force pair finder (`ACCEPTANCE.md` section 1): every pair of shapes that
+/// `MATH.md` 5.3 allows and whose reach boxes overlap, or that a moving kinematic shape's
+/// motion box makes with a reach box. All pairs, the exact boxes, in ascending key order.
+pub fn required_pairs(shapes: &[ShapeView]) -> Vec<(u32, u32, Need)> {
+    let mut out = Vec::new();
+    for i in 0..shapes.len() {
+        let a = &shapes[i];
+        for b in &shapes[i + 1..] {
+            let reach = a.reach.overlaps(&b.reach);
+            let motion = !reach
+                && (a.motion.as_ref().is_some_and(|m| m.overlaps(&b.reach))
+                    || b.motion.as_ref().is_some_and(|m| m.overlaps(&a.reach)));
+            if !(reach || motion) || !eligible(a, b) {
+                continue;
+            }
+            let need = if motion {
+                Need::Motion
+            } else if a.tight.overlaps(&b.tight) {
+                Need::Overlap
+            } else {
+                Need::Margin
+            };
+            out.push((a.index, b.index, need));
+        }
+    }
+    out
+}
+
+/// What the rules are run on: the engine, or a model.
+pub trait Subject {
+    /// The commands the host gives before the tick with this number (the first is 1).
+    fn commands(&mut self, tick: u64);
+    fn observe(&self) -> Observation;
+    /// One step: the pair list it produced, as shape indices, and the count it reported.
+    fn step(&mut self) -> (Vec<(u32, u32)>, u32);
+}
+
+/// What a test does after every tick: it gets the tick number and that tick's pair list.
+pub type EachTick<'a> = &'a mut dyn FnMut(u64, &[(u32, u32)]);
+
+/// Runs `ticks` ticks under the rules above. `each` is called after every tick, for the
+/// tests that also compare runs.
+pub fn drive(subject: &mut dyn Subject, ticks: u64, each: EachTick) -> Result<PairStats, String> {
+    let mut stats = PairStats::default();
+    let mut before: Option<Observation> = None;
+    for tick in 1..=ticks {
+        let fail = |why: String| format!("tick {tick}: {why}");
+        subject.commands(tick);
+        let start = subject.observe();
+        check_boxes(before.as_ref(), &start, Since::Commands).map_err(fail)?;
+        let (pairs, reported) = subject.step();
+        stats.add(&check_pairs(&start, &pairs, reported).map_err(fail)?);
+        let end = subject.observe();
+        check_boxes(Some(&start), &end, Since::Step).map_err(fail)?;
+        each(tick, &pairs);
+        before = Some(end);
+    }
+    Ok(stats)
+}
+
+// ---------------------------------------------------------------- models (N-oracles)
+
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum ModelKind {
+    Static,
+    Kinematic,
+    Dynamic,
+    /// Dynamic and asleep: it does not move.
+    Asleep,
+}
+
+/// One body of a model world: a ball that moves in a straight line.
+#[derive(Clone, Copy, Debug)]
+pub struct ModelBody {
+    pub kind: ModelKind,
+    pub pos: V3,
+    pub vel: V3,
+    pub radius: f64,
+}
+
+/// The broad-phases the rules are tried on. `Reference` is `MATH.md` 5.2 and 5.3 as
+/// written; the rules must accept it. Each of the others has one fault; the rules must
+/// reject it.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum ModelBroadPhase {
+    Reference,
+    /// AT-04-01's second N-mutation: the enlarged box is made from the tight box, not
+    /// from the reach box.
+    TightBoxEnlarged,
+    /// AT-04-01's first N-mutation: a moved shape keeps the box it was created with.
+    NoRefit,
+    /// No motion box for a moving kinematic shape: its pairs come a tick late.
+    NoMotionBox,
+    /// AT-04-02's N-mutation: the list is not sorted.
+    Unsorted,
+    /// Every allowed pair is listed, whatever the boxes say.
+    EveryPair,
+    /// Every box reaches 1 km further than the shape.
+    HugeBoxes,
+    /// Two sleeping bodies, or a sleeping and a static one, are listed like awake ones.
+    IgnoresSleep,
+}
+
+#[derive(Clone)]
+pub struct ModelWorld {
+    pub which: ModelBroadPhase,
+    pub tick_seconds: f64,
+    pub bodies: Vec<ModelBody>,
+    boxes: Vec<Box3>,
+}
+
+fn ball(b: &ModelBody) -> Box3 {
+    Box3 {
+        min: b.pos,
+        max: b.pos,
+    }
+    .grown(b.radius)
+}
+
+impl ModelWorld {
+    pub fn new(which: ModelBroadPhase, tick_seconds: f64, bodies: Vec<ModelBody>) -> ModelWorld {
+        let mut world = ModelWorld {
+            which,
+            tick_seconds,
+            bodies,
+            boxes: Vec::new(),
+        };
+        world.boxes = world.bodies.iter().map(|b| world.fresh(b)).collect();
+        world
+    }
+
+    fn moves(b: &ModelBody) -> bool {
+        b.kind != ModelKind::Static && b.kind != ModelKind::Asleep && b.vel != [0.0; 3]
+    }
+
+    fn fresh(&self, b: &ModelBody) -> Box3 {
+        let tight = ball(b);
+        match self.which {
+            ModelBroadPhase::TightBoxEnlarged => tight.grown(AABB_MARGIN),
+            ModelBroadPhase::HugeBoxes => tight.grown(1000.0),
+            _ => tight.grown(SPECULATIVE_MARGIN).grown(AABB_MARGIN),
+        }
+    }
+
+    fn refit(&mut self) {
+        for k in 0..self.bodies.len() {
+            let b = self.bodies[k];
+            let asked = match self.which {
+                ModelBroadPhase::NoRefit => continue,
+                ModelBroadPhase::TightBoxEnlarged => ball(&b),
+                _ => ball(&b).grown(SPECULATIVE_MARGIN),
+            };
+            if !self.boxes[k].contains(&asked) {
+                self.boxes[k] = self.fresh(&b);
+            }
+        }
+    }
+
+    fn view(&self, k: usize) -> ShapeView {
+        let b = &self.bodies[k];
+        let tight = ball(b);
+        let reach = tight.grown(SPECULATIVE_MARGIN);
+        let moving_kinematic = b.kind == ModelKind::Kinematic && b.vel != [0.0; 3];
+        let motion = moving_kinematic
+            .then(|| motion_box(&reach, scale(b.vel, self.tick_seconds), b.radius, 0.0));
+        ShapeView {
+            id: k as u64,
+            index: k as u32,
+            body: k as u32,
+            enabled: true,
+            active: b.kind == ModelKind::Dynamic || moving_kinematic,
+            moving_kinematic,
+            tight,
+            reach,
+            motion,
+            motion_loose: motion.map(|m| m.grown(slack(&m))),
+            body_pos: b.pos,
+            body_rot: IDENTITY_Q,
+            r_max: b.radius,
+        }
+    }
+}
+
+impl Subject for ModelWorld {
+    fn commands(&mut self, _tick: u64) {}
+
+    fn observe(&self) -> Observation {
+        Observation {
+            shapes: (0..self.bodies.len()).map(|k| self.view(k)).collect(),
+            boxes: self
+                .boxes
+                .iter()
+                .enumerate()
+                .map(|(k, b)| (k as u64, k as u32, *b))
+                .collect(),
+        }
+    }
+
+    fn step(&mut self) -> (Vec<(u32, u32)>, u32) {
+        let views: Vec<ShapeView> = (0..self.bodies.len()).map(|k| self.view(k)).collect();
+        let mut pairs = Vec::new();
+        for i in 0..views.len() {
+            for j in i + 1..views.len() {
+                let (a, b) = (&views[i], &views[j]);
+                let allowed = match self.which {
+                    ModelBroadPhase::IgnoresSleep => a.body != b.body,
+                    _ => eligible(a, b),
+                };
+                let by_motion = |m: &Option<Box3>, other: &Box3| {
+                    self.which != ModelBroadPhase::NoMotionBox
+                        && m.as_ref().is_some_and(|m| m.overlaps(other))
+                };
+                let found = self.which == ModelBroadPhase::EveryPair
+                    || self.boxes[i].overlaps(&self.boxes[j])
+                    || by_motion(&a.motion, &self.boxes[j])
+                    || by_motion(&b.motion, &self.boxes[i]);
+                if allowed && found {
+                    pairs.push((i as u32, j as u32));
+                }
+            }
+        }
+        if self.which == ModelBroadPhase::Unsorted {
+            pairs.reverse();
+        }
+        let dt = self.tick_seconds;
+        for b in &mut self.bodies {
+            if ModelWorld::moves(b) {
+                b.pos = add(b.pos, scale(b.vel, dt));
+            }
+        }
+        self.refit();
+        let count = pairs.len() as u32;
+        (pairs, count)
+    }
+}
diff --git a/acceptance/tests/support/p04_counting.rs b/acceptance/tests/support/p04_counting.rs
new file mode 100644
index 0000000..2979b6d
--- /dev/null
+++ b/acceptance/tests/support/p04_counting.rs
@@ -0,0 +1,235 @@
+//! A counting allocator for the test binaries of Phase 4 that must show "allocates
+//! nothing" (gate item E6; AT-04-04).
+//!
+//! A binary that includes this file replaces the global allocator and counts every thread
+//! but one: an allocation by any thread of the test or of the engine while the window is
+//! open is counted. So such a binary holds one test, and nothing else runs in its process
+//! while the test does. The file is not part of `support/p04.rs` for that reason: a test
+//! binary takes it by name.
+//!
+//! **The thread that is not counted is the test harness's own.** It prints "has been
+//! running for over 60 seconds" when a test takes that long, and it allocates to do so,
+//! whatever the test is doing at that moment. Found in the plan fix run of 2026-12-15, on
+//! a slow engine: 2 allocations, 2 frees and 1 reallocation "inside" a step that allocates
+//! nothing (`docs/phases/phase-04/NOTES.md`). The harness's thread is told from the others
+//! by one fact: it has allocated before the test body starts. What it does inside a window
+//! is kept apart and can be printed (`of_the_harness`).
+//!
+//! It is the allocator of `p03_alloc.rs` with that one difference. That file is locked and
+//! keeps its own copy, which counts the harness too.
+
+use std::alloc::{GlobalAlloc, Layout, System};
+use std::cell::Cell;
+use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
+
+static WATCHING: AtomicBool = AtomicBool::new(false);
+/// Set by `check_the_counter`, the first call of a test body.
+static TEST_HAS_STARTED: AtomicBool = AtomicBool::new(false);
+/// Allocations, frees and reallocations inside windows: of the counted threads, and of
+/// the harness's thread.
+static COUNTED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
+static HARNESS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
+
+/// `[allocations, frees, reallocations]` of a window in which nothing was counted.
+pub const NOTHING: [u64; 3] = [0; 3];
+
+const ALLOCATION: usize = 0;
+const FREE: usize = 1;
+const REALLOCATION: usize = 2;
+
+#[derive(Clone, Copy, PartialEq, Eq)]
+enum Thread {
+    /// It has not allocated yet.
+    New,
+    /// Its first allocation came before the test body started.
+    Harness,
+    /// The test's own thread, and every thread whose first allocation came later.
+    Counted,
+}
+
+thread_local! {
+    // A constant with nothing to drop: reading it does not allocate.
+    static THREAD: Cell<Thread> = const { Cell::new(Thread::New) };
+}
+
+/// The system allocator with counters in front of it. It counts only while `WATCHING` is
+/// set, and it never allocates itself.
+struct Counting;
+
+fn note(what: usize) {
+    // A thread that is ending may have no thread-local value any more: it is counted.
+    let thread = THREAD.try_with(|thread| {
+        if thread.get() == Thread::New {
+            thread.set(if TEST_HAS_STARTED.load(Ordering::SeqCst) {
+                Thread::Counted
+            } else {
+                Thread::Harness
+            });
+        }
+        thread.get()
+    });
+    if WATCHING.load(Ordering::SeqCst) {
+        let counters = match thread {
+            Ok(Thread::Harness) => &HARNESS,
+            _ => &COUNTED,
+        };
+        counters[what].fetch_add(1, Ordering::SeqCst);
+    }
+}
+
+// SAFETY: every call is passed on unchanged to the system allocator, which upholds the
+// contract of `GlobalAlloc`; the counters are atomics, the thread's mark is a constant
+// thread-local without a destructor, and neither allocates.
+unsafe impl GlobalAlloc for Counting {
+    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
+        note(ALLOCATION);
+        // SAFETY: the caller's contract for `alloc` is the system allocator's.
+        unsafe { System.alloc(layout) }
+    }
+
+    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
+        note(ALLOCATION);
+        // SAFETY: the caller's contract for `alloc_zeroed` is the system allocator's.
+        unsafe { System.alloc_zeroed(layout) }
+    }
+
+    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
+        note(FREE);
+        // SAFETY: `ptr` came from this allocator, so from the system allocator, with `layout`.
+        unsafe { System.dealloc(ptr, layout) }
+    }
+
+    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
+        note(REALLOCATION);
+        // SAFETY: `ptr` came from the system allocator with `layout`; the caller upholds the rest.
+        unsafe { System.realloc(ptr, layout, new_size) }
+    }
+}
+
+#[global_allocator]
+static GLOBAL: Counting = Counting;
+
+fn read(counters: &[AtomicU64; 3]) -> [u64; 3] {
+    [0, 1, 2].map(|k: usize| counters[k].load(Ordering::SeqCst))
+}
+
+/// What the harness's thread did inside windows so far. Not counted, and worth printing.
+pub fn of_the_harness() -> [u64; 3] {
+    read(&HARNESS)
+}
+
+/// Runs `inside` with the counters on and returns what it added to them:
+/// `[allocations, frees, reallocations]`.
+pub fn watch<T>(inside: impl FnOnce() -> T) -> (T, [u64; 3]) {
+    assert!(
+        TEST_HAS_STARTED.load(Ordering::SeqCst),
+        "a test calls check_the_counter first: before it, its own thread is not counted"
+    );
+    let before = read(&COUNTED);
+    WATCHING.store(true, Ordering::SeqCst);
+    let value = inside();
+    WATCHING.store(false, Ordering::SeqCst);
+    let after = read(&COUNTED);
+    (value, [0, 1, 2].map(|k: usize| after[k] - before[k]))
+}
+
+/// What a helper thread has been told, and what it has answered.
+const WAIT: u32 = 0;
+const READY: u32 = 1;
+const ALLOCATE: u32 = 2;
+const DONE: u32 = 3;
+
+fn wait_for(state: &AtomicU32, wanted: u32) {
+    while state.load(Ordering::SeqCst) != wanted {
+        std::thread::yield_now();
+    }
+}
+
+/// A thread that allocates once, says it is ready, and on a word allocates and frees once
+/// more.
+fn helper(state: &'static AtomicU32) -> std::thread::JoinHandle<()> {
+    let thread = std::thread::spawn(move || {
+        drop(std::hint::black_box(Box::new(1u64)));
+        state.store(READY, Ordering::SeqCst);
+        wait_for(state, ALLOCATE);
+        drop(std::hint::black_box(Box::new(2u64)));
+        state.store(DONE, Ordering::SeqCst);
+        // It ends outside the window, after the word of the test.
+        wait_for(state, WAIT);
+    });
+    wait_for(state, READY);
+    thread
+}
+
+/// What the counter sees of a helper's one allocation and one free.
+fn seen_of(state: &'static AtomicU32, thread: std::thread::JoinHandle<()>) -> [u64; 3] {
+    let ((), counts) = watch(|| {
+        state.store(ALLOCATE, Ordering::SeqCst);
+        wait_for(state, DONE);
+    });
+    state.store(WAIT, Ordering::SeqCst);
+    thread.join().expect("a helper thread ends");
+    counts
+}
+
+/// The first call of a test: from here on its thread, and every thread that starts later,
+/// is counted.
+///
+/// The counter itself, before any world exists (N-oracle): one allocation, one free and
+/// one reallocation inside a window are each counted, on the test's thread and on a thread
+/// that started after the test did; nothing is counted when nothing allocates; and what a
+/// thread does that was there before the test started is kept apart.
+pub fn check_the_counter() {
+    static EARLY: AtomicU32 = AtomicU32::new(WAIT);
+    static LATE: AtomicU32 = AtomicU32::new(WAIT);
+    let early = helper(&EARLY);
+    TEST_HAS_STARTED.store(true, Ordering::SeqCst);
+    THREAD.with(|thread| thread.set(Thread::Counted));
+    let late = helper(&LATE);
+
+    let apart = of_the_harness();
+    assert_eq!(
+        seen_of(&EARLY, early),
+        NOTHING,
+        "an allocation by a thread that was there before the test started is counted"
+    );
+    let apart_after = of_the_harness();
+    assert!(
+        apart_after[ALLOCATION] > apart[ALLOCATION] && apart_after[FREE] > apart[FREE],
+        "what such a thread does is lost: {apart:?}, then {apart_after:?}"
+    );
+    assert_eq!(
+        seen_of(&LATE, late),
+        [1, 1, 0],
+        "N-oracle: an allocation and a free by a thread that the test or the engine \
+         started are not counted"
+    );
+
+    let (kept, counts) = watch(|| std::hint::black_box(Box::new(7u64)));
+    assert_eq!(
+        counts,
+        [1, 0, 0],
+        "N-oracle: a wrapper that allocates once is not counted as one allocation"
+    );
+    drop(kept);
+    let ((), counts) = watch(|| drop(std::hint::black_box(vec![1u8, 2, 3])));
+    assert_eq!(
+        counts,
+        [1, 1, 0],
+        "N-oracle: an allocation and its free are not counted as one each"
+    );
+    let mut buffer: Vec<u64> = Vec::with_capacity(1);
+    buffer.push(1);
+    let ((), counts) = watch(|| std::hint::black_box(&mut buffer).push(2));
+    assert_eq!(
+        counts,
+        [0, 0, 1],
+        "N-oracle: a growing buffer is not counted as one reallocation"
+    );
+    let (sum, counts) = watch(|| std::hint::black_box(buffer.iter().sum::<u64>()));
+    assert_eq!(
+        (sum, counts),
+        (3, NOTHING),
+        "the counter counts when nothing allocates"
+    );
+}
diff --git a/acceptance/tests/support/p04_geom.rs b/acceptance/tests/support/p04_geom.rs
new file mode 100644
index 0000000..f5b23e8
--- /dev/null
+++ b/acceptance/tests/support/p04_geom.rs
@@ -0,0 +1,642 @@
+//! Exact geometry in `f64` for the Phase 4 oracles (`docs/spec/ACCEPTANCE.md` section 1,
+//! "Oracles"): the box of a shape, of a reach and of a motion (`docs/spec/MATH.md` 5.2),
+//! where a ray enters a shape, how far a point is from a shape, and whether a box
+//! overlaps a shape.
+//!
+//! Nothing here comes from the engine, and nothing here knows a tree, a grid or any other
+//! search structure: every function looks at one shape, and the callers look at every
+//! shape (the brute-force rule of `ACCEPTANCE.md` section 1).
+//!
+//! Sources: the slab test for a ray and a box, and the closest point on a triangle, are
+//! from C. Ericson, "Real-Time Collision Detection" (2005), sections 5.3.3 and 5.1.5
+//! (written here from the mathematics, no code copied). The separating-axis test for two
+//! convex polyhedra uses the axis set of the same book, section 5.2.1: the face normals
+//! of both and the cross products of their edge directions.
+
+use crate::p03::mass::hull_triangles;
+use crate::p03::num::*;
+use std::sync::Arc;
+
+/// An axis-aligned box.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Box3 {
+    pub min: V3,
+    pub max: V3,
+}
+
+impl Box3 {
+    pub fn grown(&self, by: f64) -> Box3 {
+        Box3 {
+            min: [self.min[0] - by, self.min[1] - by, self.min[2] - by],
+            max: [self.max[0] + by, self.max[1] + by, self.max[2] + by],
+        }
+    }
+
+    pub fn moved(&self, d: V3) -> Box3 {
+        Box3 {
+            min: add(self.min, d),
+            max: add(self.max, d),
+        }
+    }
+
+    pub fn join(&self, o: &Box3) -> Box3 {
+        let mut b = *self;
+        for i in 0..3 {
+            b.min[i] = b.min[i].min(o.min[i]);
+            b.max[i] = b.max[i].max(o.max[i]);
+        }
+        b
+    }
+
+    /// Touching counts as overlapping.
+    #[inline(always)]
+    pub fn overlaps(&self, o: &Box3) -> bool {
+        self.min[0] <= o.max[0]
+            && o.min[0] <= self.max[0]
+            && self.min[1] <= o.max[1]
+            && o.min[1] <= self.max[1]
+            && self.min[2] <= o.max[2]
+            && o.min[2] <= self.max[2]
+    }
+
+    /// Whether `o` lies inside this box, faces included.
+    pub fn contains(&self, o: &Box3) -> bool {
+        (0..3).all(|i| self.min[i] <= o.min[i] && o.max[i] <= self.max[i])
+    }
+
+    /// The longest side.
+    pub fn extent(&self) -> f64 {
+        (0..3)
+            .map(|i| self.max[i] - self.min[i])
+            .fold(0.0, f64::max)
+    }
+
+    /// The largest coordinate, as a size.
+    pub fn reach(&self) -> f64 {
+        max_abs(self.min).max(max_abs(self.max))
+    }
+
+    pub fn is_finite(&self) -> bool {
+        self.min.iter().chain(&self.max).all(|x| x.is_finite())
+    }
+}
+
+/// A convex hull as the oracle sees it: the points the test gave, the faces found by
+/// brute force (`p03_mass::hull_triangles`), their planes and their edges.
+#[derive(Debug)]
+pub struct Hull {
+    pub points: Vec<V3>,
+    pub triangles: Vec<[usize; 3]>,
+    /// Unit normal pointing outwards and offset: inside is `n . x <= d`.
+    pub planes: Vec<(V3, f64)>,
+    pub edges: Vec<[usize; 2]>,
+}
+
+impl Hull {
+    pub fn new(points: &[V3]) -> Hull {
+        let triangles = hull_triangles(points);
+        let mut planes = Vec::new();
+        let mut edges: Vec<[usize; 2]> = Vec::new();
+        for t in &triangles {
+            let (a, b, c) = (points[t[0]], points[t[1]], points[t[2]]);
+            let n = unit(cross(sub(b, a), sub(c, a)));
+            planes.push((n, dot(n, a)));
+            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
+                let e = [u.min(v), u.max(v)];
+                if !edges.contains(&e) {
+                    edges.push(e);
+                }
+            }
+        }
+        Hull {
+            points: points.to_vec(),
+            triangles,
+            planes,
+            edges,
+        }
+    }
+}
+
+/// A shape in its own frame. The numbers are the exact `f64` of the `f32` the engine holds.
+#[derive(Clone, Debug)]
+pub enum Solid {
+    Sphere {
+        radius: f64,
+    },
+    Box {
+        half: V3,
+    },
+    /// Along Y, as `ShapeKind::Capsule`.
+    Capsule {
+        half_height: f64,
+        radius: f64,
+    },
+    Hull(Arc<Hull>),
+}
+
+/// A shape in the world: `x_world = pos + rot * x_shape`.
+#[derive(Clone, Debug)]
+pub struct Placed {
+    pub solid: Solid,
+    pub pos: V3,
+    pub rot: M3,
+}
+
+fn to_local(p: &Placed, x: V3) -> V3 {
+    mat_vec(mat_t(p.rot), sub(x, p.pos))
+}
+
+fn dir_to_local(p: &Placed, d: V3) -> V3 {
+    mat_vec(mat_t(p.rot), d)
+}
+
+fn column(m: M3, j: usize) -> V3 {
+    [m[0][j], m[1][j], m[2][j]]
+}
+
+impl Placed {
+    /// The smallest axis-aligned box around the shape.
+    pub fn tight_box(&self) -> Box3 {
+        let c = self.pos;
+        match &self.solid {
+            Solid::Sphere { radius } => Box3 { min: c, max: c }.grown(*radius),
+            Solid::Box { half } => {
+                let mut e = [0.0; 3];
+                for (i, row) in self.rot.iter().enumerate() {
+                    e[i] = row[0].abs() * half[0] + row[1].abs() * half[1] + row[2].abs() * half[2];
+                }
+                Box3 {
+                    min: sub(c, e),
+                    max: add(c, e),
+                }
+            }
+            Solid::Capsule {
+                half_height,
+                radius,
+            } => {
+                let a = scale(column(self.rot, 1), *half_height);
+                let e = [a[0].abs(), a[1].abs(), a[2].abs()];
+                Box3 {
+                    min: sub(c, e),
+                    max: add(c, e),
+                }
+                .grown(*radius)
+            }
+            Solid::Hull(hull) => {
+                let first = add(c, mat_vec(self.rot, hull.points[0]));
+                let mut b = Box3 {
+                    min: first,
+                    max: first,
+                };
+                for p in &hull.points {
+                    let w = add(c, mat_vec(self.rot, *p));
+                    b = b.join(&Box3 { min: w, max: w });
+                }
+                b
+            }
+        }
+    }
+
+    /// The largest distance from `from` to a point of the shape.
+    pub fn farthest(&self, from: V3) -> f64 {
+        let c = self.pos;
+        match &self.solid {
+            Solid::Sphere { radius } => norm(sub(c, from)) + radius,
+            Solid::Box { half } => {
+                let mut far: f64 = 0.0;
+                for corner in 0..8 {
+                    let l = [
+                        if corner & 1 == 0 { -half[0] } else { half[0] },
+                        if corner & 2 == 0 { -half[1] } else { half[1] },
+                        if corner & 4 == 0 { -half[2] } else { half[2] },
+                    ];
+                    far = far.max(norm(sub(add(c, mat_vec(self.rot, l)), from)));
+                }
+                far
+            }
+            Solid::Capsule {
+                half_height,
+                radius,
+            } => {
+                let a = scale(column(self.rot, 1), *half_height);
+                norm(sub(add(c, a), from)).max(norm(sub(sub(c, a), from))) + radius
+            }
+            Solid::Hull(hull) => hull
+                .points
+                .iter()
+                .map(|p| norm(sub(add(c, mat_vec(self.rot, *p)), from)))
+                .fold(0.0, f64::max),
+        }
+    }
+
+    /// A size for tolerances: the diameter of a ball around the shape's own origin.
+    pub fn size(&self) -> f64 {
+        2.0 * self.farthest(self.pos)
+    }
+
+    /// The corners of a box or a hull in the world; empty for the round shapes.
+    fn corners(&self) -> Vec<V3> {
+        match &self.solid {
+            Solid::Box { half } => (0..8)
+                .map(|corner| {
+                    let l = [
+                        if corner & 1 == 0 { -half[0] } else { half[0] },
+                        if corner & 2 == 0 { -half[1] } else { half[1] },
+                        if corner & 4 == 0 { -half[2] } else { half[2] },
+                    ];
+                    add(self.pos, mat_vec(self.rot, l))
+                })
+                .collect(),
+            Solid::Hull(hull) => hull
+                .points
+                .iter()
+                .map(|p| add(self.pos, mat_vec(self.rot, *p)))
+                .collect(),
+            _ => Vec::new(),
+        }
+    }
+}
+
+/// The box of a motion (`MATH.md` 5.2): `reach` joined with the same box moved by
+/// `displacement`, and grown by `r_max * angle`.
+pub fn motion_box(reach: &Box3, displacement: V3, r_max: f64, angle: f64) -> Box3 {
+    reach.join(&reach.moved(displacement)).grown(r_max * angle)
+}
+
+// ---------------------------------------------------------------- rays
+
+fn ray_sphere(o: V3, d: V3, radius: f64) -> Option<f64> {
+    let c = dot(o, o) - radius * radius;
+    if c <= 0.0 {
+        return Some(0.0);
+    }
+    let b = dot(o, d);
+    let disc = b * b - c;
+    if disc < 0.0 {
+        return None;
+    }
+    let t = -b - disc.sqrt();
+    (t >= 0.0).then_some(t)
+}
+
+/// Clips the ray against half-spaces `n . x <= d`. The entry distance, 0 if the origin is
+/// inside.
+fn ray_planes(o: V3, d: V3, planes: impl Iterator<Item = (V3, f64)>) -> Option<f64> {
+    let (mut enter, mut exit) = (0.0f64, f64::INFINITY);
+    for (n, offset) in planes {
+        let speed = dot(n, d);
+        let height = dot(n, o) - offset;
+        if speed == 0.0 {
+            if height > 0.0 {
+                return None;
+            }
+        } else if speed < 0.0 {
+            enter = enter.max(-height / speed);
+        } else {
+            exit = exit.min(-height / speed);
+        }
+        if enter > exit {
+            return None;
+        }
+    }
+    Some(enter)
+}
+
+/// Where the ray `origin + t * direction` (unit direction, `t >= 0`) enters the shape
+/// grown by `offset` (shrunk if negative): 0 if the origin is inside, `None` if the ray
+/// misses. Growing is by the radius for the round shapes and by the face offsets for a
+/// box and a hull, so a grown shape always contains the shape and a shrunk one is always
+/// inside it.
+pub fn ray_entry(p: &Placed, origin: V3, direction: V3, offset: f64) -> Option<f64> {
+    let o = to_local(p, origin);
+    let d = dir_to_local(p, direction);
+    match &p.solid {
+        Solid::Sphere { radius } => {
+            let r = radius + offset;
+            if r <= 0.0 {
+                return None;
+            }
+            ray_sphere(o, d, r)
+        }
+        Solid::Box { half } => {
+            let h = [half[0] + offset, half[1] + offset, half[2] + offset];
+            if h.iter().any(|x| *x <= 0.0) {
+                return None;
+            }
+            let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
+            let planes = (0..6).map(|k| {
+                let n = if k < 3 {
+                    axes[k]
+                } else {
+                    scale(axes[k - 3], -1.0)
+                };
+                (n, h[k % 3])
+            });
+            ray_planes(o, d, planes)
+        }
+        Solid::Capsule {
+            half_height,
+            radius,
+        } => {
+            let r = radius + offset;
+            if r <= 0.0 {
+                return None;
+            }
+            let hh = *half_height;
+            // A capsule is a cylinder and two balls. A ray that enters through a flat end
+            // of the cylinder is inside one of the balls there, so the side of the
+            // cylinder and the two balls are all the ways in.
+            let mut best: Option<f64> = None;
+            let mut take = |t: Option<f64>| {
+                if let Some(t) = t {
+                    best = Some(best.map_or(t, |b: f64| b.min(t)));
+                }
+            };
+            take(ray_sphere(sub(o, [0.0, hh, 0.0]), d, r));
+            take(ray_sphere(sub(o, [0.0, -hh, 0.0]), d, r));
+            let a = d[0] * d[0] + d[2] * d[2];
+            let c = o[0] * o[0] + o[2] * o[2] - r * r;
+            if c <= 0.0 {
+                // Inside the endless cylinder: inside the capsule if between the ends.
+                if o[1].abs() <= hh {
+                    take(Some(0.0));
+                }
+            } else if a > 0.0 {
+                let b = o[0] * d[0] + o[2] * d[2];
+                let disc = b * b - a * c;
+                if disc >= 0.0 {
+                    let t = (-b - disc.sqrt()) / a;
+                    if t >= 0.0 && (o[1] + t * d[1]).abs() <= hh {
+                        take(Some(t));
+                    }
+                }
+            }
+            best
+        }
+        Solid::Hull(hull) => ray_planes(o, d, hull.planes.iter().map(|(n, at)| (*n, at + offset))),
+    }
+}
+
+/// Where the same ray leaves the grown shape for good: `None` if it misses. The shape is
+/// convex, so the way out is the way in of the ray that comes back from beyond it.
+pub fn ray_exit(p: &Placed, origin: V3, direction: V3, offset: f64) -> Option<f64> {
+    let enter = ray_entry(p, origin, direction, offset)?;
+    let back = scale(direction, -1.0);
+    // A grown box or hull has corners that reach farther than the shape and the offset
+    // together, so the start of the way back moves out until it is outside.
+    let mut far = norm(sub(p.pos, origin)) + p.farthest(p.pos) + offset.max(0.0) + 1.0;
+    while ray_entry(p, add(origin, scale(direction, far)), back, offset) == Some(0.0) {
+        far *= 2.0;
+    }
+    // A ray that only just touches may miss on the way back, by rounding: then it leaves
+    // where it enters.
+    let length = ray_entry(p, add(origin, scale(direction, far)), back, offset);
+    Some(length.map_or(enter, |l| (far - l).max(enter)))
+}
+
+/// The outward unit normals the surface of the shape has within `slack` metres of the
+/// world point `x`, a point of the surface. Each comes with how far it may turn there, as
+/// the length of the difference of two unit vectors:
+/// - on a ball and a capsule there is one normal, from the nearest point of the centre or
+///   of the axis segment, and over `slack` metres it turns by `slack / radius` at the most
+///   (`x` minus its nearest point of a convex set changes by no more than `x` does);
+/// - on a box and a hull it is the normal of every face whose plane is within `slack` of
+///   `x`, and it does not turn. Inside a face that is one; at an edge or a corner it is
+///   each face that meets there.
+pub fn surface_normals(p: &Placed, x: V3, slack: f64) -> Vec<(V3, f64)> {
+    let l = to_local(p, x);
+    let mut out: Vec<(V3, f64)> = Vec::new();
+    match &p.solid {
+        Solid::Sphere { radius } => out.push((unit(l), slack / radius)),
+        Solid::Box { half } => {
+            for axis in 0..3 {
+                for sign in [-1.0, 1.0] {
+                    if (sign * l[axis] - half[axis]).abs() <= slack {
+                        let mut n = [0.0; 3];
+                        n[axis] = sign;
+                        out.push((n, 0.0));
+                    }
+                }
+            }
+        }
+        Solid::Capsule {
+            half_height,
+            radius,
+        } => {
+            let nearest = [0.0, l[1].clamp(-half_height, *half_height), 0.0];
+            out.push((unit(sub(l, nearest)), slack / radius));
+        }
+        Solid::Hull(hull) => {
+            for (n, at) in &hull.planes {
+                if (dot(*n, l) - at).abs() <= slack {
+                    out.push((*n, 0.0));
+                }
+            }
+        }
+    }
+    for (n, _) in &mut out {
+        *n = mat_vec(p.rot, *n);
+    }
+    out
+}
+
+// ---------------------------------------------------------------- distances
+
+fn closest_on_triangle(p: V3, a: V3, b: V3, c: V3) -> V3 {
+    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
+    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
+    if d1 <= 0.0 && d2 <= 0.0 {
+        return a;
+    }
+    let bp = sub(p, b);
+    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
+    if d3 >= 0.0 && d4 <= d3 {
+        return b;
+    }
+    let vc = d1 * d4 - d3 * d2;
+    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
+        return add(a, scale(ab, d1 / (d1 - d3)));
+    }
+    let cp = sub(p, c);
+    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
+    if d6 >= 0.0 && d5 <= d6 {
+        return c;
+    }
+    let vb = d5 * d2 - d1 * d6;
+    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
+        return add(a, scale(ac, d2 / (d2 - d6)));
+    }
+    let va = d3 * d6 - d5 * d4;
+    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
+        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
+        return add(b, scale(sub(c, b), w));
+    }
+    let denom = 1.0 / (va + vb + vc);
+    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
+}
+
+/// The distance from a world point to the shape; 0 inside it.
+pub fn point_distance(p: &Placed, x: V3) -> f64 {
+    let l = to_local(p, x);
+    match &p.solid {
+        Solid::Sphere { radius } => (norm(l) - radius).max(0.0),
+        Solid::Box { half } => {
+            let d = [
+                (l[0].abs() - half[0]).max(0.0),
+                (l[1].abs() - half[1]).max(0.0),
+                (l[2].abs() - half[2]).max(0.0),
+            ];
+            norm(d)
+        }
+        Solid::Capsule {
+            half_height,
+            radius,
+        } => {
+            let y = l[1].clamp(-half_height, *half_height);
+            (norm(sub(l, [0.0, y, 0.0])) - radius).max(0.0)
+        }
+        Solid::Hull(hull) => {
+            if hull.planes.iter().all(|(n, at)| dot(*n, l) <= *at) {
+                return 0.0;
+            }
+            hull.triangles
+                .iter()
+                .map(|t| {
+                    let q = closest_on_triangle(
+                        l,
+                        hull.points[t[0]],
+                        hull.points[t[1]],
+                        hull.points[t[2]],
+                    );
+                    norm(sub(l, q))
+                })
+                .fold(f64::INFINITY, f64::min)
+        }
+    }
+}
+
+/// Whether a ball of this centre and radius touches or overlaps the shape.
+pub fn sphere_overlaps(p: &Placed, center: V3, radius: f64) -> bool {
+    radius > 0.0 && point_distance(p, center) <= radius
+}
+
+/// The separating-axis test for two convex polyhedra given by their corners, their face
+/// normals and their edge directions. True if no axis separates them.
+fn polyhedra_overlap(
+    a: &[V3],
+    a_normals: &[V3],
+    a_edges: &[V3],
+    b: &[V3],
+    b_normals: &[V3],
+    b_edges: &[V3],
+) -> bool {
+    let separated = |axis: V3| {
+        let n2 = dot(axis, axis);
+        if n2 < 1e-24 {
+            // Parallel edges: no axis.
+            return false;
+        }
+        let span = |points: &[V3]| {
+            points
+                .iter()
+                .map(|p| dot(*p, axis))
+                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
+                    (lo.min(x), hi.max(x))
+                })
+        };
+        let (a_lo, a_hi) = span(a);
+        let (b_lo, b_hi) = span(b);
+        a_hi < b_lo || b_hi < a_lo
+    };
+    if a_normals.iter().chain(b_normals).any(|n| separated(*n)) {
+        return false;
+    }
+    for ea in a_edges {
+        for eb in b_edges {
+            if separated(unit_or_zero(cross(*ea, *eb))) {
+                return false;
+            }
+        }
+    }
+    true
+}
+
+fn unit_or_zero(v: V3) -> V3 {
+    let n = norm(v);
+    if n < 1e-12 {
+        [0.0; 3]
+    } else {
+        scale(v, 1.0 / n)
+    }
+}
+
+fn hull_edge_dirs(p: &Placed, hull: &Hull) -> Vec<V3> {
+    hull.edges
+        .iter()
+        .map(|e| unit_or_zero(mat_vec(p.rot, sub(hull.points[e[1]], hull.points[e[0]]))))
+        .collect()
+}
+
+/// Whether the box `q` (a `Placed` whose solid is a box) touches or overlaps the shape.
+pub fn box_overlaps(p: &Placed, q: &Placed) -> bool {
+    let Solid::Box { half } = &q.solid else {
+        panic!("oracle: the query shape of box_overlaps is a box");
+    };
+    if half.iter().any(|h| *h <= 0.0) {
+        return false;
+    }
+    // A ball around each: if the balls are apart, so are the shapes. This only saves
+    // time; it never says "overlap".
+    if norm(sub(p.pos, q.pos)) > p.farthest(p.pos) + q.farthest(q.pos) {
+        return false;
+    }
+    let q_axes = [column(q.rot, 0), column(q.rot, 1), column(q.rot, 2)];
+    match &p.solid {
+        Solid::Sphere { radius } => point_distance(q, p.pos) <= *radius,
+        Solid::Capsule {
+            half_height,
+            radius,
+        } => {
+            // The distance from a point to a box is a convex function of the point, so
+            // along the capsule's segment it has one valley: a ternary search finds it.
+            let a = scale(column(p.rot, 1), *half_height);
+            let at = |t: f64| point_distance(q, add(p.pos, scale(a, t)));
+            let (mut lo, mut hi) = (-1.0f64, 1.0f64);
+            for _ in 0..80 {
+                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
+                if at(m1) <= at(m2) {
+                    hi = m2;
+                } else {
+                    lo = m1;
+                }
+            }
+            at(0.5 * (lo + hi)).min(at(-1.0)).min(at(1.0)) <= *radius
+        }
+        Solid::Box { .. } => {
+            let p_axes = [column(p.rot, 0), column(p.rot, 1), column(p.rot, 2)];
+            polyhedra_overlap(
+                &q.corners(),
+                &q_axes,
+                &q_axes,
+                &p.corners(),
+                &p_axes,
+                &p_axes,
+            )
+        }
+        Solid::Hull(hull) => {
+            let normals: Vec<V3> = hull
+                .planes
+                .iter()
+                .map(|(n, _)| mat_vec(p.rot, *n))
+                .collect();
+            polyhedra_overlap(
+                &q.corners(),
+                &q_axes,
+                &q_axes,
+                &p.corners(),
+                &normals,
+                &hull_edge_dirs(p, hull),
+            )
+        }
+    }
+}
diff --git a/acceptance/tests/support/p04_query.rs b/acceptance/tests/support/p04_query.rs
new file mode 100644
index 0000000..25e31ac
--- /dev/null
+++ b/acceptance/tests/support/p04_query.rs
@@ -0,0 +1,687 @@
+//! The oracle and the pass rules of AT-04-03 (`docs/spec/ACCEPTANCE.md`, Phase 4;
+//! `docs/spec/MATH.md` 5.4 and 14): ray casts and overlap queries against "a brute-force
+//! test of every shape", and the wrong query models the rules must reject (the N-oracles).
+//!
+//! **Independent of any broad-phase:** every function here loops over every shape and asks
+//! `p04_geom.rs` about that one shape. The only shortcut is a ball around each shape that
+//! can say "this shape is too far to matter" and never anything else. Nothing here imports
+//! the engine.
+//!
+//! **What a hit is.** The engine works in `f32`, so a ray that passes a shape's surface
+//! within the tolerance may be reported either way. The oracle therefore asks three
+//! questions about each shape: does the ray enter the shape itself (the distance to
+//! compare), the shape shrunk by a band (then the hit **must** be reported), the shape
+//! grown by the band (only then it **may** be reported). The band is AT-04-03's own
+//! tolerance taken on the shape's size.
+
+use super::geom::{
+    Placed, Solid, box_overlaps, ray_entry, ray_exit, sphere_overlaps, surface_normals,
+};
+use crate::p03::num::*;
+use crate::p03::rng::Rng;
+
+/// AT-04-03: "distance within 1e-4 relative + 1e-5 m. Reason: the engine works in `f32`
+/// and the oracle in `f64`."
+pub const DISTANCE_REL: f64 = 1.0e-4;
+pub const DISTANCE_ABS: f64 = 1.0e-5;
+/// A hit's point is `origin + distance * direction`, stored in `f32`: beside the
+/// tolerance of the distance it may be off by this many gaps of an `f32` at the size of
+/// its largest coordinate. Reason: one rounding of the product, one of the sum and one of
+/// the stored value, each half a gap, and as much again for an origin given in `f32`.
+pub const POINT_GAPS: f64 = 4.0;
+/// AT-04-03 (`docs/DECISIONS.md` D-043, point 2): the normal of a hit is the shape's
+/// outward surface normal at the hit point. The length of the difference of the two
+/// vectors is within this, which is 0.06 degrees, and on a ball and a capsule within this
+/// and `e / r` together: a surface of radius `r` turns by that much over the distance `e`
+/// that the hit point itself may be off. Reason: 1e-3 is the engine's own rule for a unit
+/// vector it is given (`BodyDesc::rotation`: "unit length within 1e-3"). An `f32` normal
+/// turned by an `f32` rotation is good to about 1e-6, so an honest engine has room, and
+/// any other face, or the direction against the ray, is far outside.
+pub const NORMAL_TOLERANCE: f64 = 1.0e-3;
+
+/// The tolerance of a distance `d`.
+pub fn tolerance(d: f64) -> f64 {
+    DISTANCE_REL * d + DISTANCE_ABS
+}
+
+/// How a body takes part, as the image stores it.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Kind {
+    Static,
+    Kinematic,
+    Dynamic,
+}
+
+/// One shape of the world for the query oracle.
+#[derive(Clone, Debug)]
+pub struct QueryShape {
+    pub index: u32,
+    /// `generation << 32 | index`, the bits of its handle.
+    pub id: u64,
+    /// The same of its body.
+    pub body_id: u64,
+    pub kind: Kind,
+    pub enabled: bool,
+    pub placed: Placed,
+    /// The largest distance from `placed.pos` to a point of the shape.
+    pub radius: f64,
+}
+
+/// `QueryFilter` as plain data. `exclude_body` 0 excludes nothing.
+#[derive(Clone, Copy, Debug)]
+pub struct Filter {
+    pub statics: bool,
+    pub kinematics: bool,
+    pub dynamics: bool,
+    pub exclude_body: u64,
+}
+
+impl Filter {
+    pub const ALL: Filter = Filter {
+        statics: true,
+        kinematics: true,
+        dynamics: true,
+        exclude_body: 0,
+    };
+
+    /// A disabled body is never found (`docs/DECISIONS.md` D-042, point 4).
+    fn takes(&self, s: &QueryShape) -> bool {
+        s.enabled
+            && s.body_id != self.exclude_body
+            && match s.kind {
+                Kind::Static => self.statics,
+                Kind::Kinematic => self.kinematics,
+                Kind::Dynamic => self.dynamics,
+            }
+    }
+}
+
+/// A ray as the engine is given it: every number the exact `f64` of an `f32`. The engine
+/// normalises the direction; so does the oracle.
+#[derive(Clone, Copy, Debug)]
+pub struct RayCase {
+    pub origin: V3,
+    pub direction: V3,
+    pub max_distance: f64,
+}
+
+/// Where a ray starts, as seen from one shape.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Start {
+    /// Inside the shrunk shape: the hit is at distance 0 with the normal against the ray.
+    Inside,
+    /// Within the band of the surface: inside or outside, the engine may see either.
+    AtTheSurface,
+    /// Outside the grown shape: the hit is where the ray enters.
+    Outside,
+}
+
+/// What the oracle knows about one ray and one shape the ray may hit.
+#[derive(Clone, Copy, Debug)]
+pub struct RayTruth {
+    pub index: u32,
+    /// Where the ray enters the shape itself, if it does within the ray's length.
+    pub exact: Option<f64>,
+    /// The ray enters the shrunk shape well inside its length: the hit must be reported.
+    pub must: bool,
+    /// Where the ray enters the grown shape: no reported distance may be smaller.
+    pub earliest: f64,
+    /// Where the ray leaves the grown shape: no reported distance may be larger.
+    pub latest: f64,
+    pub start: Start,
+}
+
+fn band(size: f64) -> f64 {
+    tolerance(size)
+}
+
+/// Every shape the ray may hit, in ascending shape index. Brute force over all shapes.
+pub fn ray_truth(shapes: &[QueryShape], filter: &Filter, ray: &RayCase) -> Vec<RayTruth> {
+    let d = unit(ray.direction);
+    let max = ray.max_distance;
+    let mut out = Vec::new();
+    for s in shapes {
+        if !filter.takes(s) {
+            continue;
+        }
+        let b = band(2.0 * s.radius);
+        // Too far to matter: the ball around the shape, grown by the band, is not reached.
+        let to = sub(s.placed.pos, ray.origin);
+        let along = dot(to, d).clamp(0.0, max + tolerance(max));
+        if norm(sub(to, scale(d, along))) > s.radius + b {
+            continue;
+        }
+        let Some(earliest) = ray_entry(&s.placed, ray.origin, d, b) else {
+            continue;
+        };
+        if earliest > max + tolerance(max) {
+            continue;
+        }
+        let exact = ray_entry(&s.placed, ray.origin, d, 0.0).filter(|t| *t <= max);
+        let shrunk = ray_entry(&s.placed, ray.origin, d, -b);
+        let must = exact.is_some() && shrunk.is_some_and(|t| t <= max - tolerance(max));
+        out.push(RayTruth {
+            index: s.index,
+            exact,
+            must,
+            earliest,
+            latest: ray_exit(&s.placed, ray.origin, d, b).unwrap_or(earliest),
+            start: if shrunk == Some(0.0) {
+                Start::Inside
+            } else if earliest > 0.0 {
+                Start::Outside
+            } else {
+                Start::AtTheSurface
+            },
+        });
+    }
+    out
+}
+
+fn check_hit(truth: &[RayTruth], max: f64, index: u32, distance: f64) -> Result<(), String> {
+    let Ok(k) = truth.binary_search_by_key(&index, |t| t.index) else {
+        return Err(format!(
+            "shape {index} is reported at {distance}: the ray misses it by more than the \
+             tolerance, or the filter excludes it"
+        ));
+    };
+    let t = &truth[k];
+    if !distance.is_finite() || distance < 0.0 || distance > max + tolerance(max) {
+        return Err(format!(
+            "shape {index}: the distance {distance} is outside the ray's length {max}"
+        ));
+    }
+    match (t.must, t.exact) {
+        (true, Some(exact)) => {
+            if (distance - exact).abs() > tolerance(exact) {
+                return Err(format!(
+                    "shape {index}: distance {distance}, the oracle has {exact} (allowed {:e})",
+                    tolerance(exact)
+                ));
+            }
+        }
+        _ => {
+            if distance < t.earliest - tolerance(t.earliest) {
+                return Err(format!(
+                    "shape {index}: distance {distance} is before the ray can reach it ({})",
+                    t.earliest
+                ));
+            }
+            if distance > t.latest + tolerance(t.latest) {
+                return Err(format!(
+                    "shape {index}: distance {distance} is after the ray has left it ({})",
+                    t.latest
+                ));
+            }
+        }
+    }
+    Ok(())
+}
+
+/// The pass rule for the normal of one hit, on a shape that `truth` is about: the shape's
+/// outward surface normal where the ray enters it, within `NORMAL_TOLERANCE`; at an edge
+/// or a corner that of any face that meets there; for a ray that starts inside the shape
+/// the direction against the ray. `Ok(false)` if the rule says nothing of this hit,
+/// because the ray only may hit the shape: there it may touch any part of the surface.
+///
+/// The point is the oracle's own (`RayTruth::exact`), and a face counts as meeting there if
+/// its plane is as near as a hit's point may be off: the tolerance of the distance and
+/// `POINT_GAPS` at the size of the numbers the engine works with.
+pub fn check_normal(
+    s: &QueryShape,
+    truth: &RayTruth,
+    ray: &RayCase,
+    normal: V3,
+) -> Result<bool, String> {
+    let direction = unit(ray.direction);
+    let mut right: Vec<(V3, f64)> = Vec::new();
+    if truth.start != Start::Outside {
+        right.push((scale(direction, -1.0), 0.0));
+    }
+    if truth.start != Start::Inside {
+        let Some(exact) = truth.exact.filter(|_| truth.must) else {
+            return Ok(false);
+        };
+        let x = add(ray.origin, scale(direction, exact));
+        let largest = max_abs(x).max(max_abs(s.placed.pos) + s.radius);
+        let slack = tolerance(exact) + POINT_GAPS * ulp32(largest);
+        right.extend(surface_normals(&s.placed, x, slack));
+    }
+    let close = |(n, turn): &(V3, f64)| within(norm(sub(normal, *n)), NORMAL_TOLERANCE + turn);
+    if right.iter().any(close) {
+        return Ok(true);
+    }
+    Err(format!(
+        "shape {}: the normal {normal:?} is not the outward normal of its surface where the \
+         ray enters it; right are {right:?} (a vector, and how far it may turn), each within \
+         {NORMAL_TOLERANCE:e}",
+        s.index
+    ))
+}
+
+/// The pass rule for "all hits": every shape that must be hit is there once, nothing is
+/// there that may not be hit, each distance is the oracle's within the tolerance, and
+/// the list is in the documented order: by distance, then by shape index (`MATH.md` 5.4),
+/// judged on the numbers the engine itself reports.
+pub fn check_ray_all(truth: &[RayTruth], ray: &RayCase, hits: &[(u32, f64)]) -> Result<(), String> {
+    for w in hits.windows(2) {
+        let ((i0, d0), (i1, d1)) = (w[0], w[1]);
+        if d0 > d1 || (d0 == d1 && i0 >= i1) {
+            return Err(format!(
+                "not in order of distance, then shape index: shape {i0} at {d0} before \
+                 shape {i1} at {d1}"
+            ));
+        }
+    }
+    for &(index, distance) in hits {
+        check_hit(truth, ray.max_distance, index, distance)?;
+        if hits.iter().filter(|h| h.0 == index).count() != 1 {
+            return Err(format!("shape {index} is reported twice"));
+        }
+    }
+    for t in truth.iter().filter(|t| t.must) {
+        if !hits.iter().any(|h| h.0 == t.index) {
+            return Err(format!(
+                "shape {} is not reported; the ray enters it at {:?}",
+                t.index, t.exact
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// The pass rule for "the nearest hit": no hit only if nothing must be hit; else a hit
+/// that passes the rule of one hit, and no shape that must be hit is nearer than it by
+/// more than the tolerance.
+pub fn check_ray_nearest(
+    truth: &[RayTruth],
+    ray: &RayCase,
+    hit: Option<(u32, f64)>,
+) -> Result<(), String> {
+    let Some((index, distance)) = hit else {
+        return match truth.iter().find(|t| t.must) {
+            Some(t) => Err(format!(
+                "no hit, but the ray enters shape {} at {:?}",
+                t.index, t.exact
+            )),
+            None => Ok(()),
+        };
+    };
+    check_hit(truth, ray.max_distance, index, distance)?;
+    for t in truth.iter().filter(|t| t.must && t.index != index) {
+        let exact = t.exact.expect("a shape that must be hit has a distance");
+        if exact + tolerance(exact) < distance - tolerance(distance) {
+            return Err(format!(
+                "shape {index} at {distance} is not the nearest: shape {} is hit at {exact}",
+                t.index
+            ));
+        }
+    }
+    Ok(())
+}
+
+/// A query volume as the engine is given it.
+#[derive(Clone, Debug)]
+pub enum Volume {
+    Sphere {
+        center: V3,
+        radius: f64,
+    },
+    /// A `Placed` whose solid is a box.
+    Box(Placed),
+}
+
+impl Volume {
+    fn center(&self) -> V3 {
+        match self {
+            Volume::Sphere { center, .. } => *center,
+            Volume::Box(p) => p.pos,
+        }
+    }
+
+    fn radius(&self) -> f64 {
+        match self {
+            Volume::Sphere { radius, .. } => *radius,
+            Volume::Box(p) => p.farthest(p.pos),
+        }
+    }
+
+    /// The volume grown by `by` on every side (shrunk if negative).
+    fn grown(&self, by: f64) -> Volume {
+        match self {
+            Volume::Sphere { center, radius } => Volume::Sphere {
+                center: *center,
+                radius: radius + by,
+            },
+            Volume::Box(p) => {
+                let Solid::Box { half } = &p.solid else {
+                    panic!("oracle: a box volume holds a box");
+                };
+                Volume::Box(Placed {
+                    solid: Solid::Box {
+                        half: [half[0] + by, half[1] + by, half[2] + by],
+                    },
+                    pos: p.pos,
+                    rot: p.rot,
+                })
+            }
+        }
+    }
+
+    fn overlaps(&self, shape: &Placed) -> bool {
+        match self {
+            Volume::Sphere { center, radius } => sphere_overlaps(shape, *center, *radius),
+            Volume::Box(q) => box_overlaps(shape, q),
+        }
+    }
+}
+
+/// One shape an overlap query may report.
+#[derive(Clone, Copy, Debug)]
+pub struct OverlapTruth {
+    pub index: u32,
+    /// The shape overlaps the volume itself.
+    pub exact: bool,
+    /// It overlaps the shrunk volume too: it must be reported.
+    pub must: bool,
+}
+
+/// Every shape the volume may overlap, in ascending shape index. Brute force over all
+/// shapes, against the real shapes.
+pub fn overlap_truth(shapes: &[QueryShape], filter: &Filter, volume: &Volume) -> Vec<OverlapTruth> {
+    let mut out = Vec::new();
+    for s in shapes {
+        if !filter.takes(s) {
+            continue;
+        }
+        let b = band((2.0 * s.radius).max(2.0 * volume.radius()));
+        if norm(sub(s.placed.pos, volume.center())) > s.radius + volume.radius() + b {
+            continue;
+        }
+        if !volume.grown(b).overlaps(&s.placed) {
+            continue;
+        }
+        out.push(OverlapTruth {
+            index: s.index,
+            exact: volume.overlaps(&s.placed),
+            must: volume.grown(-b).overlaps(&s.placed),
+        });
+    }
+    out
+}
+
+/// The pass rule for an overlap query: "the same set" as the brute-force test, up to the
+/// shapes that touch the volume within the tolerance, in ascending shape index.
+pub fn check_overlap(truth: &[OverlapTruth], got: &[u32]) -> Result<(), String> {
+    for w in got.windows(2) {
+        if w[0] >= w[1] {
+            return Err(format!(
+                "not in ascending shape index: {} before {}",
+                w[0], w[1]
+            ));
+        }
+    }
+    for index in got {
+        if truth.binary_search_by_key(index, |t| t.index).is_err() {
+            return Err(format!(
+                "shape {index} is reported: it is farther from the volume than the \
+                 tolerance, or the filter excludes it"
+            ));
+        }
+    }
+    for t in truth.iter().filter(|t| t.must) {
+        if got.binary_search(&t.index).is_err() {
+            return Err(format!(
+                "shape {} overlaps the volume and is not reported",
+                t.index
+            ));
+        }
+    }
+    Ok(())
+}
+
+// ---------------------------------------------------------------- models (N-oracles)
+
+/// Query models. `Reference` is `MATH.md` 5.4 and 14 as written and must pass; each of
+/// the others has one fault and must fail.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum QueryModel {
+    Reference,
+    /// AT-04-03's N-oracle: "a query that returns the first hit it finds". Here: the hit
+    /// with the lowest shape index, as a walk over the shapes finds it.
+    FirstFound,
+    /// All hits in the order they were found (by shape index), not sorted by distance.
+    FoundOrder,
+    /// The shapes' boxes in place of the shapes (CLAUDE.md, never 1).
+    BoxesForShapes,
+}
+
+fn boxed(s: &QueryShape) -> Placed {
+    let b = s.placed.tight_box();
+    Placed {
+        solid: Solid::Box {
+            half: scale(sub(b.max, b.min), 0.5),
+        },
+        pos: scale(add(b.max, b.min), 0.5),
+        rot: qmat(IDENTITY_Q),
+    }
+}
+
+fn as_f32(x: f64) -> f64 {
+    f64::from(x as f32)
+}
+
+/// Every hit of the model, as the engine would report it.
+pub fn model_ray_all(
+    shapes: &[QueryShape],
+    filter: &Filter,
+    ray: &RayCase,
+    model: QueryModel,
+) -> Vec<(u32, f64)> {
+    let d = unit(ray.direction);
+    let mut hits: Vec<(u32, f64)> = shapes
+        .iter()
+        .filter(|s| filter.takes(s))
+        .filter_map(|s| {
+            let placed = if model == QueryModel::BoxesForShapes {
+                boxed(s)
+            } else {
+                s.placed.clone()
+            };
+            ray_entry(&placed, ray.origin, d, 0.0)
+                .filter(|t| *t <= ray.max_distance)
+                .map(|t| (s.index, as_f32(t)))
+        })
+        .collect();
+    if model != QueryModel::FoundOrder {
+        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
+    }
+    hits
+}
+
+pub fn model_ray_nearest(
+    shapes: &[QueryShape],
+    filter: &Filter,
+    ray: &RayCase,
+    model: QueryModel,
+) -> Option<(u32, f64)> {
+    let found = if model == QueryModel::FirstFound {
+        QueryModel::FoundOrder
+    } else {
+        model
+    };
+    model_ray_all(shapes, filter, ray, found).first().copied()
+}
+
+/// What a model reports as the normal of a hit. `Reference` must pass `check_normal`; each
+/// of the others has one fault and must fail.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum NormalModel {
+    Reference,
+    /// The direction against the ray, for every hit. It is a unit vector against the ray,
+    /// so a rule that asks only for those two things accepts it (the test review's M2).
+    AgainstTheRay,
+    /// The surface normal, pointing into the shape.
+    Inward,
+    /// The surface normal in the shape's own frame, not turned into the world.
+    NotTurned,
+    /// From the middle of the shape to the hit point: right for a ball only.
+    FromTheMiddle,
+}
+
+/// The normal a model reports for a shape that the ray enters (`truth.exact` is there).
+pub fn model_normal(s: &QueryShape, truth: &RayTruth, ray: &RayCase, model: NormalModel) -> V3 {
+    let direction = unit(ray.direction);
+    let against = scale(direction, -1.0);
+    let exact = truth.exact.expect("a model is asked about a real hit");
+    if exact == 0.0 || model == NormalModel::AgainstTheRay {
+        return r32v(against);
+    }
+    let x = add(ray.origin, scale(direction, exact));
+    // Of the faces that meet at the point, the one that faces the ray most.
+    let outward = surface_normals(&s.placed, x, 1.0e-9 * (1.0 + exact + s.radius))
+        .into_iter()
+        .map(|(n, _)| n)
+        .min_by(|a, b| dot(*a, direction).total_cmp(&dot(*b, direction)))
+        .expect("the entry point is on the surface");
+    r32v(match model {
+        NormalModel::Inward => scale(outward, -1.0),
+        NormalModel::NotTurned => mat_vec(mat_t(s.placed.rot), outward),
+        NormalModel::FromTheMiddle => unit(sub(x, s.placed.pos)),
+        _ => outward,
+    })
+}
+
+pub fn model_overlap(
+    shapes: &[QueryShape],
+    filter: &Filter,
+    volume: &Volume,
+    model: QueryModel,
+) -> Vec<u32> {
+    shapes
+        .iter()
+        .filter(|s| filter.takes(s))
+        .filter(|s| {
+            if model == QueryModel::BoxesForShapes {
+                volume.overlaps(&boxed(s))
+            } else {
+                volume.overlaps(&s.placed)
+            }
+        })
+        .map(|s| s.index)
+        .collect()
+}
+
+// ---------------------------------------------------------------- the queries of a scene
+
+fn r32v(v: V3) -> V3 {
+    [as_f32(v[0]), as_f32(v[1]), as_f32(v[2])]
+}
+
+fn in_cube(rng: &mut Rng, center: V3, half: f64) -> V3 {
+    [
+        center[0] + rng.range(-half, half),
+        center[1] + rng.range(-half, half),
+        center[2] + rng.range(-half, half),
+    ]
+}
+
+/// A random ray in the cube of a scene. Four in ten are anywhere; five in ten are aimed at
+/// a shape from near or far, so that small shapes are hit as well; one in ten starts at a
+/// shape's own origin, which is inside most shapes.
+pub fn draw_ray(rng: &mut Rng, shapes: &[QueryShape], center: V3, half: f64) -> RayCase {
+    let direction = rng.unit_vec();
+    let mode = if shapes.is_empty() { 0 } else { rng.int(0, 9) };
+    let (origin, max_distance) = if mode < 4 {
+        (
+            in_cube(rng, center, 1.2 * half),
+            rng.log_range(0.1, 2.0 * half),
+        )
+    } else {
+        let s = &shapes[rng.int(0, shapes.len() as i64 - 1) as usize];
+        let size = 2.0 * s.radius;
+        if mode < 9 {
+            let target = add(
+                s.placed.pos,
+                scale(rng.unit_vec(), rng.range(0.0, 0.75 * size)),
+            );
+            let distance = rng.log_range(0.01 + 1.0e-3 * size, 1.0 + 3.0 * size);
+            (
+                sub(target, scale(direction, distance)),
+                distance * rng.range(0.5, 2.0),
+            )
+        } else {
+            (s.placed.pos, rng.log_range(0.01, 1.0 + size))
+        }
+    };
+    RayCase {
+        origin: r32v(origin),
+        direction: r32v(direction),
+        max_distance: as_f32(max_distance),
+    }
+}
+
+/// A random filter: seven in ten take everything.
+pub fn draw_filter(rng: &mut Rng, shapes: &[QueryShape]) -> Filter {
+    if rng.unit() < 0.7 || shapes.is_empty() {
+        return Filter::ALL;
+    }
+    Filter {
+        statics: rng.unit() < 0.7,
+        kinematics: rng.unit() < 0.7,
+        dynamics: rng.unit() < 0.7,
+        exclude_body: if rng.unit() < 0.5 {
+            shapes[rng.int(0, shapes.len() as i64 - 1) as usize].body_id
+        } else {
+            0
+        },
+    }
+}
+
+/// A random query volume, a ball or a box in turn: six in ten are near a shape and of a
+/// like size, the others anywhere, from 1 cm to 20 m.
+pub fn draw_volume(
+    rng: &mut Rng,
+    shapes: &[QueryShape],
+    center: V3,
+    half: f64,
+    sphere: bool,
+) -> (Volume, Q4) {
+    let (at, size) = if shapes.is_empty() || rng.unit() < 0.4 {
+        (in_cube(rng, center, half), rng.log_range(0.01, 20.0))
+    } else {
+        let s = &shapes[rng.int(0, shapes.len() as i64 - 1) as usize];
+        let size = 2.0 * s.radius;
+        (
+            add(
+                s.placed.pos,
+                scale(rng.unit_vec(), rng.range(0.0, 1.5 * size)),
+            ),
+            (size * rng.log_range(0.1, 2.0)).max(0.01),
+        )
+    };
+    let at = r32v(at);
+    if sphere {
+        return (
+            Volume::Sphere {
+                center: at,
+                radius: as_f32(size / 2.0),
+            },
+            IDENTITY_Q,
+        );
+    }
+    let q = q4_of(q4_to_f32(rng.quat()));
+    let half_extents = r32v([
+        size / 2.0,
+        size / 2.0 * rng.range(0.2, 1.0),
+        size / 2.0 * rng.range(0.2, 1.0),
+    ]);
+    (
+        Volume::Box(Placed {
+            solid: Solid::Box { half: half_extents },
+            pos: at,
+            rot: qmat(qnormalize(q)),
+        }),
+        q,
+    )
+}
diff --git a/acceptance/tests/support/p04_scene.rs b/acceptance/tests/support/p04_scene.rs
new file mode 100644
index 0000000..6e0df77
--- /dev/null
+++ b/acceptance/tests/support/p04_scene.rs
@@ -0,0 +1,894 @@
+//! The scenes of AT-04-01 (`docs/spec/ACCEPTANCE.md`, Phase 4), which AT-04-02 and
+//! AT-04-03 use again: worlds built through the engine's public API, the commands a host
+//! gives between ticks, and the engine's state turned into the plain data the oracles
+//! take.
+//!
+//! This is a helper, not an oracle. It builds, commands, steps and reads; it computes no
+//! expected value. The boxes it hands to the pass rules come from `p04_geom.rs`, which
+//! imports nothing from the engine, applied to the stored state (`p04_stored.rs`).
+//!
+//! AT-04-01's ranges, as this file reads them: 10 to 2,000 shapes at the start; the
+//! largest dimension of a shape from 0.01 m to 100 m, with one shape at each end in every
+//! scene; kinematic bodies at up to 20 m/s, with one at 20 m/s in every scene that has a
+//! kinematic body; bodies teleported, created and removed between ticks, shapes added
+//! and removed, bodies disabled, put to sleep, and changed in type.
+
+use super::bp::{ModelBody, ModelKind, Observation, SPECULATIVE_MARGIN, ShapeView, Subject, slack};
+use super::geom::{Box3, Hull, Placed, Solid, motion_box};
+use super::query::{self, QueryShape};
+use super::stored::{self, Kind, Stored};
+use crate::p03::num::*;
+use crate::p03::rng::Rng;
+use crate::p03::scenes as base;
+use phys_world::{
+    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, CapacityKind, PhysError, ShapeAabb,
+    ShapeDesc, ShapeHandle, ShapeKind, ShapePair, Vec3, WakeMode, World,
+};
+use std::sync::Arc;
+
+pub const SHAPES_MIN: i64 = 10;
+pub const SHAPES_MAX: i64 = 2000;
+pub const SIZE_MIN: f64 = 0.01;
+pub const SIZE_MAX: f64 = 100.0;
+pub const KINEMATIC_SPEED_MAX: f64 = 20.0;
+/// Hull assets of a scene, spread over the size range.
+const HULLS: usize = 8;
+/// Bodies and shapes a scene may gain during a run.
+const SPARE_BODIES: u32 = 64;
+const SPARE_SHAPES: u32 = 256;
+
+fn r32(x: f64) -> f64 {
+    f64::from(x as f32)
+}
+
+fn r32v(v: V3) -> V3 {
+    [r32(v[0]), r32(v[1]), r32(v[2])]
+}
+
+/// A convex hull the scene registers: the points as the engine gets them, and the oracle's
+/// own hull of the same points.
+#[derive(Clone, Debug)]
+pub struct HullAsset {
+    pub id: AssetId,
+    pub points: Vec<V3>,
+    pub size: f64,
+    pub oracle: Arc<Hull>,
+}
+
+/// One body to create.
+#[derive(Clone, Debug)]
+pub struct BodySpec {
+    pub desc: BodyDesc,
+    pub shapes: Vec<ShapeDesc>,
+    pub asleep: bool,
+    /// The largest dimension of its first shape, for shapes added later.
+    pub size: f64,
+}
+
+/// A scene: everything that is decided before the world exists.
+#[derive(Clone, Debug)]
+pub struct Scene {
+    pub seed: u64,
+    pub number: u64,
+    pub rate_hz: u32,
+    pub gravity: V3,
+    /// Bodies are placed, and teleported, inside this cube.
+    pub center: V3,
+    pub half: f64,
+    pub hulls: Vec<HullAsset>,
+    pub bodies: Vec<BodySpec>,
+    /// Whether the host gives random commands between ticks.
+    pub churn: bool,
+}
+
+/// One live body as the host knows it.
+#[derive(Clone, Debug)]
+pub struct Live {
+    pub handle: BodyHandle,
+    pub shapes: Vec<ShapeHandle>,
+    pub kind: BodyType,
+    pub enabled: bool,
+    pub size: f64,
+}
+
+/// The host's own list. A test that restores a world restores a copy of this with it.
+#[derive(Clone, Debug, Default)]
+pub struct Book {
+    pub bodies: Vec<Live>,
+    pub next_tag: u64,
+}
+
+fn shape_of_size(rng: &mut Rng, size: f64, hulls: &[HullAsset]) -> (ShapeDesc, f64) {
+    let mut size = size;
+    let kind = match rng.int(0, 3) {
+        0 => ShapeKind::Sphere {
+            radius: (size / 2.0) as f32,
+        },
+        1 => {
+            let h = size / 2.0;
+            let turn = rng.int(0, 2) as usize;
+            let f = [1.0, rng.range(0.2, 1.0), rng.range(0.2, 1.0)];
+            ShapeKind::Box {
+                half_extents: base::vec3([
+                    h * f[turn],
+                    h * f[(turn + 1) % 3],
+                    h * f[(turn + 2) % 3],
+                ]),
+            }
+        }
+        2 => {
+            let radius = size * rng.range(0.1, 0.5) / 2.0;
+            ShapeKind::Capsule {
+                half_height: (size / 2.0 - radius) as f32,
+                radius: radius as f32,
+            }
+        }
+        _ => {
+            // The registered hull whose size is nearest, on a logarithmic scale.
+            let nearest = hulls
+                .iter()
+                .min_by(|a, b| {
+                    let (da, db) = ((a.size / size).ln().abs(), (b.size / size).ln().abs());
+                    da.total_cmp(&db)
+                })
+                .expect("a scene has hull assets");
+            size = nearest.size;
+            ShapeKind::Hull { asset: nearest.id }
+        }
+    };
+    let desc = ShapeDesc {
+        kind,
+        ..base::default_shape()
+    };
+    (desc, size)
+}
+
+fn offset_shape(rng: &mut Rng, desc: &mut ShapeDesc, reach: f64) {
+    desc.local_position = base::vec3([
+        rng.range(-reach, reach),
+        rng.range(-reach, reach),
+        rng.range(-reach, reach),
+    ]);
+    desc.local_rotation = base::quat(rng.quat());
+}
+
+/// A body of a random type with one to three shapes. `size` is the largest dimension of
+/// its first shape. Its position is set by the caller.
+fn draw_body(rng: &mut Rng, size: f64, hulls: &[HullAsset], fastest: bool) -> BodySpec {
+    let (mut first, size) = shape_of_size(rng, size, hulls);
+    if rng.unit() < 0.5 {
+        offset_shape(rng, &mut first, 0.5 * size);
+    }
+    let mut shapes = vec![first];
+    if rng.unit() < 0.15 {
+        // A compound: one or two more shapes of a like size nearby. Like sizes keep the
+        // smallest moment of inertia far above the engine's limit (`MATH.md` 4.6).
+        for _ in 0..rng.int(1, 2) {
+            let smaller = size * rng.range(0.3, 1.0);
+            let (mut more, _) = shape_of_size(rng, smaller, hulls);
+            offset_shape(rng, &mut more, size);
+            shapes.push(more);
+        }
+    }
+    let roll = rng.unit();
+    let body_type = if fastest || (0.6..0.8).contains(&roll) {
+        BodyType::Kinematic
+    } else if roll < 0.6 {
+        BodyType::Dynamic
+    } else {
+        BodyType::Static
+    };
+    let (mut linear, mut angular) = ([0.0; 3], [0.0; 3]);
+    match body_type {
+        BodyType::Dynamic => {
+            linear = scale(rng.unit_vec(), rng.range(0.0, 5.0));
+            angular = scale(rng.unit_vec(), rng.range(0.0, 3.0));
+        }
+        BodyType::Kinematic if fastest => {
+            // AT-04-01: "kinematic bodies at up to 20 m/s". This one is at the end of
+            // the range, along one axis so that the speed is exactly 20.
+            linear = [rng.sign() * KINEMATIC_SPEED_MAX, 0.0, 0.0];
+        }
+        BodyType::Kinematic => {
+            if rng.unit() < 0.8 {
+                linear = scale(
+                    rng.unit_vec(),
+                    rng.log_range(0.01, KINEMATIC_SPEED_MAX) * 0.999,
+                );
+            }
+            if rng.unit() < 0.5 {
+                angular = scale(rng.unit_vec(), rng.range(0.0, 5.0));
+            }
+        }
+        BodyType::Static => {}
+    }
+    BodySpec {
+        desc: BodyDesc {
+            body_type,
+            rotation: base::quat(rng.quat()),
+            linear_velocity: base::vec3(linear),
+            angular_velocity: base::vec3(angular),
+            enabled: rng.unit() >= 0.05,
+            ..BodyDesc::default()
+        },
+        shapes,
+        asleep: body_type == BodyType::Dynamic && rng.unit() < 0.1,
+        size,
+    }
+}
+
+fn place(rng: &mut Rng, scene_center: V3, half: f64) -> Vec3 {
+    base::vec3([
+        scene_center[0] + rng.range(-half, half),
+        scene_center[1] + rng.range(-half, half),
+        scene_center[2] + rng.range(-half, half),
+    ])
+}
+
+fn stream(number: u64, part: u64) -> u64 {
+    0x0400_0000 + number * 100_003 + part
+}
+
+impl Scene {
+    /// A random scene of AT-04-01. `shapes` is drawn by the caller, so that the two ends
+    /// of its range are always among the scenes.
+    pub fn random(seed: u64, number: u64, shapes: usize) -> Scene {
+        let mut rng = Rng::new(seed, stream(number, 0));
+        // Hull assets: 4 to 12 points in a box, at sizes spread over the range.
+        let hulls: Vec<HullAsset> = (0..HULLS)
+            .map(|k| {
+                let size = SIZE_MIN * (SIZE_MAX / SIZE_MIN).powf(k as f64 / (HULLS - 1) as f64);
+                let points: Vec<V3> = (0..rng.int(4, 12))
+                    .map(|_| {
+                        r32v([
+                            rng.range(-0.5, 0.5) * size,
+                            rng.range(-0.5, 0.5) * size,
+                            rng.range(-0.5, 0.5) * size,
+                        ])
+                    })
+                    .collect();
+                // The size a hull shape counts with is what its points span.
+                let span = points
+                    .iter()
+                    .flat_map(|p| points.iter().map(move |q| norm(sub(*p, *q))))
+                    .fold(0.0, f64::max);
+                HullAsset {
+                    id: 100 + k as AssetId,
+                    oracle: Arc::new(Hull::new(&points)),
+                    points,
+                    size: span,
+                }
+            })
+            .collect();
+
+        let mut bodies: Vec<BodySpec> = Vec::new();
+        let mut count = 0usize;
+        while count < shapes {
+            // The two ends of the size range are in every scene; the rest is spread
+            // evenly over the decades.
+            let size = match bodies.len() {
+                0 => SIZE_MIN,
+                1 => SIZE_MAX,
+                _ => rng.log_range(SIZE_MIN, SIZE_MAX),
+            };
+            let mut body = draw_body(&mut rng, size, &hulls, bodies.len() == 2);
+            if bodies.len() < 2 {
+                // The two shapes at the ends of the range are spheres of exactly that
+                // diameter, alone on their bodies.
+                let radius = (size / 2.0) as f32;
+                body.shapes = vec![ShapeDesc {
+                    kind: ShapeKind::Sphere { radius },
+                    ..base::default_shape()
+                }];
+                body.size = size;
+            }
+            body.shapes.truncate(shapes - count);
+            count += body.shapes.len();
+            bodies.push(body);
+        }
+        // A cube whose volume is about that of the shapes' own boxes, so that a shape
+        // overlaps a few others and not all of them. (Counted in the plan run with the
+        // brute-force finder alone, 2,000 shapes: about 1,290 pairs in a tick; with 0.8
+        // in place of 0.5 it was about 360.)
+        let volume: f64 = bodies.iter().map(|b| b.size.powi(3)).sum();
+        let half = (0.5 * volume.cbrt()).max(1.0);
+        let center = if number.is_multiple_of(3) {
+            [0.0; 3]
+        } else {
+            r32v([
+                rng.range(-1000.0, 1000.0),
+                rng.range(-1000.0, 1000.0),
+                rng.range(-1000.0, 1000.0),
+            ])
+        };
+        for body in &mut bodies {
+            body.desc.position = place(&mut rng, center, half);
+        }
+        Scene {
+            seed,
+            number,
+            rate_hz: base::DEFAULT_RATES_HZ[(number % 2) as usize],
+            gravity: if (number / 2).is_multiple_of(2) {
+                [0.0, -9.81, 0.0]
+            } else {
+                [0.0; 3]
+            },
+            center,
+            half,
+            hulls,
+            bodies,
+            churn: true,
+        }
+    }
+
+    /// The scene of a model world (`p04_bp.rs`): one ball for each model body, no gravity,
+    /// no commands. The engine and the model are then given the same bodies.
+    pub fn of_model(bodies: &[ModelBody], rate_hz: u32) -> Scene {
+        let specs = bodies
+            .iter()
+            .map(|b| BodySpec {
+                desc: BodyDesc {
+                    body_type: match b.kind {
+                        ModelKind::Static => BodyType::Static,
+                        ModelKind::Kinematic => BodyType::Kinematic,
+                        ModelKind::Dynamic | ModelKind::Asleep => BodyType::Dynamic,
+                    },
+                    position: base::vec3(b.pos),
+                    linear_velocity: base::vec3(b.vel),
+                    ..BodyDesc::default()
+                },
+                shapes: vec![ShapeDesc {
+                    kind: ShapeKind::Sphere {
+                        radius: b.radius as f32,
+                    },
+                    ..base::default_shape()
+                }],
+                asleep: b.kind == ModelKind::Asleep,
+                size: 2.0 * b.radius,
+            })
+            .collect();
+        Scene {
+            seed: 0,
+            number: 0,
+            rate_hz,
+            gravity: [0.0; 3],
+            center: [0.0; 3],
+            half: 1.0,
+            hulls: Vec::new(),
+            bodies: specs,
+            churn: false,
+        }
+    }
+
+    /// A scene of exactly these bodies: no hulls, and no commands between ticks.
+    pub fn fixed(rate_hz: u32, gravity: V3, bodies: Vec<BodySpec>) -> Scene {
+        Scene {
+            seed: 0,
+            number: 0,
+            rate_hz,
+            gravity,
+            center: [0.0; 3],
+            half: 1.0,
+            hulls: Vec::new(),
+            bodies,
+            churn: false,
+        }
+    }
+
+    /// The shapes of the scene as it is planned, before any world exists: each shape at
+    /// `x_origin + R(q) p_local` of the body it is created on, numbered in the order of
+    /// creation. For the checks a test makes on its own rules before it calls the engine.
+    pub fn planned_shapes(&self) -> Vec<QueryShape> {
+        let mut out = Vec::new();
+        for (slot, body) in self.bodies.iter().enumerate() {
+            let origin = base::v3(body.desc.position);
+            let r = qmat(qnormalize(base::q4(body.desc.rotation)));
+            for desc in &body.shapes {
+                let solid = match desc.kind {
+                    ShapeKind::Sphere { radius } => Solid::Sphere {
+                        radius: f64::from(radius),
+                    },
+                    ShapeKind::Box { half_extents } => Solid::Box {
+                        half: base::v3(half_extents),
+                    },
+                    ShapeKind::Capsule {
+                        half_height,
+                        radius,
+                    } => Solid::Capsule {
+                        half_height: f64::from(half_height),
+                        radius: f64::from(radius),
+                    },
+                    ShapeKind::Hull { asset } => Solid::Hull(
+                        self.hulls
+                            .iter()
+                            .find(|h| h.id == asset)
+                            .expect("a planned hull shape names a hull of the scene")
+                            .oracle
+                            .clone(),
+                    ),
+                };
+                let placed = Placed {
+                    solid,
+                    pos: add(origin, mat_vec(r, base::v3(desc.local_position))),
+                    rot: mat_mul(r, qmat(qnormalize(base::q4(desc.local_rotation)))),
+                };
+                let index = out.len() as u32;
+                out.push(QueryShape {
+                    index,
+                    id: id_of(index, 1),
+                    body_id: id_of(slot as u32, 1),
+                    kind: match body.desc.body_type {
+                        BodyType::Static => query::Kind::Static,
+                        BodyType::Kinematic => query::Kind::Kinematic,
+                        BodyType::Dynamic => query::Kind::Dynamic,
+                    },
+                    enabled: body.desc.enabled,
+                    radius: placed.farthest(placed.pos),
+                    placed,
+                });
+            }
+        }
+        out
+    }
+
+    pub fn shape_count(&self) -> usize {
+        self.bodies.iter().map(|b| b.shapes.len()).sum()
+    }
+
+    pub fn body_capacity(&self) -> u32 {
+        self.bodies.len() as u32 + SPARE_BODIES
+    }
+
+    pub fn shape_capacity(&self) -> u32 {
+        self.shape_count() as u32 + SPARE_SHAPES
+    }
+
+    /// Room for every pair there could be: the pair tests are not about the capacity.
+    pub fn pair_capacity(&self) -> u32 {
+        let n = self.shape_capacity();
+        n * (n - 1) / 2
+    }
+
+    /// The assets of the scene, for a loader (`World::read_image`).
+    pub fn asset_table(&self) -> AssetTable {
+        let mut table = AssetTable::new(self.hulls.len() as u32).expect("an asset table");
+        for hull in &self.hulls {
+            let points: Vec<Vec3> = hull.points.iter().map(|p| base::vec3(*p)).collect();
+            table
+                .register_hull(hull.id, &points)
+                .expect("AssetTable::register_hull refused a valid hull");
+        }
+        table
+    }
+
+    pub fn capacities(&self, pairs: u32) -> phys_world::Capacities {
+        let mut caps = base::capacities(
+            self.body_capacity(),
+            self.shape_capacity(),
+            self.hulls.len() as u32,
+        );
+        caps.pairs = pairs;
+        caps
+    }
+
+    /// Makes the world and every body of the scene.
+    pub fn build(&self, pairs: u32) -> (World, Book) {
+        let config = base::config(
+            base::tick_nanos(self.rate_hz),
+            None,
+            self.gravity,
+            self.capacities(pairs),
+        );
+        let mut world = base::new_world(&config);
+        for hull in &self.hulls {
+            let points: Vec<Vec3> = hull.points.iter().map(|p| base::vec3(*p)).collect();
+            world
+                .register_hull(hull.id, &points)
+                .expect("register_hull refused a valid hull");
+        }
+        let mut book = Book::default();
+        for spec in &self.bodies {
+            spawn(&mut world, &mut book, spec);
+        }
+        (world, book)
+    }
+
+    /// One tick in seconds, as the world steps it: the substep the engine reports times
+    /// its substep count.
+    pub fn tick_seconds(world: &World) -> f64 {
+        f64::from(world.substep_seconds()) * f64::from(world.config().substeps)
+    }
+}
+
+fn spawn(world: &mut World, book: &mut Book, spec: &BodySpec) {
+    let mut desc = spec.desc;
+    book.next_tag += 1;
+    desc.user_tag = book.next_tag;
+    let handle = world
+        .create_body(&desc)
+        .expect("create_body refused a valid body");
+    let shapes: Vec<ShapeHandle> = spec
+        .shapes
+        .iter()
+        .map(|s| {
+            world
+                .create_shape(handle, s)
+                .expect("create_shape refused a valid shape")
+        })
+        .collect();
+    // The velocities last, when the centre of mass is known (as `p03_scenes::spawn_from`).
+    let mut state = world.body_state(handle).expect("body_state");
+    state.linear_velocity = desc.linear_velocity;
+    state.angular_velocity = desc.angular_velocity;
+    world
+        .set_body_state(handle, &state, WakeMode::Wake)
+        .expect("set_body_state refused valid velocities");
+    if spec.asleep {
+        world.set_asleep(handle, true).expect("set_asleep");
+    }
+    book.bodies.push(Live {
+        handle,
+        shapes,
+        kind: desc.body_type,
+        enabled: desc.enabled,
+        size: spec.size,
+    });
+}
+
+/// The commands a host gives before tick `tick`: a pure function of the scene, the tick
+/// and the host's list, so that a run that was restored gives the same commands as the
+/// run that was not.
+pub fn commands(scene: &Scene, world: &mut World, book: &mut Book, tick: u64) {
+    if !scene.churn {
+        return;
+    }
+    let mut rng = Rng::new(scene.seed, stream(scene.number, tick));
+    let total_shapes = |book: &Book| book.bodies.iter().map(|b| b.shapes.len()).sum::<usize>();
+    for _ in 0..1 + book.bodies.len() / 200 {
+        let roll = rng.int(0, 99);
+        if book.bodies.is_empty() && !(30..42).contains(&roll) {
+            continue;
+        }
+        let pick = |rng: &mut Rng, book: &Book| rng.int(0, book.bodies.len() as i64 - 1) as usize;
+        match roll {
+            // Teleport, as a network correction does.
+            0..=29 => {
+                let k = pick(&mut rng, book);
+                let handle = book.bodies[k].handle;
+                let mut state = world.body_state(handle).expect("body_state");
+                state.position = place(&mut rng, scene.center, scene.half);
+                if rng.unit() < 0.5 {
+                    state.rotation = base::quat(rng.quat());
+                }
+                let wake = [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto][rng.int(0, 2) as usize];
+                world
+                    .set_body_state(handle, &state, wake)
+                    .expect("set_body_state refused a valid state");
+            }
+            30..=41 => {
+                let room = (book.bodies.len() as u32) < scene.body_capacity()
+                    && total_shapes(book) as u32 + 3 <= scene.shape_capacity();
+                if room {
+                    let size = rng.log_range(SIZE_MIN, SIZE_MAX);
+                    let mut spec = draw_body(&mut rng, size, &scene.hulls, false);
+                    spec.desc.position = place(&mut rng, scene.center, scene.half);
+                    spawn(world, book, &spec);
+                }
+            }
+            42..=53 => {
+                let k = pick(&mut rng, book);
+                world
+                    .destroy_body(book.bodies[k].handle)
+                    .expect("destroy_body refused a live body");
+                book.bodies.swap_remove(k);
+            }
+            54..=58 => {
+                let k = pick(&mut rng, book);
+                if book.bodies[k].shapes.len() > 1 {
+                    let shape = book.bodies[k].shapes.pop().expect("a shape");
+                    world
+                        .destroy_shape(shape)
+                        .expect("destroy_shape refused a live shape");
+                }
+            }
+            59..=63 => {
+                let k = pick(&mut rng, book);
+                if (total_shapes(book) as u32) < scene.shape_capacity()
+                    && book.bodies[k].shapes.len() < 3
+                {
+                    let size = book.bodies[k].size;
+                    let smaller = size * rng.range(0.3, 1.0);
+                    let (mut desc, _) = shape_of_size(&mut rng, smaller, &scene.hulls);
+                    offset_shape(&mut rng, &mut desc, size);
+                    let shape = world
+                        .create_shape(book.bodies[k].handle, &desc)
+                        .expect("create_shape refused a valid shape");
+                    book.bodies[k].shapes.push(shape);
+                }
+            }
+            64..=68 => {
+                let k = pick(&mut rng, book);
+                let enabled = !book.bodies[k].enabled;
+                world
+                    .set_enabled(book.bodies[k].handle, enabled)
+                    .expect("set_enabled");
+                book.bodies[k].enabled = enabled;
+            }
+            69..=73 => {
+                let k = pick(&mut rng, book);
+                if book.bodies[k].kind == BodyType::Dynamic {
+                    let handle = book.bodies[k].handle;
+                    let asleep = world.body_state(handle).expect("body_state").asleep;
+                    world.set_asleep(handle, !asleep).expect("set_asleep");
+                }
+            }
+            74..=80 => {
+                let k = pick(&mut rng, book);
+                if book.bodies[k].kind == BodyType::Kinematic {
+                    let handle = book.bodies[k].handle;
+                    let mut state = world.body_state(handle).expect("body_state");
+                    let speed = rng.log_range(0.01, KINEMATIC_SPEED_MAX) * 0.999;
+                    state.linear_velocity = base::vec3(scale(rng.unit_vec(), speed));
+                    state.angular_velocity = base::vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
+                    world
+                        .set_body_state(handle, &state, WakeMode::Keep)
+                        .expect("set_body_state refused valid velocities");
+                }
+            }
+            81..=84 => {
+                let k = pick(&mut rng, book);
+                let next = match book.bodies[k].kind {
+                    BodyType::Dynamic => BodyType::Static,
+                    BodyType::Static => BodyType::Kinematic,
+                    BodyType::Kinematic => BodyType::Dynamic,
+                };
+                world
+                    .set_body_type(book.bodies[k].handle, next)
+                    .expect("set_body_type refused a body with shapes");
+                book.bodies[k].kind = next;
+            }
+            _ => {}
+        }
+    }
+}
+
+// ---------------------------------------------------------------- reading the engine
+
+fn id_of(index: u32, generation: u32) -> u64 {
+    (u64::from(generation) << 32) | u64::from(index)
+}
+
+pub fn shape_id(h: ShapeHandle) -> u64 {
+    id_of(h.index(), h.generation())
+}
+
+pub fn body_id(h: BodyHandle) -> u64 {
+    id_of(h.index(), h.generation())
+}
+
+/// Every shape in use with its exact place in the world, in ascending shape index: the
+/// body's stored pose, `x_shape = x_com + R(q) (p_local - c)` (`MATH.md` 1 and 2.4).
+pub fn query_shapes(stored: &Stored, hulls: &[HullAsset]) -> Vec<QueryShape> {
+    let mut out = Vec::new();
+    for (index, s) in stored.shapes.iter().enumerate() {
+        if !s.in_use {
+            continue;
+        }
+        let body = &stored.bodies[s.body as usize];
+        assert!(body.in_use, "shape {index} names a body slot that is free");
+        let r = qmat(qnormalize(body.rot));
+        let solid = match s.kind {
+            0 => Solid::Sphere { radius: s.size[0] },
+            1 => Solid::Box { half: s.size },
+            2 => Solid::Capsule {
+                half_height: s.size[0],
+                radius: s.size[1],
+            },
+            3 => {
+                let id = stored.asset_ids[s.asset_slot as usize];
+                let hull = hulls.iter().find(|h| h.id == id).unwrap_or_else(|| {
+                    panic!("shape {index} names asset {id}, which the test did not register")
+                });
+                Solid::Hull(hull.oracle.clone())
+            }
+            other => panic!("shape {index} has kind {other}"),
+        };
+        let placed = Placed {
+            solid,
+            pos: add(body.pos, mat_vec(r, sub(s.local_pos, body.com))),
+            rot: mat_mul(r, qmat(qnormalize(s.local_rot))),
+        };
+        out.push(QueryShape {
+            index: index as u32,
+            id: id_of(index as u32, s.generation),
+            body_id: id_of(s.body, body.generation),
+            kind: match body.kind {
+                Kind::Static => query::Kind::Static,
+                Kind::Kinematic => query::Kind::Kinematic,
+                Kind::Dynamic => query::Kind::Dynamic,
+            },
+            enabled: body.enabled,
+            radius: placed.farthest(placed.pos),
+            placed,
+        });
+    }
+    out
+}
+
+/// The largest coordinate, as a size, of any body in use: how far the world reaches from
+/// the origin.
+pub fn farthest_coordinate(stored: &Stored) -> f64 {
+    stored
+        .bodies
+        .iter()
+        .filter(|b| b.in_use)
+        .map(|b| max_abs(b.pos))
+        .fold(0.0, f64::max)
+}
+
+/// The shapes as the pair rules take them. `tick_seconds` is the length of the next tick.
+pub fn shape_views(stored: &Stored, hulls: &[HullAsset], tick_seconds: f64) -> Vec<ShapeView> {
+    let shapes = query_shapes(stored, hulls);
+    // The farthest point of each body from its stored position.
+    let mut body_reach = vec![0.0f64; stored.bodies.len()];
+    for q in &shapes {
+        let slot = stored.shapes[q.index as usize].body as usize;
+        body_reach[slot] = body_reach[slot].max(q.placed.farthest(stored.bodies[slot].pos));
+    }
+    shapes
+        .iter()
+        .map(|q| {
+            let slot = stored.shapes[q.index as usize].body as usize;
+            let body = &stored.bodies[slot];
+            let moves = body.linear != [0.0; 3] || body.angular != [0.0; 3];
+            let moving_kinematic = body.kind == Kind::Kinematic && moves;
+            let tight = q.placed.tight_box();
+            let reach = tight.grown(SPECULATIVE_MARGIN);
+            let displacement = scale(body.linear, tick_seconds);
+            let angle = norm(body.angular) * tick_seconds;
+            let motion = moving_kinematic
+                .then(|| motion_box(&reach, displacement, q.placed.farthest(body.pos), angle));
+            let motion_loose = moving_kinematic.then(|| {
+                let m = motion_box(&reach, displacement, body_reach[slot], angle);
+                m.grown(slack(&m))
+            });
+            ShapeView {
+                id: q.id,
+                index: q.index,
+                body: slot as u32,
+                enabled: body.enabled,
+                active: (body.kind == Kind::Dynamic && !body.asleep) || moving_kinematic,
+                moving_kinematic,
+                tight,
+                reach,
+                motion,
+                motion_loose,
+                body_pos: body.pos,
+                body_rot: body.rot,
+                r_max: body_reach[slot],
+            }
+        })
+        .collect()
+}
+
+pub fn box_of(aabb: &phys_world::Aabb) -> Box3 {
+    Box3 {
+        min: base::v3(aabb.min),
+        max: base::v3(aabb.max),
+    }
+}
+
+/// The engine's enlarged boxes, as it lists them.
+pub fn enlarged_boxes(world: &World) -> Vec<(u64, u32, Box3)> {
+    let none = ShapeAabb {
+        shape: ShapeHandle::NONE,
+        aabb: phys_world::Aabb {
+            min: Vec3::ZERO,
+            max: Vec3::ZERO,
+        },
+    };
+    let mut out = vec![none; world.in_use(CapacityKind::Shapes) as usize];
+    let count = world
+        .debug_aabbs(&mut out)
+        .expect("debug_aabbs refused a buffer of in_use(Shapes) entries");
+    assert_eq!(
+        count as usize,
+        out.len(),
+        "debug_aabbs and in_use(Shapes) count the shapes differently"
+    );
+    out.iter()
+        .map(|b| (shape_id(b.shape), b.shape.index(), box_of(&b.aabb)))
+        .collect()
+}
+
+/// The pair list of the last step, as the engine lists it, through the two calls a host
+/// makes: the count, and a buffer of exactly that size. A buffer one short must be refused
+/// with the count.
+pub fn pair_list(world: &World) -> Vec<ShapePair> {
+    let count = world.in_use(CapacityKind::Pairs) as usize;
+    let none = ShapePair {
+        a: ShapeHandle::NONE,
+        b: ShapeHandle::NONE,
+    };
+    let mut out = vec![none; count];
+    if count > 0 {
+        match world.debug_pairs(&mut out[..count - 1]) {
+            Err(PhysError::BufferTooSmall { needed }) => assert_eq!(
+                needed, count as u64,
+                "debug_pairs asks for another size than in_use(Pairs)"
+            ),
+            other => panic!("debug_pairs with a buffer one short gave {other:?}"),
+        }
+    }
+    let written = world
+        .debug_pairs(&mut out)
+        .expect("debug_pairs refused a buffer of in_use(Pairs) entries");
+    assert_eq!(written as usize, count, "debug_pairs wrote another count");
+    out
+}
+
+/// A world of a scene under the pair rules.
+pub struct EngineSubject<'a> {
+    pub scene: &'a Scene,
+    pub world: World,
+    pub book: Book,
+}
+
+impl EngineSubject<'_> {
+    pub fn stored(&self) -> Stored {
+        stored::read(&base::image_of(&self.world))
+    }
+}
+
+impl Subject for EngineSubject<'_> {
+    fn commands(&mut self, tick: u64) {
+        commands(self.scene, &mut self.world, &mut self.book, tick);
+    }
+
+    fn observe(&self) -> Observation {
+        Observation {
+            shapes: shape_views(
+                &self.stored(),
+                &self.scene.hulls,
+                Scene::tick_seconds(&self.world),
+            ),
+            boxes: enlarged_boxes(&self.world),
+        }
+    }
+
+    fn step(&mut self) -> (Vec<(u32, u32)>, u32) {
+        let report = self
+            .world
+            .step()
+            .expect("World::step failed on a valid world");
+        let pairs = pair_list(&self.world)
+            .iter()
+            .map(|p| (p.a.index(), p.b.index()))
+            .collect();
+        (pairs, report.pairs)
+    }
+}
+
+/// Random scenes for each seed. Scene 0 has 10 shapes and scene 1 has 2,000, the two ends
+/// of AT-04-01's range; the others have a number between, uniform in the logarithm.
+pub const SCENES: usize = 5;
+
+/// "The scenes of AT-04-01" for one seed, which AT-04-02 and AT-04-03 use again.
+pub fn scenes_of(seed: u64) -> Vec<Scene> {
+    (0..SCENES)
+        .map(|case| Scene::random(seed, case as u64, draw_shape_count(seed, case)))
+        .collect()
+}
+
+/// Draws the number of shapes of scene `case`, with both ends of the range always there
+/// (`ACCEPTANCE.md` section 1): case 0 has 10 shapes, case 1 has 2,000, and every other
+/// case a number between them, uniform in the logarithm.
+pub fn draw_shape_count(seed: u64, case: usize) -> usize {
+    let mut rng = Rng::new(seed, stream(case as u64, 99));
+    let count = match case {
+        0 => SHAPES_MIN,
+        1 => SHAPES_MAX,
+        _ => rng.log_int(SHAPES_MIN, SHAPES_MAX),
+    };
+    count as usize
+}
diff --git a/acceptance/tests/support/p04_stored.rs b/acceptance/tests/support/p04_stored.rs
new file mode 100644
index 0000000..172bec5
--- /dev/null
+++ b/acceptance/tests/support/p04_stored.rs
@@ -0,0 +1,215 @@
+//! What a world holds, read from its portable image: the stored pose of every body (the
+//! centre of mass, `docs/spec/MATH.md` 1) and the data of every shape. The Phase 4 oracles
+//! work from these numbers, so they judge the engine against the exact state it has and
+//! not against a pose that was rounded once more on its way out (`body_state` reports the
+//! origin, `docs/DECISIONS.md` D-033).
+//!
+//! This is a helper, not an oracle: it computes nothing. It finds the fields by their
+//! names in `phys_world::image_schema()` and the sections in the frame of
+//! `docs/spec/SNAPSHOT.md` 2, so it reads whatever format version the engine writes. What
+//! each field means is pinned by AT-03-08 (`p03_state.rs`).
+
+use crate::p03::num::*;
+use phys_world::{FieldKind, PartSchema, image_schema};
+
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum Kind {
+    Static,
+    Kinematic,
+    Dynamic,
+}
+
+#[derive(Clone, Copy, Debug)]
+pub struct StoredBody {
+    pub in_use: bool,
+    pub generation: u32,
+    pub kind: Kind,
+    pub enabled: bool,
+    pub asleep: bool,
+    pub tag: u64,
+    /// The centre of mass, world axes.
+    pub pos: V3,
+    /// Body axes to world axes, as stored (unit to `f32` accuracy).
+    pub rot: Q4,
+    pub linear: V3,
+    pub angular: V3,
+    /// The centre of mass in the body's frame, measured from the body's origin.
+    pub com: V3,
+    /// Where the `position` field of this body is in the image.
+    pub position_at: usize,
+}
+
+#[derive(Clone, Copy, Debug)]
+pub struct StoredShape {
+    pub in_use: bool,
+    pub generation: u32,
+    /// 0 sphere, 1 box, 2 capsule, 3 hull.
+    pub kind: u32,
+    pub asset_slot: u32,
+    pub size: V3,
+    pub local_pos: V3,
+    pub local_rot: Q4,
+    pub body: u32,
+}
+
+#[derive(Clone, Debug)]
+pub struct Stored {
+    pub tick: u64,
+    /// The asset ID of every asset slot.
+    pub asset_ids: Vec<u64>,
+    pub bodies: Vec<StoredBody>,
+    pub shapes: Vec<StoredShape>,
+}
+
+fn u32_at(bytes: &[u8], at: usize) -> u32 {
+    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
+}
+
+fn u64_at(bytes: &[u8], at: usize) -> u64 {
+    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("eight bytes"))
+}
+
+fn f32_at(bytes: &[u8], at: usize) -> f64 {
+    f64::from(f32::from_bits(u32_at(bytes, at)))
+}
+
+fn v3_at(bytes: &[u8], at: usize) -> V3 {
+    [
+        f32_at(bytes, at),
+        f32_at(bytes, at + 4),
+        f32_at(bytes, at + 8),
+    ]
+}
+
+fn q4_at(bytes: &[u8], at: usize) -> Q4 {
+    [
+        f32_at(bytes, at),
+        f32_at(bytes, at + 4),
+        f32_at(bytes, at + 8),
+        f32_at(bytes, at + 12),
+    ]
+}
+
+/// The first part of a section: where its records start, how many there are, and its
+/// schema. The section table is at byte 40 of the header, 24 bytes for each section from
+/// section 1 on: number, reserved, offset, length (`SNAPSHOT.md` 2).
+fn part(bytes: &[u8], section: &str) -> (usize, usize, &'static PartSchema) {
+    let schema = image_schema()
+        .iter()
+        .find(|s| s.name == section)
+        .unwrap_or_else(|| panic!("image_schema() has no section {section:?}"));
+    let entry = 40 + 24 * (schema.id as usize - 1);
+    assert_eq!(
+        u32_at(bytes, entry),
+        schema.id,
+        "the section table does not hold section {} at its place",
+        schema.id
+    );
+    let start = u64_at(bytes, entry + 8) as usize;
+    let part = &schema.parts[0];
+    if part.counted {
+        (start + 4, u32_at(bytes, start) as usize, part)
+    } else {
+        (start, 1, part)
+    }
+}
+
+fn offset(part: &PartSchema, name: &str, kind: FieldKind) -> usize {
+    let field = part
+        .fields
+        .iter()
+        .find(|f| f.name == name)
+        .unwrap_or_else(|| panic!("the part {:?} has no field {name:?}", part.name));
+    assert_eq!(field.kind, kind, "the kind of {}.{name}", part.name);
+    field.offset as usize
+}
+
+/// Reads the bodies, the shapes and the asset IDs of an image the engine wrote.
+pub fn read(bytes: &[u8]) -> Stored {
+    let (world_at, _, world) = part(bytes, "world");
+    let tick = u64_at(bytes, world_at + offset(world, "tick", FieldKind::U64));
+
+    let (at, count, p) = part(bytes, "assets");
+    let id = offset(p, "id", FieldKind::U64);
+    let asset_ids = (0..count)
+        .map(|k| u64_at(bytes, at + k * p.record_len as usize + id))
+        .collect();
+
+    let (at, count, p) = part(bytes, "bodies");
+    let f = |name: &str, kind: FieldKind| offset(p, name, kind);
+    let (generation, in_use, flags, tag) = (
+        f("generation", FieldKind::U32),
+        f("in_use", FieldKind::U32),
+        f("flags", FieldKind::U32),
+        f("user_tag", FieldKind::U64),
+    );
+    let (position, orientation, linear, angular, com) = (
+        f("position", FieldKind::Vec3),
+        f("orientation", FieldKind::Quat),
+        f("linear_velocity", FieldKind::Vec3),
+        f("angular_velocity", FieldKind::Vec3),
+        f("center_of_mass", FieldKind::Vec3),
+    );
+    let bodies = (0..count)
+        .map(|k| {
+            let r = at + k * p.record_len as usize;
+            let bits = u32_at(bytes, r + flags);
+            StoredBody {
+                in_use: u32_at(bytes, r + in_use) == 1,
+                generation: u32_at(bytes, r + generation),
+                // SNAPSHOT.md 4: bits 0 and 1 are the type, bit 2 enabled, bit 3 asleep.
+                kind: match bits & 3 {
+                    0 => Kind::Static,
+                    1 => Kind::Kinematic,
+                    _ => Kind::Dynamic,
+                },
+                enabled: bits & 4 != 0,
+                asleep: bits & 8 != 0,
+                tag: u64_at(bytes, r + tag),
+                pos: v3_at(bytes, r + position),
+                rot: q4_at(bytes, r + orientation),
+                linear: v3_at(bytes, r + linear),
+                angular: v3_at(bytes, r + angular),
+                com: v3_at(bytes, r + com),
+                position_at: r + position,
+            }
+        })
+        .collect();
+
+    let (at, count, p) = part(bytes, "shapes");
+    let f = |name: &str, kind: FieldKind| offset(p, name, kind);
+    let (generation, in_use, kind, asset_slot, body) = (
+        f("generation", FieldKind::U32),
+        f("in_use", FieldKind::U32),
+        f("kind", FieldKind::U32),
+        f("asset_slot", FieldKind::U32),
+        f("body", FieldKind::U32),
+    );
+    let (size, local_pos, local_rot) = (
+        f("size", FieldKind::Vec3),
+        f("local_position", FieldKind::Vec3),
+        f("local_rotation", FieldKind::Quat),
+    );
+    let shapes = (0..count)
+        .map(|k| {
+            let r = at + k * p.record_len as usize;
+            StoredShape {
+                in_use: u32_at(bytes, r + in_use) == 1,
+                generation: u32_at(bytes, r + generation),
+                kind: u32_at(bytes, r + kind),
+                asset_slot: u32_at(bytes, r + asset_slot),
+                size: v3_at(bytes, r + size),
+                local_pos: v3_at(bytes, r + local_pos),
+                local_rot: q4_at(bytes, r + local_rot),
+                body: u32_at(bytes, r + body),
+            }
+        })
+        .collect();
+
+    Stored {
+        tick,
+        asset_ids,
+        bodies,
+        shapes,
+    }
+}
diff --git a/crates/phys_math/src/aabb.rs b/crates/phys_math/src/aabb.rs
new file mode 100644
index 0000000..700dd97
--- /dev/null
+++ b/crates/phys_math/src/aabb.rs
@@ -0,0 +1,14 @@
+//! The axis-aligned box of the broad-phase (`docs/spec/MATH.md` 5.2).
+//!
+//! Phase 4 plan run: the type only, so that the acceptance tests compile. Its operations
+//! (join, grow, overlap, the box of a shape and of a motion) come with the build run
+//! (`docs/phases/phase-04/PLAN.md`, step 2).
+
+use crate::Vec3;
+
+/// An axis-aligned box in world axes: every point `p` with `min <= p <= max` on each axis.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Aabb {
+    pub min: Vec3,
+    pub max: Vec3,
+}
diff --git a/crates/phys_math/src/lib.rs b/crates/phys_math/src/lib.rs
index b2b8886..e6b8793 100644
--- a/crates/phys_math/src/lib.rs
+++ b/crates/phys_math/src/lib.rs
@@ -7,16 +7,19 @@
 //! capsules, closed meshes and compounds; and [`fnv`], the one hash function of the engine.
 //! Nothing here depends on another crate or calls a
 //! `std` math function, so every result has the same bits on every platform
-//! (`docs/spec/DETERMINISM.md` 4). The AABB comes with the broad-phase (Phase 4).
+//! (`docs/spec/DETERMINISM.md` 4). [`Aabb`] is the box of the broad-phase; since the Phase 4
+//! plan run it is the type only, with no operations yet.
 //!
 //! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
 //! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
 
 #![forbid(unsafe_code)]
 
+mod aabb;
 pub mod det;
 pub mod fnv;
 pub mod mass;
 mod types;
 
+pub use aabb::Aabb;
 pub use types::{Mat3, Quat, Vec3};
diff --git a/crates/phys_world/src/body.rs b/crates/phys_world/src/body.rs
index d66353e..e04095f 100644
--- a/crates/phys_world/src/body.rs
+++ b/crates/phys_world/src/body.rs
@@ -20,13 +20,14 @@ impl BodyHandle {
         BodyHandle(pack(index, generation))
     }
 
-    /// The slot the handle names.
-    pub(crate) fn index(self) -> u32 {
+    /// The slot the handle names. Public since the Phase 4 plan run: the body index is
+    /// what the documented orders are written in (`docs/spec/MATH.md` 5.3 and 5.4).
+    pub fn index(self) -> u32 {
         self.0 as u32
     }
 
     /// The generation the slot had when the handle was issued.
-    pub(crate) fn generation(self) -> u32 {
+    pub fn generation(self) -> u32 {
         (self.0 >> 32) as u32
     }
 }
@@ -43,11 +44,15 @@ impl ShapeHandle {
         ShapeHandle(pack(index, generation))
     }
 
-    pub(crate) fn index(self) -> u32 {
+    /// The shape index: the slot the handle names. The pair key of `MATH.md` 5.3 is
+    /// `(A << 32) | B` of two shape indices, and query results are ordered by it
+    /// (`MATH.md` 5.4). Public since the Phase 4 plan run.
+    pub fn index(self) -> u32 {
         self.0 as u32
     }
 
-    pub(crate) fn generation(self) -> u32 {
+    /// The generation the slot had when the handle was issued.
+    pub fn generation(self) -> u32 {
         (self.0 >> 32) as u32
     }
 }
diff --git a/crates/phys_world/src/broadphase.rs b/crates/phys_world/src/broadphase.rs
new file mode 100644
index 0000000..f49e07b
--- /dev/null
+++ b/crates/phys_world/src/broadphase.rs
@@ -0,0 +1,82 @@
+//! The broad-phase as the public API sees it: capacities, the candidate pairs of a step and
+//! the debug views (`docs/spec/ARCHITECTURE.md` sections 6 and 8; `docs/spec/MATH.md` 5).
+//!
+//! **Phase 4 plan run: signatures only.** Every body is `unimplemented!()`. The build run
+//! writes them (`docs/phases/phase-04/PLAN.md`); the tree and the pair finder themselves go
+//! into `phys_collision`.
+
+use crate::body::ShapeHandle;
+use crate::error::{CapacityKind, PhysError};
+use crate::world::World;
+use phys_math::Aabb;
+
+/// One candidate pair of a step: two shapes of different bodies with `a.index() <
+/// b.index()` (`MATH.md` 5.3). Its key is `(a.index() << 32) | b.index()`.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub struct ShapePair {
+    pub a: ShapeHandle,
+    pub b: ShapeHandle,
+}
+
+/// The enlarged box of one shape, as the broad-phase uses it (`MATH.md` 5.2).
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct ShapeAabb {
+    pub shape: ShapeHandle,
+    pub aabb: Aabb,
+}
+
+impl World {
+    /// Raises a capacity to at least `count`. May allocate; only between ticks
+    /// (`ARCHITECTURE.md` section 8). A `count` at or below the capacity changes nothing
+    /// and is `Ok`. More than 2^24 bodies, shapes or pairs is `InvalidArgument`: nothing
+    /// is allocated and nothing changes. Capacities are not state and are not hashed.
+    pub fn reserve(&mut self, kind: CapacityKind, count: u32) -> Result<(), PhysError> {
+        let _ = (kind, count);
+        unimplemented!("Phase 4 build run: World::reserve")
+    }
+
+    /// The room the world has for this kind.
+    pub fn capacity(&self, kind: CapacityKind) -> u32 {
+        let _ = kind;
+        unimplemented!("Phase 4 build run: World::capacity")
+    }
+
+    /// How many of this kind exist now: live bodies, live shapes, registered assets, and
+    /// for `Pairs` the candidate pairs of the last completed step.
+    pub fn in_use(&self, kind: CapacityKind) -> u32 {
+        let _ = kind;
+        unimplemented!("Phase 4 build run: World::in_use")
+    }
+
+    /// How many bodies in use, enabled or not, have a stored position with a coordinate
+    /// beyond the working range of 4,000 m, now: after a load or a restore the count of
+    /// that state, with no step needed. [`crate::StepReport::out_of_range_bodies`] is this
+    /// number at the end of a tick. It goes through the bodies at every call
+    /// (`docs/spec/ARCHITECTURE.md` 4.2; `docs/DECISIONS.md` D-042, point 2).
+    pub fn out_of_range_bodies(&self) -> u32 {
+        unimplemented!("Phase 4 build run: World::out_of_range_bodies")
+    }
+
+    /// Builds the broad-phase trees again from the stored boxes, in ascending shape index.
+    /// It changes no result: the trees' shape is not state (`MATH.md` 5.3; AT-04-02).
+    pub fn rebuild_broadphase(&mut self) -> Result<(), PhysError> {
+        unimplemented!("Phase 4 build run: World::rebuild_broadphase")
+    }
+
+    /// Copies the candidate pairs that stage 1 of the last completed step found, in
+    /// ascending key order, and returns how many there are. If `out` is too small:
+    /// `BufferTooSmall` with the count. A debug view: read only, and not state (there are
+    /// none before the first step and after a restore).
+    pub fn debug_pairs(&self, out: &mut [ShapePair]) -> Result<u32, PhysError> {
+        let _ = out;
+        unimplemented!("Phase 4 build run: World::debug_pairs")
+    }
+
+    /// Copies the enlarged box of every shape in use, in ascending shape index, and
+    /// returns how many there are. If `out` is too small: `BufferTooSmall` with the count.
+    /// A debug view (`ARCHITECTURE.md` section 6): the viewer draws these.
+    pub fn debug_aabbs(&self, out: &mut [ShapeAabb]) -> Result<u32, PhysError> {
+        let _ = out;
+        unimplemented!("Phase 4 build run: World::debug_aabbs")
+    }
+}
diff --git a/crates/phys_world/src/config.rs b/crates/phys_world/src/config.rs
index 7832712..5309719 100644
--- a/crates/phys_world/src/config.rs
+++ b/crates/phys_world/src/config.rs
@@ -15,18 +15,26 @@ pub struct Capacities {
     pub bodies: u32,
     pub shapes: u32,
     pub assets: u32,
+    /// Candidate pairs one step can hold (`ARCHITECTURE.md` section 8). Added in the
+    /// Phase 4 plan run as a field only: nothing reads it until the build run. A step
+    /// that finds more pairs is refused with `CapacityExceeded` and the count needed. At
+    /// most 2^24, as for bodies; more is `InvalidArgument` (`docs/DECISIONS.md` D-042).
+    pub pairs: u32,
 }
 
 /// The engine's default capacities: 8,192 bodies, 16,384 shapes, 1,024 assets
 /// (`docs/DECISIONS.md` D-038: the build run's choice; no document gave numbers). The
 /// body and shape arrays are made in `World::new`: 2,654,208 bytes for these numbers,
-/// about 2.7 MB (a unit test of `world.rs` holds the number).
+/// about 2.7 MB (a unit test of `world.rs` holds the number). 65,536 candidate pairs
+/// (`docs/DECISIONS.md` D-042, point 5): four pairs for each shape of the default shape
+/// capacity.
 impl Default for Capacities {
     fn default() -> Self {
         Capacities {
             bodies: 8192,
             shapes: 16384,
             assets: 1024,
+            pairs: 65536,
         }
     }
 }
@@ -93,7 +101,8 @@ mod tests {
             Capacities {
                 bodies: 8192,
                 shapes: 16384,
-                assets: 1024
+                assets: 1024,
+                pairs: 65536
             }
         );
     }
@@ -149,7 +158,8 @@ mod tests {
         assert!(with(|c| c.capacities = Capacities {
             bodies: 0,
             shapes: 0,
-            assets: 0
+            assets: 0,
+            pairs: 0
         }));
         assert!(with(|c| c.gravity = Vec3::new(1.0e30, -1.0e30, 0.0)));
         assert!(with(|c| c.tick_nanos = u64::MAX));
diff --git a/crates/phys_world/src/error.rs b/crates/phys_world/src/error.rs
index b51d15e..84af35a 100644
--- a/crates/phys_world/src/error.rs
+++ b/crates/phys_world/src/error.rs
@@ -6,6 +6,9 @@ pub enum CapacityKind {
     Bodies,
     Shapes,
     Assets,
+    /// Candidate pairs of one step (`ARCHITECTURE.md` section 8). Added in the Phase 4
+    /// plan run; no call returns it until the build run.
+    Pairs,
 }
 
 /// Every way a call can fail. The numbers of `ARCHITECTURE.md` section 7 are fixed and the
diff --git a/crates/phys_world/src/lib.rs b/crates/phys_world/src/lib.rs
index dfd02de..09c9710 100644
--- a/crates/phys_world/src/lib.rs
+++ b/crates/phys_world/src/lib.rs
@@ -8,15 +8,21 @@
 //! fixed-step accumulator. **Nothing collides yet:** there is no broad-phase, no
 //! narrow-phase and no solver. Those are Phases 4 to 8.
 //!
+//! **Phase 4 plan run** (`docs/phases/phase-04/PLAN.md`): the signatures of the
+//! broad-phase views, the capacities and the queries exist (`broadphase.rs`, `query.rs`)
+//! and every one of them is `unimplemented!()`.
+//!
 //! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
 //! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
 
 #![forbid(unsafe_code)]
 
 mod body;
+mod broadphase;
 mod config;
 mod error;
 mod host;
+mod query;
 mod snapshot;
 mod state;
 mod world;
@@ -25,11 +31,13 @@ pub use body::{
     BodyDesc, BodyHandle, BodyState, BodyType, Material, ShapeDesc, ShapeHandle, ShapeKind,
     WakeMode,
 };
+pub use broadphase::{ShapeAabb, ShapePair};
 pub use config::{Capacities, WorldConfig};
 pub use error::{CapacityKind, PhysError};
 pub use host::{FixedStep, FrameTicks};
 pub use phys_math::mass::MassProperties;
-pub use phys_math::{Mat3, Quat, Vec3};
+pub use phys_math::{Aabb, Mat3, Quat, Vec3};
+pub use query::{QueryFilter, Ray, RayHit};
 pub use snapshot::{
     AssetHash, AssetId, AssetTable, FieldKind, FieldSchema, PartSchema, RollbackSnapshot,
     SectionSchema, image_schema,
diff --git a/crates/phys_world/src/query.rs b/crates/phys_world/src/query.rs
new file mode 100644
index 0000000..cf61f88
--- /dev/null
+++ b/crates/phys_world/src/query.rs
@@ -0,0 +1,101 @@
+//! Queries: ray casts and overlap tests against the shapes of a world
+//! (`docs/spec/ARCHITECTURE.md` section 6; `docs/spec/MATH.md` 5.4 and 14). They read
+//! state and change nothing.
+//!
+//! **Phase 4 plan run: signatures only.** Every body is `unimplemented!()`. The rules
+//! written here are the plan's (`docs/phases/phase-04/PLAN.md`, section 3); the user accepted
+//! the ones the specs did not give (`docs/DECISIONS.md` D-042, points 3 and 4).
+
+use crate::body::{BodyHandle, ShapeHandle, ShapeKind};
+use crate::error::PhysError;
+use crate::world::World;
+use phys_math::{Quat, Vec3};
+
+/// A ray from `origin` along `direction`, `max_distance` metres long. The direction's
+/// length must be within 1e-3 of 1 (it is then normalised), as for a rotation; the
+/// length must be finite and not negative. Anything else is `InvalidArgument`.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct Ray {
+    pub origin: Vec3,
+    pub direction: Vec3,
+    pub max_distance: f32,
+}
+
+/// Where a ray meets a shape. Shapes are solid: a ray that starts inside a shape hits it
+/// at distance 0, at its origin, with the normal against the ray.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct RayHit {
+    pub shape: ShapeHandle,
+    pub body: BodyHandle,
+    /// Metres along the ray, from 0 to `max_distance`.
+    pub distance: f32,
+    /// `origin + distance * direction`.
+    pub point: Vec3,
+    /// Unit length, pointing out of the shape.
+    pub normal: Vec3,
+}
+
+/// Which bodies a query looks at. The shapes of a disabled body are never found. A
+/// sleeping body is found like an awake one. Filters by layer come with the shape filter
+/// (Phase 8).
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub struct QueryFilter {
+    pub statics: bool,
+    pub kinematics: bool,
+    pub dynamics: bool,
+    /// The shapes of this body are skipped. `BodyHandle::NONE` skips nothing.
+    pub exclude_body: BodyHandle,
+}
+
+/// Every enabled body.
+impl Default for QueryFilter {
+    fn default() -> Self {
+        QueryFilter {
+            statics: true,
+            kinematics: true,
+            dynamics: true,
+            exclude_body: BodyHandle::NONE,
+        }
+    }
+}
+
+impl World {
+    /// The nearest hit of the ray, or `None`. Of two hits at the same distance the one
+    /// with the lower shape index wins (`MATH.md` 5.4).
+    pub fn ray_cast(&self, ray: &Ray, filter: &QueryFilter) -> Result<Option<RayHit>, PhysError> {
+        let _ = (ray, filter);
+        unimplemented!("Phase 4 build run: World::ray_cast")
+    }
+
+    /// Every shape the ray meets, once, sorted by distance and then by shape index, and
+    /// how many there are. If `out` is too small: `BufferTooSmall` with the count; no hit
+    /// is left out in silence.
+    pub fn ray_cast_all(
+        &self,
+        ray: &Ray,
+        filter: &QueryFilter,
+        out: &mut [RayHit],
+    ) -> Result<u32, PhysError> {
+        let _ = (ray, filter, out);
+        unimplemented!("Phase 4 build run: World::ray_cast_all")
+    }
+
+    /// Every shape that the given solid shape touches or overlaps when it is placed at
+    /// `position` with `rotation`, in ascending shape index, and how many there are. The
+    /// test is against the real shapes, never against their boxes. If `out` is too small:
+    /// `BufferTooSmall` with the count.
+    ///
+    /// Phase 4 takes a sphere and a box. A capsule and a hull are `Unsupported` until the
+    /// narrow-phase exists (Phase 6).
+    pub fn overlap(
+        &self,
+        shape: &ShapeKind,
+        position: Vec3,
+        rotation: Quat,
+        filter: &QueryFilter,
+        out: &mut [ShapeHandle],
+    ) -> Result<u32, PhysError> {
+        let _ = (shape, position, rotation, filter, out);
+        unimplemented!("Phase 4 build run: World::overlap")
+    }
+}
diff --git a/crates/phys_world/src/state.rs b/crates/phys_world/src/state.rs
index d2ddd14..496b58f 100644
--- a/crates/phys_world/src/state.rs
+++ b/crates/phys_world/src/state.rs
@@ -772,6 +772,7 @@ mod tests {
         bodies: 8,
         shapes: 8,
         assets: 2,
+        pairs: 64,
     };
 
     fn cube_points(side: f32) -> Vec<Vec3> {
@@ -1185,6 +1186,7 @@ mod tests {
                     bodies,
                     shapes,
                     assets: 2,
+                    ..LIMITS
                 },
                 ..WorldConfig::default()
             })
@@ -1318,6 +1320,7 @@ mod tests {
             bodies: 6,
             shapes: 6,
             assets: 1,
+            ..LIMITS
         };
         assert!(World::read_image(&bytes, &table(), &tight).is_ok());
     }
diff --git a/crates/phys_world/src/world.rs b/crates/phys_world/src/world.rs
index 3d0a345..bb88cbf 100644
--- a/crates/phys_world/src/world.rs
+++ b/crates/phys_world/src/world.rs
@@ -27,6 +27,15 @@ pub struct StepReport {
     /// Body and shape slots whose generation reached `u32::MAX`: they are never used
     /// again (`ARCHITECTURE.md` section 3).
     pub retired_slots: u32,
+    /// The candidate pairs stage 1 of this tick found (`MATH.md` 5.3). **Phase 4 plan
+    /// run: the field only. `step` writes 0 here until the build run**; the acceptance
+    /// tests of Phase 4 fail on it.
+    pub pairs: u32,
+    /// Bodies in use, enabled or not, whose stored position has a coordinate beyond the
+    /// working range of 4,000 m at the end of the tick (`docs/phases/phase-04/PLAN.md`,
+    /// the world bound; `docs/DECISIONS.md` D-042, point 2; AT-04-05). **Phase 4 plan
+    /// run: the field only; `step` writes 0.**
+    pub out_of_range_bodies: u32,
 }
 
 /// One simulated world. It owns every array; several worlds share nothing.
@@ -369,6 +378,10 @@ impl World {
         Ok(StepReport {
             awake_bodies,
             retired_slots: self.retired_slots,
+            // Not counted yet: the broad-phase and the world bound are the Phase 4 build
+            // run. These two zeros are placeholders, not results.
+            pairs: 0,
+            out_of_range_bodies: 0,
         })
     }
 
@@ -1003,6 +1016,7 @@ mod tests {
                 bodies,
                 shapes,
                 assets,
+                ..Capacities::default()
             },
             ..WorldConfig::default()
         }
@@ -2410,7 +2424,9 @@ mod tests {
                     report,
                     StepReport {
                         awake_bodies: 2,
-                        retired_slots: 0
+                        retired_slots: 0,
+                        pairs: 0,
+                        out_of_range_bodies: 0
                     }
                 );
                 assert_eq!(world.tick(), u64::from(tick) + 1);
diff --git a/docs/DECISIONS.md b/docs/DECISIONS.md
index c535da2..ca33856 100644
--- a/docs/DECISIONS.md
+++ b/docs/DECISIONS.md
@@ -4051,7 +4051,303 @@ is about the lab, not the engine.**
   (then a body with a set mass takes pushes, and the limit K21 goes); a netcode design
   that must keep assets across a restore (then the review's option 1).
 - Approved by user: the seven quoted lines are the user's own decisions. The eleven
-  choices of the fix run are **not** approved; the user has not seen them.
+  choices of the fix run are **not** approved; the user has not seen them. **Answered on
+  2026-12-13: D-040.**
+
+### D-040: Phase 3 is approved; the user's answers to the fix run's questions (2026-12-13)
+- Phase: 3 (its approval) and 4 (recorded first in the Phase 4 plan run, on the user's
+  order).
+- Decision, the user's words of 2026-12-13 (the order of the Phase 4 plan run):
+  - "Lock code 379150d4eb76; Phase 3 is approved and tagged phase-03-approved."
+  - "Unsupported (code 14) for a push on a body with no mass: accepted."
+  - "A disabled body with no shape answers Ok to a push: accepted."
+  - "Explicit mass in Phase 5: accepted."
+  - "m10 and the out-of-memory error code: Phase 5 plan."
+  - "New locked tests owed from Phase 3 go into Phase 4's test files (no unlock)."
+  - "B11: closed by the gate review's mutation trials."
+- What that makes of the eleven choices of D-039:
+
+  | Choice of D-039 | Now |
+  |---|---|
+  | 1. the error for a push on a body with no mass is `Unsupported` (code 14) | **accepted** |
+  | 2. "no mass" is read from the stored inverse mass and inverse inertia | not named in the answers; it stands as the fix run wrote it |
+  | 3. the order of the checks, so a disabled body with no shape answers `Ok` | **accepted** |
+  | 4. gravity still moves a dynamic body with no shape | not named; stands |
+  | 5. the explicit mass comes in Phase 5 | **accepted** (known limit K21 is no longer "proposed") |
+  | 6. how the restore cuts the asset list back | not named; stands |
+  | 7. the order of the errors in `create_shape` | not named; stands |
+  | 8. the loader refuses a force or a torque on static and kinematic bodies | not named; stands |
+  | 9. no version changed in the fix run | not named; stands. Phase 4 proposes new versions for its own reasons (D-041) |
+  | 10. m10 (`World::new` with huge capacities ends the process) is not fixed | **the Phase 5 plan**, with the error code for "out of memory" |
+  | 11. m1, m2 and m3 need locked tests | **in Phase 4's test files; no Phase 3 file is unlocked** |
+
+- Also part of the approval (the user's commit ec4e945, "P03 approved"): it changed
+  `docs/spec/ACCEPTANCE.md` by 25 lines added and 8 removed and the lock list, which is
+  `P03-accept-more.patch` (BC-46 to BC-48) applied by the user. RUN on 2026-12-13:
+  `git show --stat ec4e945`.
+- Options considered: none in this run; these are the user's answers.
+- Why: the user's. For the tests: a Phase 3 file stays locked as it was approved, and
+  the new tests are reviewed and locked with Phase 4's.
+- Evidence: the order itself; the tag `phase-03-approved` is in `git tag --list`.
+- What would make us change it: the user.
+- Approved by user: yes, these are the user's words. The rows marked "not named" are
+  **not** answered; they stand as written until the user says otherwise.
+
+### D-041: Phase 4 plan run: proposals that wait for the user (2026-12-14)
+- Phase: 4 (plan run; `docs/phases/phase-04/PLAN.md`).
+- Decision: **none by the user yet.** Each point is a proposal of the plan run where the
+  specs give no rule, or where two documents cannot both hold. Each is already in a test
+  that is written and not locked. Nothing here is built. A point the user decides
+  otherwise changes its tests before the lock.
+- **1. The enlarged boxes of the broad-phase and the locked image format: option A or B.**
+  `MATH.md` 5.2: "The enlarged boxes are simulation state (they depend on history) and are
+  in snapshots." `SNAPSHOT.md` 4 says the "enlarged AABB of `NETCODE.md` 3, row 6, come
+  with Phases 4 and 8"; a new field is a new layout and so a new format version (the
+  run's reading; the document says "with a new format version" for the world's fields).
+  Two locked helpers of Phase 3 hold format version 1
+  (`acceptance/tests/support/p03_image.rs`, line 57; `p03_layout.rs`, `SHAPE_LEN` 80 and
+  the list of shape fields), so an engine that saves the boxes fails AT-03-08 until the
+  user changes them.
+  - **A.** A box with no history: the reach box moved outward to a grid of `AABB_MARGIN`.
+    No new state, format version 1 stays, no locked file changes. It changes `MATH.md` 5.2
+    and `NETCODE.md` 3 (row 6), and from Phase 10 the stage 6 of `ARCHITECTURE.md` 5 (the
+    box of a motion inside a tick becomes scratch). A body on a grid line can change its
+    box in every tick: time, not a wrong result.
+  - **B.** The spec as written: the boxes are saved and hashed; image format version 2; a
+    shape record of 104 bytes. The user applies a patch to the two helpers. Proposed form
+    of the patch: the helpers know both versions, so it can be applied before the build
+    run and no test is red in between.
+  - **The plan run recommends B.** Reasons: it is what the approved specs say; the Phase 10
+    sweep reads boxes that cover a whole tick (`MATH.md` 5.2, 10.2), which A takes away;
+    the format change was foreseen and no image of version 1 exists outside this
+    repository's tests. Against B: a locked file changes, and a snapshot grows by 24 bytes
+    for each shape.
+  - A third way (boxes built fresh when an image is loaded) fails AT-04-02 and is not
+    offered.
+  - The Phase 4 tests hold under A and under B. The decision is needed before the build
+    run, not before the tests are reviewed.
+- **2. The world bound** (the user's decision D-034: enforced from this phase; where and
+  how is the plan's; proposed AT-04-05, BC-51; PLAN.md section 5).
+  - a) Inside means: every coordinate within 4,000 m of zero, 4,000 m included. A cube.
+  - b) `create_body` and `set_body_state` refuse a position outside with
+    `InvalidArgument` and change nothing.
+  - c) The loader refuses it with `BadImage` at the field.
+  - d) **A body that leaves during a step is counted and not touched.** The step
+    succeeds; `StepReport.out_of_range_bodies` counts the bodies in use, enabled or not,
+    whose stored position is outside, in every tick. Options not taken: a step error (one
+    body that flies away would freeze the world); stopping, clamping or disabling the body
+    (CLAUDE.md, never 2: it hides the bug that threw it).
+  - e) Open consequences, for the user to accept or change: a world with a body outside
+    writes an image that the loader refuses (the other choice: `write_image` refuses as
+    well); `set_body_state` cannot change the velocity of a body that is outside without
+    moving it inside; the bound is on the stored position, which is the centre of mass,
+    and `create_shape` can move a centre of mass across the face without being refused (no
+    test holds a body whose origin and centre of mass are on different sides).
+  - f) `World::shift_origin` is in `ARCHITECTURE.md` 4.2 and 6 and in no roadmap phase.
+    With an enforced bound a world larger than 8 km needs it. Which phase builds it?
+- **3. Disabled and sleeping bodies.** The shapes of a disabled body are in no pair and no
+  query finds them; they keep their boxes. A sleeping body is found by queries like an
+  awake one. In AT-04-01, AT-04-03 and the proposed AT-04-06.
+- **4. Queries** (proposed AT-04-06, BC-50). Shapes are solid for a ray: a ray that starts
+  inside hits at distance 0 with the normal against the ray. The direction must be of
+  length 1 within 1e-3 and is then normalised. `max_distance` is finite and not negative.
+  Anything else is `InvalidArgument`. A buffer that is too small is `BufferTooSmall` with
+  the count. Touching counts as an overlap. **An overlap query takes a sphere or a box; a
+  capsule or a hull as the query volume returns `Unsupported` until the narrow-phase
+  exists (Phase 6).** `ray_cast`, `ray_cast_all` and `overlap` return a `Result`, where
+  `ARCHITECTURE.md` 6 has plain values. `shape_cast` and `closest_point` are not planned
+  for Phase 4.
+- **5. Capacities.** The default pair capacity is 65,536 (four for each shape of the
+  default shape capacity; about 1 MB). `in_use(Pairs)` is the number of pairs of the last
+  completed step. **`ARCHITECTURE.md` 8 has no upper limit for the pair capacity**: a
+  `reserve` of 2^32 - 1 pairs would end the process when the memory is not there. Should
+  pairs get a fixed limit like bodies and shapes (2^24), refused with `InvalidArgument`?
+  Not tested either way.
+- **6. New public calls and fields that no spec has:** `World::debug_pairs` (AT-04-01
+  compares "the engine's pair list" and no call returned it); `BodyHandle::index`,
+  `ShapeHandle::index` and both `generation` (the documented orders are written in shape
+  indices); `StepReport.out_of_range_bodies`.
+- **7. Tolerances that are new** (each a named constant with its reason in the test
+  files): a new enlarged box may be larger than "reach box plus `AABB_MARGIN`" by 1e-5 m
+  plus 1e-5 of its size and distance from the origin; a hit point may be 4 `f32` steps
+  from `origin + distance * direction`; a hit normal has length 1 within 1e-3.
+- **8. The hash comparison in CI** (gate item E5). The Phase 4 test writes
+  `target/tmp/p04-hashes-<os>-<arch>-<profile>.txt`. The locked workflow uploads and
+  compares `p03-hashes-*` only. The change it needs is in PLAN.md section 8; the build run
+  brings it as a patch when the test first passes, as `P03-ci.patch` came in Phase 3.
+- **9. The viewer's dependencies** (PLAN.md section 6): `wgpu` 30.x, `winit` 0.30.13,
+  `egui`, `egui-wgpu` and `egui-winit` 0.38.0, `bytemuck`, `pollster`; all MIT, Apache-2.0
+  or Zlib. `apps/sandbox_desktop` becomes a member of the engine workspace, so CI builds
+  it on the three systems. Whether the Linux runner can build it with no added system
+  package is UNVERIFIED.
+- **10. The tests owed from Phase 3** are in `acceptance/tests/p04_owed.rs` (the user's
+  order, D-040). Their lines for `ACCEPTANCE.md` are proposed as AT-03-14 to AT-03-17
+  (BC-49). They pass today, because the code they hold in place exists.
+- Options considered: with each point above.
+- Why: each rule is needed to write a test that can be locked; without a stated rule the
+  test would take whatever the engine does.
+- Evidence: `docs/phases/phase-04/PLAN.md` sections 0, 5, 11 and 13;
+  `docs/phases/phase-04/NOTES.md`. RUN on 2026-12-14: the 31 locked tests of Phase 3 pass
+  in debug and in release; the 15 Phase 4 tests fail at the stubs or at the missing
+  bound; the 7 owed tests pass.
+- What would make us change it: the user's answers; the test review.
+- Approved by user: **answered on 2026-12-14, see D-042**, which is right where the two
+  differ: point 1 is option B; point 2 c and e, and point 5, changed. The text above is
+  the proposal as it was made.
+
+### D-042: The user's answers to the Phase 4 plan (2026-12-14)
+- Phase: 4 (plan fix run). The answers are the user's, given in the order of the plan fix
+  run. Words in quotation marks are theirs. Where the run had to fill a gap, it says so:
+  "**Run's reading**". Those lines are not approved yet.
+- **1. Enlarged boxes: "option B. Snapshot format version 2 as MATH.md 5.2 says."**
+  - The boxes are saved, hashed and restored. A shape record grows from 80 to 104 bytes:
+    `aabb_min` (Vec3) at 80, `aabb_max` (Vec3) at 92 (`SNAPSHOT.md` 4).
+  - The two locked helpers change through `docs/phases/phase-04/P04-locked.patch`, which
+    the user applies. They then know versions 1 and 2, so the 31 tests of Phase 3 pass
+    before and after the build run. They do not say which version the engine must write;
+    `acceptance/tests/p04_image.rs` does: version 2.
+  - **Run's reading: the loader does not judge whether a stored box holds its shape.**
+    PLAN.md C3 said that it refuses a box that does not. That rule cannot stay: with it
+    AT-03-08 and AT-03-12, both locked, fail (RUN on 2026-12-15 with a throwaway engine;
+    NOTES.md), because they change a position in an image and leave the rest. The rule now:
+    - The loader refuses a box only if a number is not finite, if a minimum is above its
+      maximum, or if a slot not in use holds anything but zeros. It keeps the bytes it
+      reads.
+    - **The box the broad-phase uses** for a shape is the stored box if that holds the
+      reach box, and else the box a refit gives. Both follow from state alone, so a world
+      and its loaded copy find the same pairs, and no pair is missed. The stored box is
+      replaced at the next refit, as always. `debug_aabbs` lists the box that is used.
+    - An image the engine wrote always has boxes that hold their shapes.
+    - A bound of a box that no `f32` can hold is stored as the largest finite `f32`, so the
+      engine never writes an image its own loader refuses.
+- **2. The world bound: "accept the 4,000 m cube, InvalidArgument from commands, and
+  counting (not touching) a body that leaves during a step."**
+  - **"CHANGE: any image the engine writes, its loader must accept. The loader accepts
+    bodies outside the bound and counts them like step does; it refuses only non-finite
+    values and the other BadImage cases."** So `BadImage` for a position outside
+    (D-041, 2 c) is gone, and the first open consequence of 2 e with it.
+  - **Run's reading of "counts them like step does":** `read_image` returns a world and no
+    report, so the count needs a place. New read-only call
+    `World::out_of_range_bodies(&self) -> u32`: how many bodies in use, enabled or not,
+    are stored outside the bound now. Right after a load it is the loader's count; after a
+    step it is the number in `StepReport`. It is computed from state, is not state, and
+    answers in a poisoned world too, where the number must not be trusted.
+  - "Any image the engine writes, its loader must accept" is a test of its own:
+    `at_04_05_the_loader_takes_every_image_the_engine_writes`.
+  - Still as proposed: the bound is on the stored position, the centre of mass; a command
+    that keeps a body outside is refused (so `set_body_state` cannot change the velocity
+    of such a body without moving it inside).
+- **3. Disabled and sleeping bodies: "accepted"** (D-041, 3).
+- **4. Queries: "accepted (capsule/hull overlap Unsupported until Phase 6)"** (D-041, 4).
+- **5. Pairs: "default 65,536; a fixed upper limit of 2^24 like bodies, with the
+  documented status when exceeded."** The status is `InvalidArgument`, from `World::new`
+  and from `reserve`; nothing is allocated and nothing changes (`ARCHITECTURE.md` 8).
+  Tested in `acceptance/tests/p04_reserve.rs`. The line of AT-04-04 that names bodies and
+  shapes gets "or pairs": BC-52.
+  - Consequence: a step that needs more than 2^24 pairs is refused, and no `reserve` can
+    meet it. `CapacityExceeded` carries the exact count, so the host can see that.
+- **6. CI: "the Phase 4 hash change comes as a patch in the build run, as in Phase 3."**
+- **7. The viewer: "wgpu 30.x, winit 0.30.13, egui 0.38.0, apps/sandbox_desktop as a
+  workspace member: accepted."** "Core crates must not depend on them (the gate checks)."
+  - The licences were checked as ordered, transitive packages included: PLAN.md section
+    6.2. No package is under a copyleft licence alone. **One is not MIT, Apache-2.0, BSD,
+    Zlib or similar:** `epaint_default_fonts` 0.38.0, `(MIT OR Apache-2.0) AND OFL-1.1 AND
+    Ubuntu-font-1.0`: the fonts that egui draws its text with. **Asked, and accepted for the
+    viewer only** (D-043, point 5). Without this package egui shows no text unless the
+    viewer brings a font of its own.
+- **8. `World::shift_origin`: "not now; the Phase 13 plan decides."** Noted in STATUS.md,
+  and in `ARCHITECTURE.md` 4.2 and 6. Until then a game whose world is larger than the cube
+  has no way to keep its bodies inside.
+- **9. BC-49 to BC-51: written as `docs/phases/phase-04/P04-accept.patch`;** "I apply it
+  when the Phase 4 tests are locked." **BC-52** (point 5) is not named in the order, so it
+  is a file of its own, `P04-accept-more.patch`; without it the locked text of AT-04-04
+  names bodies and shapes only, and its test checks pairs too.
+- Points of D-041 that the order does not name: 6 (new public calls and fields), 7 (new
+  tolerances) and 10 (the owed tests, which BC-49 writes down). They are in the tests, and
+  locking the tests accepts them.
+- **A correction of the run in its own, unlocked test support:** the counting allocator of
+  `p04_alloc.rs` and `p04_reserve.rs` counted the test harness's own thread, which
+  allocates when it prints that a test runs for more than 60 seconds. An engine that
+  allocates nothing then failed on a slow computer. That one thread is now kept apart; every
+  other thread is still counted, with a check for each direction. **The locked
+  `p03_alloc.rs` has the same weakness and was not touched:** it takes 4.1 s in debug on
+  this PC, so it would need a computer some 15 times slower.
+- Options considered: with each point of D-041. For the box that does not hold its shape:
+  refuse the image (fails two locked tests); refit at load (the loader would change bits it
+  read, against `SNAPSHOT.md` 1, and "write, read, write" would not give the same bytes);
+  use the stored box as it is (a missing pair without a word, which BRIEF 8.1 forbids).
+- Why: the user's answers. For the run's readings: stated with each.
+- Evidence: `docs/phases/phase-04/NOTES.md` has the commands and their output.
+- What would make us change it: the user; the review of the tests.
+- Approved by user: **points 1 to 9 yes, these are the user's words. The lines marked
+  "Run's reading" and BC-52 are not answered yet.** The font licences: accepted on
+  2026-12-15, D-043, point 5.
+
+### D-043: The test review of Phase 4: what changes before the lock (2026-12-15)
+- Phase: 4 (plan fix run 2). The order answers `docs/phases/phase-04/P04-test-REVIEW.md`
+  (verdict FAIL: findings M1 and M2, and m1 to m8). Words in quotation marks are the
+  user's. Where the run had to choose, it says "**Run's choice**"; those lines are not
+  approved yet.
+- **1. Pair capacity (M1).** "at_04_04_pair_capacity gets cases where the last body adds many
+  pairs at once; an engine that reports capacity+1 without counting must fail."
+  - In half of the cases the last body now adds many pairs at once. The test asserts that
+    the number needed is more than the capacity plus one in each of them, so "capacity plus
+    one" is the wrong number there. Text: BC-54.
+- **2. The normal of a ray hit (M2).** "the ray hit normal must equal the shape's outward
+  surface normal at the hit point (within a stated tolerance) [...]. An engine returning
+  -direction must fail." Text: BC-53, in AT-04-03.
+  - **Run's choice, the tolerance:** the length of the difference of the two unit vectors is
+    at most 1e-3 (0.06 degrees); on a ball or a capsule of radius `r`, 1e-3 + `e / r`, where
+    `e` is the distance the hit point itself may be off. Reason: 1e-3 is the engine's own
+    rule for a unit vector it is given; an `f32` normal is good to about 1e-6; a round
+    surface turns by `e / r` over the distance `e`.
+  - **Run's choice, edges and corners:** the normal of any face that meets there is right. A
+    face counts as meeting there if its plane is within the distance the hit point may be
+    off. The review warned that "a badly made fix would fail honest engines" here.
+  - **Run's choice, what is not judged:** a shape the ray only touches within the tolerance
+    of AT-04-03 may be reported or not; its normal is then held to length 1 and "against the
+    ray" only, as before.
+- **3. Case counts (m1).** "write each scene test's real case count and the reason into its AT
+  text (P04-accept.patch). No silent exemptions." Text: BC-55.
+  - **Run's choice: where 100 cases cost little, the test now runs 100 and needs no
+    exemption.** Raised to 100 for each seed: AT-03-14 (from 40), AT-03-17 (12), AT-04-04
+    (6, and 4 for the requests above the limit), AT-04-05 (8 and 4). No count was lowered.
+  - The scene tests keep their 5 scenes for each seed (2 for the boxes in the image), and
+    their texts say so, with the number of ticks, queries or images that are judged.
+- **4. A ray that starts inside a shape (m7).** "a ray that starts inside a shape hits it at
+  t = 0 with the normal against the ray": in AT-04-06 (BC-50). Unity's `Physics.Raycast`
+  ignores a collider it starts inside; "the Unity layer decides which behaviour it exposes"
+  (noted in STATUS.md for the Phase 5 plan run).
+- **5. The fonts of the viewer.** "Fonts OFL-1.1 and the Ubuntu font licence: accepted for the
+  viewer only." So `epaint_default_fonts` may be a dependency of `apps/sandbox_desktop` and
+  of nothing else. It answers the open question of D-042, point 7.
+- **6. The other minor findings.** "Fix all other minor findings that are test or doc fixes."
+  - m2: a hit that may be reported now has an upper bound as well: it is not later than the
+    place where the ray leaves the shape. Tried on 200 grazing rays for each seed.
+  - m3: the bound is on the stored position, the centre of mass. The comment is corrected,
+    and the test has bodies whose origin and centre lie on different sides of a face, for the
+    command, the count and the loader.
+  - m4: the patched layout helper takes a box with `min <= max`, as `NETCODE.md` 6 says.
+    **Consequence:** it no longer refuses an engine that writes six zeros for a box; the
+    Phase 4 test of the boxes in the image does, because a box must hold its shape.
+  - m5: no change. CI compares the Phase 4 hash file when the build run brings the patch
+    (D-042, point 6).
+  - m6: PLAN.md 6.4, item 8: the gate review reads the viewer's source as well; `cargo tree`
+    shows dependencies and not code the viewer writes itself.
+  - m8: for every seed the scenes must hold pairs of two shapes of which one is 1,000 times
+    as large as the other. The count has a floor of ten for each tick.
+- Options considered: for point 2, a tolerance from the ray's own distance error on every
+  shape (a flat face does not turn, so it would only be looser), and to skip every hit near
+  an edge (it would hide a wrong normal there). For point 3, to write down the low counts of
+  the fast tests too (an exemption without a need). For m4, to keep `min < max` (a second
+  rule for one field, against `NETCODE.md`).
+- Why: the user's order; for the run's choices, the reason stated with each.
+- Evidence: `docs/phases/phase-04/NOTES.md`: the reviewer's honest engine passes the whole
+  suite with the changed tests, and each of the reviewer's 20 wrong engines is refused.
+- What would make us change it: the user; a second review of the tests; an honest engine
+  that the rule for the normal refuses.
+- Approved by user: **points 1 to 6 yes, these are the user's words. The lines marked "Run's
+  choice" are not answered yet.**
 
 ---
 
diff --git a/docs/STATUS.md b/docs/STATUS.md
index cee1a77..2a68e63 100644
--- a/docs/STATUS.md
+++ b/docs/STATUS.md
@@ -1,18 +1,135 @@
 # Status
 
-- Current phase: 3 (math, mass, bodies, integration, state). **Built, reviewed and
-  fixed. The gate review of 2026-12-13 says PASS with no blocker; the fix run of the same
-  day handled its three major findings and its minor ones by your decisions (D-039). All
-  31 locked acceptance tests pass unchanged, in debug and in release, on this PC and in
-  CI on Windows, Linux and macOS (run 49194628139, state hashes identical). Next,
-  yours: read the eleven choices the fix run made inside your decisions (D-039), apply
-  `P03-accept-more.patch` if you approve, run your outside gate (E1), and approve
-  Phase 3 or order another run.** The engine code: `phys_math` (types, the
-  deterministic math module, mass properties), `phys_collision` (shape data and hull
-  assets; no collision detection), `phys_dynamics` (body records and the integrator)
-  and `phys_world` (the world, the step, the image, the state hash, rollback,
-  `FixedStep`). **Nothing collides.** No `unimplemented!()` is left.
-- Last run: Phase 3 **fix run** (2026-12-13), on your order of that day, for the
+- Current phase: 4 (broad-phase, queries and a debug viewer). **The plan run (2026-12-14),
+  the plan fix run on your answers (D-042) and the plan fix run 2 on the test review
+  (D-043; both 2026-12-15) are done. No Phase 4 test is locked and no Phase 4 code
+  exists.** Phase 3 is approved and tagged `phase-03-approved` (your words, D-040).
+  **Next, yours, before the build run:**
+  1. if you want it, a second look at what run 2 changed in the tests (NOTES.md, "Review
+     findings handled");
+  2. apply `docs/phases/phase-04/P04-locked.patch` (two locked helpers of Phase 3 learn
+     image format version 2) and `P04-accept.patch` (BC-49 to BC-51 and BC-53 to BC-55).
+     Offered and not ordered: `P04-accept-more.patch` (BC-52, one sentence about pairs);
+  3. lock.
+
+  The engine code is Phase 3's: `phys_math` (types, the deterministic math
+  module, mass properties), `phys_collision` (shape data and hull assets; no collision
+  detection), `phys_dynamics` (body records and the integrator) and `phys_world` (the
+  world, the step, the image, the state hash, rollback, `FixedStep`). **Nothing
+  collides.** New since Phase 3 and **not working**: the signatures of the capacities,
+  the broad-phase views and the queries in `crates/phys_world/src/broadphase.rs` and
+  `query.rs`, ten functions, each `unimplemented!()`; and two fields of `StepReport`
+  (`pairs`, `out_of_range_bodies`) to which `step` writes 0 as a placeholder.
+- Last run: Phase 4 **plan fix run 2** (2026-12-15), on the test review
+  (`docs/phases/phase-04/P04-test-REVIEW.md`, verdict FAIL). Its report is
+  `docs/phases/phase-04/NOTES.md`; your order is **D-043** in `docs/DECISIONS.md`. What it
+  did:
+  - **The two major findings are fixed in the tests.** M1: `at_04_04_pair_capacity` has
+    cases where the last body adds many pairs at once. M2: the normal of a ray hit must be
+    the shape's outward surface normal at the hit point, within 1e-3.
+  - **Proof, RUN on the reviewer's throwaway engine in a clone:** the honest engine passes
+    all 55 acceptance tests, in debug and in release. All 20 of the reviewer's wrong engines
+    fail, the two that passed before among them; so do three more of this run (release).
+  - **RUN in the project, debug and release: 221 tests pass, 17 fail,** the same 17 as
+    before, at the same stubs and missing rules. The 31 tests of Phase 3 pass, also with
+    `P04-locked.patch` applied in a fresh clone.
+  - **The case counts** are written into the AT texts with their reasons (BC-55). Where 100
+    cases cost little the test now runs 100.
+  - **Choices of mine that you have not approved** (D-043, "Run's choice"): the tolerance
+    of the normal, what counts at an edge, what is not judged, and the raised counts.
+  - No engine code and no locked file was changed. Three patches changed and are not
+    applied. The gate check: "PLAN: REVIEW THE TESTS", no RED, lock code 379150d4eb76.
+  - **For the build run: CI's limit of 30 minutes may become tight.** The acceptance tests
+    take 848 s in debug on this PC with the throwaway engine (PLAN.md, R2).
+  - CI of this run was not read when this was committed; it is expected to be red on the
+    same 17 tests. CI stays red until the build run.
+- Before it: Phase 4 **plan fix run** (2026-12-15), on your answers to D-041 (lock code
+  379150d4eb76 at the start and at the end). Its report is
+  `git show 3947192:docs/phases/phase-04/NOTES.md`; your answers are **D-042** in
+  `docs/DECISIONS.md`. What follows is as that run left it. What it did:
+  - **The enlarged boxes are state: image format version 2** (your option B).
+    `P04-locked.patch` changes the two locked helpers; they then know versions 1 and 2.
+    RUN in a clone: `git apply --check` passes, and the 31 tests of Phase 3 pass with the
+    patch, in debug and in release.
+  - **Two new tests and one replaced: 24 tests in 9 files.** `p04_image.rs` (the image has
+    version 2 with the boxes in it); in `p04_bound.rs` "the loader takes a body outside
+    the bound and counts it" in place of "refuses it", and "the loader takes every image
+    the engine writes"; the limit of 2^24 pairs in `p04_reserve.rs`.
+  - **RUN on this PC, debug and release: 221 tests pass, 17 fail.** The 31 locked tests of
+    Phase 3, the 183 unit tests and the 7 owed tests pass. The 17 Phase 4 tests fail at a
+    stub, at the missing bound, at the missing limit or at format version 1.
+  - **13 of the 17 were shown to be passable** on a throwaway brute-force engine in a
+    clone, which is not in the project. The three query tests and the E5 test were not.
+  - **Changed documents:** D-042; `NETCODE.md` 6, `SNAPSHOT.md`, `MATH.md` 5.2 and
+    `ARCHITECTURE.md` 4.2, 6, 7 and 8 (none of them is locked, so they are edited and not
+    in a patch); PLAN.md; BC-49 to BC-52.
+  - **Three readings of mine that you have not seen** (D-042, "Run's reading"): the new
+    call `World::out_of_range_bodies`, which gives the loader's count; the loader does not
+    judge whether a stored box holds its shape, because two locked tests forbid it; the
+    broad-phase does not use such a box.
+  - **The licences of the viewer's 322 crates were read** (PLAN.md 6.2). One is not of the
+    kinds you named: the fonts in `epaint_default_fonts` (OFL-1.1 and the Ubuntu font
+    licence). Accepted since, for the viewer only (D-043, point 5).
+  - **The counting allocator of Phase 4 had a fault** (D-042, "A correction"): it counted
+    the test harness's own thread, so a test longer than 60 seconds could fail an honest
+    engine. Fixed. **The locked `p03_alloc.rs` has it too and was not touched**; it takes
+    4.1 s in debug on this PC, so it is far from that limit.
+  - **CI of this run: red, for the expected reason and no other.** Run 49548051989 on
+    commit e8dc0ad: on Windows, Linux and macOS, Format and Lint succeed and "Tests
+    (debug)" has 221 tests that pass and the same 17 that fail, with the same panic lines
+    as on this PC. The three debug hash files of Phase 3 are identical (661 lines). The
+    release tests, the wasm32 build and the gate self-test did not run in CI (a failed
+    step skips them). **CI stays red until the build run.**
+- Before it: Phase 4 **plan run** (2026-12-14), resumed after a usage limit, on your order
+  of that day (lock code 379150d4eb76 at the start and at the end). Its report is
+  `git show 41778ac:docs/phases/phase-04/NOTES.md`; the plan is
+  `docs/phases/phase-04/PLAN.md`; its proposals are D-041, answered in D-042. What
+  follows is as that run left it.
+  - **Written: 22 acceptance tests in 8 files** (`acceptance/tests/p04_*.rs`), with five
+    helper files and a counting allocator under `acceptance/tests/support/`. AT-04-01 to
+    AT-04-04 from `ACCEPTANCE.md`; E5 and E6 on Phase 4's scenes; **two tests the spec
+    does not have, proposed:** AT-04-05 (the world bound) and AT-04-06 (query arguments);
+    and **the seven tests owed from Phase 3** (AT-03-14 to AT-03-17 in `p04_owed.rs`:
+    kinematic motion, sums rounded once, free lists as stacks, the four rules of D-039).
+    Their lines for the locked `ACCEPTANCE.md` are proposals BC-49 to BC-51.
+  - **RUN on this PC, debug and release: 221 tests pass, 15 fail.** The 31 locked tests of
+    Phase 3 pass unchanged. The 183 unit tests pass. The 7 owed tests pass (the code they
+    hold exists; each runs wrong models of its rule first). The 15 Phase 4 tests fail: 12
+    at an `unimplemented!()` stub, 3 at the missing world bound and its count.
+  - **The gate check** (`python tools/gate/gate.py check --phase 4 --type plan`):
+    `VERDICT: PLAN: REVIEW THE TESTS`, lock code 379150d4eb76. Its warnings (the failing
+    new tests; the seven owed tests that pass before implementation; 12 code markers,
+    which are the stubs) are explained in NOTES.md.
+  - **The finding with most weight (D-041, point 1).** `MATH.md` 5.2 says the enlarged
+    boxes of the broad-phase are state and are in snapshots. Two locked helpers of Phase 3
+    (`p03_image.rs`, `p03_layout.rs`) hold the image at format version 1 with a shape
+    record of 80 bytes. Option A: boxes with no history, no new state, the spec changes.
+    Option B: the spec as written, format version 2, and you patch the two helpers. The
+    Phase 4 tests hold under both. The run recommends B.
+  - **The world bound** (your decision D-034; the plan's rules, D-041, point 2): a cube of
+    4,000 m with its faces inside; `create_body` and `set_body_state` refuse with
+    `InvalidArgument`; the loader with `BadImage`; **a body that leaves during a step is
+    counted in `StepReport` and not touched.**
+  - **CI will not compare the Phase 4 hash file** until the locked workflow changes
+    (D-041, point 8; the exact change is in NOTES.md, "BLOCKED", item 2).
+  - **The viewer is planned, not built**: `apps/sandbox_desktop` with `wgpu` 30.x,
+    `winit` 0.30.13 and `egui` 0.38.0; seven scenes for E10 (PLAN.md sections 6 and 7).
+  - **Not done:** no engine code; no test ran past its first engine call; no mutation of
+    the engine; no benchmark; the patches for locked files are described, not made;
+    README.md is unchanged, because nothing new works.
+  - **No locked file, test or tolerance was changed.** One slip: two read-only shell
+    commands that named locked files were refused by the guard and redone with the Read
+    and Grep tools (NOTES.md, "My slips").
+  - **CI of the plan run: red, for the expected reason and no other.** Run 49455491766 on
+    commit 1c2c5be: on Windows, Linux and macOS, Format and Lint succeed and "Tests
+    (debug)" has 221 tests `ok` and 15 `FAILED`, the same 15 new Phase 4 tests with the
+    same panic lines as on this PC. A failed step skips the later ones, so the release
+    tests, the wasm32 build and the gate self-test did not run in CI, and the job
+    `hashes` fails on three missing release files; the three debug hash files of Phase 3
+    are identical (661 lines). **CI stays red until the build run.** The commit that
+    records this line changes documents only and starts one more run; its result is in
+    the run's closing message.
+- Before it: Phase 3 **fix run** (2026-12-13), on your order of that day, for the
   findings of `docs/phases/phase-03/P03-gate-REVIEW.md` (lock code c6ca78bcc4cf at the
   start and at the end). Its report is `docs/phases/phase-03/NOTES.md`; your decisions
   and the run's own choices inside them are D-039 in `docs/DECISIONS.md`. What it did:
@@ -838,7 +955,7 @@ settled, each is measured and reported, and is neither a pass nor a failure.
 | K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phases 7, 8, 10 and 13** (D-025): the plan run of each gap's own phase names the gap in its PLAN.md before you lock that phase's tests. AT-07-05's largest mesh: Phase 7. AT-08-06's ratio rule at one substep, and the snapshot restored between the two ticks: Phase 8. The body turned and pushed by a plate: Phase 10. AT-13-09's one kind of pull: Phase 13. A new case changes the locked `ACCEPTANCE.md`, so it is your decision |
 | K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; `docs/phases/phase-01/NOTES.md` | **Phase 2** (the toolchain: pinned in part A; G2.7 on outside engines: run in part B, D-028); **Phase 3** on (this engine): the plan run wrote the tests, and the build run of 2026-12-11 wrote the first engine code (bodies that move, no contacts). Everything about contacts is still a model |
 | K18 | **wasm32 is not run in CI** (your decision of 2026-12-09, D-034; review finding m11). CI builds for wasm32 and has no test runner for it, so AT-03-09's "identical on all four platforms" is shown for three (Windows, Linux, macOS; debug and release), and E5 and G3.7 are met for three once `P03-ci.patch` is applied. **Applied by you (commit 2105d83); met for the three in CI run 48838042546 (2026-12-11).** The comparison job names wasm32 as not run. Also: CI's wasm32 step builds `phys_wasm` alone, which depends on no engine crate. **Your answer of 2026-12-10 (D-035, point 6): "the existing build-only step stays; running tests on wasm32 is a known limit."** So until `phys_wasm` depends on the engine, CI compiles no engine code for wasm32 | `DETERMINISM.md` 6; `P03-ci.patch`; BC-44 | **Phase 17** (`ACCEPTANCE.md` AT-17-01 is where wasm32 first runs), or earlier if you order a wasm runner in CI (a change of the locked CI file) |
-| K19 | **Phase 3 has no world bound** (your decision of 2026-12-09, D-034; review finding M1). The loader of an image requires a position to be finite and nothing more; a body at `f32::MAX` loads. `NETCODE.md` 6 asks for "a stated world bound". **No Phase 3 test depends on the missing bound any more** (your decision of 2026-12-10, D-036; second review, finding M3): AT-03-12 poisons a world with the body at the origin, a velocity of `-f32::MAX` and a gravity scale of `f32::MAX`. RUN: the reviewer's throwaway engine with a loader that refuses a body beyond 4 km passes all 31 tests. The unlock that this row planned until then is removed | `NETCODE.md` 6; D-016 (working range 4 km from the origin); D-036 | **Phase 4**, the phase that adds the broad-phase, enforces the bound. Nothing of Phase 3 has to be unlocked for it |
+| K19 | **Phase 3 has no world bound** (your decision of 2026-12-09, D-034; review finding M1). The loader of an image requires a position to be finite and nothing more; a body at `f32::MAX` loads. `NETCODE.md` 6 asks for "a stated world bound". **No Phase 3 test depends on the missing bound any more** (your decision of 2026-12-10, D-036; second review, finding M3): AT-03-12 poisons a world with the body at the origin, a velocity of `-f32::MAX` and a gravity scale of `f32::MAX`. RUN: the reviewer's throwaway engine with a loader that refuses a body beyond 4 km passes all 31 tests. The unlock that this row planned until then is removed | `NETCODE.md` 6; D-016 (working range 4 km from the origin); D-036 | **Phase 4**, the phase that adds the broad-phase, enforces the bound. Nothing of Phase 3 has to be unlocked for it. **Decided by you on 2026-12-14 (D-042, point 2): commands refuse a position outside the cube of 4,000 m; a step and the loader count such a body and do not touch it; "any image the engine writes, its loader must accept". `NETCODE.md` 6 says so now. Five tests are written (`p04_bound.rs`); not built** |
 | K20 | **A math module made of `std` calls fails no test on one computer** (second test review, finding m3; BLOCKED B6 of the plan fix run 3; accepted by you on 2026-12-10, D-037). On one computer a platform's `sin` is a correct function within AT-03-03's 2 ulp; what is wrong with it is that another platform's library may give other bits. RUN in the plan fix runs 3 and 4: the reviewer's fake with the nine `f32` std calls passes all 31 tests in debug and in release, and so does the reviewer's own engine, whose math module is `f64` std calls rounded to `f32`. **The guards are the lint and the CI comparison** (your words: "the lint and the cross-platform CI comparison (P03-ci.patch, applied when AT-03-09 first passes)"). RUN: Clippy with the gate's lint list names each of the fake's nine calls. Until the CI patch is applied, the lint alone stands between the engine and `std` math; and the CI job compares Windows, Linux and macOS, not wasm32 (K18) | D-036 ("What could not be shown"); D-037, point 1; PLAN.md, R15; BC-40 and BC-44 | **Phase 3 build run:** the lint runs in every gate check; the CI comparison starts when you apply `P03-ci.patch`. **Phase 17** for wasm32 (K18). A test on one computer would need correctly rounded results (a change of AT-03-03's tolerance and of scope) and is not planned. **Build run, 2026-12-11: the module is the `msun` port and calls no `std` math; the lint passes; you applied the CI patch (commit 2105d83); the comparison passed on its first run (48838042546): Windows, Linux and macOS, debug and release, identical** |
 | K21 | **A dynamic body with no shape has no mass. It falls under gravity, and a force, a torque or an impulse on it returns the error `Unsupported` and changes nothing** (your decision of 2026-12-13, D-039, after the gate review's finding M3; until then the call returned `Ok`). Density is stored on each shape and mass is derived from the shapes (D-033), so a body without a shape has nothing to derive it from. **Your remark of 2026-12-11: "in Unity a Rigidbody with no collider still responds to forces with its set mass, so this may need an explicit mass in a later phase."** A Unity developer who makes a Rigidbody first and adds colliders later, or uses one with no collider at all (a joint anchor), gets an error from `AddForce` until then. **An explicit mass is planned** (your decision of 2026-12-13): a mass that the host sets on a body, with or without shapes, like Unity's `Rigidbody.mass`. It is not built | D-039; D-038 b; `ARCHITECTURE.md` 6; `MATH.md` 2.4; unit test `phys_world` `world::tests::a_push_on_a_dynamic_body_with_no_mass_is_refused_and_stores_nothing` | **Phase 5 [PROPOSED by the fix run; `ROADMAP.md` names no phase for it; yours to confirm or move].** Why Phase 5: it has the first C interface, and an explicit mass is new state in the image and the hash (`SNAPSHOT.md` 4, a new image format version) and a change of D-033, cheaper before that interface is fixed. It must exist before the Unity package (Phase 11) and before a body with no collider is used as a joint anchor (Phase 12). The Phase 5 plan run writes its rule (a mass with the centre and inertia from the shapes, or all three set) and its locked test; the item is under "Reminders by phase" |
 
@@ -936,7 +1053,11 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
     engine code (see "Last run" above). AT-03-09 and AT-03-10 name it as not run. `ACCEPTANCE.md` says "all four" platforms
     for most Phase 3 tests; three are what CI can show before Phase 17.
 - **For the Phase 4 plan run: locked tests that the Phase 3 gate review found missing**
-  (your order of 2026-12-13, D-039). Unit tests inside the crates cover each of these
+  (your order of 2026-12-13, D-039). **Written in the Phase 4 plan run (2026-12-14):
+  items 1 to 4 are the seven tests of `acceptance/tests/p04_owed.rs` (proposed as
+  AT-03-14 to AT-03-17, BC-49); they pass, and they are not locked yet. Item 5 is in
+  PLAN.md section 8. Not covered by item 2's test: `Quat::rotate` and `Quat::to_mat3`.**
+  Unit tests inside the crates cover each of these
   today; a unit test is not locked, so a later run could change it. Phase 3's test files
   are locked, so the plan run writes these as new tests in Phase 4's files, or you unlock
   a Phase 3 file: your choice. Each needs its line in `ACCEPTANCE.md` (a proposal in
@@ -975,11 +1096,13 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
      section 5 says "`phys_world` only"; the runner depends on `phys_math`,
      `phys_dynamics` and `phys_world`. The Phase 4 plan says what is true.
 - **In Phase 4 (the phase that adds the broad-phase): enforce the world bound** (your
-  decision of 2026-12-09, D-034; row K19).
-  - The bound is D-016's working range, 4 km from the origin (`ARCHITECTURE.md` 4). From
-    Phase 4 the loader of an image refuses a position outside it (`NETCODE.md` 6, stage
-    3). The plan run says where else the bound is enforced (`create_body`,
-    `set_body_state`, a body that flies out during a step) and what each case returns.
+  decision of 2026-12-09, D-034; row K19). **You decided the rules on 2026-12-14 (D-042,
+  point 2; PLAN.md section 5); five tests hold them (`p04_bound.rs`, AT-04-05 in
+  `P04-accept.patch`). The finite check stays first and `gravity_scale` keeps having no
+  range, so AT-03-12 is untouched. Not built.**
+  - The bound is D-016's working range, 4 km from the origin (`ARCHITECTURE.md` 4.2).
+    `create_body` and `set_body_state` refuse a position outside it. **The loader does
+    not** (your change): it takes the body and counts it, as a step does.
   - **No Phase 3 test stands in its way** (your decision of 2026-12-10, D-036; this
     list planned an unlock of `at_03_12_non_finite_state_poisons_the_world` until then).
     The test's image keeps the body at the origin and poisons the world with a velocity
@@ -995,6 +1118,16 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
     - `gravity_scale` has no range today (`set_gravity_scale` takes any finite number).
       If Phase 4 or a later phase gives it one, the loader refuses the test's image and
       the test has to change. That would be a decision of yours.
+- **For the Phase 4 build run** (D-042):
+  - It starts only when `P04-locked.patch` is applied. Without it AT-03-08 fails as soon as
+    the engine writes image format version 2.
+  - **The change of the locked CI file for the Phase 4 hash file comes as a patch in that
+    run**, "as in Phase 3" (your words), when the E5 test first passes on this PC. The
+    exact change is in PLAN.md section 8.
+  - The licence list of the viewer's crates is made again from the real `Cargo.lock`
+    (PLAN.md 6.2). **The fonts (OFL-1.1 and the Ubuntu font licence) are "accepted for the
+    viewer only"** (D-043, point 5): no engine crate and no binding may depend on them.
+  - The new calls go into the table of `ARCHITECTURE.md` 7 and its unit test.
 - In Phase 7: the plan run names, in its PLAN.md, the gap of row K16 for AT-07-05's
   largest mesh (D-025).
 - Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3
@@ -1025,6 +1158,14 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
      names: `Unsupported` for a push on a body with no mass, `AssetMissing` for a hull
      whose asset is not registered (D-039). If you want other names, say so before the
      C header exists.
+  5. **A ray that starts inside a shape** (your order of 2026-12-15, D-043, point 4). The
+     engine reports a hit at t = 0 with the normal against the ray. **Unity's
+     `Physics.Raycast` ignores a collider it starts inside.** The Unity layer decides which
+     behaviour it exposes; the Phase 5 plan says which, and its test and its documents say
+     it too. The engine's rule stays (AT-04-06). To leave such hits out, the layer can ask
+     `ray_cast_all` and skip the hits at distance 0 (the run's suggestion, not tried). That
+     Unity does this is your statement; no run has tried it in Unity or opened its manual
+     for it.
 - **Before the Phase 8 plan run: REQUIRED, the 20-cube stack** (your condition of
   2026-12-08; D-031, point 1 a). The Phase 8 plan run does not start until this is done
   and reported to you. Nothing of it is done yet; you order it when you want it.
@@ -1171,6 +1312,11 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
     engines, a harness that speaks the line protocol of `tools/comparison` is enough.
 - In Phase 13: AT-13-07 settles row K13 at gate G13.7; the plan run names, in its
   PLAN.md, the gap of K16 for AT-13-09's one kind of pull (D-025).
+  - **`World::shift_origin`: "not now; the Phase 13 plan decides"** (your decision of
+    2026-12-14, D-042, point 8). `ARCHITECTURE.md` 4.2 and 6 name the call and no phase
+    builds it. The world bound is enforced from Phase 4, so until then a game whose world
+    is larger than the cube of 8 km a side cannot keep its bodies inside. The Phase 13
+    plan run says whether it is built, when, and what it does to snapshots and events.
 - Later (your list of 2026-12-02; not part of Phase 0 or 1):
   - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
   - A proper assessment of Klotho (only its README was read).
@@ -1366,10 +1512,14 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
   `docs/phases/phase-03/P03-accept.patch`, **applied by you** (commit 3165ff2; D-036).
   The words of BC-40 and BC-44 were rewritten in the plan fix run 4 for your decision on
   the infinities (D-037). **BC-46 to BC-48** are proposals of the plan fix run 3 that you
-  did not order, in `P03-accept-more.patch`: **not applied.** The gate review judged it
-  and recommends applying it; you apply it at approval (your order of 2026-12-13).
-  **Not yet written as BC entries:** the words `ACCEPTANCE.md` would need for the locked
-  tests listed under "For the Phase 4 plan run" above; the Phase 4 plan run writes them.
+  did not order, in `P03-accept-more.patch`: **applied by you** at the approval of Phase 3
+  (commit ec4e945; D-040). **BC-49 to BC-51** (the words for AT-03-14 to AT-03-17,
+  AT-04-05 and AT-04-06) are in `docs/phases/phase-04/P04-accept.patch`, on your order
+  (D-042, point 9), and so are **BC-53 to BC-55** (the normal of a ray hit, many pairs at
+  once, the real case counts; your order D-043): **not applied; you apply it when the
+  Phase 4 tests are locked.**
+  **BC-52** (AT-04-04 names pairs too) is in `P04-accept-more.patch`; you did not order
+  it: **not applied.**
 - Evidence that is not in the project: the first Phase 0 run's saved page copies and its
   reviewer's full report are in Windows temp folders (paths in
   `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
diff --git a/docs/research/BRIEF_CHANGES.md b/docs/research/BRIEF_CHANGES.md
index ea04c92..887b116 100644
--- a/docs/research/BRIEF_CHANGES.md
+++ b/docs/research/BRIEF_CHANGES.md
@@ -917,3 +917,329 @@ file has the sha256 written at the top of each patch (`0da9e6c6...5157` after th
 - The tests: `at_03_02_compound_without_a_destroyed_part` in
   `acceptance/tests/p03_mass.rs`; `at_03_02_a_part_attached_or_removed_keeps_the_motion`
   in `acceptance/tests/p03_motion.rs`.
+
+### BC-49 to BC-55. `docs/spec/ACCEPTANCE.md`: tests of the Phase 4 plan (two patches in `docs/phases/phase-04/`; not applied)
+
+**Plan fix run 2 (2026-12-15), on the user's order after the test review (D-043):** BC-49,
+BC-50 and BC-51 changed, and BC-53 to BC-55 are new. All six are in `P04-accept.patch`. The
+texts below are the patch's, to the word. BC-52 is as it was.
+
+**The user's order of 2026-12-14 (`docs/DECISIONS.md` D-042, point 9):** "BC-49 to BC-51:
+write them as docs/phases/phase-04/P04-accept.patch for ACCEPTANCE.md; I apply it when the
+Phase 4 tests are locked." That patch holds the exact text of the three below. **BC-52 is
+added by the plan fix run and is not named in the order:** one sentence of AT-04-04 that
+the user's limit for pairs (D-042, point 5) changes. It is a file of its own,
+`P04-accept-more.patch`. The rules of BC-50 and BC-51 are the user's
+decisions now (D-042, points 2 to 4). The paragraph that follows is the plan run's, kept
+as written.
+
+`ACCEPTANCE.md` is locked, so nothing in it was changed. The tests exist in
+`acceptance/tests/p04_*.rs` and are not locked. Each quotes the document that states its
+rule, so **no test depends on these lines being applied**; the lines make the locked text
+say what is tested. BC-49 is the user's order (`docs/DECISIONS.md` D-039 and D-040: "New
+locked tests owed from Phase 3 go into Phase 4's test files (no unlock)"; `docs/STATUS.md`:
+"Each needs its line in `ACCEPTANCE.md` (a proposal in `docs/research/BRIEF_CHANGES.md`
+first)"). BC-50 and BC-51 hold rules that are the plan run's proposals
+(`docs/DECISIONS.md` D-041): **if the user decides a rule otherwise, the item and its
+test change.** If the user wants the lines, the next run writes them as one patch in a
+clone outside the project.
+
+### BC-49. Phase 3: four tests the gate review found missing, AT-03-14 to AT-03-17 (in `P04-accept.patch`)
+- What is wrong (`docs/phases/phase-03/P03-gate-REVIEW.md`, findings m1, m2 and m3, and
+  the four rules of D-039): the review's mutations M16 (gravity and damping on kinematic
+  bodies), M08b (`dot` summed in `f32`) and M13 (free lists first in, first out) pass all
+  31 locked tests, and the four rules of D-039 have unit tests only.
+- Change, exact text: after AT-03-13, add:
+
+  ```
+  **AT-03-14. Kinematic motion** (found missing by the Phase 3 gate review, m1)
+  - Setup: a kinematic body with a linear and an angular velocity, a gravity scale and a
+    damping; a static body and a dynamic body in the same world; gravity on.
+  - Step and platforms: 60 and 120 Hz; all four.
+  - Ranges: speed 1 to 20 m/s; g 1 to 20 m/s^2; 0.25 to 4 s; start within 10 m of the
+    origin; damping 0.1 to 2 per second; gravity scale 0.5 to 2; angular speed 0 to
+    10 rad/s. 100 cases for each seed, each at both rates.
+  - Expected: after every tick the kinematic body is at `x0 + v t`, and its velocities are
+    the ones it was given, bit for bit. Its orientation is within AT-03-06's limits. The
+    static body does not move.
+  - Tolerance: `(N + 1) ulp(Xmax)` after `N` substeps. Reason: AT-03-01's bound without
+    its velocity term; a kinematic body's velocity is never written, so what is left is
+    one rounding of the position in every substep.
+  - Catches: gravity or damping acting on a kinematic body; a velocity that the step
+    rewrites; a static body that drifts.
+  - Negative check: N-oracle with gravity on the kinematic body, and one with its
+    damping, must each be rejected in every case.
+
+  **AT-03-15. Sums of products are rounded once** (found missing, m2; D-033, point 10)
+  - Setup: `Vec3::dot`, `Vec3::cross`, `Vec3::length`, `Mat3 * Vec3`, `Quat * Quat`, with
+    inputs that are whole numbers of at most 13 bits times a power of two.
+  - Step and platforms: no stepping; all four.
+  - Ranges: 2,000 cases for each helper and seed; cases whose large products cancel, and
+    cases with no plan.
+  - Expected: the exact value of the sum of products, rounded once to `f32`.
+  - Tolerance: none. Reason: every product and every sum of the inputs is exact in `f64`.
+  - Catches: a helper that sums its products in `f32`.
+  - Negative check: N-oracle with every product and sum in `f32` must give another result
+    in at least a quarter of the cancelling cases.
+  - Not covered: `Quat::rotate` and `Quat::to_mat3`, which are not one sum of products of
+    their inputs; AT-03-03 holds them to its own bound.
+
+  **AT-03-16. The free lists are stacks** (found missing, m3; `ARCHITECTURE.md` 3)
+  - Setup: a world with room for 24 bodies and shapes; bodies with one shape or none are
+    created and destroyed in a random order; the world is saved and restored twice on the
+    way.
+  - Step and platforms: defaults; all four.
+  - Ranges: one history for each seed, of 600 creates and destroys. Fewer than the 100 of
+    section 1, because the case is one create or destroy, judged by itself; what can be
+    wrong in a free list needs a long history and not many short ones.
+  - Expected: every handle has the index and the generation of a model of
+    `ARCHITECTURE.md` 3: destroying pushes the index, creating pops the last one pushed or
+    takes the next unused index; generation 0 is never issued; a restore brings the lists
+    back.
+  - Tolerance: none. Reason: handles are whole numbers.
+  - Catches: a free list used first in, first out; a lowest-free-index rule; a generation
+    that is not bumped; a free list that a restore does not bring back.
+  - Negative check: N-oracle: a first-in-first-out model must disagree at some step.
+
+  **AT-03-17. The rules of D-039** (found missing by the Phase 3 gate review)
+  - Setup: small worlds; 100 cases for each rule and seed.
+  - Step and platforms: defaults; all four.
+  - Ranges: random bodies, shapes, forces and assets.
+  - Expected: (1) a rollback restore removes the assets registered after the save, and
+    the state hash is the hash at the save. (2) A force, a torque or an impulse on a
+    dynamic, enabled body with no mass returns `Unsupported`; nothing is stored and the
+    body is not woken; a number that is not finite is refused first. (3) `create_shape`
+    with a hull whose asset is not registered returns `AssetMissing` and changes nothing.
+    (4) The loader refuses a force or a torque sum on a static or a kinematic body with
+    `BadImage` at the field.
+  - Tolerance: none. Reason: refused means unchanged, bit for bit.
+  - Catches: a restore that keeps a later asset; a push that reports success on a body
+    that cannot take it; a shape stored with an asset slot that does not exist; a loader
+    that takes a force on a body that takes none.
+  - Negative check: N-oracle, for each rule: the same call in the valid case next to it
+    (the asset registered, the body with a shape, the same field of a dynamic body) must
+    succeed and change the image.
+  ```
+- The tests, all in `acceptance/tests/p04_owed.rs`: `at_03_14_kinematic_motion`;
+  `at_03_15_sums_of_products_are_rounded_once`; `at_03_16_free_lists_are_stacks`;
+  `at_03_17_restore_removes_later_assets`, `at_03_17_push_on_a_body_with_no_mass`,
+  `at_03_17_hull_shape_of_a_missing_asset`,
+  `at_03_17_loader_refuses_a_push_on_a_body_that_takes_none`.
+- **They pass today** (RUN, 2026-12-14, debug and release): the code they hold in place is
+  Phase 3's. Each runs its wrong models first.
+- **One tolerance is new: AT-03-14's `(N + 1) ulp(Xmax)`.** It is AT-03-01's own bound with
+  one term left out, so it is tighter than the bound the user approved, not wider.
+- No table of gate items in `ACCEPTANCE.md` needs a new row: these are Phase 3 rules
+  (G3.3, G3.1, G3.6) with tests in a Phase 4 file.
+
+### BC-50. Phase 4: AT-04-06, query arguments (in `P04-accept.patch`; the rules are accepted: D-042, points 3 and 4)
+- What is wrong: AT-04-03 compares valid queries with brute force. No test says what a
+  query does with a ray that is not valid, with a buffer that is too small, with a query
+  volume the engine cannot test yet, or with a disabled or sleeping body. BRIEF 8.1:
+  "[REQ] No silent loss."
+- Change, exact text: after AT-04-05 (BC-51), add:
+
+  ```
+  **AT-04-06. Query arguments** (G4.3, G4.5; found missing in the Phase 4 plan run)
+  - Setup: a row of five bodies 10 m apart: a static box, a kinematic sphere, a dynamic
+    sphere, a sleeping dynamic sphere and a disabled one.
+  - Step and platforms: no stepping; all four.
+  - Ranges: a list of fixed cases, run once and not for each seed, in place of the 100 of
+    section 1: each case is one rule next to its limit, and random numbers would add no
+    rule. Rays: a direction of length 0, 0.99 and 1.01 (refused) and 0.9995 and 1.0005
+    (taken); a NaN in the direction; an infinite origin; a length that is negative, infinite
+    or NaN; a length of 0 (taken: a point); four rays that start inside the box and inside
+    two of the spheres. Volumes: a radius of 0, negative or NaN; a box with a side of 0; a
+    position that is not finite; a rotation of length 2. An output buffer one short of the
+    hits. The filter by body type, and one body left out.
+  - Expected: a ray whose direction is not of length 1 within 1e-3, or with a number that
+    is not finite, or with a negative length, returns `InvalidArgument`; so does a query
+    volume with a size that is not positive or a rotation that is not a unit quaternion.
+    A buffer that is too small returns `BufferTooSmall` with the number of hits. A
+    capsule or a hull as a query volume returns `Unsupported` until the narrow-phase
+    exists. A disabled body is never found; a sleeping one is found like an awake one. A
+    ray that starts inside a shape hits it at t = 0 with the normal against the ray. No
+    query changes the world.
+  - Tolerance: AT-04-03's for the distances and the normals. Reason: the same. For a ray
+    that starts inside a shape the distance is 0 and the point is its origin, exactly.
+  - Catches: a NaN that reaches the tree walk; a direction used without being normalised;
+    hits left out when the buffer is full; a query volume replaced by its box or its
+    ball; a disabled body that answers queries; a ray from inside a shape that misses it,
+    finds its far side or has the normal of a face.
+  - Negative check: N-oracle: each refused query is asked again with the one bad number
+    made good and must then return the hits the brute-force oracle gives.
+  ```
+- The test: `at_04_06_query_arguments` in `acceptance/tests/p04_queries.rs`.
+- **Added on the user's order of 2026-12-15 (D-043, point 4; finding m7):** "a ray that
+  starts inside a shape hits it at t = 0 with the normal against the ray". The rule was in
+  the documentation of `RayHit` and in PLAN.md C9, and the test held it, with no line here.
+  The four rays from inside are new in the test.
+- The rules were proposals of the plan run (D-041) and are accepted (D-042, points 3 and
+  4: "accepted (capsule/hull overlap Unsupported until Phase 6)"). `ARCHITECTURE.md` 6
+  gave `ray_cast` and `overlap` plain return values with no error; they are a `Result`.
+
+### BC-51. Phase 4: AT-04-05, the world bound (in `P04-accept.patch`; the user's decisions D-034 and D-042, point 2)
+- What is wrong: the user decided on 2026-12-09 that the bound "is enforced from the phase
+  that adds the broad-phase" (D-034; known limit K19 in `docs/STATUS.md`). No test names
+  the bound.
+- **Changed in the plan fix run by the user's answer** (D-042, point 2): "any image the
+  engine writes, its loader must accept. The loader accepts bodies outside the bound and
+  counts them like step does; it refuses only non-finite values and the other BadImage
+  cases." The plan run's text had the loader refuse a position outside.
+- Change, exact text: after AT-04-04, add:
+
+  ```
+  **AT-04-05. The world bound** (D-034; found missing)
+  - Setup: bodies of the three types at, inside and outside the working range of
+    `ARCHITECTURE.md` 4.2; bodies that leave it during a run; images of such worlds, and
+    images whose positions were changed; a broad-phase scene with bodies far outside.
+  - Step and platforms: 60 and 120 Hz; all four.
+  - Ranges: positions on each face of the cube of 4,000 m, and outside it from the first
+    `f32` beyond 4,000 m to `f32::MAX`, on each axis and side; leaving speeds up to
+    1e30 m/s; a centre of mass 1 to 10 m from the body's origin, with the two on different
+    sides of a face. 100 cases for each seed. The broad-phase scene is one, built by hand,
+    at both rates, compared at each of its 120 ticks and not once for each seed: what
+    matters there is how far a body is, and the scene has one at 100 km, one at 1,000 km and
+    one at 1e30 m.
+  - Expected: a position is inside if every coordinate of the body's stored position, its
+    centre of mass, is within 4,000 m of zero, 4,000 m included; where the body's origin is
+    does not matter. `create_body` and `set_body_state` refuse a position outside with
+    `InvalidArgument` and change nothing. A body that leaves during a step moves on by
+    the rules of `MATH.md` 3: it is not stopped, clamped, put to sleep or disabled. The
+    step succeeds, and `StepReport` counts, after every tick, the bodies in use, enabled
+    or not, whose position is outside. **The loader accepts every image the engine
+    writes** and has no bound: it takes a body outside as it is, and the loaded world
+    counts it like the step does (`World::out_of_range_bodies`). It refuses a position
+    that is not finite with `BadImage` at the field. With bodies far outside, the pair
+    list is still the brute-force finder's (AT-04-01). The check for a state that is not
+    finite comes first (AT-03-12).
+  - Tolerance: none for the answers of the commands and the loader, and none for the
+    pairs. For the positions of the leaving bodies: AT-03-01's bound. For the count: it
+    may differ from the formula's only for a body that is within that bound of a face,
+    and it always equals the number of stored positions that are outside.
+  - Catches: no bound; a bound that is a ball; a bound without its own edge; a bound or a
+    count on the body's origin; a body stopped or clamped at the bound; a count that leaves
+    out kinematic or disabled bodies or that is kept from tick to tick and not corrected; a
+    loader that refuses a world the engine saved, or takes it and does not count; a
+    broad-phase that fails when one body is far away.
+  - Negative check: N-oracle: the same calls with the coordinate on the face must be
+    taken and store the position bit for bit. N-oracle: models that clamp, stop, count
+    nothing, count the face, count the leaving tick only, skip kinematic bodies or count
+    by distance must each be rejected.
+  ```
+- The tests, in `acceptance/tests/p04_bound.rs`:
+  `at_04_05_commands_refuse_a_position_outside_the_bound`,
+  `at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it`,
+  `at_04_05_the_loader_takes_every_image_the_engine_writes`,
+  `at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched`,
+  `at_04_05_pairs_with_bodies_far_outside_the_bound`.
+- `ARCHITECTURE.md` 4.2 and `NETCODE.md` 6 say the same since the plan fix run (neither is
+  locked). `ROADMAP.md` has no gate item for the bound; whether it gets one is the user's
+  to say.
+- `World::out_of_range_bodies` is the plan fix run's reading of "counts them like step
+  does" (D-042, point 2) and not the user's words.
+
+### BC-52. Phase 4: AT-04-04, the fixed limit holds for pairs too (added by the plan fix run; in `P04-accept-more.patch`; NOT named in the user's order; not applied)
+- What is wrong: the user decided "a fixed upper limit of 2^24 like bodies, with the
+  documented status when exceeded" for pairs (D-042, point 5). AT-04-04 names bodies and
+  shapes only: "A `WorldConfig`, or a `reserve`, that asks for more than 2^24 bodies or
+  more than 2^24 shapes returns `InvalidArgument`". `ARCHITECTURE.md` 8 has the limit
+  since the plan fix run.
+- Change, exact text. In AT-04-04, "Expected", in place of `that asks for more than 2^24
+  bodies or more than 2^24 shapes returns `InvalidArgument``: `that asks for more than
+  2^24 bodies, more than 2^24 shapes or more than 2^24 pairs returns `InvalidArgument``.
+- It adds a check and takes none away.
+- The test: `at_04_04_a_request_above_the_limit_allocates_nothing` in
+  `acceptance/tests/p04_reserve.rs`.
+- **No rule is proposed for `at_03_08_the_image_holds_the_enlarged_boxes`**
+  (`acceptance/tests/p04_image.rs`): `ACCEPTANCE.md` section 5 asks for it in E4,
+  "AT-03-08's schema-driven coverage, extended by each phase's own restore test". Its case
+  count is in BC-55.
+
+### BC-53. Phase 4: AT-04-03, the normal of a ray hit (in `P04-accept.patch`; the user's order D-043, point 2)
+- What is wrong (`docs/phases/phase-04/P04-test-REVIEW.md`, M2): the text names the hit shape
+  and the distance. The test held the normal to length 1 and "against the ray" only, so an
+  engine that always returns the direction against the ray passed every test.
+- Change, exact text. In AT-04-03, at the end of "Expected", add:
+
+  ```
+    The normal of a hit is the shape's outward surface normal at the hit point; at an edge
+    or a corner, that of any face that meets there; for a ray that starts inside the shape,
+    the direction against the ray (AT-04-06).
+  ```
+
+  After "the oracle in `f64`." in "Tolerance", add:
+
+  ```
+    A shape whose surface the ray or the volume only touches, within
+    that tolerance of the shape's size, may be reported or not. Normal: the length of the
+    difference of the two unit vectors is within 1e-3; on a surface of radius `r` within
+    1e-3 + `e / r`, where `e` is the distance the hit point may be off. Reason: 1e-3 is the
+    engine's own rule for a unit vector, an `f32` normal is a thousand times better, and the
+    normal of a round surface turns by `e / r` over the distance `e`.
+  ```
+
+  In "Catches", after "order from tree layout": `; a normal that is always the direction
+  against the ray, points inwards or is not turned with the body.` At the end of "Negative
+  check", add:
+
+  ```
+    N-oracle: so must a normal that is always the direction against the ray, one that points
+    inwards, one that is not turned with the body, and one from the middle of the shape.
+  ```
+- The sentence about a shape that is only touched is not a new rule: the test has had it
+  since the plan run (PLAN.md section 11, U8), and no line said so.
+- The size of the tolerance is the run's choice (D-043, point 2).
+- The test: `at_04_03_rays_equal_brute_force` in `acceptance/tests/p04_queries.rs`; the rule
+  is `check_normal` in `acceptance/tests/support/p04_query.rs`.
+
+### BC-54. Phase 4: AT-04-04, many pairs at once (in `P04-accept.patch`; the user's order D-043, point 1)
+- What is wrong (`P04-test-REVIEW.md`, M1): the buffer was always exactly one pair short, so
+  "the number needed" was always the capacity plus one. An engine that reports that number
+  and has not counted passed every test.
+- Change, exact text. In AT-04-04, "Ranges", in place of `65,536; 3 seeds.`:
+
+  ```
+    65,536; 3 seeds, and 100 cases of each capacity for each seed. For pairs, as many cases
+    again in which the last body adds many pairs at once, so that the number needed is more
+    than the capacity plus one.
+  ```
+
+  At the end of "Negative check", add: `N-oracle: "the capacity plus one" must be the wrong
+  number in every case with many pairs at once.`
+- The test: `at_04_04_pair_capacity` in `acceptance/tests/p04_capacity.rs`.
+
+### BC-55. The number of cases, where it is under 100 for each seed (in `P04-accept.patch`; the user's order D-043, point 3)
+- What is wrong (`P04-test-REVIEW.md`, m1): section 1 asks for "at least 100 cases per seed
+  unless it says otherwise". Several Phase 4 tests ran fewer, and no text said so.
+- Change. Where 100 cases cost little the tests now run 100 (AT-03-14, AT-03-17, AT-04-04,
+  AT-04-05), and the texts of BC-49, BC-51 and BC-54 say it. The others get their real count
+  and the reason at the end of "Ranges". Exact text:
+  - AT-03-08: `Cases of the part that Phase 4 adds (the enlarged boxes in the image): 2
+    scenes for each seed, of 10 and of 100 shapes, 60 ticks with commands between them. That
+    is fewer than the 100 of section 1, because the case there is a changed image and not a
+    scene: about 400 changed images for each seed.`
+  - AT-03-09: `Cases in Phase 4: the 5 scenes of AT-04-01 for each seed, 300 ticks, each run
+    twice. Fewer than the 100 of section 1, because the two runs are compared after every
+    tick: 1,500 comparisons for each seed.`
+  - AT-03-10: `Cases in Phase 4: the 5 scenes of AT-04-01 for each seed. Fewer than the 100
+    of section 1, because every step is counted on its own: 1,010 in each scene, 5,050 for
+    each seed.`
+  - AT-04-01: `Cases: 5 scenes for each seed, the first of 10 and the second of 2,000 shapes,
+    and one scene built by hand at 60 and 120 Hz (260 ticks). Fewer than the 100 of section
+    1, because the case is a tick and not a scene: the pair list of every tick is compared,
+    so 1,500 lists for each seed; and the oracle tests every pair of up to 2,000 shapes at
+    every tick, so 100 scenes would cost twenty times as much for more of the same. For each
+    seed the scenes must hold pairs of two shapes of which one is at least 1,000 times as
+    large as the other, pairs that only `SPECULATIVE_MARGIN` gives and pairs that only a
+    motion box gives.`
+  - AT-04-02: `Cases: the 5 scenes of AT-04-01 for each seed, each with its own two ticks.
+    Fewer than the 100 of section 1, because a scene is run four times for up to 600 ticks
+    (without a break, after each kind of snapshot, after the rebuild) and compared after
+    every tick.`
+  - AT-04-03: `Cases: the 5 scenes of AT-04-01 for each seed, queried at 20 moments of their
+    300 ticks. Fewer than the 100 of section 1, because the case is a query and not a scene:
+    50,000 rays and 50,000 volumes for each seed, each against every shape.`
+  - AT-03-16 and AT-04-06: in their texts, BC-49 and BC-50.
+- The last sentence of AT-04-01's text writes down what the test asserts about its own
+  scenes; the pairs of very different sizes are new there (finding m8).
diff --git a/docs/spec/ARCHITECTURE.md b/docs/spec/ARCHITECTURE.md
index 1007306..b8ce272 100644
--- a/docs/spec/ARCHITECTURE.md
+++ b/docs/spec/ARCHITECTURE.md
@@ -151,8 +151,21 @@ All state is `f32`. The gap between neighbouring `f32` values is 0.06 mm at 1 km
 **documented working range: within 4 km of the origin** [PROPOSED], tested at 4 km
 (AT-06-04). Beyond it the engine still runs; contacts get visibly noisier, and the README
 says so. Contact maths works in each pair's local frame (`MATH.md` 6.10), which removes the
-worst of it. A game with a larger world shifts its origin; the API has
-`World::shift_origin` for that (an ordinary, snapshotted state change).
+worst of it. A game with a larger world shifts its origin; the API is to have
+`World::shift_origin` for that (an ordinary, snapshotted state change). **It is not built,
+and the Phase 13 plan decides when it is** (the user's decision of 2026-12-14, D-042,
+point 8).
+
+**The world bound** (the user's decisions D-034 and D-042, point 2; enforced from the
+Phase 4 build run). The bound is a cube: every coordinate of a body's stored position, its
+centre of mass, is within 4,000 m of zero, 4,000 m included.
+- `create_body` and `set_body_state` refuse a position outside: `InvalidArgument`, and
+  nothing changes.
+- A body that leaves during a step is **counted and not touched**. The step succeeds, and
+  `StepReport.out_of_range_bodies` is the number of bodies in use, enabled or not, that
+  are outside.
+- The loader of an image takes a body outside and counts it the same way (`NETCODE.md` 6).
+- `World::out_of_range_bodies` gives the same count at any time.
 
 ## 5. One tick: the step order
 
@@ -347,6 +360,20 @@ world.debug_contacts() / debug_islands() / debug_aabbs() / debug_joint_errors()
   `set_asleep`, a density on `ShapeDesc`, `image_schema`): the table in
   `docs/phases/phase-03/PLAN.md` section 3. The block above is not edited until the plan
   is approved.
+- **Phase 4 (the user's decisions of 2026-12-14, `docs/DECISIONS.md` D-042; signatures
+  only until the build run).** The table in `docs/phases/phase-04/PLAN.md` section 3 is
+  the API; where it differs from the block above, the table is right.
+  - `ray_cast`, `ray_cast_all` and `overlap` return a `Result`. Shapes are solid for a
+    ray. The normal of a hit is the shape's outward surface normal at the hit point; a ray
+    that starts inside a shape hits it at t = 0 with the normal against the ray (D-043,
+    points 2 and 4; a host layer may show its users another behaviour). An overlap query
+    takes a sphere or a box; a capsule or a hull as the query volume is `Unsupported` until
+    Phase 6. `shape_cast` and `closest_point` come later.
+  - The shapes of a disabled body are in no pair and no query finds them. A sleeping body
+    is found like an awake one.
+  - `World::reserve`, `capacity`, `in_use`, `rebuild_broadphase`, `debug_pairs`,
+    `debug_aabbs`, and `World::out_of_range_bodies` (section 4.2).
+  - `World::shift_origin` is not in Phase 4: section 4.2.
 - `StepReport` carries counters: pairs, manifolds, awake bodies, sweeps, iteration-limit
   hits, retired slots.
 - The host's fixed-step loop (accumulate frame time, run whole ticks, at most `N` per
@@ -398,6 +425,10 @@ that adds a call puts it into one of these lists in the same run.
 
 - The hash and both kinds of save are refused, not only the calls that change the world:
   a NaN must not reach a hash, an image or a snapshot.
+- **The Phase 4 calls** (planned; the build run puts them into the table and the unit
+  test). Answer `WorldPoisoned`: `reserve`, `rebuild_broadphase`, `ray_cast`,
+  `ray_cast_all`, `overlap`. Still answer: `capacity`, `in_use`, `out_of_range_bodies`,
+  `debug_pairs`, `debug_aabbs`.
 - `World::read_image`, `AssetTable` and `FixedStep` are not calls on a world; a poisoned
   world does not affect them.
 
@@ -410,7 +441,7 @@ Capacities are set in `WorldConfig` and can be raised with `reserve` between tic
 | bodies, shapes, joints, assets | a create call | the call returns `CapacityExceeded`; nothing changes |
 | candidate pairs, manifolds | inside `step()`, stages 1 and 2 | **the step is refused**: `CapacityExceeded` with the kind and the exact count needed; state and hash unchanged |
 | events, solver rows, tree nodes | never at run time | sized for the worst case from the other capacities |
-| hull vertices (64), mesh triangles (2^24), bodies and shapes (2^24) | at creation, in `WorldConfig` and in `reserve` | `InvalidArgument`; nothing changes and nothing is allocated. These are fixed limits of the formats, so no `reserve` can meet such a request. (The first text said "`InvalidArgument` or `CapacityExceeded`"; made exact in the fix run for review finding R20, tests AT-04-04 and AT-07-05; unreviewed) |
+| hull vertices (64), mesh triangles (2^24), bodies and shapes (2^24), **candidate pairs (2^24; the user's decision of 2026-12-14, D-042, point 5; the default is 65,536)** | at creation, in `WorldConfig` and in `reserve` | `InvalidArgument`; nothing changes and nothing is allocated. These are fixed limits of the formats (for pairs: a decision), so no `reserve` can meet such a request. (The first text said "`InvalidArgument` or `CapacityExceeded`"; made exact in the fix run for review finding R20, tests AT-04-04 and AT-07-05; unreviewed) |
 
 **The step is refused, never thinned out [PROPOSED]. This changes Phase 0's suggestion**
 (BC-25 proposed: finish the step, drop contacts in a fixed order, report). Reasons:
diff --git a/docs/spec/MATH.md b/docs/spec/MATH.md
index c460173..89c6219 100644
--- a/docs/spec/MATH.md
+++ b/docs/spec/MATH.md
@@ -292,6 +292,15 @@ reach boxes that overlap. Its **enlarged box** is a reach box plus `AABB_MARGIN`
 changes only when the reach box leaves it. The enlarged boxes are simulation state (they
 depend on history) and are in snapshots. **The tree's shape is not state:** see 5.3.
 
+**The box that is used** (the user's option B, D-042, point 1; this rule is the plan fix
+run's and not approved yet). The enlarged box of 5.3 and 5.4 is the stored box if it holds
+the reach box, and else the box a refit gives now: the reach box plus `AABB_MARGIN`. In a
+world that was only stepped and commanded the stored box always holds the reach box, so
+the rule changes nothing. It matters for an image whose bytes were changed: the loader
+does not judge the box (`NETCODE.md` 6). The stored box itself changes only at a refit.
+A corner that no finite `f32` can hold (a shape near `f32::MAX`) is stored as the largest
+finite `f32`.
+
 **The box of a motion** from pose 0 to pose 1 is the reach box at pose 0, joined with the
 same box moved by `x1 - x0`, and grown by `r_max * angle(q0, q1)`: no point of a turning
 body is farther than that from where the straight move alone would put it. Stage 6 uses it
diff --git a/docs/spec/NETCODE.md b/docs/spec/NETCODE.md
index d880f39..a1b4f51 100644
--- a/docs/spec/NETCODE.md
+++ b/docs/spec/NETCODE.md
@@ -179,18 +179,21 @@ loop or an unbounded allocation (BRIEF section 6; PROBLEMS.md P11).
    are not zero. Flag combinations are possible ones (a static body has inverse mass 0;
    since the Phase 3 fix run, D-039: a static or a kinematic body has no force and no
    torque waiting, as a static body has no velocity).
-   Positions lie within a stated world bound.
-   **Phase 3 has no world bound** (the user's decision of 2026-12-09,
-   `docs/DECISIONS.md` D-034). The loader of image format version 1 requires a position
-   to be finite and checks nothing else about it. The bound is the documented working
-   range, 4 km from the origin (D-016; `ARCHITECTURE.md` 4), and it is enforced from
-   Phase 4, the phase that adds the broad-phase. Until then an image with a body at
-   `f32::MAX` is loaded. **No test relies on that** (the user's decision of 2026-12-10,
-   D-036): the image with which AT-03-12 makes a state non-finite keeps the body at the
-   origin, with a velocity of `-f32::MAX` and a gravity scale of `f32::MAX`. Both are
-   finite, so this stage takes them, with a world bound and without one, and the step
-   reports `NonFinite`. A flag change that makes a static body kinematic is a possible
-   combination (both have inverse mass 0) and is taken as well (AT-03-08).
+   **A position must be finite, and nothing else is asked of it.** The world bound
+   (`ARCHITECTURE.md` 4.2) is a rule for commands, not for images. **Any image the engine
+   writes, its loader must accept** (the user's decision of 2026-12-14,
+   `docs/DECISIONS.md` D-042, point 2): a body can leave the bound during a step, is
+   counted and not touched, and the image of that world must load. So the loader takes a
+   body outside the bound and counts it as the step does; the count is
+   `World::out_of_range_bodies` of the world it returns. (The first text said "Positions
+   lie within a stated world bound". Phase 3 had no bound, D-034; the bound comes with the
+   Phase 4 build run.) The image with which AT-03-12 makes a state non-finite keeps its
+   body at the origin, with a velocity of `-f32::MAX` and a gravity scale of `f32::MAX`
+   (D-036). Both are finite, so this stage takes them, and the step reports `NonFinite`.
+   A flag change that makes a static body kinematic is a possible combination (both have
+   inverse mass 0) and is taken as well (AT-03-08).
+   **An enlarged box** (image format version 2, `SNAPSHOT.md` 4) has finite numbers and no
+   minimum above its maximum.
 4. **Structure.** Each free list contains exactly the free slots, each once (checked with
    a bit set, so a cycle cannot loop). Each body's shape list is acyclic and every shape
    on it names that body. Manifold keys are strictly ascending, name two live shapes on
@@ -205,6 +208,10 @@ loop or an unbounded allocation (BRIEF section 6; PROBLEMS.md P11).
 - **What validation does not judge:** whether the state is sensible. A hostile peer can
   send a well-formed world where everything moves at 10 km/s. The engine guarantees memory
   safety and termination. Whom to trust is the netcode's decision.
+  - **Nor whether a stored enlarged box holds its shape** (D-042, point 1; the run's
+    reading, not approved yet). Such a box is kept and not used: the broad-phase takes the
+    box a refit gives in its place (`MATH.md` 5.2), so a wrong box in an image costs no
+    pair. The engine's own images never have one.
 - **Fuzzing (gate G14.3; AT-14-03) [PROPOSED tools]:**
   - `cargo-fuzz` (libFuzzer) on the loader, on Linux CI. It needs a nightly toolchain
     (VERIFIED, its README), so it runs as a separate job outside the pinned build and can
diff --git a/docs/spec/SNAPSHOT.md b/docs/spec/SNAPSHOT.md
index 9678582..5363d56 100644
--- a/docs/spec/SNAPSHOT.md
+++ b/docs/spec/SNAPSHOT.md
@@ -7,9 +7,17 @@ gets locked.
 
 `NETCODE.md` 2 to 6 say what a snapshot contains and how a loader treats bytes it did not
 write. `ACCEPTANCE.md` AT-03-08 says "The list of fields is read from the snapshot schema".
-No document defined that schema or the byte layout. This one does, for image format
-version 1, which holds the state Phase 3 has. It changes nothing in `NETCODE.md`; where it
-adds something, section 6 says so.
+No document defined that schema or the byte layout. This one does. It changes nothing in
+`NETCODE.md`; where it adds something, section 6 says so.
+
+**Two format versions.** Version 1 holds the state Phase 3 has. **Version 2 adds the
+enlarged box of every shape** (`MATH.md` 5.2; the user's decision of 2026-12-14,
+`docs/DECISIONS.md` D-042, point 1) and is what this document describes. The two differ in
+the version word (section 2) and in the shape record (section 4, section 6 of the image),
+and in nothing else. **The engine writes version 1 until the Phase 4 build run**, and
+version 2 from then on. From then on its loader lists version 2 only and answers
+`VersionMismatch` to version 1 (`NETCODE.md` 5): no image of version 1 exists outside this
+repository's tests.
 
 ## 1. Rules of the byte stream
 
@@ -28,10 +36,10 @@ adds something, section 6 says so.
 | Offset | Size | Field |
 |---|---|---|
 | 0 | 8 | magic: the bytes `50 48 59 53 49 4D 47 00` ("PHYSIMG" and a zero) |
-| 8 | 4 | image format version, `u32`. This document: 1 |
+| 8 | 4 | image format version, `u32`. This document: 2 (1 until the Phase 4 build run) |
 | 12 | 4 | determinism version, `u32` (`DETERMINISM.md` 1) |
 | 16 | 4 | engine version, `u32` |
-| 20 | 4 | flags, `u32`. 0 in version 1 |
+| 20 | 4 | flags, `u32`. 0 in versions 1 and 2 |
 | 24 | 8 | total length of the image in bytes, `u64` |
 | 32 | 4 | number of sections, `u32`. Always 11 |
 | 36 | 4 | reserved, `u32`, 0 |
@@ -67,7 +75,10 @@ section its number and name and a list of **parts**; for each part a name, wheth
 snapshot kinds and the state hash from this one list. That is the design reason a field
 cannot be saved and not hashed. The test does not trust that reason: section 5.
 
-## 4. The fields of format version 1 (Phase 3)
+## 4. The fields of format version 2 (Phases 3 and 4)
+
+Everything here is also in version 1, except the two fields marked "version 2" in the
+shape record.
 
 Offsets are in bytes from the start of the record.
 
@@ -126,7 +137,8 @@ disabled too: they wait for the end of the tick.
 **Section 5, `body_free`.** One counted part `body_free`, 4 bytes: `slot` (U32), the free
 body slots in stack order.
 
-**Section 6, `shapes`.** One counted part `shapes`, 80 bytes per shape slot.
+**Section 6, `shapes`.** One counted part `shapes`, 104 bytes per shape slot (80 in
+version 1, which ends after `next_shape`).
 
 | Offset | Field | Kind | Meaning |
 |---|---|---|---|
@@ -143,14 +155,26 @@ body slots in stack order.
 | 68 | `restitution` | F32 | |
 | 72 | `body` | U32 | body slot |
 | 76 | `next_shape` | U32 | next shape of the same body, or `0xFFFFFFFF` |
-
-The rolling and spinning terms, combine modes, material ID, filter, trigger flag and
-enlarged AABB of `NETCODE.md` 3, row 6, come with Phases 4 and 8.
+| 80 | `aabb_min` | Vec3 | version 2: the lower corner of the **stored enlarged box** (`MATH.md` 5.2), world axes |
+| 92 | `aabb_max` | Vec3 | version 2: the upper corner |
+
+**The stored box** (version 2; D-042, point 1):
+- It is the box as the last refit left it, with its history: not the box a fresh world
+  would compute. That is why it is state.
+- The loader refuses it (`BadImage` at the field) if a number is not finite or if a
+  minimum is above its maximum. In a slot not in use the box is zero like every other
+  field (section 1).
+- **The loader does not check that the box holds the shape.** It keeps the bits, and the
+  broad-phase uses a box only if it does hold the shape (`MATH.md` 5.2). Every image the
+  engine writes has boxes that hold their shapes.
+
+The rolling and spinning terms, combine modes, material ID, filter and trigger flag of
+`NETCODE.md` 3, row 6, come with Phase 8.
 
 **Section 7, `shape_free`.** One counted part `shape_free`, 4 bytes: `slot` (U32).
 
 **Section 8, `joints`.** Two counted parts, `joints` (no fields yet) and `joint_free`
-(`slot`, U32). Both counts are 0 in version 1.
+(`slot`, U32). Both counts are 0 in versions 1 and 2.
 
 **Section 9, `manifolds`.** One counted part `manifolds`, no fields yet, count 0.
 
@@ -206,6 +230,14 @@ enlarged AABB of `NETCODE.md` 3, row 6, come with Phases 4 and 8.
    here), and what `position`, `center_of_mass` and `inverse_inertia` hold for a
    static or a kinematic body (only `inverse_mass == 0` is required there).
 
+7. **Version 2** (`acceptance/tests/p04_image.rs`,
+   `at_03_08_the_image_holds_the_enlarged_boxes`; D-042). The helpers of checks 2, 3 and
+   6 know both versions, so they do not say which one the engine must write. This test
+   does: version 2, with the box of every shape in use at offset 80, equal to what
+   `debug_aabbs` lists. It edits stored boxes too: a larger box stays in use after a load,
+   a box that does not hold its shape is kept and not used, and a number that is not
+   finite, a minimum above a maximum and a box in a free slot are refused.
+
 **The limit, stated:** a value that lives in the world and is in neither the schema, the
 image nor the hash is found only by check 5, and only if the test's inputs make it matter
 within the run. No test can list state that the engine does not declare. Each later
@@ -219,6 +251,7 @@ phase's own restore test (E4) extends check 5 with that phase's scenes.
 - The image stores a body's `position` as its centre of mass, as `MATH.md` 1 defines the
   pose. The public API gives the body's origin (D-033; `ARCHITECTURE.md` 6).
 - Sections 8 to 10 exist and are empty until their phases.
+- The stored box is not judged against its shape (section 4, "The stored box").
 
 ## 7. What I am least sure about
 
diff --git a/tools/bench/src/main.rs b/tools/bench/src/main.rs
index a09a886..1b74ea5 100644
--- a/tools/bench/src/main.rs
+++ b/tools/bench/src/main.rs
@@ -807,6 +807,7 @@ fn build_scene(bodies: u32) -> Scene {
         bodies,
         shapes: bodies * 2,
         assets: 1,
+        ..Capacities::default()
     };
     let config = WorldConfig {
         capacities,
@@ -933,6 +934,7 @@ fn versions() -> (u32, u32, u32) {
             bodies: 0,
             shapes: 0,
             assets: 0,
+            ..Capacities::default()
         },
         ..WorldConfig::default()
     };
diff --git a/tools/gate/protected.lock.json b/tools/gate/protected.lock.json
index 12d2709..eeb51c9 100644
--- a/tools/gate/protected.lock.json
+++ b/tools/gate/protected.lock.json
@@ -1,5 +1,5 @@
 {
-  "created": "2026-12-13T22:24:26-04:00",
+  "created": "2026-12-15T21:40:41-04:00",
   "files": {
     ".claude/settings.json": "dc7a776806a110e556d8cd6bfc4684a82b49878fb30db7de543101519dd25006",
     ".gitattributes": "23302dd90b8bb74b44d365fafef8df20f809b61cb347023951ecf60a88a29651",
@@ -14,11 +14,20 @@
     "acceptance/tests/p03_math.rs": "456746ee5f0730236c11121e66ed649b3f53deb38d36c315052b5537d7c4e707",
     "acceptance/tests/p03_motion.rs": "eef3ead9c11fa961afdfc1fd423b6fffbb5bd0d976e5b4d96972355fa64195a6",
     "acceptance/tests/p03_state.rs": "106736de28f7bb8046c92cd22fff3ea105ba2ee0074e1c4719b2b6fb31c3678b",
+    "acceptance/tests/p04_alloc.rs": "88dd2b67fe24f480a373b61d1c37e4eca45c9d0a86bd551e4535996dedaa1e6b",
+    "acceptance/tests/p04_bound.rs": "373103eb43e349e83552e3b406d9d57f7b5673445c46f626396924f2c64bce20",
+    "acceptance/tests/p04_capacity.rs": "131a4f2bf5bfa4a388b021fcec975eb7a09c4c9a425e98e581f3fd0758132305",
+    "acceptance/tests/p04_determinism.rs": "653108a2fb1e7074805d55aa24055f85791a167db6c1c18ab2c4b0ec7849ca96",
+    "acceptance/tests/p04_image.rs": "64b9fc710771f5ee4baa129e51581bd6d9aa0fa85cacda9153a8d6c06369b60a",
+    "acceptance/tests/p04_owed.rs": "ecdb405fd07f62f4e16a362ee3db4805a3f0afc0f00c119fbfec03ec730e0a23",
+    "acceptance/tests/p04_pairs.rs": "1643aedba8c8eacebf56f19ba31c38bf7d7f093c98c0df0b2121cbc5616ec996",
+    "acceptance/tests/p04_queries.rs": "dcccc88bed1d27ff494e54e8861a35b82957712a24164c7ece186ce84233c9cf",
+    "acceptance/tests/p04_reserve.rs": "5c47559987801b631b121f2e8276d901344b48cbd14482652ef25e2a93ca4ade",
     "acceptance/tests/support/p03.rs": "0d869b990d97828ebb608d193f5f5f062a282ba99dbc8d94c62bb9d199098016",
     "acceptance/tests/support/p03_det_inputs.rs": "47e783c3cdf9620c806a6b072694ea35fda1842c9499c4f7a1b3c9a03bcd996a",
     "acceptance/tests/support/p03_host.rs": "0052e2344048eee8302dab1d1a5123079c828ec0d7636ab9d4dc31c487cac0f4",
-    "acceptance/tests/support/p03_image.rs": "612b680f72285a7d454ffcf85e7aa34dabff117a29c52859a3b972231f89efa0",
-    "acceptance/tests/support/p03_layout.rs": "72d1691805731fc9811a988f27094f49d4c235d0b121f7cd6bd296f723ef6d7c",
+    "acceptance/tests/support/p03_image.rs": "7eb2c456cca09b9709f0898318a95a3a0b06796ecadbbe562908b07320540e6e",
+    "acceptance/tests/support/p03_layout.rs": "cc7f3e89e42be1500b1a2558e38cdc4ef42828d2c1cbc8a56b911f50bc5c12b1",
     "acceptance/tests/support/p03_mass.rs": "96790155c71e84484f1f47174ad0aaf8a27a5451754be6b5a76f276a6bdb1347",
     "acceptance/tests/support/p03_num.rs": "3034637c62734bd128e56a0da9a8ce5b2902bbe9b9ff60e506188f9760dccbda",
     "acceptance/tests/support/p03_push.rs": "56d0738620a091b49bed6b6d99abbfe35e7cb16c378a27044002e473c1542f77",
@@ -26,6 +35,13 @@
     "acceptance/tests/support/p03_rng.rs": "cd67f95291af316afb8955b3f1ac231002bcc7ec555930bd7a91036914b0b7bf",
     "acceptance/tests/support/p03_scenes.rs": "3bd2517859a3fbfcd91dc1e5217235f5eb95ef995ef32624346aade40c0e24df",
     "acceptance/tests/support/p03_trig.rs": "d821b3ecdef4b5bf5955dacb23b8e329125c2407c10be4d751b6920658240e0f",
+    "acceptance/tests/support/p04.rs": "32635e98f2f2f9d56b978c07419cad9d62368a63123df30ca7fb205a46bc855e",
+    "acceptance/tests/support/p04_bp.rs": "91090c2fc38596a61dacd4d15b13ce4bc0f131918703928637032d885d4449e8",
+    "acceptance/tests/support/p04_counting.rs": "1f1deccb5d64f3b26ad284458c2fae5f83fc73b85b19abf204ef09355b917939",
+    "acceptance/tests/support/p04_geom.rs": "76d625bc9b747935abafcab99383aef58384b7f76eed8bdb1056dce9eea7a2bd",
+    "acceptance/tests/support/p04_query.rs": "16ee691ccbaa097ecaefc84d0f3d3b25ca4a12735f57656d708957f1230a7a80",
+    "acceptance/tests/support/p04_scene.rs": "3e43d43b038a1b4ac1ff5c4c5082b66e62ac7180ac9ac0bcd61552ddcc62d124",
+    "acceptance/tests/support/p04_stored.rs": "04cd47708ecfbcb63ecc4dfb67041d268d4c71f0bf519e215b84fa0fcd7dad74",
     "crates/phys_collision/clippy.toml": "ba0cba3fe29045924916867ee1a6dd2054ae5fea7fac1699521e75a346eac8b1",
     "crates/phys_dynamics/clippy.toml": "ba0cba3fe29045924916867ee1a6dd2054ae5fea7fac1699521e75a346eac8b1",
     "crates/phys_math/clippy.toml": "ba0cba3fe29045924916867ee1a6dd2054ae5fea7fac1699521e75a346eac8b1",
@@ -72,6 +88,30 @@
     "p03_state::at_03_08_replay_after_restore_gives_the_same_hashes",
     "p03_state::at_03_08_rollback_with_pending_forces_replays_bit_for_bit",
     "p03_state::at_03_12_bad_numbers_are_refused",
-    "p03_state::at_03_12_non_finite_state_poisons_the_world"
+    "p03_state::at_03_12_non_finite_state_poisons_the_world",
+    "p04_alloc::at_03_10_no_heap_allocation_in_step_on_the_scenes_of_phase_4",
+    "p04_bound::at_04_05_a_body_that_leaves_the_bound_is_counted_and_not_touched",
+    "p04_bound::at_04_05_commands_refuse_a_position_outside_the_bound",
+    "p04_bound::at_04_05_pairs_with_bodies_far_outside_the_bound",
+    "p04_bound::at_04_05_the_loader_takes_a_position_outside_the_bound_and_counts_it",
+    "p04_bound::at_04_05_the_loader_takes_every_image_the_engine_writes",
+    "p04_capacity::at_04_04_body_capacity",
+    "p04_capacity::at_04_04_pair_capacity",
+    "p04_capacity::at_04_04_shape_capacity",
+    "p04_determinism::at_03_09_same_hashes_run_against_run_on_the_scenes_of_phase_4",
+    "p04_image::at_03_08_the_image_holds_the_enlarged_boxes",
+    "p04_owed::at_03_14_kinematic_motion",
+    "p04_owed::at_03_15_sums_of_products_are_rounded_once",
+    "p04_owed::at_03_16_free_lists_are_stacks",
+    "p04_owed::at_03_17_hull_shape_of_a_missing_asset",
+    "p04_owed::at_03_17_loader_refuses_a_push_on_a_body_that_takes_none",
+    "p04_owed::at_03_17_push_on_a_body_with_no_mass",
+    "p04_owed::at_03_17_restore_removes_later_assets",
+    "p04_pairs::at_04_01_pairs_equal_brute_force",
+    "p04_pairs::at_04_02_pair_order_restore_and_rebuild",
+    "p04_queries::at_04_03_overlaps_equal_brute_force",
+    "p04_queries::at_04_03_rays_equal_brute_force",
+    "p04_queries::at_04_06_query_arguments",
+    "p04_reserve::at_04_04_a_request_above_the_limit_allocates_nothing"
   ]
 }
````
