//! AT-05-02, the part that runs without Unity (gate item G5.2; `docs/spec/ACCEPTANCE.md`
//! section 3, Phase 5; `docs/spec/FFI.md` 1 to 5; `docs/phases/phase-05/PLAN.md` section 4):
//! bad handles, a forced panic, bad arguments, full buffers, two calls at once. All of it
//! through the C interface, with the structs of `support/p05_abi.rs`.
//!
//! The same calls from C# in the Unity editor are in
//! `integrations/unity/com.physics-engine.unity/Tests/`.
//!
//! Tolerance: none. "Reason: a crash or a wrong code is a failure outright."

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p05::abi::{self, *};
use p05::child;
use std::ptr::{null, null_mut};

/// AT-05-02: "1e4 random 64-bit values".
const RANDOM_HANDLES: usize = 10_000;
/// The most worlds that live at once (PLAN.md section 4).
const MAX_WORLDS: usize = 64;

// ---------------------------------------------------------------- handles

/// Two worlds in one process, with living and dead handles of every kind.
struct Pair {
    world: [u64; 2],
    bodies: [Vec<u64>; 2],
    shapes: [Vec<u64>; 2],
    /// A world destroyed before these two were made, and a body and a shape of it.
    gone: [u64; 3],
    /// Destroyed in living worlds; some of their slots hold a new body or shape.
    dead_bodies: [Vec<u64>; 2],
    dead_shapes: [Vec<u64>; 2],
}

fn pair(rng: &mut Rng) -> Pair {
    let old = world(&world_desc(UNITY));
    let old_body = body(old, &body_desc());
    let old_shape = shape(old, old_body, &shape_desc());
    destroy(old);
    let worlds = [world(&world_desc(UNITY)), world(&world_desc(ENGINE))];
    let mut made = Pair {
        world: worlds,
        bodies: Default::default(),
        shapes: Default::default(),
        gone: [old, old_body, old_shape],
        dead_bodies: Default::default(),
        dead_shapes: Default::default(),
    };
    for (w, &world) in worlds.iter().enumerate() {
        for k in 0..8 {
            let desc = BodyDesc {
                position: [4.0 * k as f32, 0.0, 0.0],
                ..body_desc()
            };
            let b = body(world, &desc);
            made.bodies[w].push(b);
            made.shapes[w].push(shape(world, b, &shape_desc()));
        }
        // Three bodies die, with their shapes; one shape dies alone; two slots live again.
        for _ in 0..3 {
            let k = rng.int(1, made.bodies[w].len() as i64 - 1) as usize;
            let (b, s) = (made.bodies[w].remove(k), made.shapes[w].remove(k));
            // SAFETY: a handle may be any number.
            assert_eq!(unsafe { phys_body_destroy(world, b) }, OK, "a living body");
            made.dead_bodies[w].push(b);
            made.dead_shapes[w].push(s);
        }
        let s = made.shapes[w].pop().expect("five shapes are left");
        // SAFETY: a handle may be any number.
        assert_eq!(
            unsafe { phys_shape_destroy(world, s) },
            OK,
            "a living shape"
        );
        made.dead_shapes[w].push(s);
        for _ in 0..2 {
            let b = body(world, &body_desc());
            made.shapes[w].push(shape(world, b, &shape_desc()));
            made.bodies[w].push(b);
        }
    }
    made
}

/// Every call that takes a world, with `world` in that place and everything else good. The
/// handles `body` and `shape` are living ones of some world.
fn calls_with_world(world: u64, body: u64, shape: u64) -> Vec<(&'static str, u32)> {
    let (mut handle, mut hash, mut count) = (0u64, 0u64, 0u32);
    let mut report = step_report();
    let mut detail = error_detail();
    let mut out = [NO_STATE; 16];
    // SAFETY: every pointer is to a living value of the declared type; a handle may be any
    // number.
    let statuses = unsafe {
        vec![
            ("phys_world_step", phys_world_step(world, &mut report)),
            (
                "phys_world_state_hash",
                phys_world_state_hash(world, &mut hash),
            ),
            (
                "phys_world_last_error",
                phys_world_last_error(world, &mut detail),
            ),
            (
                "phys_body_create",
                phys_body_create(world, &body_desc(), &mut handle),
            ),
            ("phys_body_destroy", phys_body_destroy(world, body)),
            ("phys_body_set_mass", phys_body_set_mass(world, body, 1.0)),
            (
                "phys_body_apply_impulse",
                push(world, body, [1.0, 2.0, 3.0], [0.5; 3]),
            ),
            (
                "phys_shape_create",
                phys_shape_create(world, body, &shape_desc(), &mut handle),
            ),
            ("phys_shape_destroy", phys_shape_destroy(world, shape)),
            (
                "phys_bodies_copy_states",
                phys_bodies_copy_states(world, out.as_mut_ptr(), 16, 64, &mut count),
            ),
            ("phys_debug_force_panic", phys_debug_force_panic(world)),
            ("phys_world_destroy", phys_world_destroy(world)),
        ]
    };
    assert_eq!(
        (handle, hash, count),
        (0, 0, 0),
        "a call with the world {world:#x}, which is none, wrote to an out-pointer"
    );
    statuses
}

/// Every call that takes a body.
fn calls_with_body(world: u64, body: u64) -> Vec<(&'static str, u32)> {
    let mut handle = 0u64;
    // SAFETY: as above.
    let statuses = unsafe {
        vec![
            ("phys_body_set_mass", phys_body_set_mass(world, body, 1.0)),
            (
                "phys_body_apply_impulse",
                push(world, body, [1.0, 2.0, 3.0], [0.5; 3]),
            ),
            (
                "phys_shape_create",
                phys_shape_create(world, body, &shape_desc(), &mut handle),
            ),
            ("phys_body_destroy", phys_body_destroy(world, body)),
        ]
    };
    assert_eq!(handle, 0, "phys_shape_create on no body wrote a handle");
    statuses
}

/// Every call that takes a shape.
fn calls_with_shape(world: u64, shape: u64) -> Vec<(&'static str, u32)> {
    // SAFETY: as above.
    vec![("phys_shape_destroy", unsafe {
        phys_shape_destroy(world, shape)
    })]
}

