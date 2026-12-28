//! `phys_bench`: the plain benchmark runner of `docs/benchmarks/BENCHMARKS.md`.
//!
//! It times the engine through the crates a game links. There is no benchmark-only switch
//! and no second copy of engine code (CLAUDE.md, "Never" 8). The one thing here that
//! computes what the engine computes in another way is the `plain_*` group: the vector
//! formulas written in plain `f32`. They exist only to be timed against the engine's, which
//! sum their products in `f64` (`docs/DECISIONS.md` D-033, point 10: "Measure the cost in
//! the build run"). Nothing else uses them, and their results are not the engine's.
//!
//! Usage:
//!
//! ```text
//! cargo run --release -p phys_bench -- <mode> [--blocks <folder>] [--out <file>] [--note <text>]...
//! ```
//!
//! Modes: `det`, `products`, `integrate`, `step`, `hash`, `snapshots`, from Phase 4
//! `pairs`, `refit`, `queries`, from Phase 5 `ffi`: a step and a reading of every body
//! through the C interface against the Rust calls, and from Phase 6 `contacts` (`contacts.rs`),
//! the only one that needs `--blocks`.
//!
//! Output: text lines on standard output, and the same lines in `<file>` with `--out`. A
//! line that starts with `#` is a note. The others are CSV with the columns of [`COLUMNS`],
//! those of `contacts` with columns of its own.
//! A `--note` is copied into the notes as it is given: it is how the machine, the compiler
//! and the commit get into the file (`BENCHMARKS.md`, rule 2).
//!
//! The clock is `std::time::Instant`. This tool is not a core crate; the engine itself has
//! no clock.

mod contacts;

use phys_dynamics::{BodyCold, BodyHot, BodyType, integrate};
use phys_ffi::convert::{self, Convention};
use phys_ffi::types::{
    PHYS_ABI_VERSION, PhysBodyDesc, PhysBodyState, PhysShapeDesc, PhysStepReport, PhysWorldDesc,
};
use phys_ffi::{
    phys_bodies_copy_states, phys_body_apply_impulse, phys_body_create, phys_shape_create,
    phys_world_create, phys_world_destroy, phys_world_state_hash, phys_world_step,
};
use phys_math::det;
use phys_world::{
    AssetId, AssetTable, BodyDesc, BodyHandle, BodyInfo, Capacities, Mat3, PhysError, Quat,
    QueryFilter, Ray, RayHit, RollbackSnapshot, ShapeDesc, ShapeHandle, ShapeKind, Vec3, WakeMode,
    World, WorldConfig,
};
use std::hint::black_box;
use std::time::Instant;

// ---- What is measured, and how often ------------------------------------------------------

/// `BENCHMARKS.md`, rule 6: "Each is the median of 5 runs, and the spread is shown."
const RUNS: usize = 5;
/// Rule 4: "over at least 1,000 ticks after 100 warm-up ticks". Used for every timing.
const WARM_UP: usize = 100;
const SAMPLES: usize = 1000;
/// Rule 4: "the count of ticks over 16.7 ms".
const FRAME_BUDGET_NS: u64 = 16_700_000;
/// Rows B4 to B6: "at 100, 200, 500 and 1,000 awake bodies".
const BODY_COUNTS: [u32; 4] = [100, 200, 500, 1000];
/// Calls in one sample of a function that takes a few nanoseconds. The clock of this
/// platform counts in steps of 100 ns, so one call cannot be timed alone.
const BATCH: usize = 8192;
/// Bodies in one sample of the integrator alone.
const INTEGRATOR_BODIES: usize = 1024;
/// Ticks a world runs before its state is hashed or saved, so that forces, velocities and
/// rotations are what a running game has.
const SETTLE_TICKS: u32 = 100;
/// Row B7 is 10,000 boxes; the smaller counts show how the time grows.
const CROWD_COUNTS: [u32; 3] = [100, 1000, 10_000];
/// Queries in one sample: one alone would be short against the clock's steps of 100 ns.
const QUERIES: usize = 256;
/// The rooms of the `pairs` scenes hold this many cubic metres for each body, at every count.
const ROOM_FOR_A_BODY: f32 = 51.2;
/// Ticks after which the bodies of the `pairs` scenes turn round, so that they stay together.
const TURN_ROUND: usize = 60;
/// One seed for every input. The same build times the same numbers every time.
const SEED: u64 = 0x0003_BE7C_0000_0001;
const HULL_ID: AssetId = 1;
/// The header and the end of a portable image (`docs/spec/SNAPSHOT.md` 2): 304 and 16
/// bytes. The rest is sections 2 to 10, which the state hash covers.
const HEADER_AND_END: usize = 304 + 16;

const COLUMNS: &str = "bench,case,size,run,samples,median_ns,p99_ns,worst_ns,min_median_ns,\
max_median_ns,per_item_ns,over_16_7_ms,awake_min,awake_max,refused,bytes";

/// What a time "for one call" means when the calls are timed in a pass.
const LOOP_NOTE: &str = "# these are times in a loop over independent inputs: the processor \
works on several calls at once and the compiler may use vector instructions, so one call inside \
a longer computation can cost more than per_item_ns";

const USAGE: &str = "usage: phys_bench \
<det|products|integrate|step|hash|snapshots|pairs|refit|queries|ffi> \
[--out <file>] [--note <text>]..., or: phys_bench contacts --blocks <folder that \
tools/comparison/contacts/blocks.py has written> [--out <file>] [--note <text>]...";

// ---- Seeded inputs --------------------------------------------------------------------------

/// SplitMix64 (Steele, Lea and Flood, "Fast splittable pseudorandom number generators",
/// 2014; the constants are the published ones). Written here so that the tool needs no
/// crate and no clock for its numbers.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From `low` to `high`, from 24 random bits.
    fn range(&mut self, low: f32, high: f32) -> f32 {
        let unit = (self.next_u64() >> 40) as f32 / (1u32 << 24) as f32;
        low + (high - low) * unit
    }

    /// Each component from `-reach` to `reach`.
    fn vec3(&mut self, reach: f32) -> Vec3 {
        Vec3::new(
            self.range(-reach, reach),
            self.range(-reach, reach),
            self.range(-reach, reach),
        )
    }

    /// A rotation: four numbers that are not all near zero, scaled to length 1.
    fn rotation(&mut self) -> Quat {
        loop {
            let q = Quat {
                x: self.range(-1.0, 1.0),
                y: self.range(-1.0, 1.0),
                z: self.range(-1.0, 1.0),
                w: self.range(-1.0, 1.0),
            };
            if q.length_squared_f64() > 0.01 {
                return q.normalized();
            }
        }
    }
}

fn inputs(rng: &mut Rng, low: f32, high: f32) -> Vec<f32> {
    (0..BATCH).map(|_| rng.range(low, high)).collect()
}

// ---- Timing and the report ------------------------------------------------------------------

struct Report {
    lines: Vec<String>,
}

impl Report {
    fn line(&mut self, text: impl Into<String>) {
        let text = text.into();
        println!("{text}");
        self.lines.push(text);
    }
}

fn nanos_since(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// `WARM_UP` calls that are not timed, then `SAMPLES` calls timed one by one, in
/// nanoseconds. What a call returns is dropped after the clock has stopped.
fn sample<R>(mut work: impl FnMut() -> R) -> Vec<u64> {
    for _ in 0..WARM_UP {
        drop(black_box(work()));
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        let result = work();
        let nanos = nanos_since(start);
        drop(black_box(result));
        samples.push(nanos);
    }
    samples
}

/// The samples of one run, and what a step said in it.
struct RunData {
    samples: Vec<u64>,
    /// The fewest and the most bodies a timed tick simulated.
    awake: Option<(u32, u32)>,
    /// Timed steps that returned an error.
    refused: Option<u32>,
}

/// `RUNS` runs of the same work.
fn runs<R>(mut work: impl FnMut() -> R) -> Vec<RunData> {
    (0..RUNS)
        .map(|_| RunData {
            samples: sample(&mut work),
            awake: None,
            refused: None,
        })
        .collect()
}

/// What a group of rows measures.
struct Case<'a> {
    bench: &'a str,
    name: &'a str,
    /// Bodies, or calls in one sample.
    size: u64,
    /// How many items one sample holds, for the column `per_item_ns`. 0 leaves it empty.
    items: u64,
    bytes: Option<u64>,
}

/// One CSV row.
struct Row {
    run: String,
    samples: usize,
    median: u64,
    p99: u64,
    worst: u64,
    /// The smallest and the largest median of the runs; only in the row of all runs.
    spread: Option<(u64, u64)>,
    over: usize,
    awake: Option<(u32, u32)>,
    refused: Option<u32>,
}

/// Nearest rank: the smallest sample that has at least `percent` of the samples at or
/// below it. `sorted` is in rising order.
fn percentile(sorted: &[u64], percent: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = (sorted.len() * percent)
        .div_ceil(100)
        .clamp(1, sorted.len());
    sorted[rank - 1]
}

fn text<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn format_row(case: &Case, row: &Row) -> String {
    let per_item = if case.items == 0 {
        String::new()
    } else {
        format!("{:.3}", row.median as f64 / case.items as f64)
    };
    format!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        case.bench,
        case.name,
        case.size,
        row.run,
        row.samples,
        row.median,
        row.p99,
        row.worst,
        text(row.spread.map(|(low, _)| low)),
        text(row.spread.map(|(_, high)| high)),
        per_item,
        row.over,
        text(row.awake.map(|(low, _)| low)),
        text(row.awake.map(|(_, high)| high)),
        text(row.refused),
        text(case.bytes),
    )
}

/// One row for each run, then the row of all runs: the median of the medians, their
/// spread, the median of the 99th percentiles and the worst sample of all.
fn emit(report: &mut Report, case: &Case, mut data: Vec<RunData>) {
    let mut medians = Vec::with_capacity(data.len());
    let mut p99s = Vec::with_capacity(data.len());
    let (mut worst, mut over, mut samples) = (0u64, 0usize, 0usize);
    let mut awake: Option<(u32, u32)> = None;
    let mut refused: Option<u32> = None;
    for (index, run) in data.iter_mut().enumerate() {
        run.samples.sort_unstable();
        let row = Row {
            run: (index + 1).to_string(),
            samples: run.samples.len(),
            median: percentile(&run.samples, 50),
            p99: percentile(&run.samples, 99),
            worst: run.samples.last().copied().unwrap_or(0),
            spread: None,
            over: run
                .samples
                .iter()
                .filter(|&&nanos| nanos > FRAME_BUDGET_NS)
                .count(),
            awake: run.awake,
            refused: run.refused,
        };
        report.line(format_row(case, &row));
        medians.push(row.median);
        p99s.push(row.p99);
        worst = worst.max(row.worst);
        over += row.over;
        samples += row.samples;
        if let Some((low, high)) = run.awake {
            awake = Some(match awake {
                Some((lowest, highest)) => (lowest.min(low), highest.max(high)),
                None => (low, high),
            });
        }
        if let Some(count) = run.refused {
            refused = Some(refused.unwrap_or(0) + count);
        }
    }
    medians.sort_unstable();
    p99s.sort_unstable();
    let all = Row {
        run: format!("median-of-{}", data.len()),
        samples,
        median: percentile(&medians, 50),
        p99: percentile(&p99s, 50),
        worst,
        spread: Some((
            medians.first().copied().unwrap_or(0),
            medians.last().copied().unwrap_or(0),
        )),
        over,
        awake,
        refused,
    };
    report.line(format_row(case, &all));
}

