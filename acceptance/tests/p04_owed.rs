//! Locked tests that the Phase 3 gate review found missing (`docs/STATUS.md`, "For the
//! Phase 4 plan run"; `docs/DECISIONS.md` D-039 and D-040: "New locked tests owed from
//! Phase 3 go into Phase 4's test files (no unlock)").
//!
//! Their lines for `docs/spec/ACCEPTANCE.md` are proposed in
//! `docs/research/BRIEF_CHANGES.md` BC-49 as AT-03-14 to AT-03-17. Each test here quotes
//! the document that states its rule.
//!
//! **These tests pass before the Phase 4 build run**, because the code they hold in place
//! is Phase 3's and exists. Each one therefore runs wrong models of its rule first, every
//! time, and fails if its own pass rule lets one of them through.

#[path = "support/p03.rs"]
mod p03;

use p03::image;
use p03::mass;
use p03::num::*;
use p03::rigid::{self, OrientationLimits};
use p03::rng::{Draw, Rng, seeds};
use p03::scenes as base;
use phys_math::{Mat3, Quat, Vec3};
use phys_world::{
    AssetId, BodyDesc, BodyHandle, BodyType, PhysError, RollbackSnapshot, ShapeDesc, ShapeHandle,
    ShapeKind, World, image_schema,
};

// ---------------------------------------------------------------- AT-03-14, kinematic motion

/// Cases for each seed and tick rate. The first cases take the corners of every range
/// (`p03_rng::Draw`).
const KINEMATIC_CASES: usize = 100;
/// AT-04-01: "kinematic bodies at up to 20 m/s". From 1 m/s, so that in the shortest run
/// the smallest damping below moves the wrong model out of the bound: `v c t^2 / 2` is
/// 3 mm for 1 m/s, 0.1 per second and a quarter of a second, and the bound is below
/// 0.2 mm there.
const KINEMATIC_SPEED: (f64, f64) = (1.0, 20.0);
/// AT-03-01's ranges: "g 1 to 20", "up to 4 s", positions from -10 to 10 m.
const GRAVITY: (f64, f64) = (1.0, 20.0);
const SECONDS: (f64, f64) = (0.25, 4.0);
const START: f64 = 10.0;
/// Damping per second and gravity scale of the kinematic body: values that would show.
const DAMPING: (f64, f64) = (0.1, 2.0);
const GRAVITY_SCALE: (f64, f64) = (0.5, 2.0);
/// Angular speed in rad/s.
const SPIN: (f64, f64) = (0.0, 10.0);
/// AT-03-06's limits, which hold for a body that turns at a constant rate: "angle error
/// at most (w h)^2 / 10 of the angle turned, plus 1e-4 rad; length within 1e-6".
const TURN: OrientationLimits = OrientationLimits {
    length: 1.0e-6,
    angle_share: 0.1,
    angle_floor: 1.0e-4,
};

/// One case. Every number is the exact `f64` of the `f32` the engine is given.
#[derive(Clone, Copy, Debug)]
struct KinematicCase {
    g: f64,
    gravity_scale: f64,
    linear_damping: f64,
    angular_damping: f64,
    x0: V3,
    q0: Q4,
    v: V3,
    w: V3,
    seconds: f64,
}

fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

fn r32v(v: V3) -> V3 {
    [r32(v[0]), r32(v[1]), r32(v[2])]
}

fn bits(v: Vec3) -> [u32; 3] {
    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
}

fn kinematic_case(d: &mut Draw) -> KinematicCase {
    let g = r32(d.range(GRAVITY.0, GRAVITY.1));
    let speed = d.log_range(KINEMATIC_SPEED.0, KINEMATIC_SPEED.1);
    let spin = d.range(SPIN.0, SPIN.1);
    let linear_damping = r32(d.log_range(DAMPING.0, DAMPING.1));
    let angular_damping = r32(d.log_range(DAMPING.0, DAMPING.1));
    let gravity_scale = r32(d.range(GRAVITY_SCALE.0, GRAVITY_SCALE.1));
    let seconds = d.range(SECONDS.0, SECONDS.1);
    let rng = d.rng();
    // At the top of the speed range the velocity lies along one axis, so that the speed
    // the engine is given is the whole 20 m/s and not a rounded direction times it.
    let direction = if speed == KINEMATIC_SPEED.1 {
        [0.0, rng.sign(), 0.0]
    } else {
        rng.unit_vec()
    };
    KinematicCase {
        g,
        gravity_scale,
        linear_damping,
        angular_damping,
        x0: r32v([
            rng.range(-START, START),
            rng.range(-START, START),
            rng.range(-START, START),
        ]),
        q0: q4_of(q4_to_f32(rng.quat())),
        v: r32v(scale(direction, speed)),
        w: r32v(scale(rng.unit_vec(), spin)),
        seconds,
    }
}

/// What can be wrong with a kinematic body's motion: the review's mutation M16 and its
/// two halves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KinematicModel {
    /// `x += h v`, nothing else (`MATH.md` 3.2; `ARCHITECTURE.md` 5).
    Reference,
    /// Gravity acts on it as on a dynamic body.
    Gravity,
    /// Its linear damping acts on it.
    Damping,
}

/// The origin after every tick, stepped in `f32` the way the engine stores it.
fn kinematic_model(
    c: &KinematicCase,
    h: f64,
    substeps: u32,
    ticks: u32,
    model: KinematicModel,
) -> Vec<V3> {
    let (mut x, mut v) = (c.x0, c.v);
    let mut out = Vec::new();
    for _ in 0..ticks {
        for _ in 0..substeps {
            if model == KinematicModel::Gravity {
                v[1] = r32(v[1] - h * c.g * c.gravity_scale);
            }
            if model == KinematicModel::Damping {
                v = r32v(scale(v, 1.0 / (1.0 + h * c.linear_damping)));
            }
            x = r32v(add(x, scale(v, h)));
        }
        out.push(x);
    }
    out
}

