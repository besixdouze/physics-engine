//! AT-05-03: the floating-point environment probe (`docs/spec/ACCEPTANCE.md` section 3,
//! Phase 5; `docs/spec/DETERMINISM.md` rules 11 and 12). Through the C interface, on the
//! three native platforms. wasm32 has no such settings.

#[path = "support/p05_float.rs"]
mod float;
#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use p03::num::{scale, v3_to_f32};
use p03::rng::{Rng, seeds};
use p05::abi::*;
use p05::child;

/// AT-05-03: "with the default settings the probe must not fire in 10,000 steps".
const QUIET_STEPS: u64 = 10_000;
/// Cases for each seed (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
const CASES: usize = 100;
const BODIES: usize = 8;

/// A few bodies that spin and fall a little, with the numbers of one case.
fn scene(rng: &mut Rng) -> (u64, Vec<(u64, u64)>) {
    let w = world(&WorldDesc {
        gravity: [0.0, -0.001, 0.0],
        ..world_desc(UNITY)
    });
    let made = (0..BODIES)
        .map(|k| {
            let spin = rng.range(0.0, 10.0);
            let b = body(
                w,
                &BodyDesc {
                    position: [5.0 * k as f32, 0.0, 0.0],
                    rotation: p03::num::q4_to_f32(rng.quat()),
                    angular_velocity: v3_to_f32(scale(rng.unit_vec(), spin)),
                    ..body_desc()
                },
            );
            (b, shape(w, b, &shape_desc()))
        })
        .collect();
    (w, made)
}

/// Two things wrong in one call (PLAN.md 4.2): a poisoned world says so whatever the settings are,
/// and no world is none. In a process of its own, because it forces a panic: without the guard that
/// ends the process.
fn a_poisoned_world() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x1503);
        for case in 0..CASES {
            let (w, _) = scene(&mut rng);
            steps(w, rng.int(0, 5) as u64);
            // SAFETY: a handle may be any number.
            assert_eq!(unsafe { phys_debug_force_panic(w) }, PANIC, "N-oracle");
            for setting in &float::SETTINGS {
                let mut report = step_report();
                let (poisoned, _) =
                    // SAFETY: the pointer is to a living value of the declared type.
                    float::under(Some(setting), || unsafe { phys_world_step(w, &mut report) });
                let (none, _) =
                    // SAFETY: as above.
                    float::under(Some(setting), || unsafe { phys_world_step(0, &mut report) });
                assert_eq!(
                    (poisoned, none),
                    (WORLD_POISONED, INVALID_HANDLE),
                    "\"{}\", seed {seed:#x}, case {case}: a poisoned world and no world",
                    setting.name
                );
            }
            destroy(w);
        }
    }
}

