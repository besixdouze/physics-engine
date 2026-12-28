//! The corner of a hull that is farthest along a direction (`docs/spec/MATH.md` 6.2): the question that
//! the searches of the narrow-phase ask most.
//!
//! Every corner is asked. The corners are kept a second time, in `f64` and in three lists, one for each
//! coordinate, so that a processor can work on two or four of them at once. The loops are written in
//! groups of [`LANES`] for that reason; the compiler makes vector instructions of them where it can, and
//! the answer is the same where it cannot: no sum depends on how the corners are grouped.

use crate::hull::MAX_HULL_CORNERS;
use crate::vector::{V3, wide};
use phys_math::Vec3;

/// How many numbers are looked at together.
pub(crate) const LANES: usize = 4;

/// The largest of a list of numbers, and where it is.
struct Largest {
    /// The best of each lane, and its place. The places are `f64` too, so that they are chosen with the
    /// numbers.
    most: [f64; LANES],
    which: [f64; LANES],
    /// The places of the next group.
    places: [f64; LANES],
}

impl Largest {
    #[inline]
    fn new() -> Largest {
        Largest {
            most: [f64::NEG_INFINITY; LANES],
            which: [0.0; LANES],
            places: [0.0, 1.0, 2.0, 3.0],
        }
    }

    #[inline]
    fn take(&mut self, group: [f64; LANES]) {
        for (lane, number) in group.into_iter().enumerate() {
            let better = number > self.most[lane];
            self.most[lane] = if better { number } else { self.most[lane] };
            self.which[lane] = if better {
                self.places[lane]
            } else {
                self.which[lane]
            };
            self.places[lane] += LANES as f64;
        }
    }

    /// Of several the first.
    #[inline]
    fn place(&self) -> usize {
        let (most, which) = (&self.most, &self.which);
        let mut best = 0;
        for lane in 1..LANES {
            if most[lane] > most[best] || most[lane] == most[best] && which[lane] < which[best] {
                best = lane;
            }
        }
        which[best] as usize
    }
}

/// Where the least of these numbers is; of several the first. Looked at are the first `count` and those
/// behind them up to the next whole group, which must not be less than any. The list has room for whole
/// groups.
#[inline]
pub(crate) fn least(numbers: &[f64], count: usize) -> usize {
    let mut largest = Largest::new();
    let (groups, _) = numbers.as_chunks::<LANES>();
    for group in &groups[..count.div_ceil(LANES)] {
        largest.take(group.map(|number| -number));
    }
    largest.place()
}

/// Four corners: their first coordinates, their second and their third.
type Group = [[f64; LANES]; 3];

/// The corners of a hull once more, for this one question.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Corners {
    /// The places behind the last corner hold the first one again, so that they never win: of equal ones
    /// the lowest number does.
    groups: [Group; MAX_HULL_CORNERS / LANES],
    /// The groups with a corner in them.
    count: u8,
}

impl Corners {
    /// Of at least one corner and at most [`MAX_HULL_CORNERS`].
    pub(crate) fn new(corners: &[Vec3]) -> Corners {
        let mut all = Corners {
            groups: [wide(corners[0]).map(|x| [x; LANES]); MAX_HULL_CORNERS / LANES],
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
        let mut largest = Largest::new();
        for [x, y, z] in &self.groups[..usize::from(self.count)] {
            let mut far = [0.0; LANES];
            for (lane, far) in far.iter_mut().enumerate() {
                *far = x[lane] * d[0] + y[lane] * d[1] + z[lane] * d[2];
            }
            largest.take(far);
        }
        largest.place() as u8
    }

    /// The corners that are at least as high along `d`, as bits. The bits behind the last corner say
    /// nothing.
    pub(crate) fn as_high_as(&self, d: V3, height: f64) -> u64 {
        let mut bits = 0;
        for (k, [x, y, z]) in self.groups[..usize::from(self.count)].iter().enumerate() {
            for lane in 0..LANES {
                let far = x[lane] * d[0] + y[lane] * d[1] + z[lane] * d[2];
                bits |= u64::from(far >= height) << (k * LANES + lane);
            }
        }
        bits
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

    #[test]
    fn the_least_number_is_the_first_of_the_least() {
        let mut rng = Rng(932);
        for _ in 0..20_000 {
            let count = 1 + rng.below(20);
            let mut numbers = [f64::INFINITY; 20];
            for number in &mut numbers[..count] {
                // Few different ones, so that many are equal; and both zeros.
                *number = [-1.5, -0.0, 0.0, 2.0, 1e-9, rng.range(-1.0, 1.0)][rng.below(6)];
            }
            let mut best = 0;
            for k in 1..count {
                if numbers[k] < numbers[best] {
                    best = k;
                }
            }
            assert_eq!(least(&numbers, count), best, "{:?}", &numbers[..count]);
        }
    }
}
