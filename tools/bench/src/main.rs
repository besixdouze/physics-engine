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
//! cargo run --release -p phys_bench -- <mode> [--out <file>] [--note <text>]...
//! ```
//!
//! Modes: `det`, `products`, `integrate`, `step`, `hash`, `snapshots`.
//!
//! Output: text lines on standard output, and the same lines in `<file>` with `--out`. A
//! line that starts with `#` is a note. The others are CSV with the columns of [`COLUMNS`].
//! A `--note` is copied into the notes as it is given: it is how the machine, the compiler
//! and the commit get into the file (`BENCHMARKS.md`, rule 2).
//!
//! The clock is `std::time::Instant`. This tool is not a core crate; the engine itself has
//! no clock.

use phys_dynamics::{BodyCold, BodyHot, BodyType, integrate};
use phys_math::det;
use phys_world::{
    AssetId, AssetTable, BodyDesc, BodyHandle, Capacities, Mat3, PhysError, Quat, RollbackSnapshot,
    ShapeDesc, ShapeKind, Vec3, World, WorldConfig,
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

const USAGE: &str = "usage: phys_bench <det|products|integrate|step|hash|snapshots> \
[--out <file>] [--note <text>]...";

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
/// in Phase 3 and nothing sleeps, so every body is simulated in every tick.
fn build_scene(bodies: u32) -> Scene {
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
                position: rng.vec3(50.0),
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
        "# step: nothing collides in Phase 3 and nothing sleeps. awake_min and awake_max are \
         the fewest and the most bodies that a timed tick simulated. refused counts the timed \
         steps that returned an error; their time is in the samples",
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

// ---- The command line -----------------------------------------------------------------------

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2)
}

/// The mode, the output file and the notes.
fn arguments() -> (String, Option<String>, Vec<String>) {
    let (mut mode, mut out, mut notes) = (None, None, Vec::new());
    let mut rest = std::env::args().skip(1);
    while let Some(argument) = rest.next() {
        match argument.as_str() {
            "--out" => out = Some(rest.next().unwrap_or_else(|| usage())),
            "--note" => notes.push(rest.next().unwrap_or_else(|| usage())),
            _ if mode.is_none() => mode = Some(argument),
            _ => usage(),
        }
    }
    (mode.unwrap_or_else(|| usage()), out, notes)
}

fn header(report: &mut Report, mode: &str, notes: &[String]) {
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
    report.line("# threads: 1 (the engine has no threads in Phase 3)");
    let (image, determinism, engine) = versions();
    report.line(format!(
        "# image format version {image}, determinism version {determinism}, engine version \
         {engine} (read from the header of an image this run wrote)"
    ));
    for note in notes {
        report.line(format!("# note (as given on the command line): {note}"));
    }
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
    let (mode, out, notes) = arguments();
    let bench: fn(&mut Report) = match mode.as_str() {
        "det" => bench_det,
        "products" => bench_products,
        "integrate" => bench_integrate,
        "step" => bench_step,
        "hash" => bench_hash,
        "snapshots" => bench_snapshots,
        _ => usage(),
    };
    let mut report = Report { lines: Vec::new() };
    header(&mut report, &mode, &notes);
    bench(&mut report);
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
