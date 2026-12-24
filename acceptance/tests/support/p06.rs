//! Helpers and oracles of the Phase 6 acceptance tests (`docs/spec/ACCEPTANCE.md` section 1 and
//! AT-06-01 to AT-06-06). A test file includes this file once, after the Phase 3 one, which the
//! files here use (`crate::p03`):
//!
//! ```text
//! #[path = "support/p03.rs"]
//! mod p03;
//! #[path = "support/p06.rs"]
//! mod p06;
//! ```
//!
//! **Oracles** (`overlap`, `distance`, `region`) are written from the mathematics in `f64` and
//! import nothing from the engine: the overlap checker, the distance oracle with the first touch
//! of a cast, and the true contact polygon. `judge` holds the pass rules and the wrong models
//! they must reject. `shapes` makes the shapes and the pairs. `engine` is the only file that
//! calls the engine; it computes no expected value.
//!
//! Each test binary uses only part of this folder, so unused items are allowed here.

#[allow(dead_code)]
#[path = "p06_distance.rs"]
pub mod distance;
#[allow(dead_code)]
#[path = "p06_engine.rs"]
pub mod engine;
#[allow(dead_code)]
#[path = "p06_judge.rs"]
pub mod judge;
#[allow(dead_code)]
#[path = "p06_overlap.rs"]
pub mod overlap;
#[allow(dead_code)]
#[path = "p06_region.rs"]
pub mod region;
#[allow(dead_code)]
#[path = "p06_shapes.rs"]
pub mod shapes;

use std::sync::atomic::{AtomicUsize, Ordering};

/// Runs `work` once for each number below `count`, on as many threads as the computer has
/// processors, and gives the results back in the order of the numbers. Each piece of work has a
/// generator of its own, so the number of threads changes how long it takes and nothing else. A
/// panic in one piece ends the test with that panic.
#[allow(dead_code)]
pub fn on_all_processors<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(count.max(1));
    let mut all: Vec<(usize, T)> = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut own = Vec::new();
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        if k >= count {
                            return own;
                        }
                        own.push((k, work(k)));
                    }
                })
            })
            .collect();
        for worker in running {
            match worker.join() {
                Ok(own) => all.extend(own),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
    });
    all.sort_by_key(|(k, _)| *k);
    all.into_iter().map(|(_, t)| t).collect()
}