/// Times a pass of `count` calls. `work` returns a sum of result bits, so that no call
/// can be left out by the compiler.
fn time_calls(
    report: &mut Report,
    bench: &str,
    name: &str,
    count: usize,
    work: impl FnMut() -> u32,
) {
    let case = Case {
        bench,
        name,
        size: count as u64,
        items: count as u64,
        bytes: None,
    };
    emit(report, &case, runs(work));
}

// ---- det: the deterministic math functions ------------------------------------------------

/// A function of one number: the engine's, then the standard library's.
fn unary(
    report: &mut Report,
    name: &str,
    values: &[f32],
    engine: impl Fn(f32) -> f32,
    library: impl Fn(f32) -> f32,
) {
    time_calls(report, "det", &format!("{name}:det"), values.len(), || {
        let mut sum = 0u32;
        for &x in black_box(values) {
            sum = sum.wrapping_add(engine(x).to_bits());
        }
        sum
    });
    time_calls(report, "det", &format!("{name}:std"), values.len(), || {
        let mut sum = 0u32;
        for &x in black_box(values) {
            sum = sum.wrapping_add(library(x).to_bits());
        }
        sum
    });
}

/// The same for a function of two numbers.
fn binary(
    report: &mut Report,
    name: &str,
    values: &[(f32, f32)],
    engine: impl Fn(f32, f32) -> f32,
    library: impl Fn(f32, f32) -> f32,
) {
    time_calls(report, "det", &format!("{name}:det"), values.len(), || {
        let mut sum = 0u32;
        for &(a, b) in black_box(values) {
            sum = sum.wrapping_add(engine(a, b).to_bits());
        }
        sum
    });
    time_calls(report, "det", &format!("{name}:std"), values.len(), || {
        let mut sum = 0u32;
        for &(a, b) in black_box(values) {
            sum = sum.wrapping_add(library(a, b).to_bits());
        }
        sum
    });
}

fn bench_det(report: &mut Report) {
    report.line("# det: one sample is one pass over `size` seeded inputs; per_item_ns is one call");
    report.line(LOOP_NOTE);
    report.line(
        "# det: <function>:det is phys_math::det, the engine's. <function>:std is the f32 \
         method of the Rust standard library on this machine, timed for comparison only: the \
         engine never calls it, and its results differ between platforms",
    );
    let mut rng = Rng(SEED);
    let turn = inputs(&mut rng, -3.2, 3.2);
    let far = inputs(&mut rng, -1.0e5, 1.0e5);
    let huge = inputs(&mut rng, 1.0e29, 1.0e30);
    let unit = inputs(&mut rng, -1.0, 1.0);
    let ten = inputs(&mut rng, -10.0, 10.0);
    let twenty = inputs(&mut rng, -20.0, 20.0);
    let positive = inputs(&mut rng, 1.0e-3, 1.0e3);
    let pairs: Vec<(f32, f32)> = (0..BATCH)
        .map(|_| (rng.range(-10.0, 10.0), rng.range(-10.0, 10.0)))
        .collect();
    let bounds: Vec<(f32, f32, f32)> = (0..BATCH)
        .map(|_| {
            (
                rng.range(-10.0, 10.0),
                rng.range(-5.0, 0.0),
                rng.range(0.0, 5.0),
            )
        })
        .collect();

    unary(report, "sin |x|<=3.2", &turn, det::sin, f32::sin);
    unary(report, "sin |x|<=1e5", &far, det::sin, f32::sin);
    unary(report, "sin 1e29<=x<=1e30", &huge, det::sin, f32::sin);
    unary(report, "cos |x|<=3.2", &turn, det::cos, f32::cos);
    unary(report, "cos |x|<=1e5", &far, det::cos, f32::cos);
    unary(report, "tan |x|<=3.2", &turn, det::tan, f32::tan);
    unary(report, "tan |x|<=1e5", &far, det::tan, f32::tan);
    for (name, values) in [("sin_cos |x|<=3.2", &turn), ("sin_cos |x|<=1e5", &far)] {
        time_calls(report, "det", &format!("{name}:det"), values.len(), || {
            let mut sum = 0u32;
            for &x in black_box(&values[..]) {
                let (sin, cos) = det::sin_cos(x);
                sum = sum.wrapping_add(sin.to_bits()).wrapping_add(cos.to_bits());
            }
            sum
        });
        time_calls(report, "det", &format!("{name}:std"), values.len(), || {
            let mut sum = 0u32;
            for &x in black_box(&values[..]) {
                let (sin, cos) = x.sin_cos();
                sum = sum.wrapping_add(sin.to_bits()).wrapping_add(cos.to_bits());
            }
            sum
        });
    }
    unary(report, "asin |x|<=1", &unit, det::asin, f32::asin);
    unary(report, "acos |x|<=1", &unit, det::acos, f32::acos);
    unary(report, "atan |x|<=10", &ten, det::atan, f32::atan);
    binary(report, "atan2 |y| |x|<=10", &pairs, det::atan2, f32::atan2);
    unary(report, "exp |x|<=20", &twenty, det::exp, f32::exp);
    unary(report, "ln 1e-3<=x<=1e3", &positive, det::ln, f32::ln);
    unary(report, "sqrt 1e-3<=x<=1e3", &positive, det::sqrt, f32::sqrt);
    binary(report, "min |a| |b|<=10", &pairs, det::min, f32::min);
    binary(report, "max |a| |b|<=10", &pairs, det::max, f32::max);
    time_calls(report, "det", "clamp lo<=0<=hi:det", bounds.len(), || {
        let mut sum = 0u32;
        for &(x, low, high) in black_box(&bounds[..]) {
            sum = sum.wrapping_add(det::clamp(x, low, high).to_bits());
        }
        sum
    });
    time_calls(report, "det", "clamp lo<=0<=hi:std", bounds.len(), || {
        let mut sum = 0u32;
        for &(x, low, high) in black_box(&bounds[..]) {
            sum = sum.wrapping_add(x.clamp(low, high).to_bits());
        }
        sum
    });
}

// ---- products: sums of products in f64 against plain f32 ----------------------------------

// The plain formulas. NOT engine code: the engine's formulas of `phys_math::types`, line by
// line, with every sum in `f32`. A plain Hamilton product is up to 5.5 ulp off, which is
// why the engine does not compute this way (`docs/DECISIONS.md` D-033, point 10).

fn plain_dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn plain_cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn plain_length(a: Vec3) -> f32 {
    (a.x * a.x + a.y * a.y + a.z * a.z).sqrt()
}

fn parts(q: Quat) -> [f32; 4] {
    [q.x, q.y, q.z, q.w]
}

fn plain_hamilton(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

fn plain_quat_mul(a: Quat, b: Quat) -> Quat {
    let p = plain_hamilton(parts(a), parts(b));
    Quat {
        x: p[0],
        y: p[1],
        z: p[2],
        w: p[3],
    }
}

fn plain_rotate(q: Quat, v: Vec3) -> Vec3 {
    let q = parts(q);
    let n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    let p = plain_hamilton(
        plain_hamilton(q, [v.x, v.y, v.z, 0.0]),
        [-q[0], -q[1], -q[2], q[3]],
    );
    Vec3::new(p[0] / n2, p[1] / n2, p[2] / n2)
}

fn plain_turned(q: Quat, w: Vec3, h: f32) -> Quat {
    let half = h / 2.0;
    let p = plain_hamilton([w.x * half, w.y * half, w.z * half, 1.0], parts(q));
    let n = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2] + p[3] * p[3]).sqrt();
    Quat {
        x: p[0] / n,
        y: p[1] / n,
        z: p[2] / n,
        w: p[3] / n,
    }
}

fn plain_mat_vec(m: Mat3, v: Vec3) -> Vec3 {
    let [a, b, c] = m.cols;
    Vec3::new(
        a.x * v.x + b.x * v.y + c.x * v.z,
        a.y * v.x + b.y * v.y + c.y * v.z,
        a.z * v.x + b.z * v.y + c.z * v.z,
    )
}

fn plain_mat_mul(a: Mat3, b: Mat3) -> Mat3 {
    Mat3 {
        cols: [
            plain_mat_vec(a, b.cols[0]),
            plain_mat_vec(a, b.cols[1]),
            plain_mat_vec(a, b.cols[2]),
        ],
    }
}

fn bits3(v: Vec3) -> u32 {
    v.x.to_bits()
        .wrapping_add(v.y.to_bits())
        .wrapping_add(v.z.to_bits())
}

fn bits4(q: Quat) -> u32 {
    q.x.to_bits()
        .wrapping_add(q.y.to_bits())
        .wrapping_add(q.z.to_bits())
        .wrapping_add(q.w.to_bits())
}

fn bits9(m: Mat3) -> u32 {
    bits3(m.cols[0])
        .wrapping_add(bits3(m.cols[1]))
        .wrapping_add(bits3(m.cols[2]))
}

/// The engine's formula, then the plain one, on the same inputs.
fn both<T>(
    report: &mut Report,
    name: &str,
    values: &[T],
    engine: impl Fn(&T) -> u32,
    plain: impl Fn(&T) -> u32,
) {
    let engine_name = format!("{name}:engine (f64 sums)");
    time_calls(report, "products", &engine_name, values.len(), || {
        let mut sum = 0u32;
        for value in black_box(values) {
            sum = sum.wrapping_add(engine(value));
        }
        sum
    });
    let plain_name = format!("{name}:plain f32 (not the engine)");
    time_calls(report, "products", &plain_name, values.len(), || {
        let mut sum = 0u32;
        for value in black_box(values) {
            sum = sum.wrapping_add(plain(value));
        }
        sum
    });
}