fn all_refused(statuses: &[(&'static str, u32)], what: &str, handle: u64) {
    for (name, status) in statuses {
        assert_eq!(
            *status, INVALID_HANDLE,
            "{name} with {what}, {handle:#018x}, must be InvalidHandle"
        );
    }
}

/// A random 64-bit value: any number at all, or one that looks like a handle: a small
/// generation, any 8 bits above the index, a small index.
fn random_handle(rng: &mut Rng, k: usize) -> u64 {
    if k.is_multiple_of(2) {
        rng.next_u64()
    } else {
        ((rng.int(0, 3) as u64) << 32) | ((rng.int(0, 255) as u64) << 24) | rng.int(0, 20) as u64
    }
}

// Catches: an index used without a check; a generation that is not compared (a destroyed body
// whose slot lives again); a handle that says neither which kind of thing nor which world it
// names, so that a shape is taken for a body and a body of one world for a body of another;
// a pointer given out as a handle (a random number then crashes the process); a refused call
// that changes a world or writes a result.
// Negative checks (N-oracle): the engine's own handles, generation and index only, are the
// same number for the first body and the first shape and in two worlds, so a library that
// passed them on would accept the wrong ones; and each call accepts the right handle.
// It runs in a child of this test for two reasons: the worlds belong to the process, so a
// random number could name a living world of a test that runs beside this one and destroy it;
// and a crash is then a failure of this test and not the end of the others.
#[test]
fn at_05_02_bad_handles() {
    const NAME: &str = "at_05_02_bad_handles";
    if child::part().is_some() {
        bad_handles();
        child::done();
        return;
    }
    let ended = child::run(NAME, "handles");
    assert!(
        ended.finished,
        "the process that gives bad handles did not get to its end: {}",
        ended.told
    );
}

fn bad_handles() {
    // The collision that the C handles must not have.
    let first = || {
        let mut world = base::new_world(&base::config(
            base::tick_nanos(60),
            None,
            [0.0; 3],
            base::capacities(4, 4, 1),
        ));
        let body = world
            .create_body(&phys_world::BodyDesc::default())
            .expect("create_body refused a valid body");
        let shape = world
            .create_shape(body, &base::default_shape())
            .expect("create_shape refused a valid shape");
        (
            (body.generation(), body.index()),
            (shape.generation(), shape.index()),
        )
    };
    let (one, two) = (first(), first());
    assert!(
        one.0 == one.1 && one == two,
        "N-oracle: the first handles of two worlds differ ({one:?}, {two:?}), so this test \
         holds no pair of handles that a plain library would mix up"
    );

    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0502);
        let made = pair(&mut rng);
        let living: Vec<u64> = (made.world.iter())
            .chain(made.bodies.iter().flatten())
            .chain(made.shapes.iter().flatten())
            .copied()
            .collect();
        let mut sorted = living.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            living.len(),
            "seed {seed:#x}: two living things of two worlds have the same handle"
        );
        let before = made.world.map(hash);
        let same = |what: &str| {
            assert_eq!(
                made.world.map(hash),
                before,
                "seed {seed:#x}: a call with {what} changed a world"
            );
        };

        for w in 0..2 {
            let (world, other) = (made.world[w], 1 - w);
            let (good_body, good_shape) = (made.bodies[w][0], made.shapes[w][0]);
            let no_world: Vec<(&str, u64)> = [
                ("null in place of a world", 0),
                ("a destroyed world", made.gone[0]),
                ("a body in place of a world", good_body),
                ("a shape in place of a world", good_shape),
            ]
            .to_vec();
            for (what, bad) in no_world {
                all_refused(&calls_with_world(bad, good_body, good_shape), what, bad);
                same(what);
            }

            let mut no_body = vec![
                ("null in place of a body", 0),
                ("the world in place of a body", world),
                ("the other world in place of a body", made.world[other]),
                ("a body of a destroyed world", made.gone[1]),
            ];
            no_body.extend(made.shapes[w].iter().map(|&s| ("a shape of this world", s)));
            no_body.extend(
                made.bodies[other]
                    .iter()
                    .map(|&b| ("a body of the other world", b)),
            );
            no_body.extend(made.dead_bodies[w].iter().map(|&b| ("a destroyed body", b)));
            for (what, bad) in no_body {
                all_refused(&calls_with_body(world, bad), what, bad);
                same(what);
            }

            let mut no_shape = vec![
                ("null in place of a shape", 0),
                ("the world in place of a shape", world),
                ("a shape of a destroyed world", made.gone[2]),
            ];
            no_shape.extend(made.bodies[w].iter().map(|&b| ("a body of this world", b)));
            no_shape.extend(
                made.shapes[other]
                    .iter()
                    .map(|&s| ("a shape of the other world", s)),
            );
            no_shape.extend(
                made.dead_shapes[w]
                    .iter()
                    .map(|&s| ("a destroyed shape", s)),
            );
            for (what, bad) in no_shape {
                all_refused(&calls_with_shape(world, bad), what, bad);
                same(what);
            }

            // One bit of a good handle changed, and random values. A value that happens to be
            // a living handle is left out.
            let flipped = (0..64).flat_map(|bit| {
                [world, good_body, good_shape]
                    .map(|h| ("a handle with one bit changed", h ^ (1 << bit)))
            });
            let random: Vec<u64> = (0..RANDOM_HANDLES)
                .map(|k| random_handle(&mut rng, k))
                .collect();
            let random = random.into_iter().map(|h| ("a random number", h));
            for (what, bad) in flipped.chain(random).filter(|(_, h)| !living.contains(h)) {
                all_refused(&calls_with_world(bad, good_body, good_shape), what, bad);
                all_refused(&calls_with_body(world, bad), what, bad);
                all_refused(&calls_with_shape(world, bad), what, bad);
            }
            same("a handle with one bit changed or a random number");
        }

        // N-oracle: the good handles work, so the calls above are not refused for anything else.
        for w in 0..2 {
            let (world, good_body, good_shape) =
                (made.world[w], made.bodies[w][0], made.shapes[w][0]);
            for (name, status) in calls_with_shape(world, good_shape) {
                assert_eq!(status, OK, "N-oracle: {name} with a living shape");
            }
            // SAFETY: a handle may be any number.
            let status = unsafe { phys_body_set_mass(world, good_body, 2.0) };
            assert_eq!(status, OK, "N-oracle: phys_body_set_mass of a living body");
            shape(world, good_body, &shape_desc());
            // SAFETY: a handle may be any number.
            let status = unsafe { phys_body_destroy(world, good_body) };
            assert_eq!(status, OK, "N-oracle: phys_body_destroy of a living body");
            assert_ne!(
                hash(world),
                before[w],
                "N-oracle: those calls change the hash"
            );
            steps(world, 1);
        }
        made.world.into_iter().for_each(destroy);
        for (w, &world) in made.world.iter().enumerate() {
            let what = "a world destroyed a moment ago";
            let calls = calls_with_world(world, made.bodies[w][1], made.shapes[w][1]);
            all_refused(&calls, what, world);
        }
    }
}

// ---------------------------------------------------------------- panics

/// The part of the test that a missing guard ends with an abort.
fn forced_panic() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x1502);
        let made = pair(&mut rng);
        let (hit, other) = (made.world[0], made.world[1]);
        // A twin of the other world, which never shares a process with anything bad in the
        // sense of this test: it takes the same steps and no panic happens between them.
        let mut twin_rng = Rng::new(seed, 0x1502);
        let twin = pair(&mut twin_rng);
        assert_eq!(hash(other), hash(twin.world[1]), "the twin starts the same");
        steps(hit, 3);
        steps(other, 3);
        steps(twin.world[1], 3);
        assert_eq!(
            last_error(hit).0.status,
            0,
            "seed {seed:#x}: no call on this world has failed yet"
        );
        // `states` asks for the count first, with no room: `BufferTooSmall`, which is recorded.
        let (before, states_before) = (hash(other), states(hit));
        assert_eq!(last_error(hit).0.status, BUFFER_TOO_SMALL, "seed {seed:#x}");

        // SAFETY: a handle may be any number.
        let status = unsafe { phys_debug_force_panic(hit) };
        assert_eq!(status, PANIC, "seed {seed:#x}: phys_debug_force_panic");

        // "That world reports WorldPoisoned afterwards": the list of ARCHITECTURE.md 7.
        let (b, s) = (made.bodies[0][0], made.shapes[0][0]);
        let (mut out, mut report) = (0u64, step_report());
        for _ in 0..2 {
            // SAFETY: every pointer is to a living value of the declared type.
            let statuses = unsafe {
                [
                    ("phys_world_step", phys_world_step(hit, &mut report)),
                    (
                        "phys_world_state_hash",
                        phys_world_state_hash(hit, &mut out),
                    ),
                    (
                        "phys_body_create",
                        phys_body_create(hit, &body_desc(), &mut out),
                    ),
                    ("phys_body_set_mass", phys_body_set_mass(hit, b, 1.0)),
                    ("phys_body_apply_impulse", push(hit, b, [1.0; 3], [0.0; 3])),
                    (
                        "phys_shape_create",
                        phys_shape_create(hit, b, &shape_desc(), &mut out),
                    ),
                    ("phys_shape_destroy", phys_shape_destroy(hit, s)),
                    ("phys_body_destroy", phys_body_destroy(hit, b)),
                    ("phys_debug_force_panic", phys_debug_force_panic(hit)),
                ]
            };
            for (name, status) in statuses {
                assert_eq!(
                    status, WORLD_POISONED,
                    "seed {seed:#x}: {name} in the world that panicked"
                );
            }
        }
        assert_eq!(out, 0, "a refused call wrote a result");
        // It still answers the read-only copies, and says what happened.
        let bits = |all: &[BodyState]| format!("{all:?}");
        assert_eq!(
            bits(&states(hit)),
            bits(&states_before),
            "seed {seed:#x}: the panic does nothing but poison the world"
        );
        let (detail, message) = last_error(hit);
        assert_eq!(
            detail.status, PANIC,
            "seed {seed:#x}: the last error is the panic, and neither a `WorldPoisoned` nor the \
             `BufferTooSmall` of a copy made after it"
        );
        assert!(
            !message.is_empty(),
            "seed {seed:#x}: the panic's message is empty"
        );

        // "The other world still works": as if nothing had happened.
        assert_eq!(
            hash(other),
            before,
            "seed {seed:#x}: the other world changed"
        );
        assert_eq!(
            last_error(other).0.status,
            0,
            "the other world has no error"
        );
        for tick in 0..60 {
            steps(other, 1);
            steps(twin.world[1], 1);
            assert_eq!(
                hash(other),
                hash(twin.world[1]),
                "seed {seed:#x}, tick {tick}: the other world and its twin"
            );
        }
        // And a new one can be made, after the bad one is destroyed.
        destroy(hit);
        let next = world(&world_desc(UNITY));
        body(next, &body_desc());
        steps(next, 2);
        for world in [next, other, twin.world[0], twin.world[1]] {
            destroy(world);
        }
    }
}

