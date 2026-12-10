//! AT-03-07, AT-03-08 and AT-03-12: the fixed step, the state hash and the first
//! snapshot, and bad numbers (gate items G3.5, G3.6, E4; BC-16).
//! `docs/spec/ACCEPTANCE.md`, section 3, Phase 3. The byte layout these tests read is
//! `docs/spec/SNAPSHOT.md`.
//!
//! None of the three has a tolerance. AT-03-07: "Bit equality. Reason: the tick is fixed, so
//! nothing may depend on the frame length." AT-03-08: "restore must give the same bits, or
//! replay diverges." AT-03-12: "an invalid value is either refused or it is not."
//!
//! Added in the plan fix run of 2026-12-09 for the findings of
//! `docs/phases/phase-03/P03-test-REVIEW.md` (`docs/DECISIONS.md` D-034):
//! - `at_03_08_rollback_with_pending_forces_replays_bit_for_bit` (M3): a save taken while
//!   a force and a torque wait for the next tick;
//! - `at_03_08_image_layout_matches_snapshot_md` (m12): offsets, sizes, byte order and
//!   the meaning of the fields of `SNAPSHOT.md` section 4. Its two tolerances are named
//!   below (`LAYOUT_LIMITS`): AT-03-02's 1e-4 on the mass properties, which the image
//!   stores, and the loader's 1e-3 on the length of a quaternion;
//! - in `at_03_08_hash_covers_every_field_of_the_schema` (m8): every bit of a body's
//!   `flags` is changed, not the enabled bit alone;
//! - in `at_03_12_bad_numbers_are_refused` (m9): restitution outside `[0, 1]`, point sets
//!   that have no hull, too many hull corners, and capacities.
//!
//! Added in the plan fix run 2 of 2026-12-10 (`docs/DECISIONS.md` D-035):
//! - in `at_03_12_bad_numbers_are_refused`: a point set of more than 64 points whose hull
//!   has 64 corners or fewer is taken, and the asset is the hull of all of its points.
//!
//! Added in the plan fix run 3 of 2026-12-10 for the findings of
//! `docs/phases/phase-03/P03-test-REVIEW-2.md` (`docs/DECISIONS.md` D-036):
//! - `at_03_12_non_finite_state_poisons_the_world` (M3): the body of the image stays at
//!   the origin, inside the working range of 4 km; its velocity is `-f32::MAX` and its
//!   gravity scale `f32::MAX`, so the first kick of the next step overflows. Run at four
//!   tick rates and five substep settings;
//! - in `at_03_08_hash_covers_every_field_of_the_schema` (m5): a static body made
//!   kinematic in the image must be accepted by the loader;
//! - the replay inputs of `support/p03_scenes.rs` destroy and attach shapes (m1).

#[path = "support/p03.rs"]
mod p03;

use p03::host::{self, HostLoop};
use p03::image;
use p03::layout::{
    self, ExpectBody, ExpectImage, ExpectMass, ExpectShape, ModelBody, ModelImage, ModelShape,
    Wrong,
};
use p03::mass::{self, Geom, Part};
use p03::num::{add, fnv1a, norm, q4_of, qrot, scale, v3_of, v3_to_f32};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes::{self, FlightScene, Scene, StateScene};
use phys_world::{
    BodyDesc, BodyHandle, BodyState, BodyType, Capacities, CapacityKind, FieldKind, FixedStep,
    Material, PhysError, Quat, RollbackSnapshot, ShapeDesc, ShapeKind, Vec3, WakeMode, World,
    WorldConfig,
};
use std::collections::BTreeSet;

// ---- Tolerances --------------------------------------------------------------------------

/// The only tolerances of this file, both in `at_03_08_image_layout_matches_snapshot_md`,
/// and neither is new:
/// - `mass_rel`: the image stores what `create_shape` computed (inverse mass, inverse
///   principal moments, the centre of mass in two fields). The limit is AT-03-02's for
///   shapes with a closed form, 1e-4 relative; for the centre it is taken relative to the
///   size of the body, as AT-03-02 takes it. A body of the layout world is a sphere, a box
///   or a capsule, or a sphere and a capsule: all closed forms.
/// - `quat_length`: the stored principal rotation is a unit quaternion "within 1e-3"
///   (`NETCODE.md` 6, the loader's rule for every quaternion of an image).
///
/// Every other value of the image is compared to the bit.
const LAYOUT_LIMITS: layout::Limits = layout::Limits {
    mass_rel: 1.0e-4,
    quat_length: 1.0e-3,
};

/// In `at_03_12_bad_numbers_are_refused`: a hull registered from more than 64 points must
/// be the hull of all of them (the user's decision of 2026-12-10, D-035). The points hold
/// the corners of a box, so the body's mass, centre and principal moments are compared
/// with the box's closed form within AT-03-02's limit for a hull, 1e-4 relative. Reason
/// (ACCEPTANCE.md, AT-03-02): "`f32` input vertices; about 200 terms". Not a new number.
const DENSE_HULL_REL: f64 = 1.0e-4;

// ---- Case counts and ranges --------------------------------------------------------------

/// AT-03-08: "1 to 200 bodies; save tick T up to 300; K from 1 to 300 ticks after it".
const REPLAY_MAX_BODIES: i64 = 200;
const REPLAY_MAX_SAVE_TICK: i64 = 300;
const REPLAY_MAX_TICKS: i64 = 300;
const REPLAY_CASES_PER_SEED: usize = 100;
/// The worlds whose every field is changed in turn, by body count, and the ticks they
/// run first so that forces, changed properties and reused slots are in the image.
const COVERAGE_BODIES: [usize; 3] = [1, 12, 60];
const COVERAGE_TICKS: u64 = 20;
/// The world of AT-03-12, "a world from AT-03-08".
const REFUSAL_BODIES: usize = 20;
const REFUSAL_TICKS: u64 = 10;

// ---- AT-03-07 ----------------------------------------------------------------------------

fn step_one(scene: &mut FlightScene) {
    scenes::drive(scene, 1, &mut scenes::plain_step);
}

// Catches: `dt` taken from the frame time, substeps that depend on the frame rate, a
// catch-up loop that runs different ticks after a dropped backlog, and a host helper that
// does not follow the documented rule.
// Negative check (N-oracle): a variable-`dt` loop must give different hashes.
#[test]
fn at_03_07_fixed_step_accumulator() {
    for seed in seeds() {
        let plain = host::model_plain(seed, scenes::FLIGHT_BODIES);
        for kind in host::HOST_LOOPS {
            if let Err(why) = host::loops_agree(
                &plain,
                &host::model_fixed(seed, scenes::FLIGHT_BODIES, kind),
            ) {
                panic!(
                    "the reference model (whole fixed ticks) fails the rule, {kind:?}, seed {seed:#x}: {why}"
                );
            }
            // At 1/60 s a frame is one tick, so the wrong model is right there.
            if kind != HostLoop::Hz60 {
                let wrong = host::model_variable(seed, scenes::FLIGHT_BODIES, kind);
                assert!(
                    host::loops_agree(&plain, &wrong).is_err(),
                    "N-oracle: a variable-dt loop gives the plain run's hashes, {kind:?}, seed {seed:#x}"
                );
            }
        }
        println!(
            "AT-03-07: seed {seed:#x}: fixed ticks agree on 4 host loops; variable dt is rejected on 3"
        );
    }

    for seed in seeds() {
        let mut scene = FlightScene::new(seed, 60);
        assert_eq!(
            scene.world().config().tick_nanos,
            host::TICK_NANOS,
            "the 60 Hz tick is not 16,666,667 ns"
        );
        let mut plain = vec![scene.hash()];
        for _ in 0..host::LAST_TICK {
            step_one(&mut scene);
            plain.push(scene.hash());
        }

        for kind in host::HOST_LOOPS {
            let mut scene = FlightScene::new(seed, 60);
            assert_eq!(
                scene.hash(),
                plain[0],
                "the same seed built another world; seed {seed:#x}"
            );
            let mut fixed = FixedStep::new(host::TICK_NANOS, host::MAX_TICKS_PER_FRAME)
                .expect("FixedStep::new");
            let mut own = host::OwnAccumulator::default();
            let (mut run, mut dropped) = (Vec::new(), 0u64);
            for (index, frame) in host::frames(kind).enumerate() {
                let got = fixed.advance(frame);
                let want = own.advance(frame);
                assert_eq!(
                    (got.run, got.dropped),
                    want,
                    "{kind:?}, frame {index} of {frame} ns: FixedStep says (run, dropped) other than the rule of KT-3 part A"
                );
                dropped += got.dropped;
                for _ in 0..got.run {
                    if scene.tick() < host::LAST_TICK {
                        step_one(&mut scene);
                        run.push((scene.tick(), scene.hash()));
                    }
                }
                if scene.tick() >= host::LAST_TICK {
                    break;
                }
            }
            if let Err(why) = host::loops_agree(&plain, &run) {
                panic!("{kind:?}, seed {seed:#x}: {why}");
            }
            if kind == HostLoop::Irregular {
                assert!(dropped > 0, "the 250 ms frame dropped no backlog");
            }
        }
        assert!(
            FixedStep::new(0, host::MAX_TICKS_PER_FRAME).is_err(),
            "FixedStep::new takes a tick of 0 ns"
        );
        assert!(
            FixedStep::new(host::TICK_NANOS, 0).is_err(),
            "FixedStep::new takes a limit of 0 ticks"
        );
    }
}

// ---- AT-03-08 ----------------------------------------------------------------------------

// Catches: state left out of the in-process snapshot or of the portable image (the replay
// diverges), a hash that is not the hash of the image's state bytes, a loader that changes
// what it reads, and anything that depends on how a world was made (stepped or loaded).
#[test]
fn at_03_08_replay_after_restore_gives_the_same_hashes() {
    // The test's own FNV-1a, against the published vectors of the algorithm (64 bits).
    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);

    for seed in seeds() {
        println!("AT-03-08 replay: seed {seed:#x}, {REPLAY_CASES_PER_SEED} cases");
        let mut rng = Rng::new(seed, 0x0308_0002);
        for case in 0..REPLAY_CASES_PER_SEED {
            let mut d = Draw::new(&mut rng, case);
            let bodies = d.log_int(1, REPLAY_MAX_BODIES) as usize;
            let save_tick = d.log_int(0, REPLAY_MAX_SAVE_TICK) as u64;
            let ticks = d.log_int(1, REPLAY_MAX_TICKS) as u64;
            let world_seed = d.rng().next_u64();
            let rate = scenes::DEFAULT_RATES_HZ[case % 2];
            let mut scene = StateScene::new(world_seed, bodies, rate);
            if let Err(why) = scene.replay_check(save_tick, ticks) {
                panic!(
                    "case {case}: {bodies} bodies at {rate} Hz, saved at tick {save_tick}, replayed for {ticks} ticks, \
                     seed {seed:#x}: {why}"
                );
            }
        }
    }
}

// ---- AT-03-08 with commands pending (review finding M3) ----------------------------------

/// The tag of the body that is pushed right before the save. The host's own inputs never
/// touch it, so it is dynamic, awake and enabled when it is pushed.
const PENDING_TAG: u64 = 0x0308_F0CE_0000_0001;
const PENDING_CASES_PER_SEED: usize = 12;
const PENDING_MAX_BODIES: i64 = 60;
const PENDING_MAX_SAVE_TICK: i64 = 40;
const PENDING_MAX_TICKS: i64 = 40;