fn bench_products(report: &mut Report) {
    report.line(
        "# products: one sample is one pass over `size` seeded inputs; per_item_ns is one call",
    );
    report.line(LOOP_NOTE);
    report.line(
        "# products: 'engine (f64 sums)' is phys_math as the engine uses it: products of f32 \
         summed in f64 and rounded once. 'plain f32 (not the engine)' is the same formula \
         with every sum in f32, written in this tool for this comparison only",
    );
    let mut rng = Rng(SEED ^ 0x70);
    let h = WorldConfig::default().tick_nanos as f32 / 4.0e9;
    let vectors: Vec<(Vec3, Vec3)> = (0..BATCH)
        .map(|_| (rng.vec3(10.0), rng.vec3(10.0)))
        .collect();
    let rotations: Vec<(Quat, Quat)> = (0..BATCH)
        .map(|_| (rng.rotation(), rng.rotation()))
        .collect();
    let turns: Vec<(Quat, Vec3)> = (0..BATCH)
        .map(|_| (rng.rotation(), rng.vec3(10.0)))
        .collect();
    let matrices: Vec<(Mat3, Mat3)> = rotations
        .iter()
        .map(|&(a, b)| (a.to_mat3(), b.to_mat3()))
        .collect();
    let matrix_vectors: Vec<(Mat3, Vec3)> = turns.iter().map(|&(q, v)| (q.to_mat3(), v)).collect();

    both(
        report,
        "Vec3::dot",
        &vectors,
        |&(a, b)| a.dot(b).to_bits(),
        |&(a, b)| plain_dot(a, b).to_bits(),
    );
    both(
        report,
        "Vec3::cross",
        &vectors,
        |&(a, b)| bits3(a.cross(b)),
        |&(a, b)| bits3(plain_cross(a, b)),
    );
    both(
        report,
        "Vec3::length",
        &vectors,
        |&(a, _)| a.length().to_bits(),
        |&(a, _)| plain_length(a).to_bits(),
    );
    both(
        report,
        "Quat * Quat",
        &rotations,
        |&(a, b)| bits4(a * b),
        |&(a, b)| bits4(plain_quat_mul(a, b)),
    );
    both(
        report,
        "Quat::rotate",
        &turns,
        |&(q, v)| bits3(q.rotate(v)),
        |&(q, v)| bits3(plain_rotate(q, v)),
    );
    both(
        report,
        "Quat::turned",
        &turns,
        |&(q, w)| bits4(q.turned(w, h)),
        |&(q, w)| bits4(plain_turned(q, w, h)),
    );
    both(
        report,
        "Mat3::mul_vec3",
        &matrix_vectors,
        |&(m, v)| bits3(m.mul_vec3(v)),
        |&(m, v)| bits3(plain_mat_vec(m, v)),
    );
    both(
        report,
        "Mat3 * Mat3",
        &matrices,
        |&(a, b)| bits9(a * b),
        |&(a, b)| bits9(plain_mat_mul(a, b)),
    );
}

// ---- integrate: the integrator alone --------------------------------------------------------

/// Body records for `phys_dynamics::integrate`, made directly: dynamic, enabled, awake.
/// `equal` gives every body three equal moments (a sphere), else the moments of a box.
/// `pushed` gives every body a pending force, a pending torque and damping.
fn integrator_bodies(count: usize, equal: bool, pushed: bool) -> (Vec<BodyHot>, Vec<BodyCold>) {
    let mut rng = Rng(SEED ^ 0x1A7E);
    (0..count)
        .map(|_| {
            let mut hot = BodyHot::EMPTY;
            hot.set_body_type(BodyType::Dynamic);
            hot.set_enabled(true);
            hot.position = rng.vec3(50.0);
            hot.orientation = rng.rotation();
            hot.linear_velocity = rng.vec3(5.0);
            hot.angular_velocity = rng.vec3(4.0);
            hot.inverse_mass = rng.range(0.01, 1.0);
            hot.inverse_inertia = if equal {
                // A sphere: I = 2/5 m r^2.
                let r = rng.range(0.2, 0.6);
                let d = 2.5 * hot.inverse_mass / (r * r);
                Vec3::new(d, d, d)
            } else {
                // A box with half sides a, b, c: I_x = m (b^2 + c^2) / 3, and so on.
                let (a, b, c) = (
                    rng.range(0.1, 0.5),
                    rng.range(0.1, 0.5),
                    rng.range(0.1, 0.5),
                );
                let m = 3.0 * hot.inverse_mass;
                Vec3::new(
                    m / (b * b + c * c),
                    m / (a * a + c * c),
                    m / (a * a + b * b),
                )
            };
            let mut cold = BodyCold::EMPTY;
            cold.principal_rotation = if equal {
                Quat::IDENTITY
            } else {
                rng.rotation()
            };
            cold.gravity_scale = 1.0;
            cold.generation = 1;
            cold.in_use = true;
            if pushed {
                cold.force = rng.vec3(10.0);
                cold.torque = rng.vec3(0.05);
                cold.linear_damping = 0.1;
                cold.angular_damping = 0.2;
            }
            (hot, cold)
        })
        .unzip()
}

fn bench_integrate(report: &mut Report) {
    report.line(
        "# integrate: one sample is one call of phys_dynamics::integrate for each of `size` \
         bodies with the substep of 60 Hz and 4 substeps; per_item_ns is one body for one \
         substep. The bodies start again from the same states in every run",
    );
    let gravity = WorldConfig::default().gravity;
    let h = WorldConfig::default().tick_nanos as f32 / 4.0e9;
    for (name, equal, pushed) in [
        ("free flight; three unequal moments", false, false),
        ("free flight; three equal moments", true, false),
        (
            "force and torque and damping; three unequal moments",
            false,
            true,
        ),
    ] {
        let (start, cold) = integrator_bodies(INTEGRATOR_BODIES, equal, pushed);
        let mut hot = start.clone();
        let mut data = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            hot.copy_from_slice(&start);
            let samples = sample(|| {
                let bodies = black_box(&mut hot[..]);
                for (hot, cold) in bodies.iter_mut().zip(black_box(&cold[..])) {
                    integrate(hot, cold, gravity, black_box(h));
                }
            });
            data.push(RunData {
                samples,
                awake: None,
                refused: None,
            });
        }
        // A state that left the finite numbers would be timed on other work.
        assert!(
            hot.iter().all(BodyHot::state_is_finite),
            "{name}: a body is no longer finite at the end of a run"
        );
        let case = Case {
            bench: "integrate",
            name,
            size: INTEGRATOR_BODIES as u64,
            items: INTEGRATOR_BODIES as u64,
            bytes: None,
        };
        emit(report, &case, data);
    }
}

// ---- The world of the whole-call timings ----------------------------------------------------

/// A world of bodies in free flight, its handles, and what a loader of its image needs.
struct Scene {
    world: World,
    bodies: Vec<BodyHandle>,
    table: AssetTable,
    capacities: Capacities,
}

/// A box that is narrower at the top: eight points, each a corner of the hull.
fn hull_points() -> [Vec3; 8] {
    let (x, y, z, top) = (0.4, 0.25, 0.3, 0.6);
    [
        Vec3::new(-x, -y, -z),
        Vec3::new(x, -y, -z),
        Vec3::new(x, -y, z),
        Vec3::new(-x, -y, z),
        Vec3::new(-x * top, y, -z * top),
        Vec3::new(x * top, y, -z * top),
        Vec3::new(x * top, y, z * top),
        Vec3::new(-x * top, y, z * top),
    ]
}

/// `bodies` dynamic bodies with seeded places, rotations and velocities: a sphere, a box, a
/// capsule and a hull in turn; every fifth body has a second shape, every third has
/// damping. The engine's default settings: 60 Hz, 4 substeps, gravity on. Nothing collides
/// yet and nothing falls asleep, so every body is simulated in every tick.
fn build_scene(bodies: u32) -> Scene {
    build_scene_in(bodies, 50.0)
}

/// The same in a cube whose half side is `reach` metres.
fn build_scene_in(bodies: u32, reach: f32) -> Scene {
    let capacities = Capacities {
        bodies,
        shapes: bodies * 2,
        assets: 1,
        ..Capacities::default()
    };
    let config = WorldConfig {
        capacities,
        ..WorldConfig::default()
    };
    let mut world = World::new(&config).expect("a world");
    let points = hull_points();
    world.register_hull(HULL_ID, &points).expect("a hull");
    let mut table = AssetTable::new(1).expect("an asset table");
    table.register_hull(HULL_ID, &points).expect("a hull");

    let mut rng = Rng(SEED);
    let mut handles = Vec::with_capacity(bodies as usize);
    for index in 0..bodies {
        let damped = index % 3 == 0;
        let body = world
            .create_body(&BodyDesc {
                position: rng.vec3(reach),
                rotation: rng.rotation(),
                linear_velocity: rng.vec3(5.0),
                angular_velocity: rng.vec3(4.0),
                linear_damping: if damped { 0.1 } else { 0.0 },
                angular_damping: if damped { 0.2 } else { 0.0 },
                user_tag: u64::from(index),
                ..BodyDesc::default()
            })
            .expect("room for the body");
        let kind = match index % 4 {
            0 => ShapeKind::Sphere {
                radius: rng.range(0.2, 0.6),
            },
            1 => ShapeKind::Box {
                half_extents: Vec3::new(
                    rng.range(0.1, 0.5),
                    rng.range(0.1, 0.5),
                    rng.range(0.1, 0.5),
                ),
            },
            2 => ShapeKind::Capsule {
                half_height: rng.range(0.2, 0.6),
                radius: rng.range(0.1, 0.3),
            },
            _ => ShapeKind::Hull { asset: HULL_ID },
        };
        world
            .create_shape(
                body,
                &ShapeDesc {
                    kind,
                    ..ShapeDesc::default()
                },
            )
            .expect("room for the shape");
        if index % 5 == 0 {
            world
                .create_shape(
                    body,
                    &ShapeDesc {
                        kind: ShapeKind::Sphere { radius: 0.2 },
                        local_position: Vec3::new(0.5, 0.3, 0.0),
                        ..ShapeDesc::default()
                    },
                )
                .expect("room for the second shape");
        }
        handles.push(body);
    }
    Scene {
        world,
        bodies: handles,
        table,
        capacities,
    }
}

/// What a game does between two ticks, here to every tenth body: a force off the centre
/// and a torque. Never timed.
fn push(scene: &mut Scene) {
    for (index, &body) in scene.bodies.iter().enumerate().step_by(10) {
        let at = scene
            .world
            .body_state(body)
            .expect("the body is alive")
            .position;
        let force = Vec3::new(0.0, 40.0 + index as f32 * 0.01, 0.0);
        scene
            .world
            .apply_force(body, force, at + Vec3::new(0.1, 0.0, 0.05))
            .expect("a finite force");
        scene
            .world
            .apply_torque(body, Vec3::new(0.0, 0.5, 0.0))
            .expect("a finite torque");
    }
}

/// The scene after `SETTLE_TICKS` ticks.
fn settled(bodies: u32) -> Scene {
    let mut scene = build_scene(bodies);
    for _ in 0..SETTLE_TICKS {
        push(&mut scene);
        scene.world.step().expect("a tick");
    }
    scene
}

/// The portable image of a world, in a buffer of exactly its length.
fn image_of(world: &World) -> Vec<u8> {
    let needed = match world.write_image(&mut []) {
        Err(PhysError::BufferTooSmall { needed }) => needed,
        other => panic!("an image written into no bytes: {other:?}"),
    };
    let mut bytes = vec![0u8; usize::try_from(needed).expect("an image that fits in memory")];
    let written = world.write_image(&mut bytes).expect("room for the image");
    assert_eq!(written, bytes.len());
    bytes
}