/// The bound of a kinematic body's position after `n` substeps, for one coordinate whose
/// largest size on the path so far is `largest`: AT-03-01's bound, `(N + 1) ulp(Xmax) +
/// h N^2 ulp(Vmax)`, without its second term. Reason: that term is the rounding of the
/// velocity in every kick, and a kinematic body's velocity is never written; what is left
/// is one rounding of the position in every substep, half a gap each.
fn kinematic_bound(n: u64, largest: f64) -> f64 {
    (n as f64 + 1.0) * ulp32(largest)
}

/// The pass rule: after every tick the origin is at `x0 + v t` within the bound, on every
/// axis. The engine's path and every model's path go through this one function.
fn kinematic_rule(c: &KinematicCase, h: f64, substeps: u32, path: &[V3]) -> Result<(), String> {
    let mut largest = [c.x0[0].abs(), c.x0[1].abs(), c.x0[2].abs()];
    for (k, x) in path.iter().enumerate() {
        let n = (k as u64 + 1) * u64::from(substeps);
        let exact = add(c.x0, scale(c.v, n as f64 * h));
        for i in 0..3 {
            largest[i] = largest[i].max(exact[i].abs());
            let bound = kinematic_bound(n, largest[i]);
            if !within((x[i] - exact[i]).abs(), bound) {
                return Err(format!(
                    "tick {}: coordinate {i} is {}, x0 + v t is {}, off by {:e} m, bound {:e} m",
                    k + 1,
                    x[i],
                    exact[i],
                    (x[i] - exact[i]).abs(),
                    bound
                ));
            }
        }
    }
    Ok(())
}

// AT-03-14 (proposed, BC-49): "A kinematic body is at `x0 + v t` after `t` seconds, within
// AT-03-01's bound; its velocity is unchanged; gravity is on and a damping is set, and
// neither acts on it. A static body in the same scene does not move." (`docs/STATUS.md`,
// the Phase 3 gate review's finding m1.)
// Catches: gravity on a kinematic body, damping on a kinematic body (the review's
// mutation M16, which passed all 31 locked tests), a kinematic body that is not moved at
// all, a velocity that is rounded or rewritten by the step, a static body that drifts.
// Negative checks (N-oracle): a model with gravity on the kinematic body and a model with
// its damping must each be rejected by the same rule, in every case.
#[test]
fn at_03_14_kinematic_motion() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0314);
        for case_number in 0..KINEMATIC_CASES {
            let case = kinematic_case(&mut Draw::new(&mut rng, case_number));
            for rate in base::DEFAULT_RATES_HZ {
                let at = format!("seed {seed:#x}, case {case_number}, {rate} Hz: {case:?}");
                let ticks = ((case.seconds * f64::from(rate)).round() as u32).max(1);
                let mut world = base::new_world(&base::config(
                    base::tick_nanos(rate),
                    None,
                    [0.0, -case.g, 0.0],
                    base::capacities(4, 4, 1),
                ));
                let (h, substeps) = (base::h_of(&world), world.config().substeps);

                // The rule on the models, before the engine is asked anything.
                let reference =
                    kinematic_model(&case, h, substeps, ticks, KinematicModel::Reference);
                if let Err(why) = kinematic_rule(&case, h, substeps, &reference) {
                    panic!(
                        "{at}: the rule rejects the reference model, so the bound cannot be met: {why}"
                    );
                }
                for wrong in [KinematicModel::Gravity, KinematicModel::Damping] {
                    let path = kinematic_model(&case, h, substeps, ticks, wrong);
                    assert!(
                        kinematic_rule(&case, h, substeps, &path).is_err(),
                        "N-oracle, {at}: the rule accepts the model {wrong:?}"
                    );
                }

                let shape = base::default_shape();
                let make = |world: &mut World, body_type: BodyType, position: V3| {
                    let body = world
                        .create_body(&BodyDesc {
                            body_type,
                            position: base::vec3(position),
                            rotation: base::quat(case.q0),
                            linear_velocity: base::vec3(case.v),
                            angular_velocity: base::vec3(case.w),
                            gravity_scale: case.gravity_scale as f32,
                            linear_damping: case.linear_damping as f32,
                            angular_damping: case.angular_damping as f32,
                            ..BodyDesc::default()
                        })
                        .expect("create_body refused a valid body");
                    world
                        .create_shape(body, &shape)
                        .expect("create_shape refused a valid shape");
                    body
                };
                let kinematic = make(&mut world, BodyType::Kinematic, case.x0);
                let fixed = make(&mut world, BodyType::Static, add(case.x0, [3.0, 0.0, 0.0]));
                // A dynamic body at rest with no damping: the witness that gravity is on.
                // (With the kinematic body's own settings it would not do: at the top of
                // every range, 20 m/s downwards is exactly the speed at which a damping of
                // 2 per second balances a gravity of 40 m/s^2.)
                let witness = world
                    .create_body(&BodyDesc {
                        position: base::vec3(add(case.x0, [-3.0, 0.0, 0.0])),
                        ..BodyDesc::default()
                    })
                    .expect("create_body refused a valid body");
                world
                    .create_shape(witness, &shape)
                    .expect("create_shape refused a valid shape");

                let start = world.body_state(kinematic).expect("body_state");
                assert_eq!(
                    (
                        bits(start.position),
                        bits(start.linear_velocity),
                        bits(start.angular_velocity)
                    ),
                    (
                        bits(base::vec3(case.x0)),
                        bits(base::vec3(case.v)),
                        bits(base::vec3(case.w))
                    ),
                    "{at}: the kinematic body does not start with the state it was given"
                );
                let fixed_start = world.body_state(fixed).expect("body_state");
                assert_eq!(
                    bits(fixed_start.position),
                    bits(base::vec3(add(case.x0, [3.0, 0.0, 0.0]))),
                    "{at}: the static body is not where it was put"
                );
                let witness_start = world.body_state(witness).expect("body_state");

                let (mut path, mut turns) = (Vec::new(), Vec::new());
                for tick in 1..=ticks {
                    world.step().expect("World::step failed on a valid world");
                    let now = world.body_state(kinematic).expect("body_state");
                    assert_eq!(
                        (bits(now.linear_velocity), bits(now.angular_velocity)),
                        (bits(start.linear_velocity), bits(start.angular_velocity)),
                        "{at}: tick {tick}: the velocity of the kinematic body changed; it was {:?} and {:?}",
                        start.linear_velocity,
                        start.angular_velocity
                    );
                    path.push(base::v3(now.position));
                    turns.push(base::q4(now.rotation));
                    assert_eq!(
                        world.body_state(fixed).expect("body_state"),
                        fixed_start,
                        "{at}: tick {tick}: the static body changed"
                    );
                }
                if let Err(why) = kinematic_rule(&case, h, substeps, &path) {
                    panic!("{at}: {why}");
                }
                if let Err(why) =
                    rigid::orientation_rule(case.w, h, substeps, case.q0, &turns, &TURN)
                {
                    panic!("{at}: the rotation of the kinematic body: {why}");
                }
                // Gravity was on in this world: the dynamic body beside it was pulled.
                let witness_end = world.body_state(witness).expect("body_state");
                assert_ne!(
                    witness_end.linear_velocity.y.to_bits(),
                    witness_start.linear_velocity.y.to_bits(),
                    "{at}: the dynamic body at rest beside the kinematic one kept its velocity, so the scene had no \
                     gravity"
                );
            }
        }
        println!(
            "AT-03-14: seed {seed:#x}: {KINEMATIC_CASES} cases at {:?} Hz; the reference model passes, gravity and \
             damping on the kinematic body are each rejected in every case",
            base::DEFAULT_RATES_HZ
        );
    }
}

