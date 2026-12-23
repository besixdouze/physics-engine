//! Gate item E6 in Phase 5: "No heap allocation inside `World::step()` after warm-up"
//! (`docs/ROADMAP.md`, "Every gate"), for the calls a host makes in every frame: the step, the
//! copy of the poses, a push and a new mass through the C interface.
//!
//! A test binary of its own with one test in it: `support/p04_counting.rs` replaces the global
//! allocator.

#[path = "support/p04_counting.rs"]
mod counting;
#[path = "support/p03.rs"]
mod p03;
#[path = "support/p05.rs"]
mod p05;

use counting::{NOTHING, watch};
use p03::num::{q4_to_f32, scale, v3_to_f32};
use p03::rng::{Rng, seeds};
use p05::abi::*;

const BODIES: u32 = 200;
const TICKS: usize = 300;
/// "After warm-up": the steps before the counting starts.
const WARM_UP: u64 = 5;

// Catches: a C layer that puts the states, a report or a status into a `Vec` or a `String` in
// every call; a guard that allocates when nothing panics; a step that allocates once bodies
// move and pairs come and go.
// Negative checks (N-oracle): the counter counts (`check_the_counter`); making a world through
// the same interface is counted.
#[test]
fn e6_the_calls_of_every_frame_allocate_nothing() {
    counting::check_the_counter();
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0506);
        let desc = WorldDesc {
            max_bodies: BODIES,
            max_shapes: BODIES,
            max_pairs: BODIES * BODIES / 2,
            ..world_desc(UNITY)
        };
        let (w, counts) = watch(|| world(&desc));
        assert!(
            counts[0] > 0,
            "N-oracle: making a world is not counted as allocating"
        );
        let mut bodies = Vec::new();
        for k in 0..BODIES {
            let speed = rng.range(0.0, 10.0);
            let given = BodyDesc {
                position: v3_to_f32(scale(rng.unit_vec(), rng.range(0.0, 15.0))),
                rotation: q4_to_f32(rng.quat()),
                linear_velocity: v3_to_f32(scale(rng.unit_vec(), speed)),
                angular_velocity: v3_to_f32(scale(rng.unit_vec(), speed)),
                mass: if k % 2 == 0 { 3.0 } else { 0.0 },
                ..body_desc()
            };
            let b = body(w, &given);
            shape(w, b, &shape_desc());
            bodies.push(b);
        }
        steps(w, WARM_UP);
        let mut out = vec![NO_STATE; BODIES as usize];
        let (mut count, mut pairs) = (0u32, 0u64);
        for tick in 0..TICKS {
            let mut report = step_report();
            let pushed = bodies[tick % bodies.len()];
            let (statuses, counts) = watch(|| {
                // SAFETY: the pointers are to living values of the declared types, and the
                // buffer holds `BODIES` records.
                unsafe {
                    [
                        phys_world_step(w, &mut report),
                        phys_bodies_copy_states(w, out.as_mut_ptr(), BODIES, 64, &mut count),
                        // A refusal is an everyday answer too.
                        phys_bodies_copy_states(w, out.as_mut_ptr(), 1, 64, &mut count),
                        phys_world_step(0, &mut report),
                        push(w, pushed, [0.0, 0.5, 0.0], [0.0; 3]),
                        phys_body_set_mass(w, pushed, 1.0 + tick as f32),
                    ]
                }
            });
            assert_eq!(
                statuses,
                [OK, OK, BUFFER_TOO_SMALL, INVALID_HANDLE, OK, OK],
                "seed {seed:#x}, tick {tick}"
            );
            assert_eq!(
                counts, NOTHING,
                "seed {seed:#x}, tick {tick}: [allocations, frees, reallocations]"
            );
            pairs += u64::from(report.pairs);
        }
        assert!(pairs > 0, "N-oracle: the scene has no pairs at all");
        destroy(w);
    }
}