/// What the procedure of the pending-command test needs from a world: the engine's, or a
/// model's.
trait Pending {
    /// The host's commands of the coming tick, a function of the seed and the tick.
    fn inputs(&mut self);
    /// A force at a point and a torque on the pushed body, for the coming tick.
    fn push(&mut self);
    fn save(&mut self);
    fn restore(&mut self);
    fn step(&mut self);
    fn hash(&self) -> u64;
}

/// The expected result of the pending-command test (`NETCODE.md` 2; `SNAPSHOT.md` 4, the
/// fields `force` and `torque`): run to the save tick; give that tick's commands and the
/// push; save; run `ticks` ticks; restore; run the same ticks; every hash equal, bit for
/// bit. The commands of the first tick after the save are given before the save and not
/// again: they are part of what was saved. Returns the hashes of the uninterrupted run.
fn pending_rule(world: &mut dyn Pending, save_tick: u64, ticks: u64) -> Result<Vec<u64>, String> {
    fn run(world: &mut dyn Pending, ticks: u64) -> Vec<u64> {
        let mut hashes = Vec::new();
        for tick in 0..ticks {
            if tick > 0 {
                world.inputs();
            }
            world.step();
            hashes.push(world.hash());
        }
        hashes
    }
    for _ in 0..save_tick {
        world.inputs();
        world.step();
    }
    world.inputs();
    world.push();
    let saved = world.hash();
    world.save();
    let first = run(world, ticks);
    world.restore();
    if world.hash() != saved {
        return Err("right after the restore the hash is not the saved one".into());
    }
    let second = run(world, ticks);
    match (0..first.len()).find(|&t| first[t] != second[t]) {
        Some(t) => Err(format!(
            "the run after the restore differs from the uninterrupted run {} ticks after the save",
            t + 1
        )),
        None => Ok(first),
    }
}

/// What a model's snapshot leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dropped {
    Nothing,
    Force,
    Torque,
}

/// A model of the part of a world that the pending-command test is about: bodies on a
/// line, each with a position, a speed, an angle, a turning rate, and the force and torque
/// that wait for the next tick (in this order). It is not the engine and it is not an
/// oracle. It exists so that the procedure can be shown to accept a snapshot that keeps
/// everything and to reject one that drops the waiting sums, before any engine is asked.
struct PendingModel {
    seed: u64,
    tick: u64,
    bodies: Vec<[f32; 6]>,
    saved: Option<(u64, Vec<[f32; 6]>)>,
    dropped: Dropped,
    /// Whether the model's hash covers the waiting sums. With `false` the hash right after
    /// a restore cannot tell that they are gone; only the ticks after it can.
    hash_sees_pending: bool,
}

impl PendingModel {
    const H: f32 = 1.0 / 60.0;

    fn new(seed: u64, bodies: usize, dropped: Dropped, hash_sees_pending: bool) -> PendingModel {
        let mut rng = Rng::new(seed, 0x0308_0004);
        PendingModel {
            seed,
            tick: 0,
            bodies: (0..bodies)
                .map(|_| {
                    [
                        rng.range(-5.0, 5.0) as f32,
                        rng.range(-5.0, 5.0) as f32,
                        rng.range(-3.0, 3.0) as f32,
                        rng.range(-5.0, 5.0) as f32,
                        0.0,
                        0.0,
                    ]
                })
                .collect(),
            saved: None,
            dropped,
            hash_sees_pending,
        }
    }
}

impl Pending for PendingModel {
    fn inputs(&mut self) {
        let mut rng = Rng::new(self.seed, 0x0308_2000_0000 + self.tick);
        for _ in 0..rng.int(0, 3) {
            let i = rng.int(0, self.bodies.len() as i64 - 1) as usize;
            if rng.int(0, 1) == 0 {
                self.bodies[i][4] += rng.range(-10.0, 10.0) as f32;
            } else {
                self.bodies[i][5] += rng.range(-1.0, 1.0) as f32;
            }
        }
    }

    fn push(&mut self) {
        // Larger than everything the inputs of one tick can add, so the sums are not zero.
        self.bodies[0][4] += 100.0;
        self.bodies[0][5] += 10.0;
    }

    fn save(&mut self) {
        let mut copy = self.bodies.clone();
        for body in &mut copy {
            match self.dropped {
                Dropped::Nothing => {}
                Dropped::Force => body[4] = 0.0,
                Dropped::Torque => body[5] = 0.0,
            }
        }
        self.saved = Some((self.tick, copy));
    }

    fn restore(&mut self) {
        let (tick, bodies) = self.saved.clone().expect("restore before save");
        self.tick = tick;
        self.bodies = bodies;
    }

    fn step(&mut self) {
        for b in &mut self.bodies {
            b[1] += Self::H * b[4];
            b[0] += Self::H * b[1];
            b[3] += Self::H * b[5];
            b[2] += Self::H * b[3];
            b[4] = 0.0;
            b[5] = 0.0;
        }
        self.tick += 1;
    }

    fn hash(&self) -> u64 {
        let mut bytes = self.tick.to_le_bytes().to_vec();
        let hashed = if self.hash_sees_pending { 6 } else { 4 };
        for body in &self.bodies {
            for x in &body[..hashed] {
                bytes.extend(x.to_bits().to_le_bytes());
            }
        }
        fnv1a(&bytes)
    }
}

/// How the engine's world is brought back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Rollback,
    Image,
}

/// The engine's world in the pending-command test.
struct PendingEngine {
    scene: StateScene,
    pushed: BodyHandle,
    force: Vec3,
    /// From the pushed body's origin to the point the force acts at, world axes.
    offset: [f64; 3],
    torque: Vec3,
    way: Way,
    snapshot: RollbackSnapshot,
    saved: Option<(scenes::Host, Vec<u8>)>,
}

/// Where the force and torque sums of the pushed body are in an image, by the test's own
/// table of `SNAPSHOT.md` section 4.
fn pending_at(bytes: &[u8]) -> (usize, usize) {
    let fields = image::walk(bytes, &layout::SECTIONS)
        .unwrap_or_else(|why| panic!("the layout of SNAPSHOT.md does not fit the image: {why}"));
    let record = fields
        .iter()
        .find(|f| {
            f.part == "bodies"
                && f.name == "user_tag"
                && image::read_u64(bytes, f.at) == PENDING_TAG
        })
        .expect("the pushed body is not in the image")
        .record;
    let at = |name: &str| {
        fields
            .iter()
            .find(|f| f.part == "bodies" && f.record == record && f.name == name)
            .unwrap_or_else(|| panic!("no field bodies.{name}"))
            .at
    };
    (at("force"), at("torque"))
}

fn three(bytes: &[u8], at: usize) -> [f32; 3] {
    [
        image::read_f32(bytes, at),
        image::read_f32(bytes, at + 4),
        image::read_f32(bytes, at + 8),
    ]
}

impl PendingEngine {
    fn new(seed: u64, bodies: usize, rate: u32, way: Way, push: &PendingPush) -> PendingEngine {
        let mut scene = StateScene::new(seed, bodies, rate);
        let desc = BodyDesc {
            body_type: BodyType::Dynamic,
            position: v(0.0, 30.0, 0.0),
            user_tag: PENDING_TAG,
            ..BodyDesc::default()
        };
        let pushed = scene.world.create_body(&desc).expect("create_body");
        scene
            .world
            .create_shape(pushed, &good_shape())
            .expect("create_shape");
        PendingEngine {
            scene,
            pushed,
            force: scenes::vec3(push.force),
            offset: push.offset,
            torque: scenes::vec3(push.torque),
            way,
            snapshot: RollbackSnapshot::new(),
            saved: None,
        }
    }
}

impl Pending for PendingEngine {
    fn inputs(&mut self) {
        self.scene.inputs();
    }

    fn push(&mut self) {
        let world = &mut self.scene.world;
        let state = world.body_state(self.pushed).expect("body_state");
        assert!(!state.asleep, "the pushed body sleeps before the push");
        let point = scenes::vec3(add(scenes::v3(state.position), self.offset));
        world
            .apply_force(self.pushed, self.force, point)
            .expect("apply_force");
        world
            .apply_torque(self.pushed, self.torque)
            .expect("apply_torque");
    }

    fn save(&mut self) {
        let world = &self.scene.world;
        let bytes = scenes::image_of(world);
        assert_eq!(
            image::independent_hash(&bytes),
            Ok(scenes::hash_of(world)),
            "with commands pending, state_hash() is not FNV-1a over sections 2 to 10 of the image"
        );
        let (at_force, at_torque) = pending_at(&bytes);
        let (force, torque) = (three(&bytes, at_force), three(&bytes, at_torque));
        assert!(
            force.iter().any(|x| *x != 0.0) && torque.iter().any(|x| *x != 0.0),
            "the image written with commands pending holds force {force:?} and torque {torque:?} for the pushed \
             body: nothing waits for the next tick"
        );
        world
            .save_rollback(&mut self.snapshot)
            .expect("save_rollback");
        self.saved = Some((self.scene.host.clone(), bytes));
    }

    fn restore(&mut self) {
        let (host, bytes) = self.saved.clone().expect("restore before save");
        match self.way {
            Way::Rollback => self
                .scene
                .world
                .restore_rollback(&self.snapshot)
                .expect("restore_rollback"),
            Way::Image => {
                self.scene.world = World::read_image(&bytes, &self.scene.assets, &self.scene.caps)
                    .expect("read_image of the saved image");
            }
        }
        self.scene.host = host;
        assert!(
            scenes::image_of(&self.scene.world) == bytes,
            "after the restore ({:?}) the image of the world is not the saved image",
            self.way
        );
    }

    fn step(&mut self) {
        scenes::plain_step(&mut self.scene.world);
    }

    fn hash(&self) -> u64 {
        scenes::hash_of(&self.scene.world)
    }
}

/// The push of one case: 50 to 500 N at a point up to 1 m from the body's origin, and 5 to
/// 50 N m. The pushed body is a sphere of about 524 kg and 52 kg m^2, so one substep of
/// either changes a velocity by 2e-4 or more: thousands of `f32` gaps.
struct PendingPush {
    force: [f64; 3],
    offset: [f64; 3],
    torque: [f64; 3],
}

struct PendingCase {
    bodies: usize,
    save_tick: u64,
    ticks: u64,
    world_seed: u64,
    rate: u32,
    push: PendingPush,
}

fn pending_cases(seed: u64) -> Vec<PendingCase> {
    let mut rng = Rng::new(seed, 0x0308_0003);
    (0..PENDING_CASES_PER_SEED)
        .map(|case| {
            let mut d = Draw::new(&mut rng, case);
            let bodies = d.log_int(1, PENDING_MAX_BODIES) as usize;
            let save_tick = d.log_int(0, PENDING_MAX_SAVE_TICK) as u64;
            let ticks = d.log_int(1, PENDING_MAX_TICKS) as u64;
            let force = d.range(50.0, 500.0);
            let torque = d.range(5.0, 50.0);
            let reach = d.range(0.0, 1.0);
            let rng = d.rng();
            PendingCase {
                bodies,
                save_tick,
                ticks,
                world_seed: rng.next_u64(),
                rate: scenes::DEFAULT_RATES_HZ[case % 2],
                push: PendingPush {
                    force: scale(rng.unit_vec(), force),
                    offset: scale(rng.unit_vec(), reach),
                    torque: scale(rng.unit_vec(), torque),
                },
            }
        })
        .collect()
}