// ---------------------------------------------------------------- AT-03-15, sums in f64

/// Cases for each seed and helper.
const SUM_CASES: usize = 2000;
/// Of the cases whose big products cancel, the share in which a sum in `f32` must give
/// another result than the exact one, or the cases could not tell the two rules apart.
/// Reason for one in four: the products of such a case have 23 to 26 bits, so about half
/// of them lose a bit in `f32`, and the lost bits rarely cancel.
const SUM_SHARE: f64 = 0.25;

/// Two rows of small whole numbers whose products with each other nearly cancel:
/// `x[0] * y[0]` and `x[1] * y[1]` are near `2^24` with opposite signs, and the other
/// products are small. Each number has at most 13 bits, so each product is exact in `f64`
/// and so is any sum of them.
fn cancelling_rows<const N: usize>(rng: &mut Rng) -> ([i64; N], [i64; N]) {
    let big = |rng: &mut Rng| rng.sign() as i64 * rng.int(1 << 11, (1 << 13) - 1);
    let (mut x, mut y) = ([0i64; N], [0i64; N]);
    x[0] = big(rng);
    y[0] = big(rng);
    x[1] = -x[0] + rng.int(-3, 3);
    y[1] = y[0] + rng.int(-3, 3);
    for k in 2..N {
        x[k] = rng.int(-16, 16);
        y[k] = rng.int(-16, 16);
    }
    // The cancelling pair is not always in the first two places.
    let turn = rng.int(0, N as i64 - 1) as usize;
    x.rotate_left(turn);
    y.rotate_left(turn);
    (x, y)
}

/// Rows with no plan: every number up to 13 bits. The sum of the products is then a
/// whole number of up to 28 bits, which an `f32` cannot always hold: the result is the
/// exact sum rounded once.
fn plain_rows<const N: usize>(rng: &mut Rng) -> ([i64; N], [i64; N]) {
    let any = |rng: &mut Rng| rng.int(-(1 << 13) + 1, (1 << 13) - 1);
    (
        std::array::from_fn(|_| any(rng)),
        std::array::from_fn(|_| any(rng)),
    )
}

fn rows<const N: usize>(rng: &mut Rng, case: usize) -> ([i64; N], [i64; N], bool) {
    if case % 4 == 3 {
        let (x, y) = plain_rows(rng);
        (x, y, false)
    } else {
        let (x, y) = cancelling_rows(rng);
        (x, y, true)
    }
}

/// A whole number times `2^e` as an `f32`. Exact: the number has at most 13 bits.
fn scaled(n: i64, e: i32) -> f32 {
    (n as f64 * pow2(e)) as f32
}

/// The exact value of a whole number times `2^e`, rounded once to `f32`. The whole number
/// is below `2^53`, so the `f64` is exact and the cast is the one rounding.
fn once(n: i64, e: i32) -> f32 {
    (n as f64 * pow2(e)) as f32
}

fn dot_i(x: &[i64], y: &[i64]) -> i64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

/// What a helper returned, what the exact rule gives, and what the same formula gives
/// with every product and sum in `f32`.
struct SumCount {
    name: &'static str,
    cancelling: usize,
    told_apart: usize,
}

impl SumCount {
    fn check(
        &mut self,
        at: &str,
        cancelling: bool,
        engine: &[f32],
        exact: &[f32],
        plain_f32: &[f32],
    ) {
        // Bit for bit, but for the sign of a zero: the exact sum is worked out in whole
        // numbers, which have one zero, and no document gives a sum of products a sign
        // when it is exactly zero.
        let same = |a: &[f32], b: &[f32]| {
            a.iter()
                .zip(b)
                .all(|(x, y)| x.to_bits() == y.to_bits() || (*x == 0.0 && *y == 0.0))
        };
        assert!(
            same(engine, exact),
            "{}: {at}: the engine gives {engine:?}; the exact sum of the products, rounded once, is {exact:?} \
             (a sum in f32 gives {plain_f32:?})",
            self.name
        );
        if cancelling {
            self.cancelling += 1;
            self.told_apart += usize::from(!same(plain_f32, exact));
        }
    }