/// Image format version, determinism version and engine version, read from the header of
/// an image (`SNAPSHOT.md` 2: the `u32` at 8, 12 and 16).
fn versions() -> (u32, u32, u32) {
    let config = WorldConfig {
        capacities: Capacities {
            bodies: 0,
            shapes: 0,
            assets: 0,
            ..Capacities::default()
        },
        ..WorldConfig::default()
    };
    let image = image_of(&World::new(&config).expect("an empty world"));
    let word =
        |at: usize| u32::from_le_bytes([image[at], image[at + 1], image[at + 2], image[at + 3]]);
    (word(8), word(12), word(16))
}

// ---- step -----------------------------------------------------------------------------------

fn bench_step(report: &mut Report) {
    report.line(
        "# step: one sample is one World::step() of a world of `size` dynamic bodies in free \
         flight: a sphere, a box, a capsule and a hull in turn, every fifth with a second \
         shape, every third with damping; 60 Hz, 4 substeps, gravity on",
    );
    report.line(
        "# step: before every tick, outside the timing, every tenth body gets a force off its \
         centre and a torque",
    );
    report.line(
        "# step: nothing collides yet and nothing falls asleep. awake_min and awake_max are \
         the fewest and the most bodies that a timed tick simulated. refused counts the timed \
         steps that returned an error; their time is in the samples",
    );
    report.line(
        "# step: the scene is the one of the Phase 3 results; since Phase 4 the step also \
         finds the candidate pairs and keeps the boxes",
    );
    report.line("# step: per_item_ns is the median over (bodies x substeps)");
    for bodies in BODY_COUNTS {
        let mut data = Vec::with_capacity(RUNS);
        let mut substeps = 0;
        for _ in 0..RUNS {
            let mut scene = build_scene(bodies);
            substeps = scene.world.config().substeps;
            let mut samples = Vec::with_capacity(SAMPLES);
            let (mut low, mut high, mut refused) = (u32::MAX, 0u32, 0u32);
            for tick in 0..WARM_UP + SAMPLES {
                push(&mut scene);
                let start = Instant::now();
                let result = scene.world.step();
                let nanos = nanos_since(start);
                if tick < WARM_UP {
                    continue;
                }
                samples.push(nanos);
                match result {
                    Ok(counters) => {
                        low = low.min(counters.awake_bodies);
                        high = high.max(counters.awake_bodies);
                    }
                    Err(_) => refused += 1,
                }
            }
            data.push(RunData {
                samples,
                awake: Some((low.min(high), high)),
                refused: Some(refused),
            });
        }
        let case = Case {
            bench: "step",
            name: "World::step",
            size: u64::from(bodies),
            items: u64::from(bodies) * u64::from(substeps),
            bytes: None,
        };
        emit(report, &case, data);
    }
}

// ---- hash -----------------------------------------------------------------------------------

fn bench_hash(report: &mut Report) {
    report.line(format!(
        "# hash: one sample is one World::state_hash() of the world of the step benchmark \
         with `size` bodies, after {SETTLE_TICKS} ticks. bytes is what the hash covers: \
         sections 2 to 10 of the image. per_item_ns is the time for one byte"
    ));
    for bodies in BODY_COUNTS {
        let scene = settled(bodies);
        let bytes = (image_of(&scene.world).len() - HEADER_AND_END) as u64;
        let data = runs(|| scene.world.state_hash().expect("a hash"));
        let case = Case {
            bench: "hash",
            name: "World::state_hash",
            size: u64::from(bodies),
            items: bytes,
            bytes: Some(bytes),
        };
        emit(report, &case, data);
    }
}

// ---- snapshots ------------------------------------------------------------------------------

fn bench_snapshots(report: &mut Report) {
    report.line(format!(
        "# snapshots: the world of the step benchmark with `size` bodies, after \
         {SETTLE_TICKS} ticks. One sample is one call. bytes is the size of what is written \
         or read; per_item_ns is the time for one byte"
    ));
    report.line(
        "# snapshots: save_rollback writes into a snapshot that was saved into once before, \
         so its buffer has its size. read_image builds a new world from the image with all \
         of the loader's checks; the new world is dropped after the clock has stopped",
    );
    for bodies in BODY_COUNTS {
        let mut scene = settled(bodies);
        let size = u64::from(bodies);
        let saved_hash = scene.world.state_hash().expect("a hash");

        // The in-process snapshot.
        let mut snapshot = RollbackSnapshot::new();
        scene.world.save_rollback(&mut snapshot).expect("a save");
        let data = runs(|| scene.world.save_rollback(&mut snapshot).expect("a save"));
        let snapshot_bytes = snapshot.size_bytes() as u64;
        let case = Case {
            bench: "snapshots",
            name: "World::save_rollback",
            size,
            items: snapshot_bytes,
            bytes: Some(snapshot_bytes),
        };
        emit(report, &case, data);

        for _ in 0..3 {
            push(&mut scene);
            scene.world.step().expect("a tick");
        }
        let data = runs(|| scene.world.restore_rollback(&snapshot).expect("a restore"));
        assert_eq!(
            scene.world.state_hash().expect("a hash"),
            saved_hash,
            "a restore did not bring the saved state back"
        );
        let case = Case {
            bench: "snapshots",
            name: "World::restore_rollback",
            size,
            items: snapshot_bytes,
            bytes: Some(snapshot_bytes),
        };
        emit(report, &case, data);

        // The portable image.
        let mut image = image_of(&scene.world);
        let image_bytes = image.len() as u64;
        let data = runs(|| scene.world.write_image(&mut image).expect("room"));
        let case = Case {
            bench: "snapshots",
            name: "World::write_image",
            size,
            items: image_bytes,
            bytes: Some(image_bytes),
        };
        emit(report, &case, data);

        let data = runs(|| {
            World::read_image(&image, &scene.table, &scene.capacities)
                .expect("the engine's own image")
        });
        let loaded = World::read_image(&image, &scene.table, &scene.capacities)
            .expect("the engine's own image");
        assert_eq!(
            loaded.state_hash().expect("a hash"),
            saved_hash,
            "the loaded image is not the saved state"
        );
        let case = Case {
            bench: "snapshots",
            name: "World::read_image",
            size,
            items: image_bytes,
            bytes: Some(image_bytes),
        };
        emit(report, &case, data);
        report.line(format!(
            "# snapshots: checked at {bodies} bodies: a restore after 3 more ticks gives the \
             saved hash, and the world loaded from the image has the saved hash"
        ));
    }
}

// ---- pairs and refit: the broad-phase inside the step -----------------------------------------

/// Dynamic cubes without gravity. A cube has three equal moments, so the integrator takes
/// its short path and little of the step is anything but the broad-phase.
struct Crowd {
    world: World,
    bodies: Vec<BodyHandle>,
}

impl Crowd {
    fn new(bodies: u32) -> Crowd {
        let config = WorldConfig {
            gravity: Vec3::ZERO,
            capacities: Capacities {
                bodies,
                shapes: bodies,
                assets: 0,
                pairs: 1 << 20,
            },
            ..WorldConfig::default()
        };
        Crowd {
            world: World::new(&config).expect("a world"),
            bodies: Vec::with_capacity(bodies as usize),
        }
    }

    fn add(&mut self, body: &BodyDesc, side: Option<f32>) {
        let handle = self.world.create_body(body).expect("room for the body");
        if let Some(side) = side {
            let half = side / 2.0;
            let cube = ShapeDesc {
                kind: ShapeKind::Box {
                    half_extents: Vec3::new(half, half, half),
                },
                ..ShapeDesc::default()
            };
            self.world.create_shape(handle, &cube).expect("room");
        }
        self.bodies.push(handle);
    }

    /// Turns every body round: the same speed the other way. Never timed.
    fn turn_round(&mut self) {
        for &body in &self.bodies {
            let mut state = self.world.body_state(body).expect("alive");
            state.linear_velocity = state.linear_velocity.scale(-1.0);
            state.angular_velocity = state.angular_velocity.scale(-1.0);
            self.world
                .set_body_state(body, &state, WakeMode::Keep)
                .expect("a finite state");
        }
    }
}

/// Row B7: cubes with sides from 0.1 to 10 m, as many small ones as large ones on a scale
/// of ratios, in a room whose volume grows with their number. Up to 2 m/s on each axis.
/// Without `shapes`, the same bodies and no shape at all.
fn mixed_crowd(bodies: u32, shapes: bool) -> Crowd {
    let mut rng = Rng(SEED ^ 0xB7);
    let reach = (bodies as f32 * ROOM_FOR_A_BODY).cbrt() / 2.0;
    let mut crowd = Crowd::new(bodies);
    for _ in 0..bodies {
        let body = BodyDesc {
            position: rng.vec3(reach),
            rotation: rng.rotation(),
            linear_velocity: rng.vec3(2.0),
            angular_velocity: rng.vec3(1.0),
            ..BodyDesc::default()
        };
        let side = 0.1 * 100.0f32.powf(rng.range(0.0, 1.0));
        crowd.add(&body, shapes.then_some(side));
    }
    crowd
}

/// Cubes of 0.5 m in a grid, 3 m apart, all with the same velocity along X and no spin: no
/// two ever come near each other, so there are no pairs and the rest is the boxes' upkeep.
fn grid_crowd(bodies: u32, speed: f32, shapes: bool) -> Crowd {
    let width = (1..=bodies)
        .find(|width| width * width * width >= bodies)
        .unwrap_or(1);
    let mut crowd = Crowd::new(bodies);
    for index in 0..bodies {
        let cell = [
            index % width,
            index / width % width,
            index / (width * width),
        ];
        let [x, y, z] = cell.map(|cell| cell as f32 * 3.0);
        let body = BodyDesc {
            position: Vec3::new(x, y, z),
            linear_velocity: Vec3::new(speed, 0.0, 0.0),
            ..BodyDesc::default()
        };
        crowd.add(&body, shapes.then_some(0.5));
    }
    crowd
}

/// Times the steps of a crowd that is built new for every run, and says how many pairs the
/// timed ticks had.
fn time_crowd(report: &mut Report, bench: &str, name: &str, turn: bool, build: impl Fn() -> Crowd) {
    let mut data = Vec::with_capacity(RUNS);
    let (mut fewest, mut most, mut size) = (u32::MAX, 0u32, 0u64);
    for _ in 0..RUNS {
        let mut crowd = build();
        size = crowd.bodies.len() as u64;
        let mut samples = Vec::with_capacity(SAMPLES);
        let (mut low, mut high, mut refused) = (u32::MAX, 0u32, 0u32);
        for tick in 0..WARM_UP + SAMPLES {
            // The first turn comes after half the time, so a body swings about its place.
            if turn && tick % TURN_ROUND == TURN_ROUND / 2 {
                crowd.turn_round();
            }
            let start = Instant::now();
            let result = crowd.world.step();
            let nanos = nanos_since(start);
            if tick < WARM_UP {
                continue;
            }
            samples.push(nanos);
            match result {
                Ok(counters) => {
                    low = low.min(counters.awake_bodies);
                    high = high.max(counters.awake_bodies);
                    fewest = fewest.min(counters.pairs);
                    most = most.max(counters.pairs);
                }
                Err(_) => refused += 1,
            }
        }
        data.push(RunData {
            samples,
            awake: Some((low.min(high), high)),
            refused: Some(refused),
        });
    }
    let case = Case {
        bench,
        name,
        size,
        items: size,
        bytes: None,
    };
    emit(report, &case, data);
    report.line(format!(
        "# {bench}: {name}, {size} bodies: {fewest} to {most} pairs in a timed tick"
    ));
}