// Catches: a panic that crosses the C boundary: the process ends, and in an editor that closes
// the editor; a caught panic after which the world goes on as if nothing had happened; a panic
// that spoils another world, for example by a lock it leaves poisoned; a message that is lost.
// The part that can end the process runs in a child of this test, so that this test reports it.
// Negative check (N-mutation, in the build run and at the gate): without the guard in
// `phys_debug_force_panic` the child aborts, and this test fails.
// N-oracle, here: a child that ends by an abort is told from one that finishes.
#[test]
fn at_05_02_forced_panic() {
    const NAME: &str = "at_05_02_forced_panic";
    match child::part().as_deref() {
        Some("abort") => std::process::abort(),
        Some("panic") => {
            forced_panic();
            child::done();
            return;
        }
        Some(other) => panic!("no such part: {other}"),
        None => {}
    }
    let ended = child::run(NAME, "abort");
    assert!(
        !ended.finished,
        "N-oracle: a child that aborts counts as finished: {}",
        ended.told
    );
    let ended = child::run(NAME, "panic");
    assert!(
        ended.finished,
        "the process that forces a panic did not get to its end: {}",
        ended.told
    );
}

// ---------------------------------------------------------------- arguments

/// Room for a struct at a chosen distance from an address that is a multiple of 8.
#[repr(C, align(8))]
struct Room([u8; 512]);

impl Room {
    fn new() -> Room {
        Room([0xAA; 512])
    }

    /// Puts `value` at `offset` bytes and returns its address.
    fn put<T: Copy>(&mut self, offset: usize, value: &T) -> *mut T {
        assert!(offset + size_of::<T>() <= self.0.len());
        let at = self.0[offset..].as_mut_ptr().cast::<T>();
        // SAFETY: the bytes are inside the room; the write needs no alignment.
        unsafe { at.write_unaligned(*value) };
        at
    }

    fn get<T: Copy>(&self, offset: usize) -> T {
        assert!(offset + size_of::<T>() <= self.0.len());
        // SAFETY: the bytes are inside the room and were written as a `T`, whose fields take
        // any bits; the read needs no alignment.
        unsafe { self.0[offset..].as_ptr().cast::<T>().read_unaligned() }
    }
}

/// The table of PLAN.md section 4, against the crate's own structs.
fn check_the_layout() {
    use phys_ffi::types as t;
    use std::mem::offset_of;
    macro_rules! holds {
        ($mine:ty, $theirs:ty, $size:literal, $($field:ident = $at:literal),+) => {
            assert_eq!(size_of::<$theirs>(), $size, "the size of {}", stringify!($theirs));
            $(
                assert_eq!(
                    (offset_of!($mine, $field), offset_of!($theirs, $field)),
                    ($at, $at),
                    "the offset of {}.{}, here and in the crate",
                    stringify!($theirs),
                    stringify!($field)
                );
            )+
        };
    }
    // Braces: the formatter leaves a table in them as it is.
    holds! {
        WorldDesc, t::PhysWorldDesc, 48,
        struct_size = 0, convention = 4, tick_nanos = 8, substeps = 16, gravity = 20,
        max_bodies = 32, max_shapes = 36, max_assets = 40, max_pairs = 44
    }
    holds! {
        BodyDesc, t::PhysBodyDesc, 88,
        struct_size = 0, body_type = 4, user_tag = 8, position = 16, rotation = 28,
        linear_velocity = 44, angular_velocity = 56, gravity_scale = 68, linear_damping = 72,
        angular_damping = 76, mass = 80, enabled = 84
    }
    holds! {
        ShapeDesc, t::PhysShapeDesc, 64,
        struct_size = 0, kind = 4, size = 8, local_position = 20, local_rotation = 32,
        density = 48, static_friction = 52, kinetic_friction = 56, restitution = 60
    }
    holds! {
        BodyState, t::PhysBodyState, 64,
        body = 0, position = 8, rotation = 20, linear_velocity = 36, angular_velocity = 48,
        flags = 60
    }
    holds! {
        StepReport, t::PhysStepReport, 32,
        struct_size = 0, awake_bodies = 4, retired_slots = 8, pairs = 12,
        out_of_range_bodies = 16, reserved = 20, tick = 24
    }
    holds! {
        ErrorDetail, t::PhysErrorDetail, 256,
        struct_size = 0, status = 4, capacity_kind = 8, reserved = 12, needed = 16, offset = 24,
        message = 32
    }
}

/// Sizes no struct of ABI 1.0 has.
fn wrong_sizes(right: u32) -> [u32; 6] {
    [0, 4, right - 4, right + 1, right + 4, u32::MAX]
}

const NOT_FINITE: [f32; 3] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];

/// Descriptions of a world that are refused, each with its status and one thing wrong.
fn bad_worlds() -> Vec<(String, WorldDesc, u32)> {
    let mut bad = Vec::new();
    let mut add = |what: String, status: u32, change: &dyn Fn(&mut WorldDesc)| {
        let mut desc = world_desc(UNITY);
        change(&mut desc);
        bad.push((what, desc, status));
    };
    for size in wrong_sizes(48) {
        add(format!("struct_size {size}"), INVALID_ARGUMENT, &|d| {
            d.struct_size = size;
        });
    }
    for convention in [2, 3, u32::MAX] {
        add(format!("convention {convention}"), UNSUPPORTED, &|d| {
            d.convention = convention;
        });
    }
    add("no tick".into(), INVALID_ARGUMENT, &|d| d.tick_nanos = 0);
    add("no substeps".into(), INVALID_ARGUMENT, &|d| d.substeps = 0);
    for x in NOT_FINITE {
        for axis in 0..3 {
            add(format!("gravity {x}"), INVALID_ARGUMENT, &|d| {
                d.gravity[axis] = x;
            });
        }
    }
    for over in [(1 << 24) + 1, u32::MAX] {
        add(format!("{over} bodies"), INVALID_ARGUMENT, &|d| {
            d.max_bodies = over;
        });
        add(format!("{over} shapes"), INVALID_ARGUMENT, &|d| {
            d.max_shapes = over;
        });
        add(format!("{over} pairs"), INVALID_ARGUMENT, &|d| {
            d.max_pairs = over;
        });
    }
    bad
}

fn bad_bodies() -> Vec<(String, BodyDesc, u32)> {
    let mut bad = Vec::new();
    let mut add = |what: String, change: &dyn Fn(&mut BodyDesc)| {
        let mut desc = body_desc();
        change(&mut desc);
        bad.push((what, desc, INVALID_ARGUMENT));
    };
    for size in wrong_sizes(88) {
        add(format!("struct_size {size}"), &|d| d.struct_size = size);
    }
    for kind in [3, 4, u32::MAX] {
        add(format!("body_type {kind}"), &|d| d.body_type = kind);
    }
    for x in NOT_FINITE {
        for axis in 0..3 {
            add(format!("position {x}"), &|d| d.position[axis] = x);
            add(format!("velocity {x}"), &|d| d.linear_velocity[axis] = x);
            add(format!("spin {x}"), &|d| d.angular_velocity[axis] = x);
        }
        for k in 0..4 {
            add(format!("rotation {x}"), &|d| d.rotation[k] = x);
        }
        add(format!("gravity scale {x}"), &|d| d.gravity_scale = x);
        add(format!("linear damping {x}"), &|d| d.linear_damping = x);
        add(format!("angular damping {x}"), &|d| d.angular_damping = x);
        add(format!("mass {x}"), &|d| d.mass = x);
    }
    add("a position outside the working range".into(), &|d| {
        d.position[2] = 4001.0;
    });
    add("a rotation of length 1.1".into(), &|d| d.rotation[3] = 1.1);
    add("a rotation of length 0".into(), &|d| d.rotation[3] = 0.0);
    add("a negative damping".into(), &|d| d.linear_damping = -0.1);
    add("a negative mass".into(), &|d| d.mass = -1.0);
    for enabled in [2, u32::MAX] {
        add(format!("enabled {enabled}"), &|d| d.enabled = enabled);
    }
    bad
}

