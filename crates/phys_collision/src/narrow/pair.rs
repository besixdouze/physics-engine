//! Two shapes as every function of the narrow-phase works on them: each is a **core** with a radius
//! around it, and everything is in the frame of the first shape (`docs/spec/MATH.md` 6.10).
//!
//! The core of a sphere is its centre and that of a capsule its axis. A box or a hull is its own core
//! and has no radius. So a round shape is exact here, and no shape is replaced by another.

use super::{LimitHits, PairError, Posed};
use crate::bounds::Frame;
use crate::faces::{BOX_FACES, Faces};
use crate::hull::HullAsset;
use crate::shape::Geometry;
use crate::vector::{V3, ZERO, add, dot, larger, length, negated, sub, wide};

/// Two shapes closer than this share of the size of the pair touch. `f64` keeps some 1e-16 of it,
/// and the searches here lose less than a thousand times that.
pub(super) const TOUCH: f64 = 1.0e-12;

/// The points a shape is made of, without its radius, in its own frame.
#[derive(Clone, Copy, Debug)]
pub(super) enum Core<'a> {
    /// The origin.
    Point,
    /// From `(0, -half, 0)`, which is corner 0, to `(0, half, 0)`, corner 1.
    Segment(f64),
    /// By its half sides. Corner `k` is on the upper side of axis `i` if bit `i` of `k` is set.
    Box(V3),
    Hull(&'a HullAsset),
}

impl<'a> Core<'a> {
    #[inline]
    pub(super) fn corner(&self, index: u8) -> V3 {
        match self {
            Core::Point => ZERO,
            Core::Segment(half) => [0.0, if index == 0 { -half } else { *half }, 0.0],
            Core::Box(half) => {
                let side = |k: usize| {
                    if index >> k & 1 == 1 {
                        half[k]
                    } else {
                        -half[k]
                    }
                };
                [side(0), side(1), side(2)]
            }
            Core::Hull(asset) => wide(asset.corners()[usize::from(index)]),
        }
    }

    pub(super) fn corner_count(&self) -> u8 {
        match self {
            Core::Point => 1,
            Core::Segment(_) => 2,
            Core::Box(_) => 8,
            Core::Hull(asset) => asset.corners().len() as u8,
        }
    }

    /// The corner that is farthest along `d`; of several the one with the lowest index (`MATH.md`
    /// 6.2).
    #[inline]
    pub(super) fn support(&self, d: V3) -> u8 {
        match self {
            Core::Point => 0,
            Core::Segment(_) => u8::from(d[1] > 0.0),
            Core::Box(_) => {
                u8::from(d[0] > 0.0) | u8::from(d[1] > 0.0) << 1 | u8::from(d[2] > 0.0) << 2
            }
            Core::Hull(asset) => asset.farthest(d),
        }
    }

    /// The farthest corners along `d` and against it.
    fn ends(&self, d: V3) -> [u8; 2] {
        match self {
            Core::Hull(asset) => asset.ends(d),
            _ => [self.support(d), self.support(negated(d))],
        }
    }

    /// The faces and edges of a box or a hull.
    pub(super) fn faces(&self) -> Option<&'a Faces> {
        match self {
            Core::Point | Core::Segment(_) => None,
            Core::Box(_) => Some(&BOX_FACES),
            Core::Hull(asset) => Some(asset.faces()),
        }
    }

    /// How far a box or a hull reaches along the normal of one of its faces.
    #[inline]
    pub(super) fn face_reach(&self, face: usize) -> f64 {
        match self {
            Core::Point | Core::Segment(_) => 0.0,
            Core::Box(half) => half[face / 2],
            Core::Hull(asset) => asset.reaches()[face],
        }
    }

    /// How far a place is from the nearest plane of the faces of a box or a hull. For a place inside
    /// that is its distance from the surface.
    pub(super) fn off_the_surface(&self, place: V3) -> f64 {
        let normals = self.faces().map_or(&[][..], Faces::normals);
        let mut most = f64::NEG_INFINITY;
        for (face, normal) in normals.iter().enumerate() {
            most = larger(most, dot(*normal, place) - self.face_reach(face));
        }
        most.abs()
    }
}

/// A shape: everything within `radius` of its core.
#[derive(Clone, Copy, Debug)]
pub(super) struct Convex<'a> {
    pub(super) core: Core<'a>,
    pub(super) radius: f64,
    /// No point of the shape is farther than this from its own origin.
    pub(super) reach: f64,
}

/// Where the second shape is, as the first one sees it: `x_a = shift + rows * x_b`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Between {
    pub(super) rows: [V3; 3],
    pub(super) shift: V3,
}