// Catches: a rollback snapshot or an image that leaves out the force and torque sums, or
// any other command that waits for the next tick; a restore that clears them; a hash that
// does not cover them. A host that applies its forces and then saves (a Unity
// `FixedUpdate` does) would lose them on every rollback.
// Negative checks (N-oracle): the same procedure rejects a model whose snapshot drops the
// force sum or the torque sum, also when the model's hash is blind to them. With the
// engine: the saved image with the pushed body's force, or torque, set to zero gives
// another hash after one tick, so the comparison would see the loss.
//
// Review finding M3: no test saved while a command was pending. Under choice f of D-033 a
// force lasts one tick, so `force` and `torque` were zero at every save.
#[test]
fn at_03_08_rollback_with_pending_forces_replays_bit_for_bit() {
    let mut all = Vec::new();
    for seed in seeds() {
        let cases = pending_cases(seed);
        let mut rejected = 0usize;
        for (index, case) in cases.iter().enumerate() {
            for sees in [true, false] {
                let mut right =
                    PendingModel::new(case.world_seed, case.bodies, Dropped::Nothing, sees);
                if let Err(why) = pending_rule(&mut right, case.save_tick, case.ticks) {
                    panic!(
                        "a model whose snapshot keeps everything fails the rule, case {index}, seed {seed:#x}: {why}"
                    );
                }
                for dropped in [Dropped::Force, Dropped::Torque] {
                    let mut wrong = PendingModel::new(case.world_seed, case.bodies, dropped, sees);
                    let result = pending_rule(&mut wrong, case.save_tick, case.ticks);
                    assert!(
                        result.is_err(),
                        "N-oracle: a model whose snapshot drops {dropped:?} passes the rule (hash sees the sums: \
                         {sees}), case {index}, seed {seed:#x}"
                    );
                    rejected += 1;
                }
            }
        }
        println!(
            "AT-03-08 pending commands: seed {seed:#x}, {} cases: a model snapshot that keeps the sums passes; \
             N-oracle: one that drops the force or the torque sum is rejected in all {rejected} runs, also with a \
             hash that does not cover them",
            cases.len()
        );
        all.push((seed, cases));
    }

    for (seed, cases) in all {
        for (index, case) in cases.iter().enumerate() {
            let at = format!(
                "case {index}: {} bodies at {} Hz, saved at tick {} with a force and a torque pending, {} ticks \
                 after it, seed {seed:#x}",
                case.bodies, case.rate, case.save_tick, case.ticks
            );
            for way in [Way::Rollback, Way::Image] {
                let mut engine =
                    PendingEngine::new(case.world_seed, case.bodies, case.rate, way, &case.push);
                let first = pending_rule(&mut engine, case.save_tick, case.ticks)
                    .unwrap_or_else(|why| panic!("{at}, restored through {way:?}: {why}"));
                if way == Way::Image {
                    continue;
                }
                // The control: what the comparison sees when a restore loses a sum.
                let (_, saved) = engine.saved.clone().expect("the rule saved");
                let (at_force, at_torque) = pending_at(&saved);
                for (name, field) in [("force", at_force), ("torque", at_torque)] {
                    let mut bytes = saved.clone();
                    for i in 0..3 {
                        image::write_f32(&mut bytes, field + 4 * i, 0.0);
                    }
                    let mut world = World::read_image(
                        &bytes,
                        &engine.scene.assets,
                        &engine.scene.caps,
                    )
                    .unwrap_or_else(|e| {
                        panic!(
                            "{at}: the saved image with a {name} sum of zero is refused with {e:?}"
                        )
                    });
                    scenes::plain_step(&mut world);
                    assert_ne!(
                        scenes::hash_of(&world),
                        first[0],
                        "{at}: without the pending {name} the next tick ends in the same state: the {name} does \
                         not act, or the comparison cannot see its loss"
                    );
                }
            }
        }
        println!(
            "AT-03-08 pending commands: seed {seed:#x}: {} cases replay bit for bit through restore_rollback and \
             through read_image; without the pending force or torque the first tick differs",
            cases.len()
        );
    }
}