    fn finish(&self, seed: u64) {
        assert!(
            self.told_apart as f64 >= SUM_SHARE * self.cancelling as f64,
            "N-oracle, {}: seed {seed:#x}: a sum in f32 differs from the exact result in only {} of {} cancelling \
             cases; the cases cannot tell the rule from the plain formula",
            self.name,
            self.told_apart,
            self.cancelling
        );
        println!(
            "AT-03-15 {}: seed {seed:#x}: the engine is exact in all cases; a sum in f32 is wrong in {} of the {} \
             cases made to show it",
            self.name, self.told_apart, self.cancelling
        );
    }
}

// AT-03-15 (proposed, BC-49): `docs/DECISIONS.md` D-033, point 10 d: "Sums of products are
// computed in `f64` and rounded once (quaternion and matrix products, `dot`, `cross`,
// `rotate`)." The inputs are whole numbers times a power of two, so every product and
// every sum is exact in `f64` and the expected value needs no tolerance.
// Catches: `dot`, `cross`, `length`, `Mat3 * Vec3` or `Quat * Quat` summed in `f32` (the
// review's mutation M08b passed all 31 locked tests: AT-03-03 measures in gaps of the
// largest term, and these sums cancel far below it).
// Not covered: `Quat::rotate` and `Quat::to_mat3`, whose results are not one sum of
// products of the inputs; AT-03-03 holds them to its own bound.
// Negative check (N-oracle): the same formulas with every product and sum in `f32` must
// give another result in at least a quarter of the cancelling cases.
#[test]
fn at_03_15_sums_of_products_are_rounded_once() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0315);
        let count = |name| SumCount {
            name,
            cancelling: 0,
            told_apart: 0,
        };
        let (mut dots, mut crosses, mut lengths, mut products, mut hamiltons) = (
            count("Vec3::dot"),
            count("Vec3::cross"),
            count("Vec3::length"),
            count("Mat3 * Vec3"),
            count("Quat * Quat"),
        );
        for case in 0..SUM_CASES {
            let (ea, eb) = (rng.int(-20, 20) as i32, rng.int(-20, 20) as i32);
            let v3 =
                |n: &[i64], e: i32| Vec3::new(scaled(n[0], e), scaled(n[1], e), scaled(n[2], e));

            // dot: three products.
            let (x, y, cancelling) = rows::<3>(&mut rng, case);
            let (a, b) = (v3(&x, ea), v3(&y, eb));
            dots.check(
                &format!("seed {seed:#x}, case {case}: {a:?} . {b:?}"),
                cancelling,
                &[a.dot(b)],
                &[once(dot_i(&x, &y), ea + eb)],
                &[(a.x * b.x + a.y * b.y) + a.z * b.z],
            );

            // cross: a_y b_z - a_z b_y nearly cancels when (a_y, a_z) and (b_y, b_z) are
            // nearly parallel; the other two parts are plain differences of two products.
            let (p, q, cancelling) = rows::<2>(&mut rng, case);
            let (free_a, free_b) = (rng.int(-4095, 4095), rng.int(-4095, 4095));
            // (a_y, a_z) = (p0, -p1) and (b_y, b_z) = (q1, q0): a_y b_z - a_z b_y = p0 q0 + p1 q1.
            let (xa, xb) = ([free_a, p[0], -p[1]], [free_b, q[1], q[0]]);
            let (a, b) = (v3(&xa, ea), v3(&xb, eb));
            let exact = [
                xa[1] * xb[2] - xa[2] * xb[1],
                xa[2] * xb[0] - xa[0] * xb[2],
                xa[0] * xb[1] - xa[1] * xb[0],
            ];
            let got = a.cross(b);
            crosses.check(
                &format!("seed {seed:#x}, case {case}: {a:?} x {b:?}"),
                cancelling,
                &[got.x, got.y, got.z],
                &[
                    once(exact[0], ea + eb),
                    once(exact[1], ea + eb),
                    once(exact[2], ea + eb),
                ],
                &[
                    a.y * b.z - a.z * b.y,
                    a.z * b.x - a.x * b.z,
                    a.x * b.y - a.y * b.x,
                ],
            );

            // length: a whole-number vector whose length is a whole number (the identity
            // of Lebesgue: (m^2+n^2-p^2-q^2)^2 + (2(mq+np))^2 + (2(nq-mp))^2 =
            // (m^2+n^2+p^2+q^2)^2). The squares have up to 28 bits; the length has 14.
            // A sum of squares does not cancel, and the root hides a lost bit. What the
            // rule gives `length` is its range: "the squares are summed in `f64`, where
            // they cannot overflow for any finite `f32`" (`phys_math`), nor vanish. So the
            // vector is scaled by `2^-110` to `2^100`: in `f32` the squares of the large
            // ones are infinite and those of the small ones are zero.
            let ea = rng.int(-110, 100) as i32;
            let [m, n, p, q]: [i64; 4] = std::array::from_fn(|_| rng.int(1, 63));
            let parts = [
                m * m + n * n - p * p - q * q,
                2 * (m * q + n * p),
                2 * (n * q - m * p),
            ];
            let whole = m * m + n * n + p * p + q * q;
            assert_eq!(
                dot_i(&parts, &parts),
                whole * whole,
                "the test's own identity"
            );
            let a = v3(&parts, ea);
            lengths.check(
                &format!("seed {seed:#x}, case {case}: |{a:?}|"),
                true,
                &[a.length()],
                &[once(whole, ea)],
                &[((a.x * a.x + a.y * a.y) + a.z * a.z).sqrt()],
            );

            // Mat3 * Vec3: three rows against one vector. Each row is made to cancel
            // against the vector where the case says so.
            let (first, v, cancelling) = rows::<3>(&mut rng, case);
            let mut matrix = [first, [0; 3], [0; 3]];
            for row in matrix.iter_mut().skip(1) {
                // Another row that cancels against the same vector: a multiple of the
                // first with one small change. Whole numbers of at most 15 bits.
                let k = rng.int(-3, 3);
                *row = [first[0] * k, first[1] * k, first[2] * k + rng.int(-8, 8)];
            }
            let column = |j: usize| v3(&[matrix[0][j], matrix[1][j], matrix[2][j]], ea);
            let m3 = Mat3 {
                cols: [column(0), column(1), column(2)],
            };
            let vector = v3(&v, eb);
            let got = m3.mul_vec3(vector);
            let entry = |i: usize, j: usize| scaled(matrix[i][j], ea);
            let plain = |i: usize| {
                (entry(i, 0) * vector.x + entry(i, 1) * vector.y) + entry(i, 2) * vector.z
            };
            products.check(
                &format!("seed {seed:#x}, case {case}: {m3:?} * {vector:?}"),
                cancelling,
                &[got.x, got.y, got.z],
                &[
                    once(dot_i(&matrix[0], &v), ea + eb),
                    once(dot_i(&matrix[1], &v), ea + eb),
                    once(dot_i(&matrix[2], &v), ea + eb),
                ],
                &[plain(0), plain(1), plain(2)],
            );

            // Quat * Quat, the Hamilton product: four products in each part. The `w` part
            // is p_w q_w - p_x q_x - p_y q_y - p_z q_z, which the rows make cancel.
            let (x, y, cancelling) = rows::<4>(&mut rng, case);
            // p = (x, y, z, w) = (-x[1], -x[2], -x[3], x[0]) and q = (y[1], y[2], y[3], y[0]).
            let (pi, qi) = ([-x[1], -x[2], -x[3], x[0]], [y[1], y[2], y[3], y[0]]);
            let quat = |n: &[i64; 4], e: i32| Quat {
                x: scaled(n[0], e),
                y: scaled(n[1], e),
                z: scaled(n[2], e),
                w: scaled(n[3], e),
            };
            let (p, q) = (quat(&pi, ea), quat(&qi, eb));
            let exact = [
                pi[3] * qi[0] + pi[0] * qi[3] + pi[1] * qi[2] - pi[2] * qi[1],
                pi[3] * qi[1] - pi[0] * qi[2] + pi[1] * qi[3] + pi[2] * qi[0],
                pi[3] * qi[2] + pi[0] * qi[1] - pi[1] * qi[0] + pi[2] * qi[3],
                pi[3] * qi[3] - pi[0] * qi[0] - pi[1] * qi[1] - pi[2] * qi[2],
            ];
            let got = p * q;
            hamiltons.check(
                &format!("seed {seed:#x}, case {case}: {p:?} * {q:?}"),
                cancelling,
                &[got.x, got.y, got.z, got.w],
                &[
                    once(exact[0], ea + eb),
                    once(exact[1], ea + eb),
                    once(exact[2], ea + eb),
                    once(exact[3], ea + eb),
                ],
                &[
                    ((p.w * q.x + p.x * q.w) + p.y * q.z) - p.z * q.y,
                    ((p.w * q.y - p.x * q.z) + p.y * q.w) + p.z * q.x,
                    ((p.w * q.z + p.x * q.y) - p.y * q.x) + p.z * q.w,
                    ((p.w * q.w - p.x * q.x) - p.y * q.y) - p.z * q.z,
                ],
            );
        }
        for counted in [&dots, &crosses, &lengths, &products, &hamiltons] {
            counted.finish(seed);
        }
    }
}

