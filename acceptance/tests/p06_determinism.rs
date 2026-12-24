//! Gate item E5 in Phase 6: "AT-03-09's CI hash comparison, with each phase's scenes added"
//! (`docs/ROADMAP.md`, "Every gate"; `docs/spec/ACCEPTANCE.md` AT-03-09).
//!
//! Phase 6 adds functions and no state, so the hash of a world says nothing about them. What is
//! hashed here is every bit of what they return for the same pairs of shapes. On one platform, in
//! one build profile, the test:
//! 1. asks everything twice and compares;
//! 2. holds the depth to the oracle of AT-06-01, so that the hashes are of right answers;
//! 3. writes the hashes as text lines to `target/tmp/p06-hashes-<os>-<arch>-<profile>.txt` and to
//!    standard output, in the form of the files of Phases 3 to 5.
//!
//! What it cannot do alone: compare platforms. The CI job `hashes` does that once the user has
//! applied `docs/phases/phase-06/P06-ci-hashes.patch`.
//!
//! Every number of a pair is drawn with `+`, `*`, `/` and `sqrt` only, which IEEE 754 rounds the
//! same way everywhere, so a difference between two platforms is never the test's own. (The other
//! tests of this phase draw with `sin` and `cos`.)

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p06::engine::Pair;
use p06::overlap::overlap;
use p06::shapes::{KINDS, Kind, Placed, Shape};
use phys_collision::{CastStatus, DistanceStatus, LimitHits, SPECULATIVE_MARGIN};
use phys_math::Vec3;
use std::io::Write;

/// Pairs for each seed and each of the 16 ordered pairs of kinds.
const PAIRS: usize = 60;
const FUNCTIONS: [&str; 4] = [
    "at-06-distance",
    "at-06-penetration",
    "at-06-contact",
    "at-06-cast",
];

/// The numbers of one answer, one after the other.
#[derive(Default)]
struct Bits(Vec<u8>);

impl Bits {
    fn int(&mut self, x: u32) {
        self.0.extend(x.to_le_bytes());
    }

    fn real(&mut self, x: f32) {
        self.int(x.to_bits());
    }

    fn vector(&mut self, v: Vec3) {
        for x in [v.x, v.y, v.z] {
            self.real(x);
        }
    }
}

fn direction(rng: &mut Rng) -> V3 {
    loop {
        let v = [0; 3].map(|_: i32| rng.range(-1.0, 1.0));
        let squared = dot(v, v);
        if squared > 0.01 && squared <= 1.0 {
            return scale(v, 1.0 / squared.sqrt());
        }
    }
}

fn rotation(rng: &mut Rng) -> Q4 {
    loop {
        let q = [0; 4].map(|_: i32| rng.range(-1.0, 1.0));
        let squared: f64 = q.iter().map(|x| x * x).sum();
        if squared > 0.01 && squared <= 1.0 {
            return q.map(|x| x / squared.sqrt());
        }
    }
}

/// A shape, and how far along each axis it reaches.
fn shape(rng: &mut Rng, kind: Kind) -> (Shape, V3) {
    // 0.02 to 5 m, the small ones as often as the large ones, more or less.
    let share = rng.range(0.0, 1.0);
    let size = 0.02 + 4.98 * share * share * share;
    let half = [0; 3].map(|_: i32| size * rng.range(0.1, 1.0));
    match kind {
        Kind::Sphere => (Shape::sphere(size), [size; 3]),
        Kind::Box => (Shape::cuboid(half), half),
        Kind::Capsule => {
            let (long, thick) = (half[0], half[1]);
            (Shape::capsule(long, thick), [thick, long + thick, thick])
        }
        Kind::Hull => {
            let corners: Vec<V3> = (0..rng.int(6, 24))
                .map(|_| {
                    let d = direction(rng);
                    [half[0] * d[0], half[1] * d[1], half[2] * d[2]]
                })
                .collect();
            (Shape::hull(&corners), half)
        }
    }
}