// Catches: a field that is saved and not hashed, or hashed and not restored; raw memory
// hashed with padding (the hash would not be the FNV-1a of the image's state bytes); a
// schema that leaves bytes of the image unnamed; a field of SNAPSHOT.md that is missing; a
// loader that drops a bit of a body's flags (its type, enabled, asleep).
// A new field that the schema names and the loader or the hash forgets fails here too.
#[test]
fn at_03_08_hash_covers_every_field_of_the_schema() {
    // The two lists of this test name each field of SNAPSHOT.md section 4 once.
    let listed: BTreeSet<(&str, &str)> = image::VALUE_FIELDS
        .iter()
        .chain(&image::LINK_FIELDS)
        .copied()
        .collect();
    assert_eq!(
        listed.len(),
        image::VALUE_FIELDS.len() + image::LINK_FIELDS.len(),
        "a field is listed twice"
    );

    for seed in seeds() {
        let mut accepted: BTreeSet<(&str, &str)> = BTreeSet::new();
        let (mut changes, mut refused) = (0usize, 0usize);
        // The changes of a body's flags, as (which bit, accepted or not).
        let mut flag_changes: Vec<(usize, bool)> = Vec::new();
        // Static bodies whose type was changed to kinematic (second test review, finding
        // m5): a loader that refuses every changed type bit must not pass.
        let mut static_to_kinematic = 0usize;
        for (n, &bodies) in COVERAGE_BODIES.iter().enumerate() {
            let rate = scenes::DEFAULT_RATES_HZ[n % 2];
            let mut scene = StateScene::new(seed.wrapping_add(n as u64), bodies, rate);
            for _ in 0..COVERAGE_TICKS {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            // Commands that wait for the next tick are state too.
            scene.inputs();
            let original = scenes::image_of(&scene.world);
            let hash = scenes::hash_of(&scene.world);
            assert_eq!(
                image::independent_hash(&original),
                Ok(hash),
                "state_hash() is not FNV-1a over sections 2 to 10 of the image; seed {seed:#x}"
            );

            let schema = phys_world::image_schema();
            let named: BTreeSet<(&str, &str)> = schema
                .iter()
                .flat_map(|section| section.parts.iter())
                .flat_map(|part| part.fields.iter().map(move |field| (part.name, field.name)))
                .collect();
            for field in &listed {
                assert!(
                    named.contains(field),
                    "the schema lacks {}.{} of SNAPSHOT.md section 4",
                    field.0,
                    field.1
                );
            }
            let fields = image::walk(&original, schema).unwrap_or_else(|why| {
                panic!("the schema does not describe the image, seed {seed:#x}: {why}")
            });

            for field in &fields {
                let is_flags = field.part == "bodies" && field.name == "flags";
                for variant in 0..image::variants(field) {
                    let mut changed = original.clone();
                    if !image::mutate(&mut changed, field, variant) {
                        continue;
                    }
                    changes += 1;
                    let what = if is_flags {
                        format!(
                            "bodies.flags of record {} (the bit \"{}\")",
                            field.record,
                            image::FLAG_BITS[variant].1
                        )
                    } else {
                        format!("{}.{} of record {}", field.part, field.name, field.record)
                    };
                    // A static body made kinematic: types 0 and 1 of SNAPSHOT.md 4. Both
                    // have inverse mass 0, so the changed image holds a possible body.
                    let to_kinematic = is_flags
                        && image::FLAG_BITS[variant].0 == 1
                        && image::read_u32(&original, field.at) & 3 == 0;
                    static_to_kinematic += usize::from(to_kinematic);
                    match World::read_image(&changed, &scene.assets, &scene.caps) {
                        Err(why) => {
                            assert!(
                                !to_kinematic,
                                "{what}: the loader refused, with {why:?}, an image in which a static body is \
                                 kinematic and nothing else differs; that is a possible body (NETCODE.md 6), so \
                                 the type bit is not restored; seed {seed:#x}"
                            );
                            refused += 1;
                            if is_flags {
                                flag_changes.push((variant, false));
                            }
                        }
                        Ok(world) => {
                            assert_ne!(
                                scenes::hash_of(&world),
                                hash,
                                "{what} was changed in the image and the loaded world has the old hash: the field \
                                 is not restored or not hashed; seed {seed:#x}"
                            );
                            assert!(
                                scenes::image_of(&world) == changed,
                                "{what}: the loader did not keep the bytes it read; seed {seed:#x}"
                            );
                            if is_flags {
                                flag_changes.push((variant, true));
                            }
                            // For the flags, only a bit that is valid on its own counts.
                            if !is_flags || variant < image::FLAG_BITS_ACCEPTED {
                                accepted.insert((field.part, field.name));
                            }
                        }
                    }
                }
            }
        }
        println!(
            "AT-03-08 coverage: seed {seed:#x}: {changes} one-field changes, {refused} refused by the loader, {} accepted",
            changes - refused
        );
        for (variant, (bit, name)) in image::FLAG_BITS.iter().enumerate() {
            let count = |accepted: bool| {
                flag_changes
                    .iter()
                    .filter(|c| **c == (variant, accepted))
                    .count()
            };
            let (taken, turned_down) = (count(true), count(false));
            println!(
                "  bodies.flags, bit {bit:#x} ({name}): {taken} changes accepted with another hash, {turned_down} refused"
            );
            assert!(
                taken + turned_down > 0,
                "no body's flag bit \"{name}\" was changed; seed {seed:#x}"
            );
            if variant < image::FLAG_BITS_ACCEPTED {
                assert!(
                    taken > 0,
                    "no change of the flag bit \"{name}\" was accepted by the loader in any of the worlds; seed \
                     {seed:#x}"
                );
            }
        }
        println!(
            "  bodies.flags, type static changed to kinematic: {static_to_kinematic} changes, all accepted with \
             another hash"
        );
        assert!(
            static_to_kinematic > 0,
            "no static body in any of the worlds had its type changed to kinematic; seed {seed:#x}"
        );
        for field in image::VALUE_FIELDS {
            assert!(
                accepted.contains(&field),
                "no change of {}.{} was accepted by the loader in any of the worlds; seed {seed:#x}",
                field.0,
                field.1
            );
        }
    }
}

// ---- AT-03-08: the layout of the image (review finding m12) ------------------------------

const LAYOUT_HULL_ID: u64 = 0x0A55_E700_0000_0001;
/// A tick of 16,666,667 ns as the image must hold it: little-endian (`SNAPSHOT.md` 1).
const TICK_60_HZ_BYTES: [u8; 8] = [0x2B, 0x50, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x00];
/// The substep count of the layout worlds. Not the engine's default: the test knows it.
const LAYOUT_SUBSTEPS: u32 = 3;

#[derive(Clone, Debug)]
struct LayoutShape {
    /// `None`: the hull asset.
    geom: Option<Geom>,
    local_position: [f32; 3],
    local_rotation: [f32; 4],
    density: f32,
    /// Static friction, kinetic friction, restitution.
    material: [f32; 3],
}

#[derive(Clone, Debug)]
struct LayoutBody {
    tag: u64,
    body_type: BodyType,
    origin: [f32; 3],
    rotation: [f32; 4],
    linear_velocity: [f32; 3],
    angular_velocity: [f32; 3],
    gravity_scale: f32,
    linear_damping: f32,
    angular_damping: f32,
    asleep: bool,
    enabled: bool,
    /// A force and the world point it acts at, given before the image is written.
    force: Option<([f32; 3], [f32; 3])>,
    torque: Option<[f32; 3]>,
    shapes: Vec<LayoutShape>,
    /// Made and destroyed again: its slot and its shapes' slots are free in the image.
    destroyed: bool,
}

/// A world in which every field of `SNAPSHOT.md` section 4 holds a value the test chose.
struct LayoutWorld {
    tick_nanos: u64,
    gravity: [f32; 3],
    hull_points: Vec<[f32; 3]>,
    /// In the order they are made.
    bodies: Vec<LayoutBody>,
}

/// One of the 24 quaternions whose components are 0 and one ±1, or four ±1/2. Their
/// length is exactly 1, so "unit length within 1e-3, then normalised" (`ARCHITECTURE.md`
/// 6) leaves every bit, and the image can be compared to the bit.
fn exact_rotation(rng: &mut Rng) -> [f32; 4] {
    if rng.int(0, 2) == 0 {
        let mut q = [0.0f32; 4];
        q[rng.int(0, 3) as usize] = rng.sign() as f32;
        q
    } else {
        [
            0.5 * rng.sign() as f32,
            0.5 * rng.sign() as f32,
            0.5 * rng.sign() as f32,
            0.5 * rng.sign() as f32,
        ]
    }
}

fn three_in(rng: &mut Rng, size: f64) -> [f32; 3] {
    [
        rng.range(-size, size) as f32,
        rng.range(-size, size) as f32,
        rng.range(-size, size) as f32,
    ]
}

/// A shape of kind 0 (sphere), 1 (box), 2 (capsule) or 3 (the hull asset), 0.25 to 0.75 m
/// from the body's origin, so that the centre of mass is not at the origin.
fn layout_shape(rng: &mut Rng, kind: u32) -> LayoutShape {
    let size = rng.range(0.1, 0.6) as f32;
    let (a, b, c) = (
        f64::from(size),
        f64::from(size * 0.5),
        f64::from(size * 0.75),
    );
    let geom = match kind {
        0 => Some(Geom::Sphere { radius: a }),
        1 => Some(Geom::Box { half: [a, b, c] }),
        2 => Some(Geom::Capsule {
            half_height: a,
            radius: b,
        }),
        _ => None,
    };
    let static_friction = rng.range(0.25, 1.0) as f32;
    let away = scale(rng.unit_vec(), rng.range(0.25, 0.75));
    LayoutShape {
        geom,
        local_position: v3_to_f32(away),
        local_rotation: exact_rotation(rng),
        density: rng.range(200.0, 4000.0) as f32,
        material: [
            static_friction,
            static_friction * 0.5,
            rng.range(0.0, 1.0) as f32,
        ],
    }
}

fn layout_body(rng: &mut Rng, body_type: BodyType, moving: bool, kinds: &[u32]) -> LayoutBody {
    LayoutBody {
        tag: rng.next_u64() | 1,
        body_type,
        origin: three_in(rng, 20.0),
        rotation: exact_rotation(rng),
        linear_velocity: if moving { three_in(rng, 5.0) } else { [0.0; 3] },
        angular_velocity: if moving { three_in(rng, 3.0) } else { [0.0; 3] },
        gravity_scale: rng.range(-2.0, 2.0) as f32,
        linear_damping: rng.range(0.0, 2.0) as f32,
        angular_damping: rng.range(0.0, 2.0) as f32,
        asleep: false,
        enabled: true,
        force: None,
        torque: None,
        shapes: kinds.iter().map(|&kind| layout_shape(rng, kind)).collect(),
        destroyed: false,
    }
}

/// Seven bodies, one of them destroyed again: a dynamic body with a torque pending; the
/// destroyed one; a dynamic body of two shapes with a force pending; a static body with
/// the hull; a kinematic body; a sleeping body; a disabled body.
fn layout_world(seed: u64, rate_hz: u32) -> LayoutWorld {
    let mut rng = Rng::new(seed, 0x0308_0005 + u64::from(rate_hz));
    let rng = &mut rng;
    let mut with_torque = layout_body(rng, BodyType::Dynamic, true, &[1]);
    with_torque.torque = Some(three_in(rng, 30.0));
    let mut destroyed = layout_body(rng, BodyType::Dynamic, true, &[0, 2]);
    destroyed.destroyed = true;
    let mut with_force = layout_body(rng, BodyType::Dynamic, true, &[0, 2]);
    with_force.force = Some((three_in(rng, 50.0), three_in(rng, 20.0)));
    let fixed = layout_body(rng, BodyType::Static, false, &[3]);
    let moved = layout_body(rng, BodyType::Kinematic, true, &[0]);
    let mut asleep = layout_body(rng, BodyType::Dynamic, true, &[2]);
    asleep.asleep = true;
    let mut disabled = layout_body(rng, BodyType::Dynamic, false, &[1]);
    disabled.enabled = false;
    LayoutWorld {
        tick_nanos: scenes::tick_nanos(rate_hz),
        gravity: [
            rng.range(-1.0, 1.0) as f32,
            rng.range(-20.0, -1.0) as f32,
            rng.range(-1.0, 1.0) as f32,
        ],
        hull_points: (0..10)
            .map(|_| {
                [
                    rng.range(-0.5, 0.5) as f32,
                    rng.range(-0.4, 0.4) as f32,
                    rng.range(-0.3, 0.3) as f32,
                ]
            })
            .collect(),
        bodies: vec![
            with_torque,
            destroyed,
            with_force,
            fixed,
            moved,
            asleep,
            disabled,
        ],
    }
}

fn expect_shape(s: &LayoutShape) -> ExpectShape {
    let (kind, size) = match &s.geom {
        Some(Geom::Sphere { radius }) => (0, [*radius as f32, 0.0, 0.0]),
        Some(Geom::Box { half }) => (1, v3_to_f32(*half)),
        Some(Geom::Capsule {
            half_height,
            radius,
        }) => (2, [*half_height as f32, *radius as f32, 0.0]),
        Some(Geom::Hull { .. }) => unreachable!("the layout world names its hull by the asset"),
        None => (3, [0.0; 3]),
    };
    ExpectShape {
        kind,
        hull_asset: s.geom.is_none().then_some(LAYOUT_HULL_ID),
        size,
        local_position: s.local_position,
        local_rotation: s.local_rotation,
        density: s.density,
        static_friction: s.material[0],
        kinetic_friction: s.material[1],
        restitution: s.material[2],
    }
}

/// What the image of the layout world must hold, from what the test gave and from the
/// mass oracle of AT-03-02. Nothing here comes from the engine but the asset's content
/// hash, which the test cannot know and only looks for at the place the document names.
fn layout_expect(w: &LayoutWorld, hull_hash: u64, tick: u64) -> ExpectImage {
    let bodies = w
        .bodies
        .iter()
        .filter(|b| !b.destroyed)
        .map(|b| {
            let type_bits = match b.body_type {
                BodyType::Static => 0,
                BodyType::Kinematic => 1,
                BodyType::Dynamic => 2,
            };
            let mass = (b.body_type == BodyType::Dynamic).then(|| {
                let parts: Vec<Part> = b
                    .shapes
                    .iter()
                    .map(|s| Part {
                        geom: s
                            .geom
                            .clone()
                            .expect("a dynamic body of the layout world has no hull"),
                        pos: v3_of(s.local_position),
                        rot: q4_of(s.local_rotation),
                        density: f64::from(s.density),
                    })
                    .collect();
                let p = mass::principal(&mass::body_props(&parts));
                ExpectMass {
                    // ARCHITECTURE.md 6: x_com = x_origin + R(q) c.
                    position: add(v3_of(b.origin), qrot(q4_of(b.rotation), p.center)),
                    center: p.center,
                    mass: p.mass,
                    moments: p.moments,
                    size: mass::body_radius(&parts, p.center),
                }
            });
            ExpectBody {
                user_tag: b.tag,
                flags: type_bits | if b.enabled { 4 } else { 0 } | if b.asleep { 8 } else { 0 },
                orientation: b.rotation,
                linear_velocity: b.linear_velocity,
                angular_velocity: b.angular_velocity,
                force: Some(b.force.map_or([0.0; 3], |f| f.0)),
                // A force at a point adds r x F to the torque sum; not compared then.
                torque: if b.force.is_some() {
                    None
                } else {
                    Some(b.torque.unwrap_or([0.0; 3]))
                },
                gravity_scale: b.gravity_scale,
                linear_damping: b.linear_damping,
                angular_damping: b.angular_damping,
                mass,
                shapes: b.shapes.iter().map(expect_shape).collect(),
            }
        })
        .collect();
    ExpectImage {
        tick,
        tick_nanos: w.tick_nanos,
        substeps: LAYOUT_SUBSTEPS,
        gravity: w.gravity,
        assets: vec![(LAYOUT_HULL_ID, hull_hash)],
        bodies,
        free_bodies: w.bodies.iter().filter(|b| b.destroyed).count(),
        free_shapes: w
            .bodies
            .iter()
            .filter(|b| b.destroyed)
            .map(|b| b.shapes.len())
            .sum(),
    }
}

/// The layout world as an image that the test writes itself: slots in the order the
/// bodies and shapes are made, a body's shapes linked in that order. Values that only an
/// engine computes are filled from the oracle (inverse mass and moments, the centre of
/// mass) or with any valid value (generations, the principal rotation).
fn layout_model(w: &LayoutWorld, expect: &ExpectImage) -> ModelImage {
    let (mut bodies, mut shapes) = (Vec::new(), Vec::new());
    let (mut body_free, mut shape_free) = (Vec::new(), Vec::new());
    let mut live = expect.bodies.iter();
    for (slot, b) in w.bodies.iter().enumerate() {
        let first = shapes.len() as u32;
        if b.destroyed {
            for k in 0..b.shapes.len() as u32 {
                shape_free.push(first + k);
                shapes.push(ModelShape::free(2));
            }
            body_free.push(slot as u32);
            bodies.push(ModelBody::free(2));
            continue;
        }
        let e = live.next().expect("one expected body for each live body");
        for (k, s) in e.shapes.iter().enumerate() {
            shapes.push(ModelShape {
                generation: 1,
                in_use: true,
                kind: s.kind,
                asset_slot: if s.hull_asset.is_some() {
                    0
                } else {
                    layout::NONE
                },
                size: s.size,
                local_position: s.local_position,
                local_rotation: s.local_rotation,
                density: s.density,
                static_friction: s.static_friction,
                kinetic_friction: s.kinetic_friction,
                restitution: s.restitution,
                body: slot as u32,
                next_shape: if k + 1 < e.shapes.len() {
                    first + k as u32 + 1
                } else {
                    layout::NONE
                },
            });
        }
        let (inverse_mass, inverse_inertia, position, center_of_mass) = match &e.mass {
            Some(m) => (
                (1.0 / m.mass) as f32,
                [
                    (1.0 / m.moments[0]) as f32,
                    (1.0 / m.moments[1]) as f32,
                    (1.0 / m.moments[2]) as f32,
                ],
                v3_to_f32(m.position),
                v3_to_f32(m.center),
            ),
            None => (0.0, [0.0; 3], b.origin, [0.0; 3]),
        };
        bodies.push(ModelBody {
            generation: 1,
            in_use: true,
            flags: e.flags,
            first_shape: first,
            user_tag: e.user_tag,
            position,
            orientation: e.orientation,
            linear_velocity: e.linear_velocity,
            angular_velocity: e.angular_velocity,
            force: e.force.unwrap_or([0.0; 3]),
            torque: e.torque.unwrap_or([1.0, 2.0, 3.0]),
            inverse_mass,
            inverse_inertia,
            principal_rotation: [0.0, 0.0, 0.0, 1.0],
            center_of_mass,
            gravity_scale: e.gravity_scale,
            linear_damping: e.linear_damping,
            angular_damping: e.angular_damping,
        });
    }
    ModelImage {
        tick: expect.tick,
        tick_nanos: expect.tick_nanos,
        substeps: expect.substeps,
        gravity: expect.gravity,
        assets: expect.assets.clone(),
        bodies,
        body_free,
        shapes,
        shape_free,
    }
}

fn quat_of(q: [f32; 4]) -> Quat {
    Quat {
        x: q[0],
        y: q[1],
        z: q[2],
        w: q[3],
    }
}

fn vec_of(a: [f32; 3]) -> Vec3 {
    v(a[0], a[1], a[2])
}

/// The layout world in the engine, through the public API. Returns the hull's content
/// hash as `register_hull` gave it.
fn build_layout_world(w: &LayoutWorld) -> (World, u64) {
    let mut world = scenes::new_world(&scenes::config(
        w.tick_nanos,
        Some(LAYOUT_SUBSTEPS),
        v3_of(w.gravity),
        scenes::capacities(8, 12, 2),
    ));
    let points: Vec<Vec3> = w.hull_points.iter().map(|p| vec_of(*p)).collect();
    let hull_hash = world
        .register_hull(LAYOUT_HULL_ID, &points)
        .expect("register_hull");
    let mut doomed = Vec::new();
    for b in &w.bodies {
        let desc = BodyDesc {
            body_type: b.body_type,
            position: vec_of(b.origin),
            rotation: quat_of(b.rotation),
            gravity_scale: b.gravity_scale,
            linear_damping: b.linear_damping,
            angular_damping: b.angular_damping,
            user_tag: b.tag,
            ..BodyDesc::default()
        };
        let body = world.create_body(&desc).expect("create_body");
        for s in &b.shapes {
            let mut desc = scenes::default_shape();
            desc.kind = match &s.geom {
                Some(Geom::Sphere { radius }) => ShapeKind::Sphere {
                    radius: *radius as f32,
                },
                Some(Geom::Box { half }) => ShapeKind::Box {
                    half_extents: scenes::vec3(*half),
                },
                Some(Geom::Capsule {
                    half_height,
                    radius,
                }) => ShapeKind::Capsule {
                    half_height: *half_height as f32,
                    radius: *radius as f32,
                },
                Some(Geom::Hull { .. }) | None => ShapeKind::Hull {
                    asset: LAYOUT_HULL_ID,
                },
            };
            desc.local_position = vec_of(s.local_position);
            desc.local_rotation = quat_of(s.local_rotation);
            desc.density = s.density;
            desc.material = scenes::material(s.material[0], s.material[1], s.material[2]);
            world.create_shape(body, &desc).expect("create_shape");
        }
        // The velocities last, when the centre of mass is known (as `scenes::spawn_from`).
        let mut state = world.body_state(body).expect("body_state");
        state.linear_velocity = vec_of(b.linear_velocity);
        state.angular_velocity = vec_of(b.angular_velocity);
        world
            .set_body_state(body, &state, WakeMode::Wake)
            .expect("set_body_state");
        if let Some((force, point)) = b.force {
            world
                .apply_force(body, vec_of(force), vec_of(point))
                .expect("apply_force");
        }
        if let Some(torque) = b.torque {
            world
                .apply_torque(body, vec_of(torque))
                .expect("apply_torque");
        }
        if b.asleep {
            world.set_asleep(body, true).expect("set_asleep");
        }
        if !b.enabled {
            world.set_enabled(body, false).expect("set_enabled");
        }
        if b.destroyed {
            doomed.push(body);
        }
    }
    for body in doomed {
        world.destroy_body(body).expect("destroy_body");
    }
    (world, hull_hash)
}

// Catches: another layout under format version 1 (a body record in another order, a
// record with a filler, big-endian numbers); `image_schema()` describing something other
// than `SNAPSHOT.md` section 4; the body's origin stored where the document says "the
// centre of mass"; force and torque sums in each other's place; a free slot that is not
// zeros; links that are not slot numbers.
// Negative checks (N-oracle): images that the test writes itself, wrong in each of those
// ways, and wrong copies of the table, must all be rejected by the same two rules.
//
// Review finding m12. Before it, every test read the image through the engine's own
// schema, so the bytes only had to agree with themselves.
#[test]
fn at_03_08_image_layout_matches_snapshot_md() {
    // The test's own table: it tiles, and wrong copies of it are told apart.
    let own = layout::describe(&layout::SECTIONS);
    layout::tiles(&own).unwrap_or_else(|why| panic!("the test's table of SNAPSHOT.md: {why}"));
    layout::compare(&own, &own).expect("the table against itself");
    let body_part = own
        .iter()
        .position(|p| p.name == "bodies")
        .expect("the part bodies");
    let mut reordered = own.clone();
    for f in &mut reordered[body_part].fields {
        match f.0.as_str() {
            "orientation" => f.2 = 24,
            "position" => f.2 = 40,
            _ => {}
        }
    }
    reordered[body_part].fields.sort_by_key(|f| f.2);
    let mut padded = own.clone();
    padded[body_part].record_len = 160;
    padded[body_part]
        .fields
        .push(("reserved".to_string(), FieldKind::U32, 156));
    for (name, wrong) in [
        ("orientation before position", &reordered),
        ("a 160-byte body record with a filler", &padded),
    ] {
        layout::tiles(wrong).unwrap_or_else(|why| panic!("{name} should still tile: {why}"));
        assert!(
            layout::compare(&own, wrong).is_err(),
            "N-oracle: a schema with {name} is taken for the layout of SNAPSHOT.md"
        );
    }
    println!(
        "AT-03-08 layout: the test's table tiles every record; N-oracle: a schema with the body record reordered, \
         and one with a 160-byte body record, are rejected"
    );

    let mut all = Vec::new();
    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            let w = layout_world(seed, rate);
            // A hash and a tick that no engine gave: the model image is the test's own.
            let expect = layout_expect(&w, 0x1122_3344_5566_7788, 0x0102_0304);
            let model = layout_model(&w, &expect);
            let right = layout::write_model(&model, Wrong::Nothing);
            if let Err(why) = layout::check(&right, &expect, &LAYOUT_LIMITS) {
                panic!(
                    "an image written as SNAPSHOT.md says fails the rule, seed {seed:#x}: {why}"
                );
            }
            assert!(
                image::independent_hash(&right).is_ok(),
                "the frame of the test's own image"
            );
            let mut wrong_images: Vec<(&str, Vec<u8>)> = vec![
                (
                    "big-endian numbers",
                    layout::write_model(&model, Wrong::BigEndian),
                ),
                (
                    "orientation before position",
                    layout::write_model(&model, Wrong::OrientationBeforePosition),
                ),
                (
                    "a 160-byte body record",
                    layout::write_model(&model, Wrong::PaddedBodyRecord),
                ),
            ];
            let mut origin = model.clone();
            for (m, b) in origin.bodies.iter_mut().zip(&w.bodies) {
                if m.in_use {
                    m.position = b.origin;
                }
            }
            wrong_images.push((
                "the body's origin in place of the centre of mass",
                layout::write_model(&origin, Wrong::Nothing),
            ));
            let mut swapped = model.clone();
            for m in &mut swapped.bodies {
                std::mem::swap(&mut m.force, &mut m.torque);
            }
            wrong_images.push((
                "force and torque in each other's place",
                layout::write_model(&swapped, Wrong::Nothing),
            ));
            let mut dirty = model.clone();
            let free = dirty
                .bodies
                .iter_mut()
                .find(|m| !m.in_use)
                .expect("a free slot");
            free.user_tag = 7;
            wrong_images.push((
                "a free slot that is not zeros",
                layout::write_model(&dirty, Wrong::Nothing),
            ));
            let mut handles = model.clone();
            for m in &mut handles.shapes {
                if m.in_use {
                    m.body += 1;
                }
            }
            wrong_images.push((
                "shape-to-body links that are not the slot numbers",
                layout::write_model(&handles, Wrong::Nothing),
            ));
            for (name, bytes) in &wrong_images {
                assert!(
                    layout::check(bytes, &expect, &LAYOUT_LIMITS).is_err(),
                    "N-oracle: an image with {name} passes the rule; seed {seed:#x}, {rate} Hz"
                );
            }
            if rate == scenes::DEFAULT_RATES_HZ[0] {
                println!(
                    "AT-03-08 layout: seed {seed:#x}: the test's own image passes; N-oracle: {} wrong images are \
                     rejected ({})",
                    wrong_images.len(),
                    wrong_images
                        .iter()
                        .map(|w| w.0)
                        .collect::<Vec<_>>()
                        .join("; ")
                );
            }
            all.push((seed, rate, w));
        }
    }

    // The engine's schema is the document's table.
    if let Err(why) = layout::compare(&own, &layout::describe(phys_world::image_schema())) {
        panic!("image_schema() is not the layout of SNAPSHOT.md section 4: {why}");
    }
    for (seed, rate, w) in all {
        let (mut world, hull_hash) = build_layout_world(&w);
        let bytes = scenes::image_of(&world);
        let expect = layout_expect(&w, hull_hash, 0);
        if let Err(why) = layout::check(&bytes, &expect, &LAYOUT_LIMITS) {
            panic!("the image of the layout world, seed {seed:#x}, {rate} Hz: {why}");
        }
        if rate == 60 {
            assert!(
                bytes[image::HEADER_LEN + 8..image::HEADER_LEN + 16] == TICK_60_HZ_BYTES,
                "tick_nanos of a 60 Hz world is not the bytes 2B 50 FE 00 00 00 00 00 at offset 8 of section 2"
            );
        }
        // The tick counter is the first field of section 2, which starts at byte 304.
        for _ in 0..3 {
            scenes::plain_step(&mut world);
        }
        let after = scenes::image_of(&world);
        assert_eq!(
            after[image::HEADER_LEN..image::HEADER_LEN + 8],
            3u64.to_le_bytes(),
            "after 3 ticks the first 8 bytes of section 2 are not the tick 3, little-endian; seed {seed:#x}"
        );
    }
}