// ---------------------------------------------------------------- AT-03-16, free lists

/// Creates and destroys of one plan.
const SLOT_STEPS: usize = 600;
const SLOT_ROOM: u32 = 24;

/// The slots of one kind as `docs/spec/ARCHITECTURE.md` 3 describes them: "Destroying an
/// object bumps the slot's generation and pushes the index on that kind's free list (last
/// in, first out). Creating pops the free list, or takes the next unused index."
/// "Generation 0 is never issued."
#[derive(Clone, Debug)]
struct SlotModel {
    generations: Vec<u32>,
    free: Vec<u32>,
    /// The wrong model: the slot that was freed first is used first.
    first_in_first_out: bool,
}

impl SlotModel {
    fn new(first_in_first_out: bool) -> SlotModel {
        SlotModel {
            generations: Vec::new(),
            free: Vec::new(),
            first_in_first_out,
        }
    }

    /// The index and generation of the next object.
    fn create(&mut self) -> (u32, u32) {
        let index = if self.free.is_empty() {
            self.generations.push(1);
            self.generations.len() as u32 - 1
        } else if self.first_in_first_out {
            self.free.remove(0)
        } else {
            self.free.pop().expect("a free slot")
        };
        (index, self.generations[index as usize])
    }

    fn destroy(&mut self, index: u32) {
        self.generations[index as usize] += 1;
        self.free.push(index);
    }
}

/// One live body of the plan: its handle and its shape, if it has one.
#[derive(Clone, Copy, Debug)]
struct Held {
    body: BodyHandle,
    shape: Option<ShapeHandle>,
}

/// The models of the two kinds, and what the host holds: restored together.
#[derive(Clone, Debug)]
struct SlotBook {
    bodies: SlotModel,
    shapes: SlotModel,
    held: Vec<Held>,
}

