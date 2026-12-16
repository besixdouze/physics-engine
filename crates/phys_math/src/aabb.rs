//! Axis-aligned boxes (`docs/spec/MATH.md` 5.2): [`Aabb`], the box as the broad-phase
//! stores it, and [`WideAabb`], the same box in `f64` while it is being computed.
//!
//! **Why two.** A box must hold its shape, with no tolerance: a box that is short by one
//! rounding is a missed pair. So a box is computed in `f64` from the stored `f32` state and
//! rounded once, **outwards** ([`WideAabb::outward`]; `docs/phases/phase-04/PLAN.md`, C2).

use crate::{Vec3, det};

/// An axis-aligned box in world axes: every point `p` with `min <= p <= max` on each axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// The box of one point, the origin: what a slot that holds no box has.
    pub const ZERO: Aabb = Aabb {
        min: Vec3::ZERO,
        max: Vec3::ZERO,
    };

    /// Whether the two boxes have a point in common. Touching counts. A box with a NaN
    /// overlaps nothing.
    #[inline]
    pub fn overlaps(&self, other: &Aabb) -> bool {
        self.min.x <= other.max.x
            && other.min.x <= self.max.x
            && self.min.y <= other.max.y
            && other.min.y <= self.max.y
            && self.min.z <= other.max.z
            && other.min.z <= self.max.z
    }

    /// Whether `other` lies inside this box, faces included.
    #[inline]
    pub fn contains(&self, other: &Aabb) -> bool {
        self.min.x <= other.min.x
            && self.min.y <= other.min.y
            && self.min.z <= other.min.z
            && other.max.x <= self.max.x
            && other.max.y <= self.max.y
            && other.max.z <= self.max.z
    }

    /// The smallest box around both. Exact.
    #[inline]
    pub fn join(&self, other: &Aabb) -> Aabb {
        Aabb {
            min: Vec3::new(
                det::min(self.min.x, other.min.x),
                det::min(self.min.y, other.min.y),
                det::min(self.min.z, other.min.z),
            ),
            max: Vec3::new(
                det::max(self.max.x, other.max.x),
                det::max(self.max.y, other.max.y),
                det::max(self.max.z, other.max.z),
            ),
        }
    }

    /// Half of the surface: `ab + bc + ca` of the three sides. In `f64`, where the sides of
    /// any finite box and their products are finite.
    #[inline]
    pub fn half_area(&self) -> f64 {
        let a = f64::from(self.max.x) - f64::from(self.min.x);
        let b = f64::from(self.max.y) - f64::from(self.min.y);
        let c = f64::from(self.max.z) - f64::from(self.min.z);
        a * b + b * c + c * a
    }

    /// Whether all six numbers are finite and no minimum is above its maximum.
    #[inline]
    pub fn is_valid(&self) -> bool {
        self.min.is_finite()
            && self.max.is_finite()
            && self.min.x <= self.max.x
            && self.min.y <= self.max.y
            && self.min.z <= self.max.z
    }
}

/// The nearest `f32` and then one step down: below `x` by half an `f32` step or more.
/// What no finite `f32` can hold becomes the largest finite one (`MATH.md` 5.2).
#[inline]
fn round_down(x: f64) -> f32 {
    let y = (x as f32).next_down();
    // Written so that a NaN fails the test too and the side goes as far out as it can.
    if y > -f32::MAX { y } else { -f32::MAX }
}

/// As [`round_down`], upwards.
#[inline]
fn round_up(x: f64) -> f32 {
    let y = (x as f32).next_up();
    if y < f32::MAX { y } else { f32::MAX }
}