fn bench_pairs(report: &mut Report) {
    report.line(format!(
        "# pairs: row B7. `size` dynamic cubes, sides 0.1 to 10 m (uniform in the logarithm), \
         in a cubic room of {ROOM_FOR_A_BODY} m^3 for each body, up to 2 m/s on each axis and \
         1 rad/s, no gravity, 60 Hz, 4 substeps. Nothing collides: they pass through each other"
    ));
    report.line(format!(
        "# pairs: every {TURN_ROUND} ticks, outside the timing, the host turns every velocity \
         round, so that the bodies stay in the room"
    ));
    report.line(
        "# pairs: the engine has no call for the broad-phase alone, and none is made for a \
         benchmark. 'World::step' is the whole step. 'no shapes' is the whole step of the same \
         bodies without their shapes. The difference is what the shapes cost: finding and \
         sorting the pairs, and the boxes. per_item_ns is for one body",
    );
    for bodies in CROWD_COUNTS {
        time_crowd(report, "pairs", "World::step", true, || {
            mixed_crowd(bodies, true)
        });
        time_crowd(report, "pairs", "World::step; no shapes", true, || {
            mixed_crowd(bodies, false)
        });
        let mut crowd = mixed_crowd(bodies, true);
        for _ in 0..TURN_ROUND / 2 {
            crowd.world.step().expect("a tick");
        }
        let hash = crowd.world.state_hash().expect("a hash");
        let data = runs(|| crowd.world.rebuild_broadphase().expect("a usable world"));
        assert_eq!(crowd.world.state_hash(), Ok(hash), "a rebuild is not state");
        let case = Case {
            bench: "pairs",
            name: "World::rebuild_broadphase",
            size: u64::from(bodies),
            items: u64::from(bodies),
            bytes: None,
        };
        emit(report, &case, data);
    }
}

fn bench_refit(report: &mut Report) {
    report.line(
        "# refit: `size` dynamic cubes of 0.5 m in a grid, 3 m apart, all with the same \
         velocity along X, no spin, no gravity, 60 Hz, 4 substeps: there are no pairs. One \
         sample is one World::step(). per_item_ns is for one body",
    );
    report.line(
        "# refit: at 0 m/s no shape ever leaves its box, so the tick computes every tight box \
         and compares it, and changes nothing. At 20 m/s every box is made again in every \
         tick. 'no shapes' is the step of the same bodies without shapes",
    );
    for bodies in CROWD_COUNTS {
        time_crowd(report, "refit", "no shapes; 0 m/s", false, || {
            grid_crowd(bodies, 0.0, false)
        });
        for speed in [0.0f32, 1.0, 20.0] {
            let name = format!("cubes; {speed} m/s");
            time_crowd(report, "refit", &name, false, || {
                grid_crowd(bodies, speed, true)
            });
        }
    }
}

// ---- queries: rays and overlaps ---------------------------------------------------------------

const NO_HIT: RayHit = RayHit {
    shape: ShapeHandle::NONE,
    body: BodyHandle::NONE,
    distance: 0.0,
    point: Vec3::ZERO,
    normal: Vec3::ZERO,
};

/// The mixed bodies of the step benchmark in a room of 8 m^3 for each, after ten ticks.
fn query_scene(bodies: u32) -> (Scene, f32) {
    let reach = (bodies as f32).cbrt();
    let mut scene = build_scene_in(bodies, reach);
    for _ in 0..10 {
        push(&mut scene);
        scene.world.step().expect("a tick");
    }
    (scene, reach)
}

/// A direction of length 1: the image of the X axis under a random rotation.
fn direction(rng: &mut Rng) -> Vec3 {
    rng.rotation().rotate(Vec3::new(1.0, 0.0, 0.0))
}

fn bench_queries(report: &mut Report) {
    report.line(format!(
        "# queries: `size` bodies, the shapes of the step benchmark (sphere, box, capsule and \
         hull in turn, every fifth body with a second shape), in a cubic room of 8 m^3 for each \
         body, after 10 ticks. One sample is {QUERIES} queries with seeded inputs; per_item_ns \
         is one query"
    ));
    report.line(
        "# queries: rays start in the room in any direction and are 50 m long. The sphere has \
         a radius of 1 m, the box has sides of 2 m and any rotation",
    );
    let filter = QueryFilter::default();
    for bodies in CROWD_COUNTS {
        let (scene, reach) = query_scene(bodies);
        let world = &scene.world;
        let mut rng = Rng(SEED ^ 0x4A75);
        let rays: Vec<Ray> = (0..QUERIES)
            .map(|_| Ray {
                origin: rng.vec3(reach),
                direction: direction(&mut rng),
                max_distance: 50.0,
            })
            .collect();
        let places: Vec<(Vec3, Quat)> = (0..QUERIES)
            .map(|_| (rng.vec3(reach), rng.rotation()))
            .collect();
        let shapes = world.in_use(phys_world::CapacityKind::Shapes) as usize;
        let mut hits = vec![NO_HIT; shapes];
        let mut found = vec![ShapeHandle::NONE; shapes];
        let time = |report: &mut Report, name: &str, work: &mut dyn FnMut() -> u32| {
            let total = work();
            let case = Case {
                bench: "queries",
                name,
                size: u64::from(bodies),
                items: QUERIES as u64,
                bytes: None,
            };
            emit(report, &case, runs(&mut *work));
            report.line(format!(
                "# queries: {name}, {bodies} bodies with {shapes} shapes: {total} results in \
                 {QUERIES} queries"
            ));
        };
        time(report, "World::ray_cast", &mut || {
            let mut sum = 0;
            for ray in black_box(&rays[..]) {
                let hit = black_box(world.ray_cast(ray, &filter)).expect("a valid ray");
                sum += u32::from(hit.is_some());
            }
            sum
        });
        time(report, "World::ray_cast_all", &mut || {
            let mut sum = 0;
            for ray in black_box(&rays[..]) {
                sum += world
                    .ray_cast_all(ray, &filter, black_box(&mut hits))
                    .expect("a valid ray");
            }
            sum
        });
        for (name, volume) in [
            ("World::overlap; sphere", ShapeKind::Sphere { radius: 1.0 }),
            (
                "World::overlap; box",
                ShapeKind::Box {
                    half_extents: Vec3::new(1.0, 1.0, 1.0),
                },
            ),
        ] {
            time(report, name, &mut || {
                let mut sum = 0;
                for &(place, turn) in black_box(&places[..]) {
                    sum += world
                        .overlap(&volume, place, turn, &filter, black_box(&mut found))
                        .expect("a valid volume");
                }
                sum
            });
        }
    }
}

// ---- ffi ------------------------------------------------------------------------------------

/// Calls of `phys_bodies_copy_states` in one sample: one copy of 100 bodies is short against
/// the clock's steps of 100 ns.
const COPIES: usize = 16;
/// Steps of a world with no body in one sample: the cost of one call is below the clock's
/// steps.
const EMPTY_STEPS: usize = 256;
/// The second shape of every fifth body: a small sphere off the origin.
const SECOND_RADIUS: f32 = 0.2;
const SECOND_AT: [f32; 3] = [0.5, 0.3, 0.0];

/// One body of the `ffi` scene, in the engine's axes. The same numbers go to the Rust calls
/// and to the C calls. ABI 1.0 has no hull, so this scene has none.
struct Part {
    position: Vec3,
    rotation: Quat,
    linear_velocity: Vec3,
    angular_velocity: Vec3,
    damped: bool,
    /// `PhysShapeDesc::kind` and `size`: 0 a sphere `(radius, 0, 0)`, 1 a box (its half
    /// extents), 2 a capsule `(half_height, radius, 0)`.
    kind: u32,
    size: [f32; 3],
    second: bool,
}

/// `bodies` dynamic bodies with seeded places, rotations and velocities: a sphere, a box and
/// a capsule in turn; every fifth body has a second shape, every fourth has damping.
fn ffi_parts(bodies: u32) -> Vec<Part> {
    let mut rng = Rng(SEED);
    (0..bodies)
        .map(|index| {
            let position = rng.vec3(50.0);
            let rotation = rng.rotation();
            let linear_velocity = rng.vec3(5.0);
            let angular_velocity = rng.vec3(4.0);
            let kind = index % 3;
            let size = match kind {
                0 => [rng.range(0.2, 0.6), 0.0, 0.0],
                1 => [
                    rng.range(0.1, 0.5),
                    rng.range(0.1, 0.5),
                    rng.range(0.1, 0.5),
                ],
                _ => [rng.range(0.2, 0.6), rng.range(0.1, 0.3), 0.0],
            };
            Part {
                position,
                rotation,
                linear_velocity,
                angular_velocity,
                damped: index % 4 == 0,
                kind,
                size,
                second: index % 5 == 0,
            }
        })
        .collect()
}

/// The engine's default settings (60 Hz, 4 substeps, gravity on) with room for `bodies`
/// bodies of two shapes each and for no asset.
fn ffi_config(bodies: u32) -> WorldConfig {
    WorldConfig {
        capacities: Capacities {
            bodies,
            shapes: bodies * 2,
            assets: 0,
            ..Capacities::default()
        },
        ..WorldConfig::default()
    }
}

fn ffi_damping(part: &Part) -> (f32, f32) {
    if part.damped { (0.1, 0.2) } else { (0.0, 0.0) }
}

fn three(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

fn vec3_of(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}

/// The scene through the Rust calls: the world, and its bodies in the order of `parts`.
fn ffi_rust_world(parts: &[Part]) -> (World, Vec<BodyHandle>) {
    let bodies = u32::try_from(parts.len()).expect("a count of bodies");
    let mut world = World::new(&ffi_config(bodies)).expect("a world");
    let mut handles = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        let (linear_damping, angular_damping) = ffi_damping(part);
        let body = world
            .create_body(&BodyDesc {
                position: part.position,
                rotation: part.rotation,
                linear_velocity: part.linear_velocity,
                angular_velocity: part.angular_velocity,
                linear_damping,
                angular_damping,
                user_tag: index as u64,
                ..BodyDesc::default()
            })
            .expect("room for the body");
        let kind = match part.kind {
            0 => ShapeKind::Sphere {
                radius: part.size[0],
            },
            1 => ShapeKind::Box {
                half_extents: vec3_of(part.size),
            },
            _ => ShapeKind::Capsule {
                half_height: part.size[0],
                radius: part.size[1],
            },
        };
        world
            .create_shape(
                body,
                &ShapeDesc {
                    kind,
                    ..ShapeDesc::default()
                },
            )
            .expect("room for the shape");
        if part.second {
            world
                .create_shape(
                    body,
                    &ShapeDesc {
                        kind: ShapeKind::Sphere {
                            radius: SECOND_RADIUS,
                        },
                        local_position: vec3_of(SECOND_AT),
                        ..ShapeDesc::default()
                    },
                )
                .expect("room for the second shape");
        }
        handles.push(body);
    }
    (world, handles)
}