fn bad_shapes() -> Vec<(String, ShapeDesc, u32)> {
    let mut bad = Vec::new();
    let mut add = |what: String, status: u32, change: &dyn Fn(&mut ShapeDesc)| {
        let mut desc = shape_desc();
        change(&mut desc);
        bad.push((what, desc, status));
    };
    for size in wrong_sizes(64) {
        add(format!("struct_size {size}"), INVALID_ARGUMENT, &|d| {
            d.struct_size = size;
        });
    }
    // A hull needs an asset, and assets do not cross this ABI yet.
    add("kind 3, a hull".into(), UNSUPPORTED, &|d| d.kind = 3);
    for kind in [4, 5, u32::MAX] {
        add(format!("kind {kind}"), INVALID_ARGUMENT, &|d| d.kind = kind);
    }
    for x in [f32::NAN, f32::INFINITY, 0.0, -1.0] {
        for axis in 0..3 {
            add(format!("half extent {x}"), INVALID_ARGUMENT, &|d| {
                d.size[axis] = x;
            });
        }
        add(format!("density {x}"), INVALID_ARGUMENT, &|d| d.density = x);
    }
    // A number the kind does not use is a mistake of the caller.
    add("a sphere's second size".into(), INVALID_ARGUMENT, &|d| {
        d.kind = SPHERE;
        d.size = [0.5, 0.5, 0.0];
    });
    add("a capsule's third size".into(), INVALID_ARGUMENT, &|d| {
        d.kind = CAPSULE;
        d.size = [0.5, 0.5, 0.5];
    });
    for x in NOT_FINITE {
        add(format!("local position {x}"), INVALID_ARGUMENT, &|d| {
            d.local_position[1] = x;
        });
        add(format!("local rotation {x}"), INVALID_ARGUMENT, &|d| {
            d.local_rotation[2] = x;
        });
    }
    add("kinetic above static".into(), INVALID_ARGUMENT, &|d| {
        d.kinetic_friction = 0.7;
    });
    add("restitution 1.5".into(), INVALID_ARGUMENT, &|d| {
        d.restitution = 1.5;
    });
    bad
}

// Catches: a struct whose layout is not the one the host compiled; a null or a misaligned
// pointer that is read; a struct of another version taken for this one; an enum value that
// falls through to a default; a check that is made after the first change; an aligned read of
// a field of 8 bytes at an address that is a multiple of 4 only, which the ABI allows.
// Negative check (N-oracle): each call succeeds once its one bad thing is good again, and a
// description at such an address is taken.
#[test]
fn at_05_02_bad_arguments() {
    check_the_layout();

    // Versions: another major, or a newer minor.
    // SAFETY: no argument.
    assert_eq!(unsafe { phys_abi_version() }, VERSION, "the ABI version");
    let good = world_desc(UNITY);
    let mut made = 77u64;
    let others = [0, 1, 0xFFFF, 0x0001_0001, 0x0001_FFFF, 0x0002_0000, !0];
    for version in others {
        // SAFETY: the pointers are to living values of the declared types.
        let status = unsafe { phys_world_create(version, &good, &mut made) };
        assert_eq!(status, VERSION_MISMATCH, "a caller of version {version:#x}");
    }
    let mut room = Room::new();
    // SAFETY: null is allowed and refused; a misaligned address is inside the room and is
    // refused before it is read.
    unsafe {
        let status = phys_world_create(VERSION, null(), &mut made);
        assert_eq!(status, INVALID_ARGUMENT, "a null description of a world");
        let status = phys_world_create(VERSION, &good, null_mut());
        assert_eq!(status, INVALID_ARGUMENT, "a null place for the handle");
        for offset in [1, 2, 3] {
            let status = phys_world_create(VERSION, room.put(offset, &good), &mut made);
            assert_eq!(status, INVALID_ARGUMENT, "a description {offset} bytes off");
            let status = phys_world_create(VERSION, &good, room.put(offset, &0u64));
            assert_eq!(status, INVALID_ARGUMENT, "its handle {offset} bytes off");
            assert_eq!(room.get::<u64>(offset), 0, "a refused call wrote there");
        }
    }
    for (what, desc, want) in bad_worlds() {
        // SAFETY: as above.
        let status = unsafe { phys_world_create(VERSION, &desc, &mut made) };
        assert_eq!(status, want, "a world with {what}");
    }
    assert_eq!(made, 77, "a refused phys_world_create wrote a handle");

    // N-oracle: the same description, good, at an address that is 4 bytes off a multiple of 8.
    let mut place = Room::new();
    place.put(4, &0u64);
    // SAFETY: both addresses are inside the rooms and aligned to 4 bytes.
    let status = unsafe { phys_world_create(VERSION, room.put(4, &good), place.put(4, &0u64)) };
    assert_eq!(status, OK, "N-oracle: a good description, 4 bytes off");
    let w: u64 = place.get(4);
    let b = body(w, &body_desc());
    let s = shape(w, b, &shape_desc());
    let before = hash(w);
    let refused = |what: &str, status: u32, want: u32| {
        assert_eq!(status, want, "{what}");
        assert_eq!(hash(w), before, "{what}: refused, and the world changed");
        assert_eq!(states(w).len(), 1, "{what}: the refused call made a body");
    };

    let mut out = 77u64;
    for (what, desc, want) in bad_bodies() {
        // SAFETY: the pointers are to living values of the declared types.
        let status = unsafe { phys_body_create(w, &desc, &mut out) };
        refused(&format!("a body with {what}"), status, want);
    }
    for (what, desc, want) in bad_shapes() {
        // SAFETY: as above.
        let status = unsafe { phys_shape_create(w, b, &desc, &mut out) };
        refused(&format!("a shape with {what}"), status, want);
    }
    for mass in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        // SAFETY: a handle may be any number.
        let status = unsafe { phys_body_set_mass(w, b, mass) };
        refused(&format!("a set mass of {mass}"), status, INVALID_ARGUMENT);
    }
    for x in NOT_FINITE {
        for axis in 0..3 {
            let mut bad = [0.5; 3];
            bad[axis] = x;
            let status = push(w, b, bad, [0.5; 3]);
            refused(&format!("an impulse with {x}"), status, INVALID_ARGUMENT);
            let status = push(w, b, [0.5; 3], bad);
            refused(&format!("an impulse at {x}"), status, INVALID_ARGUMENT);
        }
    }
    let (good_body, good_shape) = (body_desc(), shape_desc());
    let mut count = 77u32;
    let mut buffer = [NO_STATE; 4];
    // SAFETY: null is allowed and refused; every misaligned address is inside a room and is
    // refused before it is read or written.
    unsafe {
        let status = phys_body_create(w, null(), &mut out);
        refused("a null description of a body", status, INVALID_ARGUMENT);
        let status = phys_body_create(w, &good_body, null_mut());
        refused("a null place for a body handle", status, INVALID_ARGUMENT);
        let status = phys_shape_create(w, b, null(), &mut out);
        refused("a null description of a shape", status, INVALID_ARGUMENT);
        let status = phys_shape_create(w, b, &good_shape, null_mut());
        refused("a null place for a shape handle", status, INVALID_ARGUMENT);
        let status = phys_world_step(w, null_mut());
        refused("a null report of a step", status, INVALID_ARGUMENT);
        let status = phys_world_state_hash(w, null_mut());
        refused("a null place for the hash", status, INVALID_ARGUMENT);
        let status = phys_world_last_error(w, null_mut());
        refused("a null place for the last error", status, INVALID_ARGUMENT);
        let three = [0.5f32; 3];
        let status = phys_body_apply_impulse(w, b, null(), three.as_ptr());
        refused("a null impulse", status, INVALID_ARGUMENT);
        let status = phys_body_apply_impulse(w, b, three.as_ptr(), null());
        refused("an impulse at a null point", status, INVALID_ARGUMENT);
        for size in wrong_sizes(32) {
            let mut report = step_report();
            report.struct_size = size;
            let status = phys_world_step(w, &mut report);
            refused("a report of another size", status, INVALID_ARGUMENT);
        }
        for size in wrong_sizes(256) {
            let mut detail = error_detail();
            detail.struct_size = size;
            let status = phys_world_last_error(w, &mut detail);
            refused("an error detail of another size", status, INVALID_ARGUMENT);
        }
        for offset in [1, 2, 3] {
            let status = phys_body_create(w, room.put(offset, &good_body), &mut out);
            refused("a body's description, misaligned", status, INVALID_ARGUMENT);
            let status = phys_shape_create(w, b, room.put(offset, &good_shape), &mut out);
            refused("a shape description, misaligned", status, INVALID_ARGUMENT);
            let status = phys_body_create(w, &good_body, room.put(offset, &0u64));
            refused("a place for a handle, misaligned", status, INVALID_ARGUMENT);
            let status = phys_shape_create(w, b, &good_shape, room.put(offset, &0u64));
            refused("a shape's handle, misaligned", status, INVALID_ARGUMENT);
            assert_eq!(room.get::<u64>(offset), 0, "a refused call wrote there");
            let status = phys_world_last_error(w, room.put(offset, &error_detail()));
            refused("the last error, misaligned", status, INVALID_ARGUMENT);
            let off = room.put(offset, &three).cast();
            let status = phys_body_apply_impulse(w, b, off, three.as_ptr());
            refused("an impulse, misaligned", status, INVALID_ARGUMENT);
            let status = phys_body_apply_impulse(w, b, three.as_ptr(), off);
            refused("an impulse's point, misaligned", status, INVALID_ARGUMENT);
            let at = buffer.as_mut_ptr();
            let status = phys_bodies_copy_states(w, at, 4, 64, room.put(offset, &0u32));
            refused("the count's place, misaligned", status, INVALID_ARGUMENT);
            assert_eq!(room.get::<u32>(offset), 0, "a refused call wrote there");
            let status = phys_world_step(w, room.put(offset, &step_report()));
            refused("a step's report, misaligned", status, INVALID_ARGUMENT);
            let status = phys_world_state_hash(w, room.put(offset, &0u64));
            refused("the hash's place, misaligned", status, INVALID_ARGUMENT);
            let states = room.put(offset, &NO_STATE);
            let status = phys_bodies_copy_states(w, states, 1, 64, &mut count);
            refused("a buffer of states, misaligned", status, INVALID_ARGUMENT);
        }
        let at = buffer.as_mut_ptr();
        let status = phys_bodies_copy_states(w, null_mut(), 4, 64, &mut count);
        refused("no buffer, with room for 4", status, INVALID_ARGUMENT);
        let status = phys_bodies_copy_states(w, at, 4, 64, null_mut());
        refused("a null place for the count", status, INVALID_ARGUMENT);
        for stride in [0, 4, 60, 63, 65, 66, 67] {
            let status = phys_bodies_copy_states(w, at, 2, stride, &mut count);
            refused(&format!("a stride of {stride}"), status, INVALID_ARGUMENT);
        }
    }
    assert_eq!(
        (out, count),
        (77, 77),
        "a refused call wrote a handle or a count"
    );

    // N-oracle: good arguments, each at an address aligned to 4 bytes and not to 8.
    let mut places = [Room::new(), Room::new()];
    // SAFETY: every address is inside a room of its own and aligned to 4 bytes.
    unsafe {
        let [from, to] = &mut places;
        let status = phys_body_create(w, from.put(4, &good_body), to.put(4, &0u64));
        assert_eq!(status, OK, "N-oracle: a good body");
        let b: u64 = to.get(4);
        let status = phys_shape_create(w, b, from.put(4, &good_shape), to.put(4, &0u64));
        assert_eq!(status, OK, "N-oracle: a good shape");
        let status = phys_world_step(w, to.put(4, &step_report()));
        assert_eq!(status, OK, "N-oracle: a good report");
        let report: StepReport = to.get(4);
        assert_eq!(
            (report.tick, report.awake_bodies, report.reserved),
            (1, 2, 0),
            "N-oracle: {report:?}"
        );
        // A push, and the detail and the count at such an address.
        let numbers = from.put(4, &[0.5f32; 3]).cast_const().cast::<f32>();
        let at_rest = hash(w);
        let status = phys_body_apply_impulse(w, b, numbers, numbers);
        assert_eq!(status, OK, "N-oracle: a good impulse");
        assert_ne!(hash(w), at_rest, "N-oracle: an impulse changes the hash");
        let status = phys_world_last_error(w, to.put(4, &error_detail()));
        assert_eq!(status, OK, "N-oracle: a good place for the last error");
        let status = phys_bodies_copy_states(w, buffer.as_mut_ptr(), 4, 64, to.put(4, &0u32));
        assert_eq!((status, to.get::<u32>(4)), (OK, 2), "N-oracle: the count");
    }
    // A push on a dynamic body that has no mass at all says so (D-039), as in the Rust API.
    let empty = body(w, &body_desc());
    let last = hash(w);
    assert_eq!(push(w, empty, [1.0; 3], [0.0; 3]), UNSUPPORTED, "no mass");
    assert_eq!(hash(w), last, "a refused push changed the world");
    assert_ne!(hash(w), before, "N-oracle: the good calls change the hash");
    // SAFETY: a handle may be any number.
    assert_eq!(unsafe { phys_shape_destroy(w, s) }, OK);
    destroy(w);
}

