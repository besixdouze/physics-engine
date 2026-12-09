//! `f64` vectors, quaternions and matrices for the oracles, the `f32` gap `ulp`, and an
//! FNV-1a of the test's own. Written from the definitions in `docs/spec/MATH.md` 1 and 2
//! and `docs/spec/DETERMINISM.md` 5. Nothing here comes from the engine.

pub type V3 = [f64; 3];
/// A quaternion `x, y, z, w` with the Hamilton product (`MATH.md` 2.1).
pub type Q4 = [f64; 4];
/// A matrix as three rows.
pub type M3 = [[f64; 3]; 3];

pub const IDENTITY_Q: Q4 = [0.0, 0.0, 0.0, 1.0];

/// True if `x` is at most `limit`. A NaN is within no limit, so a rule written with this
/// fails on a NaN.
pub fn within(x: f64, limit: f64) -> bool {
    x <= limit
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

/// The largest absolute component.
pub fn max_abs(a: V3) -> f64 {
    a[0].abs().max(a[1].abs()).max(a[2].abs())
}

/// Hamilton product `a * b`: the rotation `b` first, then `a`.
pub fn qmul(a: Q4, b: Q4) -> Q4 {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

pub fn qconj(q: Q4) -> Q4 {
    [-q[0], -q[1], -q[2], q[3]]
}

pub fn qlen(q: Q4) -> f64 {
    (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt()
}

pub fn qnormalize(q: Q4) -> Q4 {
    let n = qlen(q);
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// The rotation matrix `R(q)` of a unit quaternion, as rows.
pub fn qmat(q: Q4) -> M3 {
    let [x, y, z, w] = q;
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// `v' = q v q^-1` for a unit quaternion, through the product itself (not through `qmat`),
/// so the two forms check each other in the tests.
pub fn qrot(q: Q4, v: V3) -> V3 {
    let p = qmul(qmul(q, [v[0], v[1], v[2], 0.0]), qconj(q));
    [p[0], p[1], p[2]]
}

/// The rotation by the angle `|rv|` about `rv`.
pub fn qexp(rv: V3) -> Q4 {
    let angle = norm(rv);
    if angle < 1e-300 {
        return IDENTITY_Q;
    }
    let s = (0.5 * angle).sin() / angle;
    [rv[0] * s, rv[1] * s, rv[2] * s, (0.5 * angle).cos()]
}

/// The rotation vector (axis times angle, angle in `[0, pi]`) of a unit quaternion.
pub fn qlog(q: Q4) -> V3 {
    let q = if q[3] < 0.0 {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        q
    };
    let s = norm([q[0], q[1], q[2]]);
    if s < 1e-300 {
        return [0.0, 0.0, 0.0];
    }
    let angle = 2.0 * s.atan2(q[3]);
    scale([q[0], q[1], q[2]], angle / s)
}

/// The angle in `[0, pi]` of the rotation that takes orientation `a` to orientation `b`.
pub fn qangle(a: Q4, b: Q4) -> f64 {
    norm(qlog(qmul(b, qconj(a))))
}

pub fn mat_vec(m: M3, v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

pub fn mat_t(m: M3) -> M3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

pub fn mat_mul(a: M3, b: M3) -> M3 {
    let bt = mat_t(b);
    [
        [dot(a[0], bt[0]), dot(a[0], bt[1]), dot(a[0], bt[2])],
        [dot(a[1], bt[0]), dot(a[1], bt[1]), dot(a[1], bt[2])],
        [dot(a[2], bt[0]), dot(a[2], bt[1]), dot(a[2], bt[2])],
    ]
}

pub fn mat_add(a: M3, b: M3) -> M3 {
    [add(a[0], b[0]), add(a[1], b[1]), add(a[2], b[2])]
}

pub fn mat_scale(a: M3, s: f64) -> M3 {
    [scale(a[0], s), scale(a[1], s), scale(a[2], s)]
}

pub fn mat_diag(d: V3) -> M3 {
    [[d[0], 0.0, 0.0], [0.0, d[1], 0.0], [0.0, 0.0, d[2]]]
}

/// `m (|d|^2 E - d d^T)`: the parallel-axis term for a point mass `m` at `d`
/// (`MATH.md` 4.4).
pub fn point_inertia(m: f64, d: V3) -> M3 {
    let dd = dot(d, d);
    [
        [m * (dd - d[0] * d[0]), -m * d[0] * d[1], -m * d[0] * d[2]],
        [-m * d[1] * d[0], m * (dd - d[1] * d[1]), -m * d[1] * d[2]],
        [-m * d[2] * d[0], -m * d[2] * d[1], m * (dd - d[2] * d[2])],
    ]
}

/// The eigenvalues of a symmetric matrix in ascending order, and the matching unit
/// eigenvectors. Cyclic Jacobi rotations until the off-diagonal part is below 1e-30 of
/// the matrix (Golub and Van Loan, "Matrix Computations", section 8.5). The oracle stops
/// on the data; the engine may not (`MATH.md` 4.5), which is one of the things compared.
pub fn sym_eigen(m: M3) -> (V3, [V3; 3]) {
    let mut a = m;
    let mut v: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..100 {
        let off = a[0][1] * a[0][1] + a[0][2] * a[0][2] + a[1][2] * a[1][2];
        let all = a[0][0] * a[0][0] + a[1][1] * a[1][1] + a[2][2] * a[2][2] + 2.0 * off;
        if off <= 1e-30 * all {
            break;
        }
        for (p, q) in [(0usize, 1usize), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for row in &mut a {
                let (akp, akq) = (row[p], row[q]);
                row[p] = c * akp - s * akq;
                row[q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&i, &j| a[i][i].partial_cmp(&a[j][j]).unwrap());
    let values = [
        a[order[0]][order[0]],
        a[order[1]][order[1]],
        a[order[2]][order[2]],
    ];
    let column = |j: usize| [v[0][j], v[1][j], v[2][j]];
    (
        values,
        [column(order[0]), column(order[1]), column(order[2])],
    )
}

/// `2^e` as an exact `f64`, for `e` in the normal range.
pub fn pow2(e: i32) -> f64 {
    f64::from_bits(((e + 1023) as u64) << 52)
}

/// The gap between neighbouring `f32` values at size `|x|` (`ACCEPTANCE.md` section 1,
/// "Rounding bounds"): `2^(floor(log2 |x|) - 23)`, and `2^-149` below `2^-126`. Read from
/// the bits of `x`, so no logarithm is involved.
pub fn ulp32(x: f64) -> f64 {
    let x = x.abs();
    assert!(x.is_finite(), "ulp32 of a value that is not finite");
    if x < pow2(-126) {
        return pow2(-149);
    }
    let exponent = ((x.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    pow2(exponent.min(127) - 23)
}

/// How far `got` is from the true value `want`, in `f32` gaps at the size of `want`
/// (AT-03-03). An infinity must be matched exactly; a NaN from the engine is never close.
pub fn ulp_error(got: f32, want: f64) -> f64 {
    if got.is_nan() || want.is_nan() {
        return f64::INFINITY;
    }
    let rounded = want as f32;
    if rounded.is_infinite() || got.is_infinite() {
        return if got == rounded { 0.0 } else { f64::INFINITY };
    }
    (f64::from(got) - want).abs() / ulp32(f64::from(rounded))
}

/// FNV-1a, 64 bits (`DETERMINISM.md` 5): start `0xcbf29ce484222325`; for each byte, XOR
/// then multiply by `0x100000001b3`, wrapping. Source of the constants: Fowler, Noll and
/// Vo, IETF draft "The FNV Non-Cryptographic Hash Algorithm".
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn v3_of(v: [f32; 3]) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}

pub fn v3_to_f32(v: V3) -> [f32; 3] {
    [v[0] as f32, v[1] as f32, v[2] as f32]
}

pub fn q4_of(q: [f32; 4]) -> Q4 {
    [
        f64::from(q[0]),
        f64::from(q[1]),
        f64::from(q[2]),
        f64::from(q[3]),
    ]
}

/// A quaternion rounded to `f32` and normalised again in `f32`, so that what the test
/// hands to the engine is unit length to the last bit an `f32` can give.
pub fn q4_to_f32(q: Q4) -> [f32; 4] {
    let r = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];
    let n = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3]).sqrt();
    [r[0] / n, r[1] / n, r[2] / n, r[3] / n]
}