/// What a game does between two ticks, to the body with this index and this origin: an
/// impulse and the point it acts at, both in the engine's axes. It is the force of `push`
/// over one tick of 1/60 s, because ABI 1.0 has an impulse and no force.
fn ffi_impulse(index: usize, origin: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let impulse = [0.0, (40.0 + index as f32 * 0.01) / 60.0, 0.0];
    let point = [origin[0] + 0.1, origin[1], origin[2] + 0.05];
    (impulse, point)
}

/// The pushes of one tick through the Rust calls, to every tenth body. Never timed.
fn ffi_push(world: &mut World, bodies: &[BodyHandle]) {
    for (index, &body) in bodies.iter().enumerate().step_by(10) {
        let origin = world.body_state(body).expect("the body is alive").position;
        let (impulse, point) = ffi_impulse(index, three(origin));
        world
            .apply_impulse(body, vec3_of(impulse), vec3_of(point))
            .expect("a finite impulse");
    }
}

/// A status of the C interface that is not 0 (`Ok`) outside a timing ends the run: the
/// numbers after it would be those of refused calls.
fn accepted(status: u32, call: &str) {
    assert_eq!(status, 0, "{call} returned the status {status}");
}

fn step_report() -> PhysStepReport {
    PhysStepReport {
        struct_size: size_of::<PhysStepReport>() as u32,
        awake_bodies: 0,
        retired_slots: 0,
        pairs: 0,
        out_of_range_bodies: 0,
        reserved: 0,
        tick: 0,
    }
}

/// The scene behind the C interface: the world's handle, the bodies' handles in the order of
/// the parts, and room for one record for each body. Everything goes through the 14 exported
/// functions, called as a C caller calls them. They are linked into this program from the
/// crate's `rlib`: the same code as the DLL's.
struct CWorld {
    world: u64,
    convention: Convention,
    bodies: Vec<u64>,
    states: Vec<PhysBodyState>,
}

impl Drop for CWorld {
    fn drop(&mut self) {
        // The library has 64 places for worlds; one that is not destroyed keeps its place.
        phys_world_destroy(self.world);
    }
}

impl CWorld {
    /// The scene of `parts`, told in the axes of `convention`.
    fn new(parts: &[Part], convention: Convention) -> CWorld {
        let bodies = u32::try_from(parts.len()).expect("a count of bodies");
        let config = ffi_config(bodies);
        let desc = PhysWorldDesc {
            struct_size: size_of::<PhysWorldDesc>() as u32,
            convention: match convention {
                Convention::Engine => 0,
                Convention::Unity => 1,
            },
            tick_nanos: config.tick_nanos,
            substeps: config.substeps,
            gravity: convert::vector(convention, three(config.gravity)),
            max_bodies: config.capacities.bodies,
            max_shapes: config.capacities.shapes,
            max_assets: config.capacities.assets,
            max_pairs: config.capacities.pairs,
        };
        let mut world = 0u64;
        // SAFETY: both pointers are to live values of the types the function names.
        let status = unsafe { phys_world_create(PHYS_ABI_VERSION, &desc, &mut world) };
        accepted(status, "phys_world_create");
        let mut scene = CWorld {
            world,
            convention,
            bodies: Vec::with_capacity(parts.len()),
            states: vec![
                PhysBodyState {
                    body: 0,
                    position: [0.0; 3],
                    rotation: [0.0; 4],
                    linear_velocity: [0.0; 3],
                    angular_velocity: [0.0; 3],
                    flags: 0,
                };
                parts.len()
            ],
        };
        let plain = ShapeDesc::default();
        let shape = |kind: u32, size: [f32; 3], at: [f32; 3]| PhysShapeDesc {
            struct_size: size_of::<PhysShapeDesc>() as u32,
            kind,
            size,
            local_position: convert::vector(convention, at),
            local_rotation: convert::rotation(convention, [0.0, 0.0, 0.0, 1.0]),
            density: plain.density,
            static_friction: plain.material.static_friction,
            kinetic_friction: plain.material.kinetic_friction,
            restitution: plain.material.restitution,
        };
        for (index, part) in parts.iter().enumerate() {
            let (linear_damping, angular_damping) = ffi_damping(part);
            let q = part.rotation;
            let desc = PhysBodyDesc {
                struct_size: size_of::<PhysBodyDesc>() as u32,
                body_type: 2,
                user_tag: index as u64,
                position: convert::vector(convention, three(part.position)),
                rotation: convert::rotation(convention, [q.x, q.y, q.z, q.w]),
                linear_velocity: convert::vector(convention, three(part.linear_velocity)),
                angular_velocity: convert::axial(convention, three(part.angular_velocity)),
                gravity_scale: 1.0,
                linear_damping,
                angular_damping,
                // 0: the mass comes from the shapes, as `BodyMass::FromShapes` in Rust.
                mass: 0.0,
                enabled: 1,
            };
            let mut body = 0u64;
            // SAFETY: both pointers are to live values of the types the function names.
            let status = unsafe { phys_body_create(scene.world, &desc, &mut body) };
            accepted(status, "phys_body_create");
            let mut made = 0u64;
            let first = shape(part.kind, part.size, [0.0; 3]);
            // SAFETY: as above.
            let status = unsafe { phys_shape_create(scene.world, body, &first, &mut made) };
            accepted(status, "phys_shape_create");
            if part.second {
                let second = shape(0, [SECOND_RADIUS, 0.0, 0.0], SECOND_AT);
                // SAFETY: as above.
                let status = unsafe { phys_shape_create(scene.world, body, &second, &mut made) };
                accepted(status, "phys_shape_create");
            }
            scene.bodies.push(body);
        }
        scene
    }

    /// One `phys_bodies_copy_states` into `states`; the count it gave.
    fn copy(&mut self) -> u32 {
        let mut count = 0u32;
        // SAFETY: `states` has `len` records of 64 bytes each, the stride is the size of a
        // record, and `count` is a live `u32`.
        let status = unsafe {
            phys_bodies_copy_states(
                self.world,
                self.states.as_mut_ptr(),
                self.states.len() as u32,
                size_of::<PhysBodyState>() as u32,
                &mut count,
            )
        };
        accepted(status, "phys_bodies_copy_states");
        count
    }

    /// The pushes of `ffi_push` through the C calls: the places come from one copy of the
    /// states, as a host has them. Never timed.
    fn push(&mut self) {
        let count = self.copy();
        assert_eq!(count as usize, self.bodies.len());
        for index in (0..self.bodies.len()).step_by(10) {
            let state = self.states[index];
            assert_eq!(
                state.body, self.bodies[index],
                "the records come in the order the bodies were made"
            );
            let origin = convert::vector(self.convention, state.position);
            let (impulse, point) = ffi_impulse(index, origin);
            let impulse = convert::vector(self.convention, impulse);
            let point = convert::vector(self.convention, point);
            // SAFETY: each pointer is to three live `f32`.
            let status = unsafe {
                phys_body_apply_impulse(
                    self.world,
                    self.bodies[index],
                    impulse.as_ptr(),
                    point.as_ptr(),
                )
            };
            accepted(status, "phys_body_apply_impulse");
        }
    }

    /// One `phys_world_step`: its status and what it reported.
    fn step(&self) -> (u32, PhysStepReport) {
        let mut report = step_report();
        // SAFETY: the pointer is to a live report with its size set.
        let status = unsafe { phys_world_step(self.world, &mut report) };
        (status, report)
    }

    fn hash(&self) -> u64 {
        let mut hash = 0u64;
        // SAFETY: the pointer is to a live `u64`.
        let status = unsafe { phys_world_state_hash(self.world, &mut hash) };
        accepted(status, "phys_world_state_hash");
        hash
    }
}

/// `WARM_UP + SAMPLES` pushed ticks of the scene through the Rust calls, the last `SAMPLES`
/// timed; and the state hash at the end.
fn ffi_run_rust(parts: &[Part]) -> (RunData, u64) {
    let (mut world, handles) = ffi_rust_world(parts);
    let mut samples = Vec::with_capacity(SAMPLES);
    let (mut low, mut high, mut refused) = (u32::MAX, 0u32, 0u32);
    for tick in 0..WARM_UP + SAMPLES {
        ffi_push(&mut world, &handles);
        let start = Instant::now();
        let result = world.step();
        let nanos = nanos_since(start);
        if tick < WARM_UP {
            continue;
        }
        samples.push(nanos);
        match result {
            Ok(counters) => {
                low = low.min(counters.awake_bodies);
                high = high.max(counters.awake_bodies);
            }
            Err(_) => refused += 1,
        }
    }
    let data = RunData {
        samples,
        awake: Some((low.min(high), high)),
        refused: Some(refused),
    };
    (data, world.state_hash().expect("a state hash"))
}

/// The same through the C interface.
fn ffi_run_c(parts: &[Part]) -> (RunData, u64) {
    let mut scene = CWorld::new(parts, Convention::Engine);
    let mut samples = Vec::with_capacity(SAMPLES);
    let (mut low, mut high, mut refused) = (u32::MAX, 0u32, 0u32);
    for tick in 0..WARM_UP + SAMPLES {
        scene.push();
        let start = Instant::now();
        let (status, counters) = scene.step();
        let nanos = nanos_since(start);
        if tick < WARM_UP {
            continue;
        }
        samples.push(nanos);
        if status == 0 {
            low = low.min(counters.awake_bodies);
            high = high.max(counters.awake_bodies);
        } else {
            refused += 1;
        }
    }
    let data = RunData {
        samples,
        awake: Some((low.min(high), high)),
        refused: Some(refused),
    };
    (data, scene.hash())
}