// Two things wrong in one call, the order of PLAN.md section 4.2: the version; the world
// handle; a poisoned world; (the float settings: `p05_float_env.rs`); the pointers and the
// `struct_size`; the handle of the body or the shape; the numbers; the room.
// Catches: a library that looks at a pointer before it knows the world, so that a host with a
// poisoned world is told that its argument is wrong; two builds that answer the same mistake
// with two statuses; a full world that hides a bad number.
// Negative check (N-oracle): each second fault, alone, gives its own status.
#[test]
fn at_05_02_two_faults_in_one_call() {
    const NAME: &str = "at_05_02_two_faults_in_one_call";
    if child::part().is_some() {
        two_faults();
        child::done();
        return;
    }
    let ended = child::run(NAME, "two faults");
    assert!(
        ended.finished,
        "the process that makes calls with two faults did not get to its end: {}",
        ended.told
    );
}

/// In a process of its own, because it forces a panic: without the guard that ends the process.
fn two_faults() {
    let (good_world, good_body, good_shape) = (world_desc(UNITY), body_desc(), shape_desc());
    let bad_size = BodyDesc {
        struct_size: 4,
        ..good_body
    };
    let bad_size_shape = ShapeDesc {
        struct_size: 4,
        kind: 9,
        ..good_shape
    };
    let nan_body = BodyDesc {
        gravity_scale: f32::NAN,
        ..good_body
    };
    let (no_kind, hull) = (
        ShapeDesc {
            kind: 9,
            ..good_shape
        },
        ShapeDesc {
            kind: 3,
            ..good_shape
        },
    );
    let two_wrong = WorldDesc {
        struct_size: 4,
        convention: 7,
        ..good_world
    };
    let (nan, three) = ([f32::NAN; 3], [0.5f32; 3]);

    let gone = world(&good_world);
    let gone_body = body(gone, &good_body);
    destroy(gone);
    let (hit, w) = (world(&good_world), world(&good_world));
    let (hit_body, b) = (body(hit, &good_body), body(w, &good_body));
    let s = shape(w, b, &good_shape);
    // A world that is full: one body, one shape.
    let full = world(&WorldDesc {
        max_bodies: 1,
        max_shapes: 1,
        ..good_world
    });
    let full_body = body(full, &good_body);
    shape(full, full_body, &good_shape);
    // SAFETY: a handle may be any number.
    assert_eq!(unsafe { phys_debug_force_panic(hit) }, PANIC);

    let (mut out, mut count) = (77u64, 77u32);
    let before = [hash(w), hash(full)];
    // SAFETY: a pointer is null or to a living value of the declared type; a handle may be any
    // number.
    let calls: Vec<(&str, u32, u32)> = unsafe {
        vec![
            (
                "another version and no description",
                phys_world_create(0x0002_0000, null(), &mut out),
                VERSION_MISMATCH,
            ),
            (
                "another version and a wrong size",
                phys_world_create(0x0002_0000, &two_wrong, &mut out),
                VERSION_MISMATCH,
            ),
            (
                "a wrong size and a convention there is not",
                phys_world_create(VERSION, &two_wrong, &mut out),
                INVALID_ARGUMENT,
            ),
            // No such world.
            (
                "no world: step, null",
                phys_world_step(gone, null_mut()),
                INVALID_HANDLE,
            ),
            (
                "no world: hash, null",
                phys_world_state_hash(gone, null_mut()),
                INVALID_HANDLE,
            ),
            (
                "no world: last error, null",
                phys_world_last_error(gone, null_mut()),
                INVALID_HANDLE,
            ),
            (
                "no world: body, null",
                phys_body_create(gone, null(), null_mut()),
                INVALID_HANDLE,
            ),
            (
                "no world: shape, null",
                phys_shape_create(gone, gone_body, null(), null_mut()),
                INVALID_HANDLE,
            ),
            (
                "no world: push, null",
                phys_body_apply_impulse(gone, gone_body, null(), null()),
                INVALID_HANDLE,
            ),
            (
                "no world: states, null",
                phys_bodies_copy_states(gone, null_mut(), 4, 0, null_mut()),
                INVALID_HANDLE,
            ),
            (
                "no world: a mass that is none",
                phys_body_set_mass(gone, gone_body, f32::NAN),
                INVALID_HANDLE,
            ),
            // A poisoned world.
            (
                "poisoned: step, null",
                phys_world_step(hit, null_mut()),
                WORLD_POISONED,
            ),
            (
                "poisoned: hash, null",
                phys_world_state_hash(hit, null_mut()),
                WORLD_POISONED,
            ),
            (
                "poisoned: body, null",
                phys_body_create(hit, null(), null_mut()),
                WORLD_POISONED,
            ),
            (
                "poisoned: shape on a dead body",
                phys_shape_create(hit, gone_body, &no_kind, &mut out),
                WORLD_POISONED,
            ),
            (
                "poisoned: push, null",
                phys_body_apply_impulse(hit, hit_body, null(), null()),
                WORLD_POISONED,
            ),
            (
                "poisoned: a mass for a dead body",
                phys_body_set_mass(hit, gone_body, f32::NAN),
                WORLD_POISONED,
            ),
            (
                "poisoned: destroy a dead body",
                phys_body_destroy(hit, gone_body),
                WORLD_POISONED,
            ),
            (
                "poisoned: destroy a body as a shape",
                phys_shape_destroy(hit, hit_body),
                WORLD_POISONED,
            ),
            // The two reads that a poisoned world answers look at their pointers.
            (
                "poisoned: last error, null",
                phys_world_last_error(hit, null_mut()),
                INVALID_ARGUMENT,
            ),
            (
                "poisoned: states, no count",
                phys_bodies_copy_states(hit, null_mut(), 0, 64, null_mut()),
                INVALID_ARGUMENT,
            ),
            // Pointers and sizes before the other handle.
            (
                "a shape on a dead body, null",
                phys_shape_create(w, gone_body, null(), &mut out),
                INVALID_ARGUMENT,
            ),
            (
                "a shape on a dead body, a wrong size",
                phys_shape_create(w, gone_body, &bad_size_shape, &mut out),
                INVALID_ARGUMENT,
            ),
            (
                "a push on a dead body, null",
                phys_body_apply_impulse(w, gone_body, three.as_ptr(), null()),
                INVALID_ARGUMENT,
            ),
            (
                "a body of a wrong size in a full world",
                phys_body_create(full, &bad_size, &mut out),
                INVALID_ARGUMENT,
            ),
            // The other handle before the numbers.
            (
                "a mass that is none for a dead body",
                phys_body_set_mass(w, gone_body, f32::NAN),
                INVALID_HANDLE,
            ),
            (
                "a push of NaN on a dead body",
                push(w, gone_body, nan, nan),
                INVALID_HANDLE,
            ),
            (
                "a kind there is not, on a dead body",
                phys_shape_create(w, gone_body, &no_kind, &mut out),
                INVALID_HANDLE,
            ),
            (
                "a hull on a dead body",
                phys_shape_create(w, gone_body, &hull, &mut out),
                INVALID_HANDLE,
            ),
            // The numbers before the room.
            (
                "NaN in a full world",
                phys_body_create(full, &nan_body, &mut out),
                INVALID_ARGUMENT,
            ),
            (
                "a kind there is not, in a full world",
                phys_shape_create(full, full_body, &no_kind, &mut out),
                INVALID_ARGUMENT,
            ),
            // N-oracle: the second faults, each alone.
            (
                "alone: the convention",
                phys_world_create(
                    VERSION,
                    &WorldDesc {
                        convention: 7,
                        ..good_world
                    },
                    &mut out,
                ),
                UNSUPPORTED,
            ),
            (
                "alone: a dead body",
                push(w, gone_body, three, three),
                INVALID_HANDLE,
            ),
            ("alone: NaN", push(w, b, nan, nan), INVALID_ARGUMENT),
            (
                "alone: a kind there is not",
                phys_shape_create(w, b, &no_kind, &mut out),
                INVALID_ARGUMENT,
            ),
            (
                "alone: a hull",
                phys_shape_create(w, b, &hull, &mut out),
                UNSUPPORTED,
            ),
            (
                "alone: a full world",
                phys_body_create(full, &good_body, &mut out),
                CAPACITY_EXCEEDED,
            ),
            (
                "alone: null",
                phys_bodies_copy_states(w, null_mut(), 4, 64, &mut count),
                INVALID_ARGUMENT,
            ),
        ]
    };
    for (what, status, want) in calls {
        assert_eq!(status, want, "{what}");
    }
    assert_eq!((out, count), (77, 77), "a refused call wrote a result");
    let after = [hash(w), hash(full)];
    assert_eq!(after, before, "a refused call changed a world");
    let (detail, message) = last_error(hit);
    assert!(
        detail.status == PANIC && !message.is_empty(),
        "the poisoned world lost its panic's record: {}",
        detail.status
    );
    // SAFETY: a handle may be any number.
    assert_eq!(unsafe { phys_shape_destroy(w, s) }, OK, "a living shape");
    [hit, w, full].into_iter().for_each(destroy);
}

