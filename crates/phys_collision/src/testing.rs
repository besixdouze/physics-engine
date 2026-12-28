//! What the unit tests of this crate share: random numbers from a fixed seed, and the corners of
//! some hulls. Only there under `cfg(test)`, and nothing of the engine reads it.

use crate::vector::{V3, add, dot};
use phys_math::{Quat, Vec3};

/// SplitMix64 (Steele, Lea and Flood, 2014).
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub(crate) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }

    /// A length between `lo` and `hi`, every size as likely as any other.
    pub(crate) fn size(&mut self, lo: f64, hi: f64) -> f64 {
        let ln = |x: f64| f64::from(phys_math::det::ln(x as f32));
        f64::from(phys_math::det::exp(self.range(ln(lo), ln(hi)) as f32))
    }

    pub(crate) fn unit(&mut self) -> V3 {
        loop {
            let v = [0; 3].map(|_: i32| self.range(-1.0, 1.0));
            let square = dot(v, v);
            if square > 0.01 && square <= 1.0 {
                return v.map(|x| x / square.sqrt());
            }
        }
    }

    pub(crate) fn quat(&mut self) -> Quat {
        loop {
            let q = [0; 4].map(|_: i32| self.range(-1.0, 1.0));
            let square: f64 = q.iter().map(|x| x * x).sum();
            if square > 0.01 && square <= 1.0 {
                let [x, y, z, w] = q.map(|x| (x / square.sqrt()) as f32);
                return Quat { x, y, z, w };
            }
        }
    }

    /// The points stretched, turned at random, moved by `away` and rounded to `f32`.
    pub(crate) fn placed(&mut self, points: &[V3], stretch: V3, away: V3) -> Vec<Vec3> {
        let rows = self.quat().to_rows_f64();
        points
            .iter()
            .map(|p| {
                let long = [p[0] * stretch[0], p[1] * stretch[1], p[2] * stretch[2]];
                let at = add(rows.map(|row| dot(row, long)), away);
                Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32)
            })
            .collect()
    }
}

/// The corners of the cube from -1 to 1; corner `k` is above zero on the axes whose bit is set.
pub(crate) fn cube() -> Vec<V3> {
    (0..8usize)
        .map(|k| [0, 1, 2].map(|i| if k >> i & 1 == 1 { 1.0 } else { -1.0 }))
        .collect()
}

/// Points of a circle in the XZ plane, `count` in one round.
fn ring(count: usize, radius: f64, y: f64) -> impl Iterator<Item = V3> {
    (0..count).map(move |k| {
        let angle = core::f64::consts::TAU * k as f64 / count as f64;
        let (sin, cos) = phys_math::det::sin_cos(angle as f32);
        [radius * f64::from(cos), y, radius * f64::from(sin)]
    })
}

/// A prism along Y, or a pyramid with its top cut off if `top` is not 1.
pub(crate) fn prism(sides: usize, top: f64) -> Vec<V3> {
    ring(sides, 1.0, -1.0)
        .chain(ring(sides, top, 1.0))
        .collect()
}

/// 64 corners on two nearly flat caps.
pub(crate) fn lens(bulge: f64) -> Vec<V3> {
    let mut points = Vec::new();
    for side in [-1.0, 1.0] {
        for (count, r) in [(1, 0.0), (7, 0.35), (11, 0.65), (13, 1.0)] {
            let y = side * (0.02 + bulge * (1.0 - r * r));
            points.extend(ring(count, r, y));
        }
    }
    points
}