fn bench_ffi(report: &mut Report) {
    report.line(
        "# ffi: the 14 functions of the C interface (ABI 1.0) are linked into this program from \
         the crate phys_ffi and called as a C caller calls them. It is the same code as in \
         phys_ffi.dll, but the calls do not go through a DLL and do not come from C#: what \
         Unity adds to a call is NOT in these numbers",
    );
    report.line(
        "# ffi: the scene is `size` dynamic bodies in free flight, made twice from the same \
         seeded numbers, once with the Rust calls and once with the C calls: a sphere, a box and \
         a capsule in turn (ABI 1.0 has no hull), every fifth with a second shape, every fourth \
         with damping; 60 Hz, 4 substeps, gravity on, the engine's axes",
    );
    report.line(
        "# ffi-step: one sample is one step. Before every tick, outside the timing, every tenth \
         body gets an impulse off its centre; through the C interface the places for it come \
         from one phys_bodies_copy_states. per_item_ns is the median over (bodies x substeps). \
         refused counts the timed steps that did not return Ok",
    );
    let mut compared = 0u32;
    let mut different = 0u32;
    for bodies in BODY_COUNTS {
        let parts = ffi_parts(bodies);
        let substeps = ffi_config(bodies).substeps;
        let mut rust = Vec::with_capacity(RUNS);
        let mut through_c = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let (rust_data, rust_hash) = ffi_run_rust(&parts);
            let (c_data, c_hash) = ffi_run_c(&parts);
            rust.push(rust_data);
            through_c.push(c_data);
            compared += 1;
            if rust_hash != c_hash {
                different += 1;
                report.line(format!(
                    "# ffi-step: DIFFERENT STATE at {bodies} bodies: the Rust world's hash is \
                     {rust_hash:#018x}, the C world's {c_hash:#018x}"
                ));
            }
        }
        for (name, data) in [
            ("World::step (the Rust call)", rust),
            ("phys_world_step (the C interface)", through_c),
        ] {
            let case = Case {
                bench: "ffi-step",
                name,
                size: u64::from(bodies),
                items: u64::from(bodies) * u64::from(substeps),
                bytes: None,
            };
            emit(report, &case, data);
        }
    }
    report.line(format!(
        "# ffi-step: after the {} pushed ticks of a run the state hash of the Rust world and of \
         the world behind the C interface were compared {compared} times and differed \
         {different} times",
        WARM_UP + SAMPLES
    ));

    report.line(format!(
        "# ffi-call: one sample is {EMPTY_STEPS} steps of a world with no body, for the cost of \
         a call alone: what the C interface does around the engine's step (find the world by \
         its handle and take it, look at the thread's float settings, catch a panic, fill the \
         report). per_item_ns is the median over the steps"
    ));
    let mut empty = World::new(&ffi_config(0)).expect("a world with no body");
    let data = runs(|| {
        let mut sum = 0u32;
        for _ in 0..EMPTY_STEPS {
            sum = sum.wrapping_add(empty.step().expect("a tick").awake_bodies);
        }
        sum
    });
    let mut case = Case {
        bench: "ffi-call",
        name: "World::step of a world with no body (the Rust call)",
        size: EMPTY_STEPS as u64,
        items: EMPTY_STEPS as u64,
        bytes: None,
    };
    emit(report, &case, data);
    let empty = CWorld::new(&[], Convention::Engine);
    let data = runs(|| {
        let mut sum = 0u32;
        for _ in 0..EMPTY_STEPS {
            let (status, counters) = empty.step();
            sum = sum.wrapping_add(status).wrapping_add(counters.awake_bodies);
        }
        sum
    });
    case.name = "phys_world_step of a world with no body (the C interface)";
    emit(report, &case, data);
    let (status, _) = empty.step();
    report.line(format!(
        "# ffi-call: the status of one more step of that world: {status} (0 is Ok)"
    ));

    report.line(format!(
        "# ffi-copy: one sample is {COPIES} readings of every body of the scene after \
         {SETTLE_TICKS} pushed ticks. Through the C interface a reading is one \
         phys_bodies_copy_states into a buffer of `size` records of 64 bytes; `bytes` is what \
         one call writes. In Rust it is World::body_at for every slot, kept in a Vec. \
         per_item_ns is the median over (readings x bodies)"
    ));
    let (mut hashes, mut unequal) = (0u32, 0u32);
    for bodies in BODY_COUNTS {
        let parts = ffi_parts(bodies);
        let (mut world, handles) = ffi_rust_world(&parts);
        for _ in 0..SETTLE_TICKS {
            ffi_push(&mut world, &handles);
            world.step().expect("a tick");
        }
        let slots = world.body_slots();
        let mut kept: Vec<BodyInfo> = Vec::with_capacity(parts.len());
        let data = runs(|| {
            let mut read = 0usize;
            for _ in 0..COPIES {
                kept.clear();
                for slot in 0..slots {
                    if let Some(info) = world.body_at(slot) {
                        kept.push(info);
                    }
                }
                read += black_box(&kept).len();
            }
            read
        });
        let mut case = Case {
            bench: "ffi-copy",
            name: "World::body_at for every slot (the Rust calls)",
            size: u64::from(bodies),
            items: COPIES as u64 * u64::from(bodies),
            bytes: None,
        };
        emit(report, &case, data);
        let rust_hash = world.state_hash().expect("a state hash");
        for (convention, name) in [
            (
                Convention::Engine,
                "phys_bodies_copy_states (the engine's axes)",
            ),
            (Convention::Unity, "phys_bodies_copy_states (Unity's axes)"),
        ] {
            let mut scene = CWorld::new(&parts, convention);
            for _ in 0..SETTLE_TICKS {
                scene.push();
                let (status, _) = scene.step();
                accepted(status, "phys_world_step");
            }
            let data = runs(|| {
                let mut read = 0u32;
                for _ in 0..COPIES {
                    read = read.wrapping_add(scene.copy());
                    black_box(&scene.states);
                }
                read
            });
            case.name = name;
            case.bytes = Some(u64::from(bodies) * size_of::<PhysBodyState>() as u64);
            emit(report, &case, data);
            hashes += 1;
            if scene.hash() != rust_hash {
                unequal += 1;
            }
        }
    }
    report.line(format!(
        "# ffi-copy: the state hash of each world behind the C interface (the engine's axes and \
         Unity's axes) was compared with the Rust world's after the {SETTLE_TICKS} ticks: \
         {hashes} comparisons, {unequal} different"
    ));
}

// ---- The command line -----------------------------------------------------------------------

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2)
}

/// The mode, the folder of the blocks, the output file and the notes.
struct Arguments {
    mode: String,
    blocks: Option<String>,
    out: Option<String>,
    notes: Vec<String>,
}

fn arguments() -> Arguments {
    let (mut mode, mut blocks, mut out, mut notes) = (None, None, None, Vec::new());
    let mut rest = std::env::args().skip(1);
    while let Some(argument) = rest.next() {
        match argument.as_str() {
            "--blocks" => blocks = Some(rest.next().unwrap_or_else(|| usage())),
            "--out" => out = Some(rest.next().unwrap_or_else(|| usage())),
            "--note" => notes.push(rest.next().unwrap_or_else(|| usage())),
            _ if mode.is_none() => mode = Some(argument),
            _ => usage(),
        }
    }
    Arguments {
        mode: mode.unwrap_or_else(|| usage()),
        blocks,
        out,
        notes,
    }
}