// ---------------------------------------------------------------- room

// Catches: a buffer that is written although it is too small, or whose missing count is not
// said; records written without the stride, over the host's own fields; a full world that
// drops a body, a shape or a pair without a word; an error whose detail is lost, or is
// replaced by a call that succeeds.
// Negative check (N-oracle): with the count that each refusal names, the call succeeds.
#[test]
fn at_05_02_room_and_the_last_error() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x2502);
        for case in 0..100 {
            let at = format!("seed {seed:#x}, case {case}");
            let many = rng.int(1, 12) as u32;
            // Bodies in one place: every shape meets every other.
            let pairs = many * (many - 1) / 2;
            let room_for_pairs = if pairs == 0 {
                0
            } else {
                rng.int(0, i64::from(pairs) - 1) as u32
            };
            let desc = |max_pairs: u32| WorldDesc {
                max_bodies: many,
                max_shapes: many,
                max_pairs,
                ..world_desc(UNITY)
            };
            let w = world(&desc(room_for_pairs));
            let enough = world(&desc(pairs));
            let mut bodies = Vec::new();
            for k in 0..many {
                let given = BodyDesc {
                    position: [0.01 * k as f32, 0.0, 0.0],
                    ..body_desc()
                };
                bodies.push(body(w, &given));
                shape(w, bodies[k as usize], &shape_desc());
                let twin = body(enough, &given);
                shape(enough, twin, &shape_desc());
            }
            let before = hash(w);
            assert_eq!(last_error(w).0.status, 0, "{at}: nothing has failed yet");

            let mut out = 77u64;
            // SAFETY: the pointers are to living values of the declared types.
            let status = unsafe { phys_body_create(w, &body_desc(), &mut out) };
            let detail = last_error(w).0;
            assert_eq!(
                (status, detail.status, detail.capacity_kind, detail.needed),
                (CAPACITY_EXCEEDED, CAPACITY_EXCEEDED, 1, u64::from(many) + 1),
                "{at}: one body more than there is room for"
            );
            // SAFETY: as above.
            let status = unsafe { phys_shape_create(w, bodies[0], &shape_desc(), &mut out) };
            let detail = last_error(w).0;
            assert_eq!(
                (status, detail.status, detail.capacity_kind, detail.needed),
                (CAPACITY_EXCEEDED, CAPACITY_EXCEEDED, 2, u64::from(many) + 1),
                "{at}: one shape more than there is room for"
            );
            assert_eq!(out, 77, "{at}: a refused call wrote a handle");

            let (status, _) = step(w);
            if pairs > 0 {
                let detail = last_error(w).0;
                assert_eq!(
                    (status, detail.capacity_kind, detail.needed),
                    (CAPACITY_EXCEEDED, 4, u64::from(pairs)),
                    "{at}: a step with {pairs} pairs and room for {room_for_pairs}"
                );
                assert_eq!(hash(w), before, "{at}: the refused step changed the world");
                // A call that succeeds leaves the detail; so does asking for it.
                let mut hash_out = 0u64;
                // SAFETY: as above.
                assert_eq!(unsafe { phys_world_state_hash(w, &mut hash_out) }, OK);
                assert_eq!(
                    last_error(w).0.needed,
                    u64::from(pairs),
                    "{at}: a call that succeeds cleared the last error"
                );
            } else {
                assert_eq!(status, OK, "{at}: a step with no pair");
            }
            // N-oracle: with the room the refusal named.
            let (status, report) = step(enough);
            assert_eq!(
                (status, report.pairs),
                (OK, pairs),
                "N-oracle, {at}: a step with room for exactly {pairs} pairs"
            );

            // The states, into a host's own records: a stride with room between.
            let stride = 64 + 4 * rng.int(0, 16) as u32;
            let words = (stride / 4) as usize;
            let mut buffer = vec![0xA5A5_A5A5u32; words * many as usize];
            let mut count = 0u32;
            for capacity in [0, many / 2, many - 1] {
                // SAFETY: the buffer holds `many` records of `stride` bytes.
                let status = unsafe {
                    phys_bodies_copy_states(
                        enough,
                        buffer.as_mut_ptr().cast(),
                        capacity,
                        stride,
                        &mut count,
                    )
                };
                assert_eq!(
                    (status, count, last_error(enough).0.needed),
                    (BUFFER_TOO_SMALL, many, u64::from(many)),
                    "{at}: {many} bodies and room for {capacity}"
                );
                assert!(
                    buffer.iter().all(|&word| word == 0xA5A5_A5A5),
                    "{at}: a buffer that is too small was written to"
                );
            }
            // SAFETY: as above.
            let status = unsafe {
                phys_bodies_copy_states(
                    enough,
                    buffer.as_mut_ptr().cast(),
                    many,
                    stride,
                    &mut count,
                )
            };
            assert_eq!((status, count), (OK, many), "{at}: the states");
            let plain = abi::states(enough);
            for (k, record) in buffer.chunks(words).enumerate() {
                // SAFETY: the record has 64 bytes, and every field takes any bits.
                let got = unsafe { record.as_ptr().cast::<BodyState>().read_unaligned() };
                assert_eq!(
                    format!("{got:?}"),
                    format!("{:?}", plain[k]),
                    "{at}: record {k} with a stride of {stride}"
                );
                assert!(
                    record[16..].iter().all(|&word| word == 0xA5A5_A5A5),
                    "{at}: the bytes between two records were written to"
                );
            }
            destroy(w);
            destroy(enough);
        }
    }
}