/// Runs one plan of creates and destroys on a world and on the models of its two free
/// lists. Every body has one shape or none, so that no step frees two slots of a kind at
/// once (the order of those is not written anywhere). At two ticks of the plan the world
/// is saved and later restored, and the models with it: "The free lists and generations
/// are in the snapshot."
///
/// Returns the handles created, as `(kind, index, generation)`, or the first step at which
/// the world and the model disagree.
fn slot_plan(seed: u64, first_in_first_out: bool) -> Result<Vec<(u8, u32, u32)>, String> {
    let mut rng = Rng::new(seed, 0x0316);
    let mut world = base::new_world(&base::config(
        base::tick_nanos(60),
        None,
        [0.0; 3],
        base::capacities(SLOT_ROOM, SLOT_ROOM, 1),
    ));
    let mut book = SlotBook {
        bodies: SlotModel::new(first_in_first_out),
        shapes: SlotModel::new(first_in_first_out),
        held: Vec::new(),
    };
    let mut saved: Option<(RollbackSnapshot, SlotBook, usize)> = None;
    let mut created = Vec::new();
    let shape = base::default_shape();
    for step in 0..SLOT_STEPS {
        let check = |kind: u8, got: (u32, u32), want: (u32, u32)| {
            if got == want {
                Ok(())
            } else {
                Err(format!(
                    "step {step}: the new {} has index {} and generation {}; the model has index {} and \
                     generation {}",
                    if kind == 0 { "body" } else { "shape" },
                    got.0,
                    got.1,
                    want.0,
                    want.1
                ))
            }
        };
        let roll = rng.int(0, 99);
        let pick = |rng: &mut Rng, held: &[Held]| rng.int(0, held.len() as i64 - 1) as usize;
        match roll {
            // A new body, with a shape two times in three.
            0..=39 if (book.held.len() as u32) < SLOT_ROOM => {
                let body = world
                    .create_body(&BodyDesc::default())
                    .expect("create_body refused a valid body");
                let got = (body.index(), body.generation());
                created.push((0, got.0, got.1));
                check(0, got, book.bodies.create())?;
                let mut held = Held { body, shape: None };
                if rng.int(0, 2) > 0 {
                    let handle = world
                        .create_shape(body, &shape)
                        .expect("create_shape refused a valid shape");
                    let got = (handle.index(), handle.generation());
                    created.push((1, got.0, got.1));
                    check(1, got, book.shapes.create())?;
                    held.shape = Some(handle);
                }
                book.held.push(held);
            }
            // A body goes, with its one shape if it has one.
            40..=69 if !book.held.is_empty() => {
                let k = pick(&mut rng, &book.held);
                let gone = book.held.swap_remove(k);
                world
                    .destroy_body(gone.body)
                    .expect("destroy_body refused a live body");
                book.bodies.destroy(gone.body.index());
                if let Some(shape) = gone.shape {
                    book.shapes.destroy(shape.index());
                }
            }
            // A shape goes, or a body without one gets one.
            70..=89 if !book.held.is_empty() => {
                let k = pick(&mut rng, &book.held);
                match book.held[k].shape.take() {
                    Some(gone) => {
                        world
                            .destroy_shape(gone)
                            .expect("destroy_shape refused a live shape");
                        book.shapes.destroy(gone.index());
                    }
                    None => {
                        let handle = world
                            .create_shape(book.held[k].body, &shape)
                            .expect("create_shape refused a valid shape");
                        let got = (handle.index(), handle.generation());
                        created.push((1, got.0, got.1));
                        check(1, got, book.shapes.create())?;
                        book.held[k].shape = Some(handle);
                    }
                }
            }
            // Save, or go back to the save: the free lists come back with the state.
            90..=94 => {
                let mut snapshot = RollbackSnapshot::new();
                world.save_rollback(&mut snapshot).expect("save_rollback");
                saved = Some((snapshot, book.clone(), step));
            }
            95..=99 => {
                if let Some((snapshot, then, _)) = &saved {
                    world.restore_rollback(snapshot).expect("restore_rollback");
                    book = then.clone();
                }
            }
            _ => {}
        }
    }
    Ok(created)
}

// AT-03-16 (proposed, BC-49): `docs/spec/ARCHITECTURE.md` 3: "Destroying an object bumps
// the slot's generation and pushes the index on that kind's free list (last in, first
// out). Creating pops the free list, or takes the next unused index." "The free lists and
// generations are in the snapshot."
// Catches: a free list used first in, first out (the review's mutation M13, which passed
// all 31 locked tests), a lowest-free-index rule, a generation that is not bumped, a free
// list that a restore does not bring back.
// Negative check (N-oracle): on the same plan a first-in-first-out model must disagree
// with the engine at some step, or the plan could not tell the two apart.
#[test]
fn at_03_16_free_lists_are_stacks() {
    for seed in seeds() {
        let created = match slot_plan(seed, false) {
            Ok(created) => created,
            Err(why) => panic!("seed {seed:#x}: {why}"),
        };
        let reused = created.iter().filter(|c| c.2 > 1).count();
        assert!(
            reused >= 50,
            "seed {seed:#x}: only {reused} of {} handles reuse a slot; the plan does not exercise the free lists",
            created.len()
        );
        let wrong = slot_plan(seed, true);
        assert!(
            wrong.is_err(),
            "N-oracle, seed {seed:#x}: a first-in-first-out model of the free lists agrees with the engine on the \
             whole plan"
        );
        println!(
            "AT-03-16: seed {seed:#x}: {} handles, {reused} of them in a reused slot, all as the stack model says; \
             the first-in-first-out model fails: {}",
            created.len(),
            wrong.expect_err("checked above")
        );
    }
}

// ---------------------------------------------------------------- AT-03-17, the rules of D-039

/// Cases for each seed and rule (`ACCEPTANCE.md` section 1: "at least 100 cases per seed").
const D039_CASES: usize = 100;

fn register(world: &mut World, id: AssetId, points: &[V3]) -> phys_world::AssetHash {
    let points: Vec<Vec3> = points.iter().map(|p| base::vec3(*p)).collect();
    world
        .register_hull(id, &points)
        .expect("register_hull refused a valid hull")
}

fn hull_points(d: &mut Draw) -> Vec<V3> {
    match mass::gen_hull(d, 0.0) {
        mass::Geom::Hull { points } => points,
        other => panic!("gen_hull gave {other:?}"),
    }
}

/// One of the three calls that push a body, with the vector it is given.
type Push<'a> = &'a dyn Fn(&mut World, Vec3) -> Result<(), PhysError>;

fn hull_shape(asset: AssetId) -> ShapeDesc {
    ShapeDesc {
        kind: ShapeKind::Hull { asset },
        ..base::default_shape()
    }
}

