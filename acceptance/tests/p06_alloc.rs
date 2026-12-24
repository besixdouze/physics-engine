//! Gate item E6 in Phase 6: "No heap allocation inside `World::step()` after warm-up"
//! (`docs/ROADMAP.md`, "Every gate"). The step does not call the narrow-phase before Phase 8
//! (`docs/phases/phase-06/PLAN.md`), so its functions are watched here, one call at a time.
//!
//! A test binary of its own with one test in it: `support/p04_counting.rs` replaces the global
//! allocator.

#[path = "support/p04_counting.rs"]
mod counting;
#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;

use counting::{NOTHING, watch};
use p03::num::{scale, v3_to_f32};
use p03::rng::{Rng, seeds};
use p06::engine::Pair;
use p06::shapes::{CASES, kind_pairs, pair};
use phys_collision::{LimitHits, SPECULATIVE_MARGIN};

/// Pairs of one kind pair and one case, for each seed.
const EACH: usize = 6;

// Catches: a clipped polygon, a list of directions or a simplex in a `Vec`; a panic that is caught
// and turned into an answer; a buffer that is taken with the first call and kept.
// Negative checks (N-oracle): the counter counts (`check_the_counter`); building the hulls of a pair
// is counted; and the pairs do have contacts, up to four points, and casts that hit.
#[test]
fn e6_the_narrow_phase_allocates_nothing() {
    counting::check_the_counter();
    let (mut points, mut hits_of_casts, mut built) = ([0u32; 5], 0, 0);
    for seed in seeds() {
        for (k, kinds) in kind_pairs().into_iter().enumerate() {
            let mut rng = Rng::new(seed, 0x0606_0600 + k as u64);
            for case in CASES {
                for index in 0..EACH {
                    let (a, b) = pair(&mut rng, kinds, case, index);
                    let motion = v3_to_f32(scale(rng.unit_vec(), rng.range(0.01, 10.0)));
                    let (engine, counts) = watch(|| Pair::new(&a, &b));
                    built += counts[0];
                    let mut hits = LimitHits::default();
                    let ((contact, cast), counts) = watch(|| {
                        std::hint::black_box(engine.distance(&mut hits));
                        std::hint::black_box(engine.penetration(&mut hits));
                        (
                            engine.contact(SPECULATIVE_MARGIN, &mut hits),
                            engine.cast(motion, &mut hits),
                        )
                    });
                    assert_eq!(
                        counts, NOTHING,
                        "seed {seed:#x}, {kinds:?}, {case:?}, pair {index}: [allocations, frees, \
                         reallocations]"
                    );
                    points[contact.count as usize] += 1;
                    hits_of_casts += usize::from(cast.status == phys_collision::CastStatus::Hit);
                }
            }
        }
    }
    println!("E6: contacts by their number of points {points:?}, casts that hit {hits_of_casts}");
    assert!(
        built > 0,
        "N-oracle: building hulls is not counted as allocating"
    );
    assert!(
        points.iter().all(|n| *n > 0) && hits_of_casts > 0,
        "N-oracle: contacts by their number of points: {points:?}, casts that hit: {hits_of_casts}"
    );
}