/// In a process of its own, because it takes every world there is.
fn every_world() {
    let desc = world_desc(UNITY);
    let mut worlds: Vec<u64> = (0..MAX_WORLDS).map(|_| world(&desc)).collect();
    let mut firsts: Vec<u64> = worlds.iter().map(|&w| body(w, &body_desc())).collect();
    let mut seen = worlds.clone();
    let mut rng = Rng::new(seeds()[0], 0x3502);
    for round in 0..1_000 {
        let mut out = 77u64;
        // SAFETY: the pointers are to living values of the declared types.
        let status = unsafe { phys_world_create(VERSION, &desc, &mut out) };
        assert_eq!(
            (status, out),
            (CAPACITY_EXCEEDED, 77),
            "round {round}: one world more than {MAX_WORLDS}"
        );
        // Every world's first body has the same slot and generation: the C handle must say
        // which world it belongs to.
        let (a, b) = (
            rng.int(0, MAX_WORLDS as i64 - 1) as usize,
            rng.int(0, MAX_WORLDS as i64 - 1) as usize,
        );
        // SAFETY: a handle may be any number.
        let status = unsafe { phys_body_set_mass(worlds[a], firsts[b], 2.0) };
        let want = if a == b { OK } else { INVALID_HANDLE };
        assert_eq!(status, want, "round {round}: world {a}, body of world {b}");

        // One goes and one comes, in the only slot that is free.
        destroy(worlds[a]);
        let next = world(&desc);
        assert!(
            !seen.contains(&next),
            "round {round}: the handle of a destroyed world was given out again"
        );
        let old = std::mem::replace(&mut worlds[a], next);
        firsts[a] = body(next, &body_desc());
        seen.push(next);
        let (status, _) = step(old);
        assert_eq!(status, INVALID_HANDLE, "round {round}: a destroyed world");
        steps(next, 1);
    }
    worlds.into_iter().for_each(destroy);
}

// Catches: a registry that grows without a limit or wraps around it and hands one world to two
// hosts; a world's handle that comes back to life when its place in the registry does.
// Negative check (N-oracle, inside): the body of a world is accepted by that world and by no
// other of the 64.
#[test]
fn at_05_02_every_world_there_is() {
    const NAME: &str = "at_05_02_every_world_there_is";
    if child::part().is_some() {
        every_world();
        child::done();
        return;
    }
    let ended = child::run(NAME, "every world");
    assert!(
        ended.finished,
        "the process that makes {MAX_WORLDS} worlds did not get to its end: {}",
        ended.told
    );
}

// ---------------------------------------------------------------- handles of destroyed worlds

/// Rounds in which one place of a full registry changes hands, for each seed.
const ROUNDS: usize = 120;
/// Worlds that come and go in one place while the first handles are still held: more than a
/// counter of 16 bits can tell apart.
const LONG_ROUNDS: usize = 70_000;
/// Worlds, one after the other in one place, whose one slot is used `LONG_ROUNDS` times.
const LONG_LIVES: usize = 3;

/// Every handle that one world gave out, and the ones that still live.
struct Given {
    world: u64,
    bodies: Vec<u64>,
    shapes: Vec<u64>,
    living: Vec<(u64, u64)>,
}

/// A small world in which `churn` bodies are destroyed and made again, each with its shape, so
/// that its slots reach higher and higher generations.
fn churned(rng: &mut Rng, churn: usize) -> Given {
    let w = world(&world_desc(UNITY));
    let mut made = Given {
        world: w,
        bodies: Vec::new(),
        shapes: Vec::new(),
        living: Vec::new(),
    };
    let many = rng.int(1, 4) as usize;
    for k in 0..many + churn {
        if k >= many {
            let gone = rng.int(0, many as i64 - 1) as usize;
            let (b, _) = made.living.swap_remove(gone);
            // SAFETY: a handle may be any number.
            assert_eq!(unsafe { phys_body_destroy(w, b) }, OK, "a living body");
        }
        let b = body(w, &body_desc());
        let s = shape(w, b, &shape_desc());
        made.bodies.push(b);
        made.shapes.push(s);
        made.living.push((b, s));
    }
    made
}