// AT-03-17, part 1 (proposed, BC-49): `docs/DECISIONS.md` D-039: "A restore gives back
// exactly the saved state, the asset table included: an asset registered after the save
// is removed", "so the state hash after a restore is the hash at the save".
// Catches: a restore that keeps a later asset (the hash then differs from a peer's that
// never registered it), one that keeps its slot in use, one that forgets an asset of the
// save.
// Negative check (N-oracle): the image taken with the later asset registered must differ
// from the saved image and hash differently, or "the hash is the saved one" would say
// nothing about the asset table.
#[test]
fn at_03_17_restore_removes_later_assets() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x0317);
        for case in 0..D039_CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let (first, later) = (hull_points(&mut d), hull_points(&mut d));
            let (first_id, later_id) = (d.rng().next_u64() | 1, d.rng().next_u64() & !1);
            let ticks_before = d.rng().int(0, 5);
            // Room for exactly two assets: the later one fills the table.
            let mut world = base::new_world(&base::config(
                base::tick_nanos(60),
                None,
                [0.0, -9.81, 0.0],
                base::capacities(8, 8, 2),
            ));
            register(&mut world, first_id, &first);
            let body = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a valid body");
            world
                .create_shape(body, &hull_shape(first_id))
                .expect("create_shape refused a registered hull");
            for _ in 0..ticks_before {
                world.step().expect("World::step failed on a valid world");
            }
            let mut snapshot = RollbackSnapshot::new();
            world.save_rollback(&mut snapshot).expect("save_rollback");
            let (saved_image, saved_hash) = (base::image_of(&world), base::hash_of(&world));

            let later_hash = register(&mut world, later_id, &later);
            let with_later = base::image_of(&world);
            assert!(
                with_later != saved_image && base::hash_of(&world) != saved_hash,
                "N-oracle, {at}: an asset registered after the save changes neither the image nor the hash, so \
                 the hash cannot show whether a restore removes it"
            );
            // The later asset is used, and time passes, before the host goes back.
            let other = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a valid body");
            world
                .create_shape(other, &hull_shape(later_id))
                .expect("create_shape refused a registered hull");
            world.step().expect("World::step failed on a valid world");

            world.restore_rollback(&snapshot).expect("restore_rollback");
            assert_eq!(
                base::hash_of(&world),
                saved_hash,
                "{at}: the state hash after the restore is not the hash at the save"
            );
            assert!(
                base::image_of(&world) == saved_image,
                "{at}: the image after the restore is not the image at the save"
            );
            // The asset is gone: a hull shape that names it is refused, and nothing changes.
            assert_eq!(
                world.create_shape(body, &hull_shape(later_id)),
                Err(PhysError::AssetMissing),
                "{at}: a hull shape of the asset registered after the save, after the restore"
            );
            assert!(
                base::image_of(&world) == saved_image,
                "{at}: the refused shape changed the world"
            );
            // Its slot is free again: the host registers it once more and uses it.
            assert_eq!(
                register(&mut world, later_id, &later),
                later_hash,
                "{at}: the asset registered again has another content hash"
            );
            world
                .create_shape(body, &hull_shape(later_id))
                .expect("create_shape refused an asset registered again after the restore");
            // And the asset of the save is still there.
            world
                .create_shape(body, &hull_shape(first_id))
                .expect("create_shape refused the asset that was registered before the save");
        }
    }
}

// AT-03-17, part 2 (proposed, BC-49): `docs/DECISIONS.md` D-039: a force, a torque or an
// impulse on a dynamic, enabled body with no mass "is `Unsupported`, and nothing is
// stored"; "the order is: a poisoned world, the handle, the numbers, a body that takes no
// pushes, a body with no mass".
// Catches: a push on a body with no mass that reports success, one that wakes the body or
// stores a force sum, a check of the mass before the check of the numbers.
// Negative check (N-oracle): the same push on the same body once it has a shape must
// change the image, or "nothing changes" would hold for any call.
#[test]
fn at_03_17_push_on_a_body_with_no_mass() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x1317);
        for case in 0..D039_CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let size = d.log_range(1.0e-3, 1.0e3);
            let rng = d.rng();
            let push = base::vec3(scale(rng.unit_vec(), size));
            let point = base::vec3([
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
            ]);
            let asleep = case % 2 == 1;
            let mut world = base::new_world(&base::config(
                base::tick_nanos(60),
                None,
                [0.0, -9.81, 0.0],
                base::capacities(4, 4, 1),
            ));
            let body = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a dynamic body with no shape");
            if asleep {
                world.set_asleep(body, true).expect("set_asleep");
            }
            let before = base::image_of(&world);
            let calls: [(&str, Push); 3] = [
                ("apply_force", &|w, v| w.apply_force(body, v, point)),
                ("apply_impulse", &|w, v| w.apply_impulse(body, v, point)),
                ("apply_torque", &|w, v| w.apply_torque(body, v)),
            ];
            for (name, call) in calls {
                assert_eq!(
                    call(&mut world, push),
                    Err(PhysError::Unsupported),
                    "{at}: {name} on a dynamic body with no mass"
                );
                // The numbers are checked before the mass.
                assert_eq!(
                    call(&mut world, Vec3::new(f32::NAN, 0.0, 0.0)),
                    Err(PhysError::InvalidArgument),
                    "{at}: {name} with a NaN on a dynamic body with no mass"
                );
                assert!(
                    base::image_of(&world) == before,
                    "{at}: {name} on a body with no mass changed the world (asleep before: {asleep})"
                );
            }
            // A disabled body takes no pushes: the call is ignored before the mass is asked.
            world.set_enabled(body, false).expect("set_enabled");
            let disabled = base::image_of(&world);
            for (name, call) in calls {
                assert_eq!(
                    call(&mut world, push),
                    Ok(()),
                    "{at}: {name} on a disabled body with no mass"
                );
                assert!(
                    base::image_of(&world) == disabled,
                    "{at}: {name} on a disabled body changed the world"
                );
            }
            world.set_enabled(body, true).expect("set_enabled");
            // With a shape the body has a mass, and each push is stored.
            world
                .create_shape(body, &base::default_shape())
                .expect("create_shape refused a valid shape");
            for (name, call) in calls {
                let with_mass = base::image_of(&world);
                assert_eq!(
                    call(&mut world, push),
                    Ok(()),
                    "{at}: {name} on a body with a mass"
                );
                assert!(
                    base::image_of(&world) != with_mass,
                    "N-oracle, {at}: {name} on a body with a mass leaves the image as it was, so an unchanged \
                     image says nothing"
                );
            }
        }
    }
}