// ---- AT-03-12 ----------------------------------------------------------------------------

const NON_FINITE: [(&str, f32); 3] = [
    ("NaN", f32::NAN),
    ("+infinity", f32::INFINITY),
    ("-infinity", f32::NEG_INFINITY),
];

/// One float of an argument of type `T`, by name, with the way to set it.
type Poke<T> = (String, Box<dyn Fn(&mut T, f32)>);

fn scalar<T: 'static>(name: &str, set: fn(&mut T, f32)) -> Vec<Poke<T>> {
    vec![(name.to_string(), Box::new(set))]
}

fn vector<T: 'static>(name: &str, get: fn(&mut T) -> &mut Vec3) -> Vec<Poke<T>> {
    vec![
        (
            format!("{name}.x"),
            Box::new(move |t: &mut T, v: f32| get(t).x = v),
        ),
        (
            format!("{name}.y"),
            Box::new(move |t: &mut T, v: f32| get(t).y = v),
        ),
        (
            format!("{name}.z"),
            Box::new(move |t: &mut T, v: f32| get(t).z = v),
        ),
    ]
}

fn rotation<T: 'static>(name: &str, get: fn(&mut T) -> &mut Quat) -> Vec<Poke<T>> {
    vec![
        (
            format!("{name}.x"),
            Box::new(move |t: &mut T, v: f32| get(t).x = v),
        ),
        (
            format!("{name}.y"),
            Box::new(move |t: &mut T, v: f32| get(t).y = v),
        ),
        (
            format!("{name}.z"),
            Box::new(move |t: &mut T, v: f32| get(t).z = v),
        ),
        (
            format!("{name}.w"),
            Box::new(move |t: &mut T, v: f32| get(t).w = v),
        ),
    ]
}