/// A box in `f64`, not yet rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WideAabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl WideAabb {
    /// The box with this centre that reaches `half[i]` metres each way along axis `i`.
    #[inline]
    pub fn around(center: [f64; 3], half: [f64; 3]) -> WideAabb {
        let ([x, y, z], [a, b, c]) = (center, half);
        WideAabb {
            min: [x - a, y - b, z - c],
            max: [x + a, y + b, z + c],
        }
    }

    /// The box with every side moved out by `by` metres.
    #[inline]
    pub fn grown(&self, by: f64) -> WideAabb {
        WideAabb {
            min: self.min.map(|x| x - by),
            max: self.max.map(|x| x + by),
        }
    }

    /// The smallest box around this box and the same box moved by `d`: what the box
    /// covers on a straight way along `d`.
    #[inline]
    pub fn swept(&self, d: [f64; 3]) -> WideAabb {
        let mut b = *self;
        for ((min, max), d) in b.min.iter_mut().zip(&mut b.max).zip(d) {
            if d < 0.0 {
                *min += d;
            } else {
                *max += d;
            }
        }
        b
    }

    /// Makes the box reach the point `p`.
    #[inline]
    pub fn include(&mut self, p: [f64; 3]) {
        for ((min, max), p) in self.min.iter_mut().zip(&mut self.max).zip(p) {
            if p < *min {
                *min = p;
            }
            if p > *max {
                *max = p;
            }
        }
    }

    /// The largest coordinate, without its sign.
    #[inline]
    pub fn farthest_coordinate(&self) -> f64 {
        let mut far = 0.0;
        for x in self.min.iter().chain(&self.max) {
            if x.abs() > far {
                far = x.abs();
            }
        }
        far
    }

    /// The box in `f32`, rounded **outwards**: every side is moved out by at least half an
    /// `f32` step and at most one and a half. So the result holds this box, and still
    /// holds it if the `f64` numbers are off by the rounding of their last few digits. A
    /// side beyond the range of `f32` becomes the largest finite `f32`, so the result is
    /// always a valid box if `min <= max` holds here.
    ///
    /// It is monotonic: if one `f64` box holds another, so do the rounded ones.
    #[inline]
    pub fn outward(&self) -> Aabb {
        let ([a, b, c], [x, y, z]) = (self.min, self.max);
        Aabb {
            min: Vec3::new(round_down(a), round_down(b), round_down(c)),
            max: Vec3::new(round_up(x), round_up(y), round_up(z)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64 (Steele, Lea and Flood, 2014).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        fn vec(&mut self, size: f64) -> Vec3 {
            let mut x = || self.range(-size, size) as f32;
            Vec3::new(x(), x(), x())
        }

        /// A box with a corner within `size` and sides up to `side`.
        fn aabb(&mut self, size: f64, side: f64) -> Aabb {
            let min = self.vec(size);
            let mut d = || self.range(0.0, side) as f32;
            Aabb {
                min,
                max: min + Vec3::new(d(), d(), d()),
            }
        }
    }

    fn parts(v: Vec3) -> [f32; 3] {
        [v.x, v.y, v.z]
    }

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    #[test]
    fn overlap_is_an_overlap_on_every_axis_and_touching_counts() {
        let b = Aabb {
            min: v(-1.0, -2.0, -3.0),
            max: v(1.0, 2.0, 3.0),
        };
        let sides = [2.0f32, 4.0, 6.0];
        for axis in 0..3 {
            for sign in [-1.0f32, 1.0] {
                let moved = |by: f32| {
                    let mut d = [0.0f32; 3];
                    d[axis] = sign * by;
                    let d = v(d[0], d[1], d[2]);
                    Aabb {
                        min: b.min + d,
                        max: b.max + d,
                    }
                };
                assert!(b.overlaps(&moved(sides[axis] - 0.5)));
                assert!(b.overlaps(&moved(sides[axis])), "touching counts");
                assert!(!b.overlaps(&moved(sides[axis] + 0.5)));
            }
        }
        let mut broken = b;
        broken.min.y = f32::NAN;
        assert!(!b.overlaps(&broken) && !broken.overlaps(&b) && !broken.overlaps(&broken));
        assert!(b.is_valid() && Aabb::ZERO.is_valid() && !broken.is_valid());
    }

    /// Both relations against their definition on points: two boxes overlap when the
    /// point that is nearest to one of them is in the other; one holds the other when it
    /// holds its two corners. And `join` is the smallest box that holds both.
    #[test]
    fn overlap_contains_and_join_agree_with_their_definitions() {
        let mut rng = Rng(1);
        let (mut met, mut apart, mut held) = (0, 0, 0);
        for case in 0..4000 {
            // Every second `b` is small, so that some lie inside `a`.
            let side = if case % 2 == 0 { 3.0 } else { 0.5 };
            let (a, b) = (rng.aabb(1.0, 3.0), rng.aabb(1.0, side));
            let (a0, a1, b0, b1) = (parts(a.min), parts(a.max), parts(b.min), parts(b.max));
            let overlap = (0..3).all(|i| {
                // The smallest number of both intervals' tops, the largest of the bottoms.
                let top = if a1[i] < b1[i] { a1[i] } else { b1[i] };
                let bottom = if a0[i] > b0[i] { a0[i] } else { b0[i] };
                bottom <= top
            });
            assert_eq!(a.overlaps(&b), overlap);
            assert_eq!(b.overlaps(&a), overlap);
            if overlap {
                met += 1;
            } else {
                apart += 1;
            }
            let inside = |p: [f32; 3]| (0..3).all(|i| a0[i] <= p[i] && p[i] <= a1[i]);
            assert_eq!(a.contains(&b), inside(b0) && inside(b1));
            held += usize::from(a.contains(&b));
            let j = a.join(&b);
            assert!(j.contains(&a) && j.contains(&b));
            for i in 0..3 {
                let (lo, hi) = (parts(j.min)[i], parts(j.max)[i]);
                assert!(lo == a0[i] || lo == b0[i]);
                assert!(hi == a1[i] || hi == b1[i]);
            }
            assert!(a.contains(&a) && a.overlaps(&a) && a.join(&a) == a);
        }
        // The sample holds each case many times.
        assert!(
            met > 500 && apart > 500 && held > 50,
            "{met} {apart} {held}"
        );
    }

    #[test]
    fn half_area_is_half_of_the_surface() {
        let b = Aabb {
            min: v(1.0, -2.0, 0.5),
            max: v(3.0, 1.0, 4.5),
        };
        // Sides 2, 3 and 4: 6 + 12 + 8.
        assert_eq!(b.half_area(), 26.0);
        assert_eq!(Aabb::ZERO.half_area(), 0.0);
        let all = Aabb {
            min: v(-f32::MAX, -f32::MAX, -f32::MAX),
            max: v(f32::MAX, f32::MAX, f32::MAX),
        };
        assert!(all.half_area().is_finite());
    }

    #[test]
    fn rounding_goes_outwards_by_half_a_step_to_one_and_a_half() {
        let mut rng = Rng(2);
        for case in 0..20_000 {
            // Sizes from 1e-30 to 1e30, both signs, and plain zero.
            let size = crate::det::exp(rng.range(-69.0, 69.0) as f32);
            let x = if case % 100 == 0 {
                0.0
            } else {
                rng.range(-1.0, 1.0) * f64::from(size)
            };
            let (lo, hi) = (round_down(x), round_up(x));
            let nearest = x as f32;
            let step_up = f64::from(nearest.next_up()) - f64::from(nearest);
            let step_down = f64::from(nearest) - f64::from(nearest.next_down());
            assert!(f64::from(hi) - x >= 0.49 * step_up, "{x:e} {hi:e}");
            assert!(f64::from(hi) - x <= 1.51 * step_up, "{x:e} {hi:e}");
            assert!(x - f64::from(lo) >= 0.49 * step_down, "{x:e} {lo:e}");
            assert!(x - f64::from(lo) <= 1.51 * step_down, "{x:e} {lo:e}");
        }
    }

    #[test]
    fn what_no_f32_holds_becomes_the_largest_finite_one() {
        let max = f64::from(f32::MAX);
        for x in [max, 1.5 * max, 1.0e300, f64::INFINITY] {
            assert_eq!(round_up(x), f32::MAX);
            assert_eq!(round_down(-x), -f32::MAX);
        }
        // A lower side beyond the range is still not above the upper one.
        let far = WideAabb::around([1.0e200, -1.0e200, 0.0], [1.0, 1.0, 1.0]).outward();
        assert!(far.is_valid(), "{far:?}");
        assert_eq!(far.max.x, f32::MAX);
        assert_eq!(far.min.y, -f32::MAX);
        // A NaN gives the widest side and never a NaN.
        assert_eq!(round_up(f64::NAN), f32::MAX);
        assert_eq!(round_down(f64::NAN), -f32::MAX);
    }

    #[test]
    fn a_rounded_box_holds_the_box_and_every_box_inside_it() {
        let mut rng = Rng(3);
        for _ in 0..4000 {
            let size = f64::from(crate::det::exp(rng.range(-5.0, 9.0) as f32));
            let center: [f64; 3] = core::array::from_fn(|_| rng.range(-size, size));
            let half: [f64; 3] = core::array::from_fn(|_| rng.range(0.0, 10.0));
            let b = WideAabb::around(center, half);
            let r = b.outward();
            for i in 0..3 {
                assert!(f64::from(parts(r.min)[i]) < b.min[i]);
                assert!(f64::from(parts(r.max)[i]) > b.max[i]);
                assert!((b.max[i] - b.min[i] - 2.0 * half[i]).abs() < 1.0e-12 * (size + 10.0));
            }
            let by = rng.range(0.0, 0.2);
            assert!(b.grown(by).outward().contains(&r));
            assert!(b.grown(0.0) == b);
            // The way along `d` holds the box at its start, at its end and between.
            let d: [f64; 3] = core::array::from_fn(|_| rng.range(-5.0, 5.0));
            let way = b.swept(d);
            for part in [0.0, 0.25, 0.5, 1.0] {
                for i in 0..3 {
                    assert!(way.min[i] <= b.min[i] + part * d[i] + 1.0e-12 * (size + 10.0));
                    assert!(way.max[i] >= b.max[i] + part * d[i] - 1.0e-12 * (size + 10.0));
                }
            }
            for i in 0..3 {
                let length = way.max[i] - way.min[i];
                let wants = 2.0 * half[i] + d[i].abs();
                assert!(
                    (length - wants).abs() < 1.0e-12 * (size + 10.0),
                    "no larger"
                );
            }
        }
    }

    #[test]
    fn a_box_grows_to_reach_points() {
        let mut b = WideAabb::around([1.0, 1.0, 1.0], [0.0; 3]);
        b.include([2.0, 1.0, -4.0]);
        b.include([1.5, 0.5, 0.0]);
        assert_eq!(b.min, [1.0, 0.5, -4.0]);
        assert_eq!(b.max, [2.0, 1.0, 1.0]);
        assert_eq!(b.farthest_coordinate(), 4.0);
    }
}