impl Between {
    fn new(a: &Frame, b: &Frame, shift: V3) -> Between {
        let (r, s) = (&a.rows, &b.rows);
        let product =
            |i: usize, j: usize| r[0][i] * s[0][j] + r[1][i] * s[1][j] + r[2][i] * s[2][j];
        Between {
            rows: [
                [product(0, 0), product(0, 1), product(0, 2)],
                [product(1, 0), product(1, 1), product(1, 2)],
                [product(2, 0), product(2, 1), product(2, 2)],
            ],
            shift,
        }
    }

    /// A direction in the axes of the second shape, in those of the first.
    #[inline]
    pub(super) fn turn(&self, v: V3) -> V3 {
        [
            dot(self.rows[0], v),
            dot(self.rows[1], v),
            dot(self.rows[2], v),
        ]
    }

    /// The other way round.
    #[inline]
    pub(super) fn turn_back(&self, v: V3) -> V3 {
        let r = &self.rows;
        [
            r[0][0] * v[0] + r[1][0] * v[1] + r[2][0] * v[2],
            r[0][1] * v[0] + r[1][1] * v[1] + r[2][1] * v[2],
            r[0][2] * v[0] + r[1][2] * v[1] + r[2][2] * v[2],
        ]
    }

    /// A point of the second shape, in the frame of the first.
    #[inline]
    pub(super) fn place(&self, p: V3) -> V3 {
        add(self.shift, self.turn(p))
    }
}

/// Two shapes that can be worked on: their numbers are numbers, and their assets are there. How they are
/// turned to each other is not worked out yet: most pairs of the broad-phase are done before that.
#[derive(Clone, Copy, Debug)]
pub(super) struct Checked<'a> {
    frames: [&'a Frame; 2],
    a: Convex<'a>,
    b: Convex<'a>,
    shift: V3,
    /// As in [`Pair`].
    pub(super) size: f64,
}

/// Two shapes, everything in the frame of the first.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pair<'a> {
    pub(super) a: Convex<'a>,
    pub(super) b: Convex<'a>,
    pub(super) between: Between,
    /// The size of the numbers in this pair: both reaches and the way between the origins. What
    /// rounding does goes by it.
    pub(super) size: f64,
}

/// A corner of `A - B`: a corner of each core, and the way from the one of B to the one of A.
#[derive(Clone, Copy, Debug)]
pub(super) struct Difference {
    pub(super) w: V3,
    pub(super) a: u8,
    pub(super) b: u8,
}

impl<'a> Checked<'a> {
    /// Looks at the numbers first and at the assets second (`MATH.md` 6.11). `way` is the length of
    /// the motion of a cast.
    #[inline]
    pub(super) fn new(
        a: &'a Posed,
        b: &'a Posed,
        way: f64,
        hulls: &'a [HullAsset],
        hits: &mut LimitHits,
    ) -> Result<Checked<'a>, PairError> {
        if !(has_numbers(a) && has_numbers(b)) {
            return Err(refused(hits));
        }
        let (first, second) = (convex(a, hulls), convex(b, hulls));
        let reach = |c: &Option<Convex>| c.map_or(0.0, |c| c.reach);
        // The origins are subtracted before anything is turned, so two shapes far from the origin of the
        // world are the same small numbers as two near it.
        let shift = a.frame.turn_back(sub(b.frame.origin, a.frame.origin));
        let size = length(shift) + reach(&first) + reach(&second);
        if way.is_nan() || size + way > f64::from(f32::MAX) {
            return Err(refused(hits));
        }
        let frames = [&a.frame, &b.frame];
        match (first, second) {
            (Some(a), Some(b)) => Ok(Checked {
                frames,
                a,
                b,
                shift,
                size,
            }),
            _ => Err(PairError::NoAsset),
        }
    }

    /// How far the balls around the two shapes are apart, below zero deep in each other. It says one
    /// thing only: the shapes are at least as far apart.
    #[inline]
    pub(super) fn between_the_balls(&self) -> f64 {
        self.size - 2.0 * (self.a.reach + self.b.reach)
    }

    #[inline]
    pub(super) fn pair(&self) -> Pair<'a> {
        Pair {
            a: self.a,
            b: self.b,
            between: Between::new(self.frames[0], self.frames[1], self.shift),
            size: self.size,
        }
    }
}