/// In a process of its own, because it takes every world there is.
fn destroyed_worlds() {
    // Every number the library ever gave out, over all seeds: one process, one life.
    let mut ever = std::collections::BTreeSet::new();
    let mut old: Vec<Given> = Vec::new();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x4502);
        // "63 live worlds": one place is left, so each new world takes the place of the one
        // that was destroyed a moment ago.
        let others: Vec<Given> = (1..MAX_WORLDS).map(|_| churned(&mut rng, 0)).collect();
        for round in 0..ROUNDS {
            let at = format!("seed {seed:#x}, round {round}");
            // Long and short lives in every order: the slots of the world before may have had
            // more generations than those of this one, or fewer.
            let churn = [0, 0, rng.int(0, 3), rng.int(0, 40)][rng.int(0, 3) as usize] as usize;
            let now = churned(&mut rng, churn);
            let given = (now.bodies.iter()).chain(&now.shapes).chain([&now.world]);
            for &handle in given {
                assert!(
                    ever.insert(handle),
                    "{at}: the handle {handle:#018x} was given out before in this process"
                );
            }
            let guest = &others[rng.int(0, others.len() as i64 - 1) as usize];
            let before = [hash(now.world), hash(guest.world)];
            // The worlds that went last, and some of the older ones.
            let last = old.len().saturating_sub(4);
            let older = (0..if last > 0 { 12 } else { 0 })
                .map(|_| rng.int(0, last as i64 - 1) as usize)
                .collect::<Vec<_>>();
            for gone in (older.into_iter().chain(last..old.len())).map(|k| &old[k]) {
                let what = "a destroyed world";
                let calls = calls_with_world(gone.world, now.bodies[0], now.shapes[0]);
                all_refused(&calls, what, gone.world);
                for &b in &gone.bodies {
                    let what = "a body of a destroyed world";
                    all_refused(&calls_with_body(now.world, b), what, b);
                }
                for &s in &gone.shapes {
                    let what = "a shape of a destroyed world";
                    all_refused(&calls_with_shape(now.world, s), what, s);
                }
                // The worlds in the other places refuse them too.
                let (b, s) = (gone.bodies[0], gone.shapes[0]);
                let what = "a handle of a destroyed world, in a world beside it";
                all_refused(&calls_with_body(guest.world, b), what, b);
                all_refused(&calls_with_shape(guest.world, s), what, s);
            }
            assert_eq!(
                [hash(now.world), hash(guest.world)],
                before,
                "{at}: a handle of a destroyed world changed a living one"
            );

            // N-oracle: the living handles are taken, so nothing above was refused because the
            // library refuses everything; and the copies name the same bodies.
            let mut named: Vec<u64> = states(now.world).iter().map(|s| s.body).collect();
            let mut living: Vec<u64> = now.living.iter().map(|(b, _)| *b).collect();
            named.sort_unstable();
            living.sort_unstable();
            assert_eq!(named, living, "{at}: the bodies the copied states name");
            for &(b, s) in &now.living {
                // SAFETY: a handle may be any number.
                let status = unsafe { phys_body_set_mass(now.world, b, 2.0) };
                assert_eq!(status, OK, "N-oracle, {at}: a living body");
                // SAFETY: as above.
                let status = unsafe { phys_shape_destroy(now.world, s) };
                assert_eq!(status, OK, "N-oracle, {at}: a living shape");
            }
            assert_ne!(hash(now.world), before[0], "N-oracle, {at}: the hash");
            steps(now.world, 1);
            destroy(now.world);
            old.push(now);
        }
        for other in others {
            destroy(other.world);
            old.push(other);
        }
    }

    // And after more worlds than a counter of 16 bits can tell apart.
    let small = WorldDesc {
        max_bodies: 1,
        max_shapes: 1,
        max_pairs: 1,
        ..world_desc(UNITY)
    };
    let others: Vec<u64> = (1..MAX_WORLDS).map(|_| world(&small)).collect();
    let first = world(&small);
    let first_body = body(first, &body_desc());
    let first_shape = shape(first, first_body, &shape_desc());
    destroy(first);
    for round in 0..LONG_ROUNDS {
        let now = world(&small);
        let b = body(now, &body_desc());
        let s = shape(now, b, &shape_desc());
        // SAFETY: a handle may be any number.
        let statuses = unsafe {
            [
                phys_world_destroy(first),
                phys_shape_destroy(now, first_shape),
                phys_body_set_mass(now, first_body, 2.0),
                phys_body_destroy(now, first_body),
            ]
        };
        assert_eq!(
            statuses, [INVALID_HANDLE; 4],
            "handles of a world destroyed {round} worlds ago, in its place: {first:#018x}, \
             {first_body:#018x}, {first_shape:#018x} against {now:#018x}, {b:#018x}, {s:#018x}"
        );
        destroy(now);
    }

    // And in worlds with long lives, whose one slot is used more often than a counter of 16 bits
    // can tell apart: the next world in the place must start above all of that.
    let mut before: [Vec<u64>; 2] = [Vec::new(), Vec::new()];
    for life in 0..LONG_LIVES {
        let now = world(&small);
        let mut given: [Vec<u64>; 2] = [Vec::new(), Vec::new()];
        for used in 1..=LONG_ROUNDS {
            let b = body(now, &body_desc());
            given[0].push(b);
            given[1].push(shape(now, b, &shape_desc()));
            if used < LONG_ROUNDS {
                // SAFETY: a handle may be any number.
                assert_eq!(unsafe { phys_body_destroy(now, b) }, OK, "a living body");
            }
        }
        for &handle in given[0].iter().chain(&given[1]).chain([&now]) {
            assert!(
                ever.insert(handle),
                "long life {life}: the handle {handle:#018x} was given out before in this process"
            );
        }
        for (&b, &s) in before[0].iter().zip(&before[1]) {
            // SAFETY: as above.
            let statuses = unsafe { [phys_body_set_mass(now, b, 2.0), phys_shape_destroy(now, s)] };
            assert_eq!(
                statuses, [INVALID_HANDLE; 2],
                "long life {life}: {b:#018x} and {s:#018x} are of the world before"
            );
        }
        // SAFETY: as above.
        let status = unsafe { phys_body_set_mass(now, given[0][LONG_ROUNDS - 1], 2.0) };
        assert_eq!(status, OK, "N-oracle, long life {life}: the living body");
        destroy(now);
        before = given;
    }
    others.into_iter().for_each(destroy);
}

// Catches: a body or a shape of a destroyed world that the world in its place takes for its
// own, at once when 63 worlds live (finding M3 of the Phase 5 test review), or after 64 worlds,
// or after 65,536, or after a world in which one slot was used 256 or 65,536 times; a generation
// of the world that is mixed into the handle and can meet another one (added, with one step for
// each world; or by XOR).
// Negative checks (N-oracle, inside): the living handles of every world are taken. N-mutation,
// in the plan fix run: the handles of the plan before D-049 and three other ways to mix the
// world in fail this test (`docs/phases/phase-05/PLAN.md` section 17).
#[test]
fn at_05_02_handles_of_destroyed_worlds() {
    const NAME: &str = "at_05_02_handles_of_destroyed_worlds";
    if child::part().is_some() {
        destroyed_worlds();
        child::done();
        return;
    }
    let ended = child::run(NAME, "destroyed worlds");
    assert!(
        ended.finished,
        "the process that keeps handles of destroyed worlds did not get to its end: {}",
        ended.told
    );
}

// ---------------------------------------------------------------- two calls at once

// Catches: no busy flag, so that two threads change one world at the same time; a flag that is
// not given back after a call, after a refused one included; a flag for the whole library, so
// that one world stops the others.
// Negative check (N-oracle): the steps that were accepted, taken one after another in a twin
// world, give the same state: a `Busy` that had done part of its work would show.
#[test]
fn at_05_02_two_calls_at_once() {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    /// Steps of the first thread, at least. It goes on until the other has met `Busy`.
    const STEPS: u64 = 200;
    /// And at most: a library without the flag ends here.
    const MOST: u64 = 200_000;
    const BODIES: u32 = 400;

    let desc = WorldDesc {
        max_bodies: BODIES,
        max_shapes: BODIES,
        max_pairs: 1 << 16,
        ..world_desc(UNITY)
    };
    let fill = |w: u64| {
        for k in 0..BODIES {
            let b = body(
                w,
                &BodyDesc {
                    position: [3.5 * (k % 20) as f32, 3.5 * (k / 20) as f32, 0.0],
                    angular_velocity: [0.1, 0.2, 0.01 * k as f32],
                    gravity_scale: 0.0,
                    ..body_desc()
                },
            );
            shape(w, b, &shape_desc());
        }
    };
    let (shared, twin, apart) = (world(&desc), world(&desc), world(&desc));
    [shared, twin, apart].into_iter().for_each(fill);
    let done = AtomicBool::new(false);
    let (accepted, busy) = (AtomicU64::new(0), AtomicU64::new(0));
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut tries = 0u64;
            while tries < STEPS || (busy.load(Ordering::SeqCst) == 0 && tries < MOST) {
                match step(shared).0 {
                    OK => accepted.fetch_add(1, Ordering::SeqCst),
                    BUSY => busy.fetch_add(1, Ordering::SeqCst),
                    other => panic!("a step beside another call gave status {other}"),
                };
                tries += 1;
            }
            done.store(true, Ordering::SeqCst);
        });
        // The other thread steps the same world, and one that nobody else uses.
        while !done.load(Ordering::SeqCst) {
            match step(shared).0 {
                OK => accepted.fetch_add(1, Ordering::SeqCst),
                BUSY => busy.fetch_add(1, Ordering::SeqCst),
                other => panic!("a step beside another call gave status {other}"),
            };
            steps(apart, 1);
        }
    });
    let (accepted, busy) = (accepted.into_inner(), busy.into_inner());
    println!("AT-05-02: {accepted} steps accepted, {busy} refused with Busy");
    assert!(busy > 0, "two threads stepped one world, neither was told");
    steps(twin, accepted);
    assert_eq!(
        hash(shared),
        hash(twin),
        "{accepted} steps from two threads against the same steps from one"
    );
    [shared, twin, apart].into_iter().for_each(destroy);
}