/// The call must fail with `InvalidArgument` and leave the hash and every byte of the
/// image as they were.
fn refused(world: &mut World, what: &str, call: &dyn Fn(&mut World) -> Result<(), PhysError>) {
    let (hash, bytes) = (scenes::hash_of(world), scenes::image_of(world));
    assert_eq!(
        call(world),
        Err(PhysError::InvalidArgument),
        "{what}: not refused as an invalid argument"
    );
    assert_eq!(
        scenes::hash_of(world),
        hash,
        "{what}: refused, and the hash changed"
    );
    assert!(
        scenes::image_of(world) == bytes,
        "{what}: refused, and the state changed"
    );
}

/// Every float of the argument in turn as NaN, +infinity and -infinity; then the values
/// that are out of range; then the valid argument, which must be taken (a call that
/// refuses everything would pass the rest). Returns the number of refusals checked.
fn check_call<T: Clone>(
    world: &mut World,
    name: &str,
    good: &T,
    pokes: &[Poke<T>],
    out_of_range: &[(&str, T)],
    call: &dyn Fn(&mut World, &T) -> Result<(), PhysError>,
) -> usize {
    let mut count = 0;
    for (field, poke) in pokes {
        for (label, bad) in NON_FINITE {
            let mut argument = good.clone();
            poke(&mut argument, bad);
            refused(world, &format!("{name} with {field} = {label}"), &|w| {
                call(w, &argument)
            });
            count += 1;
        }
    }
    for (label, argument) in out_of_range {
        refused(world, &format!("{name} with {label}"), &|w| {
            call(w, argument)
        });
        count += 1;
    }
    assert_eq!(call(world, good), Ok(()), "{name} refuses valid arguments");
    count
}

#[derive(Clone, Copy)]
struct Pair {
    a: Vec3,
    b: Vec3,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

const ZERO_QUAT: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 0.0,
};
/// Twice the identity: its length is not 1 within 1e-3 (ARCHITECTURE.md section 6).
const LONG_QUAT: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 2.0,
};

fn good_body() -> BodyDesc {
    BodyDesc {
        body_type: BodyType::Dynamic,
        position: v(1.0, 2.0, 3.0),
        rotation: Quat {
            x: 0.5,
            y: 0.5,
            z: 0.5,
            w: 0.5,
        },
        linear_velocity: v(0.5, -1.0, 2.0),
        angular_velocity: v(1.0, 0.25, -0.5),
        gravity_scale: 0.5,
        linear_damping: 0.125,
        angular_damping: 0.25,
        ..BodyDesc::default()
    }
}

fn good_shape() -> ShapeDesc {
    // Every field that Phase 3 has is set; a later phase's fields keep their defaults.
    let mut desc = scenes::default_shape();
    desc.kind = ShapeKind::Sphere { radius: 0.5 };
    desc.local_position = v(0.125, 0.0, -0.25);
    desc.local_rotation = Quat {
        x: 0.5,
        y: -0.5,
        z: 0.5,
        w: 0.5,
    };
    desc.density = 1000.0;
    desc.material = scenes::material(0.75, 0.5, 0.25);
    desc
}

/// The sizes of every shape kind, each float in turn non-finite, negative and zero. A
/// capsule's half height may be zero (that is a sphere), so only its other values are
/// tried there.
fn bad_shape_kinds() -> Vec<(String, ShapeKind)> {
    let mut out = Vec::new();
    let mut values: Vec<(&str, f32)> = NON_FINITE.to_vec();
    values.extend([("a negative number", -1.0), ("zero", 0.0)]);
    for (label, bad) in values {
        out.push((
            format!("a sphere's radius = {label}"),
            ShapeKind::Sphere { radius: bad },
        ));
        for axis in 0..3 {
            let mut half = [0.5f32, 0.25, 0.125];
            half[axis] = bad;
            let half_extents = v(half[0], half[1], half[2]);
            out.push((
                format!("a box's half extent {axis} = {label}"),
                ShapeKind::Box { half_extents },
            ));
        }
        out.push((
            format!("a capsule's radius = {label}"),
            ShapeKind::Capsule {
                half_height: 0.5,
                radius: bad,
            },
        ));
        if bad != 0.0 {
            out.push((
                format!("a capsule's half height = {label}"),
                ShapeKind::Capsule {
                    half_height: bad,
                    radius: 0.25,
                },
            ));
        }
    }
    out
}

fn bad_materials() -> Vec<(&'static str, Material)> {
    vec![
        (
            "negative static friction",
            scenes::material(-0.25, 0.0, 0.25),
        ),
        (
            "negative kinetic friction",
            scenes::material(0.75, -0.25, 0.25),
        ),
        (
            "kinetic friction above static friction",
            scenes::material(0.5, 0.75, 0.25),
        ),
        // Restitution is a number from 0 to 1 (the user's order of 2026-12-09, D-034;
        // ACCEPTANCE.md AT-08-07 has "restitution at most 1"). Review finding m9.
        ("restitution below 0", scenes::material(0.75, 0.5, -0.25)),
        ("restitution above 1", scenes::material(0.75, 0.5, 1.25)),
    ]
}

/// 65 points of which each one is a corner of their convex hull: they lie on the bowl
/// `z = (x^2 + y^2) / 2`, 13 by 5 of them, 0.25 m apart. Every coordinate is exact in
/// `f32`. Between two neighbours the bowl is 7.8 mm below the straight line, so no honest
/// hull builder can take a point for part of a face.
fn bowl_points() -> Vec<Vec3> {
    (0..65)
        .map(|k| {
            let (x, y) = (0.25 * (k % 13) as f32 - 1.5, 0.25 * (k / 13) as f32 - 0.5);
            v(x, y, 0.5 * (x * x + y * y))
        })
        .collect()
}

/// 133 points whose hull has 8 corners: 125 points well inside the box of `corners` (a grid
/// that stays 0.125 m or more from every face), and after them the 8 corners. Every
/// coordinate is exact in `f32`. The points inside come first, so a builder that reads only
/// the first 64 points gets a hull of an eighth of the volume.
fn dense_box_points(corners: &[Vec3]) -> Vec<Vec3> {
    let mut points: Vec<Vec3> = (0..125)
        .map(|k| {
            v(
                0.25 + 0.125 * (k % 5) as f32,
                0.25 + 0.125 * ((k / 5) % 5) as f32,
                0.125 + 0.0625 * (k / 25) as f32,
            )
        })
        .collect();
    points.extend_from_slice(corners);
    points
}

/// 128 points whose hull has 64 corners: the first 64 points of the bowl, each a corner,
/// and before them 64 points inside their hull, each a corner moved half of the way to
/// the mean of the 64 corners. The one nearest to the surface is 0.238 m inside the hull
/// (computed once, outside the tests, from each of the 712 planes through three corners
/// that have every other corner on one side), so no honest hull builder can take an inner
/// point for a corner.
fn bowl_with_inner_points() -> Vec<Vec3> {
    let corners = &bowl_points()[..64];
    let mean = |pick: fn(&Vec3) -> f32| corners.iter().map(pick).sum::<f32>() / 64.0;
    let (cx, cy, cz) = (mean(|p| p.x), mean(|p| p.y), mean(|p| p.z));
    let mut points: Vec<Vec3> = corners
        .iter()
        .map(|p| v(0.5 * (p.x + cx), 0.5 * (p.y + cy), 0.5 * (p.z + cz)))
        .collect();
    points.extend_from_slice(corners);
    points
}

/// Point sets that have no convex hull with a volume, or too many corners. Review finding
/// m9; `MATH.md` 4.3 ("Negative or zero volume is an error"), `ARCHITECTURE.md` 8 ("hull
/// vertices (64)"). The sets in a plane and on a line are tilted against the axes, so a
/// check of the bounding box alone does not find them; their coordinates are small
/// multiples of 1/8, so the volume is zero exactly and not by rounding.
fn bad_hulls(corners: &[Vec3]) -> Vec<(String, Vec<Vec3>)> {
    let mut out: Vec<(String, Vec<Vec3>)> = (0..4)
        .map(|n| (format!("{n} points"), corners[..n].to_vec()))
        .collect();
    out.push((
        "65 points, each a corner of their hull".into(),
        bowl_points(),
    ));
    out.push((
        "8 different points in one plane".into(),
        (0..8)
            .map(|k| {
                let (x, y) = (0.25 * k as f32, 0.125 * (k * k) as f32);
                v(x, y, x + 2.0 * y)
            })
            .collect(),
    ));
    out.push((
        "5 different points on one line".into(),
        (0..5)
            .map(|k| v(0.25 * k as f32, 0.5 * k as f32, -0.25 * k as f32))
            .collect(),
    ));
    out.push(("8 points at one place".into(), vec![v(0.5, 0.25, -1.0); 8]));
    out.push((
        "3 different points, each of them twice".into(),
        (0..6).map(|k| corners[k % 3]).collect(),
    ));
    out
}

