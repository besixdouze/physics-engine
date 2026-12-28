//! The corner of a hull that is farthest along a direction (`docs/spec/MATH.md` 6.2): the question that
//! the searches of the narrow-phase ask most.
//!
//! Every corner is asked. The corners are kept a second time, in `f64` and in three lists, one for each
//! coordinate, so that a processor can work on two or four of them at once. The loops are written in
//! groups of [`LANES`] for that reason; the compiler makes vector instructions of them where it can, and
//! the answer is the same where it cannot: no sum depends on how the corners are grouped.

use crate::hull::MAX_HULL_CORNERS;
use crate::vector::{V3, larger, smaller, wide};
use phys_math::Vec3;

/// How many numbers are looked at together.
const LANES: usize = 4;

/// One number of each lane is left in the end, and the least or the largest of them is that of all.
type Lanes = [f64; LANES];

const LEAST: Lanes = [f64::INFINITY; LANES];
const LARGEST: Lanes = [f64::NEG_INFINITY; LANES];

#[inline]
fn keep_least(least: &mut Lanes, group: &Lanes) {
    for (least, x) in least.iter_mut().zip(group) {
        *least = smaller(*least, *x);
    }
}

#[inline]
fn keep_largest(largest: &mut Lanes, group: &Lanes) {
    for (largest, x) in largest.iter_mut().zip(group) {
        *largest = larger(*largest, *x);
    }
}

/// Where a number is for the first time. It is there.
#[inline]
fn first_place(groups: &[Lanes], number: f64) -> usize {
    for (k, group) in groups.iter().enumerate() {
        let mut found = 0u32;
        for (lane, x) in group.iter().enumerate() {
            found |= u32::from(*x == number) << lane;
        }
        if found != 0 {
            return k * LANES + found.trailing_zeros() as usize;
        }
    }
    0
}

/// Four corners: their first coordinates, their second and their third.
type Group = [Lanes; 3];

/// The most groups of a hull.
const GROUPS: usize = MAX_HULL_CORNERS / LANES;

/// How far each of the four is along `d`.
#[inline]
fn along([x, y, z]: &Group, d: V3) -> Lanes {
    let mut far = [0.0; LANES];
    for (lane, far) in far.iter_mut().enumerate() {
        *far = x[lane] * d[0] + y[lane] * d[1] + z[lane] * d[2];
    }
    far
}

/// The corners of a hull once more, for this one question.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Corners {
    /// The places behind the last corner hold the first one again, so that they never win: of equal ones
    /// the lowest number does.
    groups: [Group; GROUPS],
    /// The groups with a corner in them.
    count: u8,
}

impl Corners {
    /// Of at least one corner and at most [`MAX_HULL_CORNERS`].
    pub(crate) fn new(corners: &[Vec3]) -> Corners {
        let mut all = Corners {
            groups: [wide(corners[0]).map(|x| [x; LANES]); GROUPS],
            count: corners.len().div_ceil(LANES) as u8,
        };
        for (k, corner) in corners.iter().enumerate() {
            let group = &mut all.groups[k / LANES];
            for (list, x) in group.iter_mut().zip(wide(*corner)) {
                list[k % LANES] = x;
            }
        }
        all
    }

    /// The number of the farthest corner; of several the lowest.
    #[inline]
    pub(crate) fn farthest(&self, d: V3) -> u8 {
        let mut far = [[0.0; LANES]; GROUPS];
        let mut largest = LARGEST;
        for (far, group) in far.iter_mut().zip(self.groups()) {
            *far = along(group, d);
            keep_largest(&mut largest, far);
        }
        let largest = largest.into_iter().fold(f64::NEG_INFINITY, larger);
        first_place(&far[..self.groups().len()], largest) as u8
    }

    /// The farthest corners along `d` and the other way.
    pub(crate) fn ends(&self, d: V3) -> [u8; 2] {
        let mut far = [[0.0; LANES]; GROUPS];
        let (mut largest, mut least) = (LARGEST, LEAST);
        for (far, group) in far.iter_mut().zip(self.groups()) {
            *far = along(group, d);
            keep_largest(&mut largest, far);
            keep_least(&mut least, far);
        }
        let largest = largest.into_iter().fold(f64::NEG_INFINITY, larger);
        let least = least.into_iter().fold(f64::INFINITY, smaller);
        let far = &far[..self.groups().len()];
        [largest, least].map(|x| first_place(far, x) as u8)
    }

    /// The corners that are at least as high along `d`, as bits. The bits behind the last corner say
    /// nothing.
    pub(crate) fn as_high_as(&self, d: V3, height: f64) -> u64 {
        let mut bits = 0;
        for (k, group) in self.groups().iter().enumerate() {
            for (lane, far) in along(group, d).into_iter().enumerate() {
                bits |= u64::from(far >= height) << (k * LANES + lane);
            }
        }
        bits
    }

    /// The groups with a corner in them.
    #[inline]
    fn groups(&self) -> &[Group] {
        &self.groups[..usize::from(self.count)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Rng, prism};
    use crate::vector::{AXES, ZERO, dot, negated};

    /// Against one corner after the other, also where many are equally far: a prism along its axis, and
    /// along the normals of its sides.
    #[test]
    fn the_farthest_corner_is_the_one_that_a_plain_loop_finds() {
        let mut rng = Rng(931);
        let mut ties = 0;
        for case in 0..4_000 {
            let corners: Vec<Vec3> = if case % 3 == 0 {
                let sides = 3 + rng.below(30);
                let as_it_is = |p: &V3| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
                prism(sides, 1.0).iter().map(as_it_is).collect()
            } else {
                let count = 1 + rng.below(MAX_HULL_CORNERS);
                let points: Vec<V3> = (0..count).map(|_| rng.unit()).collect();
                rng.placed(&points, [1.0, 0.5, 2.0], ZERO)
            };
            let all = Corners::new(&corners);
            for k in 0..12 {
                let d = match k {
                    0..3 => AXES[k],
                    3..6 => negated(AXES[k - 3]),
                    6 => wide(corners[rng.below(corners.len())]),
                    7 => ZERO,
                    _ => rng.unit().map(|x| x * rng.size(1e-6, 1e3)),
                };
                let mut best = (f64::NEG_INFINITY, 0);
                for (index, corner) in corners.iter().enumerate() {
                    let far = dot(wide(*corner), d);
                    if far > best.0 {
                        best = (far, index);
                    }
                }
                let as_far = |p: &&Vec3| dot(wide(**p), d) == best.0;
                ties += usize::from(corners.iter().filter(as_far).count() > 1);
                assert_eq!(usize::from(all.farthest(d)), best.1, "case {case}, {d:?}");
                let ends = [d, negated(d)].map(|d| all.farthest(d));
                assert_eq!(all.ends(d), ends, "case {case}, {d:?}");
                // From the height of any of them on.
                let height = dot(wide(corners[rng.below(corners.len())]), d);
                let bits = all.as_high_as(d, height);
                for (index, corner) in corners.iter().enumerate() {
                    let high = dot(wide(*corner), d) >= height;
                    assert_eq!(bits >> index & 1 == 1, high, "case {case}, {d:?}, {index}");
                }
            }
        }
        assert!(ties > 5_000, "{ties}");
    }
}