// AT-03-17, part 3 (proposed, BC-49): `docs/DECISIONS.md` D-039: "`create_shape` with a
// hull whose asset is not registered returns `AssetMissing`."
// Catches: a shape stored with an asset slot that does not exist, another error code, a
// body left with a half-made shape.
// Negative check (N-oracle): the same call with the asset registered must succeed and
// change the image.
#[test]
fn at_03_17_hull_shape_of_a_missing_asset() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x2317);
        for case in 0..D039_CASES {
            let at = format!("seed {seed:#x}, case {case}");
            let mut d = Draw::new(&mut rng, case);
            let points = hull_points(&mut d);
            let rng = d.rng();
            let (known, unknown) = (rng.next_u64() | 1, rng.next_u64() & !1);
            let mut world = base::new_world(&base::config(
                base::tick_nanos(60),
                None,
                [0.0; 3],
                base::capacities(4, 4, 2),
            ));
            let body = world
                .create_body(&BodyDesc::default())
                .expect("create_body refused a valid body");
            // With no asset at all, and with another asset registered.
            for registered in [false, true] {
                if registered {
                    register(&mut world, known, &points);
                }
                let before = base::image_of(&world);
                assert_eq!(
                    world.create_shape(body, &hull_shape(unknown)),
                    Err(PhysError::AssetMissing),
                    "{at}: a hull shape of asset {unknown:#x}, which is not registered (another asset is: \
                     {registered})"
                );
                assert!(
                    base::image_of(&world) == before,
                    "{at}: the refused shape changed the world"
                );
            }
            let before = base::image_of(&world);
            world
                .create_shape(body, &hull_shape(known))
                .expect("create_shape refused a registered hull");
            assert!(
                base::image_of(&world) != before,
                "N-oracle, {at}: a hull shape that is accepted leaves the image as it was"
            );
        }
    }
}

/// The three numbers of a `Vec3` field of the image.
fn field_of(bytes: &[u8], name: &str, record: usize) -> image::FieldAt {
    *image::walk(bytes, image_schema())
        .expect("the image of a healthy world")
        .iter()
        .find(|f| f.part == "bodies" && f.name == name && f.record == record)
        .unwrap_or_else(|| panic!("the image has no field bodies.{name} of record {record}"))
}

// AT-03-17, part 4 (proposed, BC-49): `docs/spec/ARCHITECTURE.md` 6: the loader "refuses a
// force or a torque sum on a static or a kinematic body (`BadImage` at the field), as it
// refuses a velocity on a static body" (`docs/DECISIONS.md` D-039).
// Catches: a loader that takes such an image (the body would then carry a sum that no
// call can give it, and two peers would hash differently), a refusal with another code or
// at another place.
// Negative check (N-oracle): the same number in the same field of the dynamic body must
// be accepted, or the loader could be refusing every changed image.
#[test]
fn at_03_17_loader_refuses_a_push_on_a_body_that_takes_none() {
    for seed in seeds() {
        let mut rng = Rng::new(seed, 0x3317);
        for case in 0..D039_CASES {
            let mut d = Draw::new(&mut rng, case);
            let size = d.log_range(1.0e-3, 1.0e3);
            let rng = d.rng();
            let caps = base::capacities(4, 4, 1);
            let mut world = base::new_world(&base::config(
                base::tick_nanos(60),
                None,
                [0.0, -9.81, 0.0],
                caps,
            ));
            let mut slots = Vec::new();
            for body_type in [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic] {
                let body = world
                    .create_body(&BodyDesc {
                        body_type,
                        position: base::vec3([rng.range(-5.0, 5.0), rng.range(-5.0, 5.0), 0.0]),
                        ..BodyDesc::default()
                    })
                    .expect("create_body refused a valid body");
                world
                    .create_shape(body, &base::default_shape())
                    .expect("create_shape refused a valid shape");
                slots.push((body_type, body.index() as usize));
            }
            let original = base::image_of(&world);
            let assets = phys_world::AssetTable::new(1).expect("an asset table");
            World::read_image(&original, &assets, &caps)
                .expect("the loader refused the engine's own image");
            for (body_type, slot) in &slots {
                for name in ["force", "torque"] {
                    for axis in 0..3 {
                        let at = format!(
                            "seed {seed:#x}, case {case}: bodies.{name}[{axis}] of the {body_type:?} body set to \
                             {size}"
                        );
                        let field = field_of(&original, name, *slot);
                        let mut changed = original.clone();
                        image::write_f32(
                            &mut changed,
                            field.at + 4 * axis,
                            (rng.sign() * size) as f32,
                        );
                        let loaded = World::read_image(&changed, &assets, &caps);
                        if *body_type == BodyType::Dynamic {
                            let loaded = loaded.unwrap_or_else(|why| {
                                panic!("N-oracle, {at}: the loader refused it with {why:?}; a dynamic body may carry one")
                            });
                            assert!(
                                base::image_of(&loaded) == changed,
                                "{at}: the loader did not keep the bytes it read"
                            );
                            continue;
                        }
                        match loaded {
                            Err(PhysError::BadImage { offset }) => assert!(
                                (field.at..field.at + 12).contains(&(offset as usize)),
                                "{at}: refused at byte {offset}; the field is at bytes {} to {}",
                                field.at,
                                field.at + 11
                            ),
                            Err(other) => panic!(
                                "{at}: refused with {other:?}, expected BadImage at the field"
                            ),
                            Ok(_) => panic!("{at}: the loader took the image"),
                        }
                    }
                }
            }
        }
    }
}