// Catches: a NaN or an infinity stored silently, a setter that validates after it has
// written, a zero or a long quaternion normalised into something, a mass that is not
// positive, friction that is negative or larger moving than at rest, restitution outside
// 0 to 1, a hull asset with no volume or with more corners than the format has room for,
// a capacity above the format's limit, and a call that refuses valid arguments too: among
// them a hull builder that counts the points it is given instead of the corners of their
// hull, or that reads only the first 64 of them.
#[test]
fn at_03_12_bad_numbers_are_refused() {
    for seed in seeds() {
        for rate in scenes::DEFAULT_RATES_HZ {
            let mut scene = StateScene::new(seed, REFUSAL_BODIES, rate);
            for _ in 0..REFUSAL_TICKS {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            let world = &mut scene.world;
            let body = world
                .create_body(&good_body())
                .expect("create_body with valid arguments");
            let shape = world
                .create_shape(body, &good_shape())
                .expect("create_shape with valid arguments");
            let mut count = 0;

            // create_body
            let mut pokes = vector::<BodyDesc>("position", |d| &mut d.position);
            pokes.extend(rotation::<BodyDesc>("rotation", |d| &mut d.rotation));
            pokes.extend(vector::<BodyDesc>("linear_velocity", |d| {
                &mut d.linear_velocity
            }));
            pokes.extend(vector::<BodyDesc>("angular_velocity", |d| {
                &mut d.angular_velocity
            }));
            pokes.extend(scalar::<BodyDesc>("gravity_scale", |d, x| {
                d.gravity_scale = x
            }));
            pokes.extend(scalar::<BodyDesc>("linear_damping", |d, x| {
                d.linear_damping = x
            }));
            pokes.extend(scalar::<BodyDesc>("angular_damping", |d, x| {
                d.angular_damping = x
            }));
            let out_of_range = [
                (
                    "a zero quaternion",
                    BodyDesc {
                        rotation: ZERO_QUAT,
                        ..good_body()
                    },
                ),
                (
                    "a quaternion of length 2",
                    BodyDesc {
                        rotation: LONG_QUAT,
                        ..good_body()
                    },
                ),
                (
                    "negative linear damping",
                    BodyDesc {
                        linear_damping: -1.0,
                        ..good_body()
                    },
                ),
                (
                    "negative angular damping",
                    BodyDesc {
                        angular_damping: -1.0,
                        ..good_body()
                    },
                ),
            ];
            count += check_call(
                world,
                "create_body",
                &good_body(),
                &pokes,
                &out_of_range,
                &|w, d| w.create_body(d).map(|_| ()),
            );

            // create_shape
            let mut pokes = vector::<ShapeDesc>("local_position", |d| &mut d.local_position);
            pokes.extend(rotation::<ShapeDesc>("local_rotation", |d| {
                &mut d.local_rotation
            }));
            pokes.extend(scalar::<ShapeDesc>("density", |d, x| d.density = x));
            pokes.extend(scalar::<ShapeDesc>("static_friction", |d, x| {
                d.material.static_friction = x
            }));
            pokes.extend(scalar::<ShapeDesc>("kinetic_friction", |d, x| {
                d.material.kinetic_friction = x
            }));
            pokes.extend(scalar::<ShapeDesc>("restitution", |d, x| {
                d.material.restitution = x
            }));
            let kinds = bad_shape_kinds();
            let mut out_of_range: Vec<(&str, ShapeDesc)> = kinds
                .iter()
                .map(|(label, kind)| {
                    (
                        label.as_str(),
                        ShapeDesc {
                            kind: *kind,
                            ..good_shape()
                        },
                    )
                })
                .collect();
            out_of_range.extend([
                (
                    "a zero quaternion",
                    ShapeDesc {
                        local_rotation: ZERO_QUAT,
                        ..good_shape()
                    },
                ),
                (
                    "a quaternion of length 2",
                    ShapeDesc {
                        local_rotation: LONG_QUAT,
                        ..good_shape()
                    },
                ),
                (
                    "negative density (negative mass)",
                    ShapeDesc {
                        density: -1000.0,
                        ..good_shape()
                    },
                ),
                (
                    "zero density (no mass)",
                    ShapeDesc {
                        density: 0.0,
                        ..good_shape()
                    },
                ),
            ]);
            for (label, material) in bad_materials() {
                out_of_range.push((
                    label,
                    ShapeDesc {
                        material,
                        ..good_shape()
                    },
                ));
            }
            count += check_call(
                world,
                "create_shape",
                &good_shape(),
                &pokes,
                &out_of_range,
                &|w, d| w.create_shape(body, d).map(|_| ()),
            );

            // set_body_state
            let state = world.body_state(body).expect("body_state");
            let mut pokes = vector::<BodyState>("position", |s| &mut s.position);
            pokes.extend(rotation::<BodyState>("rotation", |s| &mut s.rotation));
            pokes.extend(vector::<BodyState>("linear_velocity", |s| {
                &mut s.linear_velocity
            }));
            pokes.extend(vector::<BodyState>("angular_velocity", |s| {
                &mut s.angular_velocity
            }));
            let out_of_range = [
                (
                    "a zero quaternion",
                    BodyState {
                        rotation: ZERO_QUAT,
                        ..state
                    },
                ),
                (
                    "a quaternion of length 2",
                    BodyState {
                        rotation: LONG_QUAT,
                        ..state
                    },
                ),
            ];
            for mode in [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto] {
                count += check_call(
                    world,
                    "set_body_state",
                    &state,
                    &pokes,
                    &out_of_range,
                    &|w, s| w.set_body_state(body, s, mode),
                );
            }

            // apply_force, apply_impulse, apply_torque
            let push = Pair {
                a: v(1.0, 2.0, 3.0),
                b: v(0.5, 0.25, -0.5),
            };
            let mut pokes = vector::<Pair>("the vector", |p| &mut p.a);
            pokes.extend(vector::<Pair>("the point", |p| &mut p.b));
            count += check_call(world, "apply_force", &push, &pokes, &[], &|w, p| {
                w.apply_force(body, p.a, p.b)
            });
            count += check_call(world, "apply_impulse", &push, &pokes, &[], &|w, p| {
                w.apply_impulse(body, p.a, p.b)
            });
            count += check_call(world, "apply_torque", &push, &pokes[..3], &[], &|w, p| {
                w.apply_torque(body, p.a)
            });

            // set_gravity_scale, set_damping
            let numbers = Pair {
                a: v(0.5, 0.25, 0.0),
                b: v(0.0, 0.0, 0.0),
            };
            let pokes = scalar::<Pair>("the scale", |p, x| p.a.x = x);
            count += check_call(
                world,
                "set_gravity_scale",
                &numbers,
                &pokes,
                &[],
                &|w, p| w.set_gravity_scale(body, p.a.x),
            );
            let mut pokes = scalar::<Pair>("linear damping", |p, x| p.a.x = x);
            pokes.extend(scalar::<Pair>("angular damping", |p, x| p.a.y = x));
            let out_of_range = [
                (
                    "negative linear damping",
                    Pair {
                        a: v(-1.0, 0.25, 0.0),
                        ..numbers
                    },
                ),
                (
                    "negative angular damping",
                    Pair {
                        a: v(0.5, -1.0, 0.0),
                        ..numbers
                    },
                ),
            ];
            count += check_call(
                world,
                "set_damping",
                &numbers,
                &pokes,
                &out_of_range,
                &|w, p| w.set_damping(body, p.a.x, p.a.y),
            );

            // set_shape_material
            let material = scenes::material(0.75, 0.5, 0.25);
            let mut pokes = scalar::<Material>("static_friction", |m, x| m.static_friction = x);
            pokes.extend(scalar::<Material>("kinetic_friction", |m, x| {
                m.kinetic_friction = x
            }));
            pokes.extend(scalar::<Material>("restitution", |m, x| m.restitution = x));
            count += check_call(
                world,
                "set_shape_material",
                &material,
                &pokes,
                &bad_materials(),
                &|w, m| w.set_shape_material(shape, m),
            );
            // The two ends of the range of restitution are inside it.
            for end in [0.0, 1.0] {
                assert_eq!(
                    world.set_shape_material(shape, &scenes::material(0.75, 0.5, end)),
                    Ok(()),
                    "set_shape_material refuses a restitution of {end}"
                );
            }

            // register_hull: one coordinate of one point in turn.
            let corners: Vec<Vec3> = (0..8)
                .map(|k| {
                    v(
                        (k & 1) as f32,
                        ((k >> 1) & 1) as f32,
                        ((k >> 2) & 1) as f32 * 0.5,
                    )
                })
                .collect();
            for (label, bad) in NON_FINITE {
                for axis in 0..3 {
                    let mut points = corners.clone();
                    match axis {
                        0 => points[5].x = bad,
                        1 => points[5].y = bad,
                        _ => points[5].z = bad,
                    }
                    refused(
                        world,
                        &format!("register_hull with coordinate {axis} of a point = {label}"),
                        &|w| w.register_hull(77, &points).map(|_| ()),
                    );
                    count += 1;
                }
            }
            // register_hull: point sets with no hull, and one corner too many.
            for (label, points) in bad_hulls(&corners) {
                refused(world, &format!("register_hull with {label}"), &|w| {
                    w.register_hull(77, &points).map(|_| ())
                });
                count += 1;
            }
            world
                .register_hull(77, &corners)
                .expect("register_hull with valid points");
            // 64 corners are the most a hull can have, and they are taken.
            world
                .register_hull(78, &bowl_points()[..64])
                .expect("register_hull with 64 points, each a corner of their hull");

            // World::new: there is no world whose state could change.
            let config = scenes::config(
                scenes::tick_nanos(rate),
                None,
                [0.0, -9.81, 0.0],
                scene.caps,
            );
            let mut bad_configs: Vec<(String, WorldConfig)> = Vec::new();
            // More bodies or shapes than the formats have room for (ARCHITECTURE.md 8:
            // 2^24 of each; "InvalidArgument; nothing changes and nothing is allocated").
            // 2^24 itself is not tried: such a world would take gigabytes.
            for over in [(1u32 << 24) + 1, u32::MAX] {
                bad_configs.push((
                    format!("room for {over} bodies"),
                    WorldConfig {
                        capacities: Capacities {
                            bodies: over,
                            ..scene.caps
                        },
                        ..config
                    },
                ));
                bad_configs.push((
                    format!("room for {over} shapes"),
                    WorldConfig {
                        capacities: Capacities {
                            shapes: over,
                            ..scene.caps
                        },
                        ..config
                    },
                ));
            }
            for (label, bad) in NON_FINITE {
                for (axis, gravity) in [v(bad, -9.81, 0.0), v(0.0, bad, 0.0), v(0.0, -9.81, bad)]
                    .into_iter()
                    .enumerate()
                {
                    bad_configs.push((
                        format!("gravity component {axis} = {label}"),
                        WorldConfig { gravity, ..config },
                    ));
                }
            }
            bad_configs.push((
                "a tick of 0 ns".into(),
                WorldConfig {
                    tick_nanos: 0,
                    ..config
                },
            ));
            bad_configs.push((
                "0 substeps".into(),
                WorldConfig {
                    substeps: 0,
                    ..config
                },
            ));
            for (label, bad) in &bad_configs {
                assert_eq!(
                    World::new(bad).err(),
                    Some(PhysError::InvalidArgument),
                    "World::new with {label}: not refused as an invalid argument"
                );
                count += 1;
            }
            assert!(
                World::new(&config).is_ok(),
                "World::new refuses a valid configuration"
            );

            // Capacities of zero are valid: a world with no hull assets needs no room for
            // them, and the same holds for bodies and shapes. [PROPOSED in the plan fix
            // run, D-034: no document said.] The first create call then says what is
            // missing, and nothing changes (ARCHITECTURE.md 8, first row).
            let mut empty = World::new(&WorldConfig {
                capacities: scenes::capacities(0, 0, 0),
                ..config
            })
            .expect("World::new refuses capacities of zero");
            let hash = scenes::hash_of(&empty);
            assert_eq!(
                empty.create_body(&good_body()).err(),
                Some(PhysError::CapacityExceeded {
                    kind: CapacityKind::Bodies,
                    needed: 1
                }),
                "create_body in a world with room for no body"
            );
            assert_eq!(
                empty.register_hull(77, &corners).err(),
                Some(PhysError::CapacityExceeded {
                    kind: CapacityKind::Assets,
                    needed: 1
                }),
                "register_hull in a world with room for no asset"
            );
            assert_eq!(
                scenes::hash_of(&empty),
                hash,
                "a create call that found no room changed the state"
            );
            let mut one = World::new(&WorldConfig {
                capacities: scenes::capacities(1, 0, 0),
                ..config
            })
            .expect("World::new refuses room for one body and no shape");
            let lone = one
                .create_body(&good_body())
                .expect("create_body in a world with room for one body");
            let hash = scenes::hash_of(&one);
            assert_eq!(
                one.create_shape(lone, &good_shape()).err(),
                Some(PhysError::CapacityExceeded {
                    kind: CapacityKind::Shapes,
                    needed: 1
                }),
                "create_shape in a world with room for no shape"
            );
            assert!(
                matches!(
                    one.create_body(&good_body()),
                    Err(PhysError::CapacityExceeded {
                        kind: CapacityKind::Bodies,
                        ..
                    })
                ),
                "a second body in a world with room for one"
            );
            assert_eq!(
                scenes::hash_of(&one),
                hash,
                "a create call that found no room changed the state"
            );

            // The 64 is counted on the corners of the hull, not on the points given (the
            // user's decision of 2026-12-10, D-035: "count corners. A game developer passes
            // a mesh's vertices, so counting input points would refuse most real meshes").
            // 133 points whose hull has 8 corners and 128 points whose hull has 64 corners
            // are taken. The scene's own world has room for no more assets, so they go
            // into a new one.
            let mut dense = World::new(&WorldConfig {
                capacities: scenes::capacities(1, 1, 2),
                ..config
            })
            .expect("World::new refuses room for one body, one shape and two assets");
            dense
                .register_hull(77, &dense_box_points(&corners))
                .expect("register_hull with 133 points whose hull has 8 corners");
            dense
                .register_hull(78, &bowl_with_inner_points())
                .expect("register_hull with 128 points whose hull has 64 corners");
            // And the asset is the hull of all of the points. `corners` are the corners of
            // the box from the origin to (1, 1, 0.5): its half sides are (0.5, 0.5, 0.25),
            // and so is its centre.
            let half = [0.5, 0.5, 0.25];
            let mut hull_shape = good_shape();
            hull_shape.kind = ShapeKind::Hull { asset: 77 };
            hull_shape.local_position = v(0.0, 0.0, 0.0);
            hull_shape.local_rotation = Quat::IDENTITY;
            let boxed = dense
                .create_body(&good_body())
                .expect("create_body with valid arguments");
            dense
                .create_shape(boxed, &hull_shape)
                .expect("create_shape with the hull of 133 points");
            let want = mass::principal(&mass::Props {
                center: half,
                ..mass::box_props(half, f64::from(hull_shape.density))
            });
            if let Err(why) = mass::compare(
                &scenes::reported(&dense, boxed),
                &want,
                DENSE_HULL_REL,
                norm(half),
                None,
            ) {
                panic!(
                    "the hull of 133 points, 8 of them the corners of a box, is not that box: {why}; seed {seed:#x}"
                );
            }

            println!(
                "AT-03-12: seed {seed:#x}, {rate} Hz: {count} bad calls refused, state and hash unchanged"
            );
        }
    }
}

/// The tick rates and substep counts of `at_03_12_non_finite_state_poisons_the_world`:
/// the four rates of AT-03-01 (the rates a Phase 3 test steps at), each with the engine's
/// default substep count and with 1, 2, 4 and 8. The image of the test must poison the
/// world in its first step at every one of them (the user's decision of 2026-12-10,
/// `docs/DECISIONS.md` D-036, finding M3 of the second test review).
const POISON_RATES_HZ: [u32; 4] = [30, 60, 120, 240];
const POISON_SUBSTEPS: [Option<u32>; 5] = [None, Some(1), Some(2), Some(4), Some(8)];
/// D-016's working range: a body this near the origin is inside every world bound a later
/// phase may enforce (`docs/STATUS.md`, Phase 4).
const WORKING_RANGE_M: f64 = 4.0e3;
/// The image of the test: the body's centre of mass at the origin, its velocity
/// `(0, -f32::MAX, 0)` and its gravity scale `f32::MAX`. Every number is finite, so the
/// loader takes it (`NETCODE.md` 6).
const POISON_VELOCITY_Y: f32 = -f32::MAX;
const POISON_GRAVITY_SCALE: f32 = f32::MAX;

/// What the first kick of `MATH.md` 3.1, `v' = v + h (g s)`, makes of a velocity, written
/// in every order of `f32` operations an engine may use, and once in `f64` rounded at the
/// end (`docs/DECISIONS.md` D-033). No engine is involved.
fn first_kick(v: f32, h: f32, g: f32, s: f32) -> [f32; 4] {
    [
        v + h * (g * s),
        v + (h * g) * s,
        v + (h * s) * g,
        (f64::from(v) + f64::from(h) * (f64::from(g) * f64::from(s))) as f32,
    ]
}

/// The model of the test's image, run before the engine is called: at every rate and
/// substep count the first kick leaves no finite velocity, in every order of operations,
/// while the body has not moved yet. The exact sum lies past the largest `f32` by far
/// more than half a gap, so no rounding brings it back.
///
/// The control is the image this test used before (a huge velocity and nothing else),
/// with the body at the origin: its velocity and its position stay finite in the first
/// tick, which is why a velocity alone is not enough inside the working range.
fn check_poison_model(rate: u32, substeps: u32) {
    let h = scenes::expected_h(scenes::tick_nanos(rate), substeps);
    let g = scenes::STATE_GRAVITY[1] as f32;
    assert!(
        scenes::STATE_GRAVITY[0] == 0.0 && scenes::STATE_GRAVITY[2] == 0.0 && g < 0.0,
        "the model takes the gravity of the state world to point down the Y axis"
    );
    for (order, v) in first_kick(POISON_VELOCITY_Y, h, g, POISON_GRAVITY_SCALE)
        .into_iter()
        .enumerate()
    {
        assert!(
            !v.is_finite(),
            "model: at {rate} Hz with {substeps} substeps the first kick leaves the finite velocity {v:e} \
             (order of operations {order})"
        );
    }
    let exact = f64::from(POISON_VELOCITY_Y)
        + f64::from(h) * f64::from(g) * f64::from(POISON_GRAVITY_SCALE);
    // The largest f32 is 2^128 - 2^104; a sum at or past 2^128 - 2^103 rounds to infinity.
    let rounds_to_infinity = (2.0f64).powi(128) - (2.0f64).powi(103);
    assert!(
        -exact >= rounds_to_infinity * (1.0 + 1.0e-3),
        "model: at {rate} Hz with {substeps} substeps the exact first kick is {exact:e}, not past the largest f32 by a clear margin"
    );
    // The control: the same body with a gravity scale of 1.
    for v in first_kick(POISON_VELOCITY_Y, h, g, 1.0) {
        let mut y = 0.0f32;
        for _ in 0..substeps {
            y += h * v;
        }
        assert!(
            v.is_finite() && y.is_finite(),
            "N-oracle: at {rate} Hz with {substeps} substeps a huge velocity alone poisons a body at the origin \
             in one tick (velocity {v:e}, position {y:e}); the control no longer shows why the gravity scale is needed"
        );
    }
}

// Catches: a loader that takes NaN or infinity; a step that carries on with a non-finite
// state; a poisoned world that still steps, takes commands or gives a hash (a NaN in the
// hash); a restore that does not bring the world back.
//
// The image that poisons the world keeps the body at the origin (second test review,
// finding M3; the user's decision of 2026-12-10, D-036). The first image of this test put
// the body at the largest `f32`, which a world bound refuses: the test would have had to
// be unlocked in the phase that adds the bound. This one holds with a bound: the velocity
// stops being finite in the first kick, before the body has moved.
#[test]
fn at_03_12_non_finite_state_poisons_the_world() {
    const TAG: u64 = 0x0312_0BAD_F10A_7000;
    // The models first, for every rate and every substep count named here; then the
    // engine's default count, which is the first thing asked of the engine.
    for rate in POISON_RATES_HZ {
        for substeps in POISON_SUBSTEPS.into_iter().flatten() {
            check_poison_model(rate, substeps);
        }
    }
    let default_substeps = scenes::default_substeps();
    for rate in POISON_RATES_HZ {
        check_poison_model(rate, default_substeps);
    }
    for seed in seeds() {
        for (rate, substeps) in POISON_RATES_HZ
            .into_iter()
            .flat_map(|rate| POISON_SUBSTEPS.map(|substeps| (rate, substeps)))
        {
            let at_step = format!("{rate} Hz, substeps {substeps:?}, seed {seed:#x}");
            let mut scene = StateScene::with_substeps(seed, 8, rate, substeps);
            let desc = BodyDesc {
                body_type: BodyType::Dynamic,
                user_tag: TAG,
                ..BodyDesc::default()
            };
            let body = scene.world.create_body(&desc).expect("create_body");
            scene
                .world
                .create_shape(body, &good_shape())
                .expect("create_shape");
            for _ in 0..5 {
                scene.inputs();
                scenes::plain_step(&mut scene.world);
            }
            let sane = scenes::image_of(&scene.world);
            let fields = image::walk(&sane, phys_world::image_schema())
                .unwrap_or_else(|why| panic!("the schema does not describe the image: {why}"));
            let record = fields
                .iter()
                .find(|f| {
                    f.part == "bodies"
                        && f.name == "user_tag"
                        && image::read_u64(&sane, f.at) == TAG
                })
                .expect("the tagged body is not in the image")
                .record;
            let at = |name: &str| {
                fields
                    .iter()
                    .find(|f| f.part == "bodies" && f.record == record && f.name == name)
                    .unwrap_or_else(|| panic!("no field bodies.{name}"))
                    .at
            };

            // The loader refuses what is not finite (NETCODE.md 6, "Every float is finite").
            for (label, bad) in NON_FINITE {
                let mut bytes = sane.clone();
                image::write_f32(&mut bytes, at("linear_velocity"), bad);
                let loaded = World::read_image(&bytes, &scene.assets, &scene.caps);
                assert!(
                    matches!(loaded, Err(PhysError::BadImage { .. })),
                    "an image with a velocity of {label} was not refused as a bad image; {at_step}"
                );
            }

            // A huge and finite state is not the loader's to judge. The body's centre of
            // mass is at the origin, it moves down at the largest f32, and its gravity
            // scale is the largest f32: the first kick of the first substep takes the
            // velocity past the largest f32 (`check_poison_model`).
            let mut bytes = sane.clone();
            for (i, y) in [0.0, POISON_VELOCITY_Y, 0.0].into_iter().enumerate() {
                image::write_f32(&mut bytes, at("position") + 4 * i, 0.0);
                image::write_f32(&mut bytes, at("linear_velocity") + 4 * i, y);
            }
            image::write_f32(&mut bytes, at("gravity_scale"), POISON_GRAVITY_SCALE);
            let mut world = World::read_image(&bytes, &scene.assets, &scene.caps)
                .unwrap_or_else(|e| panic!("an image with a huge and finite velocity and gravity scale, the body at the origin, was refused with {e:?}; {at_step}"));
            let loaded = world
                .body_state(body)
                .expect("body_state of the loaded body");
            let origin = norm(scenes::v3(loaded.position));
            assert!(
                origin <= WORKING_RANGE_M,
                "the loaded body's origin is {origin} m from the world's; the image puts its centre of mass at \
                 the origin; {at_step}"
            );
            assert_eq!(
                loaded.linear_velocity.y.to_bits(),
                POISON_VELOCITY_Y.to_bits(),
                "the loaded body does not have the velocity of the image; {at_step}"
            );
            let loaded_hash = scenes::hash_of(&world);
            let mut snapshot = RollbackSnapshot::new();
            world
                .save_rollback(&mut snapshot)
                .expect("save_rollback of a healthy world");

            assert_eq!(
                world.step().err(),
                Some(PhysError::NonFinite),
                "the first step of a body at the origin with a velocity of -f32::MAX and a gravity scale of \
                 f32::MAX; {at_step}"
            );
            assert_eq!(
                world.step().err(),
                Some(PhysError::WorldPoisoned),
                "a poisoned world stepped again"
            );
            assert_eq!(
                world.state_hash(),
                Err(PhysError::WorldPoisoned),
                "a poisoned world gave a hash"
            );
            assert_eq!(
                world.set_gravity_scale(body, 1.0),
                Err(PhysError::WorldPoisoned),
                "a poisoned world took a setter"
            );
            assert_eq!(
                world.create_body(&BodyDesc::default()).err(),
                Some(PhysError::WorldPoisoned),
                "a poisoned world took a create call"
            );

            world
                .restore_rollback(&snapshot)
                .expect("a poisoned world refuses the restore");
            assert_eq!(
                world.state_hash(),
                Ok(loaded_hash),
                "after the restore the hash is not the saved one"
            );
            // Restored means usable: the same state steps into the same wall, and the
            // error is NonFinite again, not WorldPoisoned.
            assert_eq!(
                world.step().err(),
                Some(PhysError::NonFinite),
                "after the restore the world is still poisoned"
            );
        }
    }
}