impl<'a> Pair<'a> {
    /// As [`Checked::new`].
    pub(super) fn new(
        a: &'a Posed,
        b: &'a Posed,
        way: f64,
        hulls: &'a [HullAsset],
        hits: &mut LimitHits,
    ) -> Result<Pair<'a>, PairError> {
        Checked::new(a, b, way, hulls, hits).map(|checked| checked.pair())
    }

    /// The corner of `A - B` that is farthest along `d`.
    #[inline]
    pub(super) fn support(&self, d: V3) -> Difference {
        let a = self.a.core.support(d);
        let b = self.b.core.support(negated(self.between.turn_back(d)));
        self.difference(a, b)
    }

    /// The corners of `A - B` that are farthest along `d` and against it.
    pub(super) fn ends(&self, d: V3) -> [Difference; 2] {
        let a = self.a.core.ends(d);
        let b = self.b.core.ends(negated(self.between.turn_back(d)));
        [self.difference(a[0], b[0]), self.difference(a[1], b[1])]
    }

    /// How far B has to go along the unit vector `n` until no point of its core is before one of A's.
    /// Below zero: the cores are apart, by that much or more.
    #[inline]
    pub(super) fn overlap(&self, n: V3) -> f64 {
        dot(self.support(n).w, n)
    }

    #[inline]
    pub(super) fn difference(&self, a: u8, b: u8) -> Difference {
        let on_b = self.between.place(self.b.core.corner(b));
        Difference {
            w: sub(self.a.core.corner(a), on_b),
            a,
            b,
        }
    }
}

/// Counts a refusal and names it.
pub(super) fn refused(hits: &mut LimitHits) -> PairError {
    hits.bad_input += 1;
    PairError::BadInput
}

/// Whether all numbers can be those of a shape and its place.
fn has_numbers(posed: &Posed) -> bool {
    let frame = &posed.frame;
    // One sum: it is finite only if every part of it is.
    let mut sum = 0.0;
    for row in [
        &frame.origin,
        &frame.rows[0],
        &frame.rows[1],
        &frame.rows[2],
    ] {
        sum += row[0].abs() + row[1].abs() + row[2].abs();
    }
    sum.is_finite() && posed.geometry.sizes_are_valid()
}

/// The shape, or `None` if it is a hull without an asset. **A capsule whose half height is 0 is
/// taken as the sphere that it is** before anything else is looked at, so every function gives for
/// it bit for bit what it gives for that sphere (`MATH.md` 6.1).
fn convex<'a>(posed: &Posed, hulls: &'a [HullAsset]) -> Option<Convex<'a>> {
    let ball = |radius: f32| Convex {
        core: Core::Point,
        radius: f64::from(radius),
        reach: f64::from(radius),
    };
    Some(match posed.geometry {
        Geometry::Sphere { radius } => ball(radius),
        // This holds for -0.0 too.
        Geometry::Capsule {
            half_height: 0.0,
            radius,
        } => ball(radius),
        Geometry::Capsule {
            half_height,
            radius,
        } => Convex {
            core: Core::Segment(f64::from(half_height)),
            radius: f64::from(radius),
            reach: f64::from(half_height) + f64::from(radius),
        },
        Geometry::Box { half_extents } => Convex {
            core: Core::Box(wide(half_extents)),
            radius: 0.0,
            reach: length(wide(half_extents)),
        },
        Geometry::Hull { slot } => {
            let asset = hulls.get(slot as usize)?;
            Convex {
                core: Core::Hull(asset),
                radius: 0.0,
                reach: asset.radius(),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cube;
    use phys_math::Vec3;

    /// `MATH.md` 6.2: "ties go to the lowest vertex index". A replay depends on it. Every direction with
    /// parts of -2, -1, -0, 0, 1 and 2: along an axis, square to it, and at the same angle to several.
    /// (`farthest.rs` has more hulls.)
    #[test]
    fn of_equally_far_corners_the_lowest_one_is_taken() {
        let corners: Vec<Vec3> = cube()
            .iter()
            .map(|p| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32))
            .collect();
        let asset = HullAsset::build(&corners).expect("a hull");
        let cores = [
            Core::Point,
            Core::Segment(0.5),
            Core::Box([1.0, 2.0, 1.0]),
            Core::Hull(&asset),
        ];
        const PARTS: [f64; 6] = [-2.0, -1.0, -0.0, 0.0, 1.0, 2.0];
        let mut ties = [0; 4];
        for (core, ties) in cores.iter().zip(&mut ties) {
            for k in 0..PARTS.len().pow(3) {
                let d = [PARTS[k % 6], PARTS[k / 6 % 6], PARTS[k / 36]];
                // Whole numbers and halves, so the sums are exact.
                let far = |k: &u8| dot(core.corner(*k), d);
                let most = (0..core.corner_count())
                    .map(|k| far(&k))
                    .fold(f64::NEG_INFINITY, larger);
                let mut farthest = (0..core.corner_count()).filter(|k| far(k) == most);
                let lowest = farthest.next().expect("one of them");
                *ties += usize::from(farthest.next().is_some());
                assert_eq!(core.support(d), lowest, "{core:?} along {d:?}");
                assert_eq!(core.ends(d)[0], lowest, "{core:?} along {d:?}");
                assert_eq!(core.ends(negated(d))[1], lowest, "{core:?} along {d:?}");
            }
        }
        // Of 216 directions: 72 are square to the segment, and 152 to one axis of the box or more.
        assert_eq!(ties[..3], [0, 72, 152]);
        assert!(ties[3] >= 152);
    }
}