// Catches: results that silently differ under a host's float settings; a probe in the step
// and not in the other calls that change the world; a probe that the compiler worked out
// beforehand, so that it never fires; a probe for flushed results only, which denormals-are-
// zero passes; a library that sets the environment itself (rule 11) in place of saying so; a
// refused call that did part of its work.
// Negative checks: N-oracle: each setting changes arithmetic as its name says
// (`check_the_settings`); with the default settings the same calls succeed and nothing fires in
// 10,000 steps. N-mutation, in the build run and at the gate: without the probe the calls
// succeed and this test fails.
#[test]
fn at_05_03_float_environment() {
    if child::part().is_some() {
        a_poisoned_world();
        child::done();
        return;
    }
    float::check_the_settings();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0503);
        for case in 0..CASES {
            let (w, made) = scene(&mut rng);
            steps(w, rng.int(0, 5) as u64);
            let before = hash(w);
            let (body_0, shape_0) = made[rng.int(0, BODIES as i64 - 1) as usize];
            let (world_desc, body_desc, shape_desc) =
                (world_desc(UNITY), body_desc(), shape_desc());
            for setting in &float::SETTINGS {
                // "At each FFI call that steps or mutates" (rule 12). Each is made under the
                // setting; nothing in the closures can panic.
                let (mut out, mut report) = (77u64, step_report());
                // SAFETY, for all: the pointers are to living values of the declared types; a
                // handle may be any number.
                let numbers = [0.5f32; 3];
                let calls: [(&str, (u32, bool)); 9] = [
                    (
                        "phys_body_apply_impulse",
                        float::under(Some(setting), || unsafe {
                            phys_body_apply_impulse(w, body_0, numbers.as_ptr(), numbers.as_ptr())
                        }),
                    ),
                    // Two things wrong: the settings come before the pointers (PLAN.md 4.2).
                    (
                        "phys_body_create, with no description,",
                        float::under(Some(setting), || unsafe {
                            phys_body_create(w, std::ptr::null(), &mut out)
                        }),
                    ),
                    (
                        "phys_world_create",
                        float::under(Some(setting), || unsafe {
                            phys_world_create(VERSION, &world_desc, &mut out)
                        }),
                    ),
                    (
                        "phys_world_step",
                        float::under(Some(setting), || unsafe { phys_world_step(w, &mut report) }),
                    ),
                    (
                        "phys_body_create",
                        float::under(Some(setting), || unsafe {
                            phys_body_create(w, &body_desc, &mut out)
                        }),
                    ),
                    (
                        "phys_body_set_mass",
                        float::under(Some(setting), || unsafe {
                            phys_body_set_mass(w, body_0, 3.0)
                        }),
                    ),
                    (
                        "phys_shape_create",
                        float::under(Some(setting), || unsafe {
                            phys_shape_create(w, body_0, &shape_desc, &mut out)
                        }),
                    ),
                    (
                        "phys_shape_destroy",
                        float::under(Some(setting), || unsafe { phys_shape_destroy(w, shape_0) }),
                    ),
                    (
                        "phys_body_destroy",
                        float::under(Some(setting), || unsafe { phys_body_destroy(w, body_0) }),
                    ),
                ];
                for (name, (status, untouched)) in calls {
                    let at = format!("{name} with \"{}\", seed {seed:#x}, {case}", setting.name);
                    assert_eq!(status, FP_ENVIRONMENT, "{at}");
                    assert!(untouched, "{at}: the library changed the float settings");
                }
                assert_eq!(out, 77, "a refused call wrote a handle");
                assert_eq!(
                    hash(w),
                    before,
                    "\"{}\", seed {seed:#x}, case {case}: the state hash changed",
                    setting.name
                );
                assert_eq!(
                    last_error(w).0.status,
                    FP_ENVIRONMENT,
                    "\"{}\": the last error",
                    setting.name
                );
            }
            // N-oracle: the same calls with the default settings.
            let (status, untouched) = float::under(None, || step(w).0);
            assert_eq!((status, untouched), (OK, true), "N-oracle: the default");
            assert_ne!(hash(w), before, "N-oracle: a step changes the hash");
            assert_eq!(push(w, body_0, [0.5; 3], [0.5; 3]), OK, "N-oracle");
            // SAFETY: a handle may be any number.
            unsafe {
                assert_eq!(phys_body_set_mass(w, body_0, 3.0), OK, "N-oracle");
                assert_eq!(phys_shape_destroy(w, shape_0), OK, "N-oracle");
                assert_eq!(phys_body_destroy(w, body_0), OK, "N-oracle");
            }
            destroy(w);
        }

        let (w, _) = scene(&mut rng);
        for tick in 0..QUIET_STEPS {
            let (status, _) = step(w);
            assert_eq!(status, OK, "seed {seed:#x}: the default, tick {tick}");
        }
        destroy(w);
    }
    let ended = child::run("at_05_03_float_environment", "a poisoned world");
    assert!(
        ended.finished,
        "the process with a poisoned world did not get to its end: {}",
        ended.told
    );
    let names: Vec<&str> = float::SETTINGS.iter().map(|s| s.name).collect();
    println!(
        "AT-05-03 on {}-{}: {names:?}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
}