/// What every file starts with, whatever the mode.
fn about_this_run(report: &mut Report, mode: &str, notes: &[String]) {
    let arguments: Vec<String> = std::env::args()
        .skip(1)
        .map(|argument| {
            if argument.contains(' ') {
                format!("\"{argument}\"")
            } else {
                argument
            }
        })
        .collect();
    report.line(format!("# phys_bench {mode}"));
    report.line(format!("# arguments: {}", arguments.join(" ")));
    report.line(format!(
        "# os: {}, arch: {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    let build = if cfg!(debug_assertions) {
        "debug. NOT A RESULT: only a release build is timed"
    } else {
        "release"
    };
    report.line(format!("# build: {build}"));
    report.line(format!(
        "# RUSTFLAGS in the environment of this run: {}",
        std::env::var("RUSTFLAGS").unwrap_or_else(|_| "(not set)".to_string())
    ));
    report.line("# threads: 1 (the engine has no threads yet)");
    let (image, determinism, engine) = versions();
    report.line(format!(
        "# image format version {image}, determinism version {determinism}, engine version \
         {engine} (read from the header of an image this run wrote)"
    ));
    for note in notes {
        report.line(format!("# note (as given on the command line): {note}"));
    }
}

/// How the modes with the columns of [`COLUMNS`] time, and those columns.
fn header(report: &mut Report) {
    report.line(format!(
        "# every timing: {WARM_UP} calls that are not timed, then {SAMPLES} samples timed one \
         by one, {RUNS} runs. median_ns and p99_ns are nearest-rank values of one run's samples"
    ));
    report.line(format!(
        "# the row with run = median-of-{RUNS}: median_ns is the median of the {RUNS} medians, \
         min_median_ns and max_median_ns are their spread, p99_ns is the median of the {RUNS} \
         p99, worst_ns is the worst sample of all runs"
    ));
    report.line(COLUMNS);
}

fn main() {
    let Arguments {
        mode,
        blocks,
        out,
        notes,
    } = arguments();
    let bench: Option<fn(&mut Report)> = match mode.as_str() {
        "det" => Some(bench_det),
        "products" => Some(bench_products),
        "integrate" => Some(bench_integrate),
        "step" => Some(bench_step),
        "hash" => Some(bench_hash),
        "snapshots" => Some(bench_snapshots),
        "pairs" => Some(bench_pairs),
        "refit" => Some(bench_refit),
        "queries" => Some(bench_queries),
        "ffi" => Some(bench_ffi),
        "contacts" => None,
        _ => usage(),
    };
    let mut report = Report { lines: Vec::new() };
    match (bench, blocks) {
        (Some(bench), None) => {
            about_this_run(&mut report, &mode, &notes);
            header(&mut report);
            bench(&mut report);
        }
        (None, Some(folder)) => {
            about_this_run(&mut report, &mode, &notes);
            if let Err(why) = contacts::bench(&mut report, std::path::Path::new(&folder)) {
                eprintln!("{why}");
                std::process::exit(1);
            }
        }
        _ => usage(),
    }
    if let Some(path) = out {
        let path = std::path::PathBuf::from(path);
        let mut text = report.lines.join("\n");
        text.push('\n');
        let written = match path.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => std::fs::create_dir_all(folder),
            _ => Ok(()),
        }
        .and_then(|()| std::fs::write(&path, text));
        if let Err(error) = written {
            eprintln!("cannot write {}: {error}", path.display());
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `ffi` mode compares a step of two worlds. This holds that they are the same world:
    /// made with the Rust calls, made with the C calls in the engine's axes, and made with the
    /// C calls in Unity's axes, pushed alike, they have the same state hash before and after.
    #[test]
    fn the_ffi_scene_is_the_same_world_through_the_rust_calls_and_the_c_calls() {
        const BODIES: u32 = 37;
        const TICKS: usize = 20;
        let parts = ffi_parts(BODIES);
        let (mut world, handles) = ffi_rust_world(&parts);
        let mut engine = CWorld::new(&parts, Convention::Engine);
        let mut unity = CWorld::new(&parts, Convention::Unity);
        let start = world.state_hash().expect("a state hash");
        assert_eq!(engine.hash(), start);
        assert_eq!(unity.hash(), start);
        for _ in 0..TICKS {
            ffi_push(&mut world, &handles);
            world.step().expect("a tick");
            for scene in [&mut engine, &mut unity] {
                scene.push();
                assert_eq!(scene.step().0, 0);
            }
        }
        let after = world.state_hash().expect("a state hash");
        assert_ne!(after, start);
        assert_eq!(engine.hash(), after);
        assert_eq!(unity.hash(), after);

        // The pushes arrive: a world that is only stepped is another world.
        let (mut unpushed, _) = ffi_rust_world(&parts);
        for _ in 0..TICKS {
            unpushed.step().expect("a tick");
        }
        assert_ne!(unpushed.state_hash().expect("a state hash"), after);

        // What the two C worlds give out is the same scene in two sets of axes: Unity's z
        // has the other sign.
        assert_eq!(engine.copy(), BODIES);
        assert_eq!(unity.copy(), BODIES);
        for (index, (ours, theirs)) in engine.states.iter().zip(&unity.states).enumerate() {
            let origin = world
                .body_state(handles[index])
                .expect("the body is alive")
                .position;
            assert_eq!(
                ours.position.map(f32::to_bits),
                three(origin).map(f32::to_bits)
            );
            assert_eq!(ours.position[0].to_bits(), theirs.position[0].to_bits());
            assert_eq!(ours.position[1].to_bits(), theirs.position[1].to_bits());
            assert_eq!(ours.position[2].to_bits(), (-theirs.position[2]).to_bits());
        }
    }

    #[test]
    fn a_percentile_is_the_nearest_rank() {
        let sorted: Vec<u64> = (1..=1000).collect();
        assert_eq!(percentile(&sorted, 50), 500);
        assert_eq!(percentile(&sorted, 99), 990);
        assert_eq!(percentile(&sorted, 100), 1000);
        assert_eq!(percentile(&[7, 8, 9, 10, 11], 50), 9);
        assert_eq!(percentile(&[7, 8, 9, 10, 11], 99), 11);
        assert_eq!(percentile(&[4], 50), 4);
        assert_eq!(percentile(&[4], 0), 4);
        assert_eq!(percentile(&[], 50), 0);
    }

    #[test]
    fn the_generator_repeats_and_stays_in_its_range() {
        let (mut a, mut b) = (Rng(SEED), Rng(SEED));
        for _ in 0..10_000 {
            let x = a.range(-3.0, 5.0);
            assert_eq!(x.to_bits(), b.range(-3.0, 5.0).to_bits());
            assert!((-3.0..=5.0).contains(&x));
        }
        // The first output of SplitMix64 for the state 0, from the published code.
        assert_eq!(Rng(0).next_u64(), 0xE220_A839_7B1D_CDAF);
        for _ in 0..1000 {
            let q = a.rotation();
            assert!((q.length_squared_f64() - 1.0).abs() < 1.0e-6);
        }
    }

    #[test]
    fn the_rows_of_a_case_are_each_run_and_then_the_median_of_the_runs() {
        let mut report = Report { lines: Vec::new() };
        let case = Case {
            bench: "b",
            name: "n",
            size: 10,
            items: 4,
            bytes: Some(64),
        };
        let run = |samples: &[u64], awake, refused| RunData {
            samples: samples.to_vec(),
            awake: Some(awake),
            refused: Some(refused),
        };
        let data = vec![
            run(&[30, 10, 20], (9, 10), 0),
            run(&[200, 100, 17_000_000], (10, 10), 1),
            run(&[5, 6, 7], (8, 10), 0),
        ];
        emit(&mut report, &case, data);
        assert_eq!(
            report.lines,
            [
                "b,n,10,1,3,20,30,30,,,5.000,0,9,10,0,64",
                "b,n,10,2,3,200,17000000,17000000,,,50.000,1,10,10,1,64",
                "b,n,10,3,3,6,7,7,,,1.500,0,8,10,0,64",
                "b,n,10,median-of-3,9,20,30,17000000,6,200,5.000,1,8,10,1,64",
            ]
        );
        assert_eq!(
            report.lines[0].split(',').count(),
            COLUMNS.split(',').count()
        );
    }

    #[test]
    fn a_sample_is_the_warm_up_and_then_one_time_for_each_call() {
        let mut calls = 0;
        let samples = sample(|| calls += 1);
        assert_eq!(samples.len(), SAMPLES);
        assert_eq!(calls, WARM_UP + SAMPLES);
        assert_eq!(runs(|| 0u32).len(), RUNS);
    }

    #[test]
    fn the_scene_is_all_awake_and_the_same_every_time() {
        let (mut a, mut b) = (build_scene(40), build_scene(40));
        assert_eq!(a.bodies.len(), 40);
        for _ in 0..5 {
            push(&mut a);
            push(&mut b);
            assert_eq!(a.world.step().expect("a tick").awake_bodies, 40);
            b.world.step().expect("a tick");
        }
        let hash = a.world.state_hash().expect("a hash");
        assert_eq!(hash, b.world.state_hash().expect("a hash"));
        // The scene's own table and capacities are what a loader of its image needs.
        let image = image_of(&a.world);
        let loaded = World::read_image(&image, &a.table, &a.capacities).expect("its own image");
        assert_eq!(loaded.state_hash().expect("a hash"), hash);
        // A push changes the state: the forces are in the hash until the tick clears them.
        push(&mut a);
        assert_ne!(a.world.state_hash().expect("a hash"), hash);
    }

    #[test]
    fn the_crowd_of_the_pairs_scene_stays_together_and_has_pairs() {
        let mut crowd = mixed_crowd(300, true);
        let mut bare = mixed_crowd(300, false);
        let reach = (300.0 * ROOM_FOR_A_BODY).cbrt() / 2.0;
        for tick in 0..4 * TURN_ROUND {
            if tick % TURN_ROUND == TURN_ROUND / 2 {
                crowd.turn_round();
                bare.turn_round();
            }
            let counters = crowd.world.step().expect("a tick");
            assert!(counters.pairs > 100, "{}", counters.pairs);
            assert_eq!(counters.awake_bodies, 300);
            let counters = bare.world.step().expect("a tick");
            assert_eq!((counters.pairs, counters.awake_bodies), (0, 300));
        }
        for (&body, &other) in crowd.bodies.iter().zip(&bare.bodies) {
            let place = crowd.world.body_state(body).expect("alive").position;
            let same = bare.world.body_state(other).expect("alive").position;
            // Half of `TURN_ROUND` ticks at 2 m/s is 1 m. With and without a shape a body
            // makes the same way: nothing collides.
            for (at, same) in [(place.x, same.x), (place.y, same.y), (place.z, same.z)] {
                assert!(at.abs() < reach + 1.1);
                assert!((at - same).abs() < 1.0e-3);
            }
        }
    }

    #[test]
    fn the_grid_of_the_refit_scene_never_has_a_pair() {
        for (bodies, speed) in [(1, 0.0), (8, 1.0), (30, 20.0)] {
            let mut crowd = grid_crowd(bodies, speed, true);
            for _ in 0..200 {
                let counters = crowd.world.step().expect("a tick");
                assert_eq!((counters.pairs, counters.awake_bodies), (0, bodies));
            }
            let mut places: Vec<[u32; 3]> = crowd
                .bodies
                .iter()
                .map(|&body| crowd.world.body_state(body).expect("alive").position)
                .map(|p| [p.x, p.y, p.z].map(f32::to_bits))
                .collect();
            places.sort_unstable();
            places.dedup();
            assert_eq!(places.len(), bodies as usize);
        }
    }

    #[test]
    fn the_query_scene_is_hit() {
        let (scene, reach) = query_scene(200);
        let mut rng = Rng(SEED);
        let (mut hits, filter) = (0, QueryFilter::default());
        for _ in 0..200 {
            let way = direction(&mut rng);
            assert!((way.length() - 1.0).abs() < 1.0e-5);
            let ray = Ray {
                origin: rng.vec3(reach),
                direction: way,
                max_distance: 50.0,
            };
            hits += u32::from(
                scene
                    .world
                    .ray_cast(&ray, &filter)
                    .expect("valid")
                    .is_some(),
            );
        }
        assert!((40..200).contains(&hits), "{hits}");
    }

    #[test]
    fn the_versions_are_read_from_an_image() {
        let (image, determinism, engine) = versions();
        assert!(image >= 1 && determinism >= 1 && engine >= 1);
    }

    #[test]
    fn the_integrator_bodies_move_and_stay_finite_for_a_whole_run() {
        let h = WorldConfig::default().tick_nanos as f32 / 4.0e9;
        let gravity = WorldConfig::default().gravity;
        for (equal, pushed) in [(false, false), (true, false), (false, true)] {
            let (start, cold) = integrator_bodies(64, equal, pushed);
            let mut hot = start.clone();
            for _ in 0..WARM_UP + SAMPLES {
                for (hot, cold) in hot.iter_mut().zip(&cold) {
                    integrate(hot, cold, gravity, h);
                }
            }
            assert!(hot.iter().all(BodyHot::state_is_finite));
            assert!(hot.iter().zip(&start).all(|(now, then)| now != then));
            let d = start[0].inverse_inertia;
            assert_eq!(d.x == d.y && d.y == d.z, equal);
        }
    }

    /// `a` and `b` agree to a few `f32` roundings of the largest number in play.
    fn close(a: f32, b: f32, scale: f32) -> bool {
        (a - b).abs() <= 1.0e-5 * scale
    }

    #[test]
    fn the_plain_formulas_are_the_engine_s_formulas_in_f32() {
        let mut rng = Rng(SEED ^ 0x7E57);
        for _ in 0..2000 {
            let (a, b) = (rng.vec3(10.0), rng.vec3(10.0));
            let (p, q) = (rng.rotation(), rng.rotation());
            assert!(close(plain_dot(a, b), a.dot(b), 300.0));
            assert!(close(plain_length(a), a.length(), 20.0));
            let (plain, engine) = (plain_cross(a, b), a.cross(b));
            assert!(close(plain.x, engine.x, 200.0) && close(plain.y, engine.y, 200.0));
            assert!(close(plain.z, engine.z, 200.0));
            let (plain, engine) = (plain_quat_mul(p, q), p * q);
            assert!(close(plain.x, engine.x, 1.0) && close(plain.y, engine.y, 1.0));
            assert!(close(plain.z, engine.z, 1.0) && close(plain.w, engine.w, 1.0));
            let (plain, engine) = (plain_rotate(p, a), p.rotate(a));
            assert!(close(plain.x, engine.x, 20.0) && close(plain.y, engine.y, 20.0));
            assert!(close(plain.z, engine.z, 20.0));
            let (plain, engine) = (plain_turned(p, a, 0.004), p.turned(a, 0.004));
            assert!(close(plain.x, engine.x, 1.0) && close(plain.y, engine.y, 1.0));
            assert!(close(plain.z, engine.z, 1.0) && close(plain.w, engine.w, 1.0));
            let (m, n) = (p.to_mat3(), q.to_mat3());
            let (plain, engine) = (plain_mat_vec(m, a), m.mul_vec3(a));
            assert!(close(plain.x, engine.x, 20.0) && close(plain.y, engine.y, 20.0));
            assert!(close(plain.z, engine.z, 20.0));
            let (plain, engine) = (plain_mat_mul(m, n), m * n);
            for column in 0..3 {
                let (plain, engine) = (plain.cols[column], engine.cols[column]);
                assert!(close(plain.x, engine.x, 1.0) && close(plain.y, engine.y, 1.0));
                assert!(close(plain.z, engine.z, 1.0));
            }
        }
    }
}