/// Two shapes: apart, just touching or far into each other. One pair in four has its axes along
/// the world's and lies exactly side by side: there many directions are equally good, and which
/// one is taken must not depend on the last bit.
fn pair(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> (Placed, Placed) {
    let ((a, reach_a), (b, reach_b)) = (shape(rng, kinds.0), shape(rng, kinds.1));
    let at = scale(direction(rng), rng.range(0.0, 100.0));
    if index.is_multiple_of(4) {
        let axis = rng.int(0, 2) as usize;
        let mut off = [0.0; 3];
        off[axis] = reach_a[axis] + reach_b[axis];
        return (
            Placed::new(a, [0.0; 3], IDENTITY_Q),
            Placed::new(b, off, IDENTITY_Q),
        );
    }
    let far = norm(reach_a) + norm(reach_b);
    let off = scale(direction(rng), far * rng.range(0.0, 1.0));
    (
        Placed::new(a, at, rotation(rng)),
        Placed::new(b, add(at, off), rotation(rng)),
    )
}

/// What the four functions say about one pair.
fn ask(a: &Placed, b: &Placed, motion: [f32; 3], hits: &mut LimitHits) -> [Bits; 4] {
    let pair = Pair::new(a, b);
    let mut all: [Bits; 4] = Default::default();
    let [distance, penetration, contact, cast] = &mut all;

    let d = pair.distance(hits);
    distance.int(match d.status {
        DistanceStatus::Separated => 0,
        DistanceStatus::Overlapping => 1,
        DistanceStatus::IterationLimit => 2,
    });
    distance.real(d.distance);
    distance.vector(d.on_a);
    distance.vector(d.on_b);
    distance.int(d.iterations);

    if let Some(p) = pair.penetration(hits) {
        penetration.real(p.depth);
        penetration.vector(p.normal);
        penetration.int(u32::from(p.limit_hit));
    }

    let c = pair.contact(SPECULATIVE_MARGIN, hits);
    contact.vector(c.normal);
    contact.int(u32::from(c.limit_hit));
    contact.int(c.count);
    for p in &c.points[..c.count as usize] {
        contact.vector(p.on_a);
        contact.vector(p.on_b);
        contact.real(p.separation);
        contact.int(p.feature);
    }

    let t = pair.cast(motion, hits);
    cast.int(match t.status {
        CastStatus::Hit => 0,
        CastStatus::Miss => 1,
        CastStatus::IterationLimit => 2,
    });
    cast.real(t.fraction);
    cast.vector(t.normal);
    cast.int(t.iterations);
    all
}

/// The bytes of everything the functions say about the pairs of one seed and one pair of kinds.
/// With `nudge` every shape B is one `f32` further along: the N-oracle.
fn run(seed: u64, kinds: usize, nudge: bool) -> [Vec<u8>; 4] {
    let mut rng = Rng::new(seed, 0x0309_0600 + kinds as u64);
    let kinds = (KINDS[kinds / 4], KINDS[kinds % 4]);
    let mut hits = LimitHits::default();
    let mut all: [Vec<u8>; 4] = Default::default();
    let mut overlapping = 0;
    for index in 0..PAIRS {
        let (a, mut b) = pair(&mut rng, kinds, index);
        let motion = v3_to_f32(scale(direction(&mut rng), rng.range(0.01, 10.0)));
        if nudge {
            b.pos32 = b.pos32.map(|x| f32::from_bits(x.to_bits() + 1));
        }
        let said = ask(&a, &b, motion, &mut hits);
        if !nudge {
            // The rule of AT-06-01 for the depth, "within 1e-4 relative + 2e-5 m", and 4 steps of
            // `f32` at 100 m from the origin (AT-06-04).
            let limit = |x: f64| 1.0e-4 * x + 2.0e-5 + 4.0 * ulp32(100.0);
            let depth = overlap(&a, &b).map(|o| o.depth);
            overlapping += usize::from(depth.is_some());
            let got = said[1].0.first_chunk::<4>().map(|x| f32::from_le_bytes(*x));
            let (depth, got) = (depth.unwrap_or(0.0), f64::from(got.unwrap_or(0.0)));
            assert!(
                within((depth - got).abs(), limit(depth)),
                "seed {seed:#x}, {kinds:?}, pair {index}: a depth of {got}, the oracle says {depth}\n\
                 {a:?}\n{b:?}"
            );
        }
        for (all, one) in all.iter_mut().zip(said) {
            all.extend(one.0);
        }
    }
    assert!(
        nudge || overlapping * 5 > PAIRS && overlapping * 5 < 5 * PAIRS,
        "N-oracle: {overlapping} of {PAIRS} pairs of {kinds:?} overlap"
    );
    all[0].extend(hits.distance.to_le_bytes());
    all[3].extend(hits.cast.to_le_bytes());
    all
}

// Catches: an answer that depends on what was asked before, or on memory that was not written; with
// the CI job, which reads this file: a multiplication and an addition fused into one, or a function
// of the platform's library, anywhere in the narrow-phase; a choice between two equally good
// directions or points that the last bit decides; and a difference between debug and release.
// Negative check (N-oracle): shapes that are one `f32` further along change the hash of every
// function, for every seed and every pair of kinds.
#[test]
fn at_03_09_same_hashes_run_against_run_on_the_pairs_of_phase_6() {
    let mut text = String::from("p06-hashes format 1\n");
    for seed in seeds() {
        for kinds in 0..KINDS.len() * KINDS.len() {
            let (first, again) = (run(seed, kinds, false), run(seed, kinds, false));
            let nudged = run(seed, kinds, true);
            for (k, function) in FUNCTIONS.iter().enumerate() {
                assert!(
                    first[k] == again[k],
                    "{function}, seed {seed:#x}, pair of kinds {kinds}: two runs differ"
                );
                assert!(
                    first[k] != nudged[k],
                    "N-oracle, {function}, seed {seed:#x}, pair of kinds {kinds}: shapes one f32 \
                     further along give the same answers"
                );
                text.push_str(&format!(
                    "{function} seed={seed:#018x} case={kinds} pairs={PAIRS} all={:016x}\n",
                    fnv1a(&first[k])
                ));
            }
        }
    }

    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let platform = format!(
        "{}-{}-{profile}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("p06-hashes-{platform}.txt"));
    std::fs::write(&path, &text).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));

    // Directly, because the harness captures `println!` of a passing test, and the CI log
    // must show these lines.
    let note = format!(
        "p06-hashes platform={platform} lines={} file={}\np06-hashes not run by this job: \
         wasm32 (no test runner in CI)\n",
        text.lines().count(),
        path.display()
    );
    let mut out = std::io::stdout().lock();
    out.write_all(note.as_bytes())
        .and_then(|()| out.write_all(text.as_bytes()))
        .expect("standard output");
}
