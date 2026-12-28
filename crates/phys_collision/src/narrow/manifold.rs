//! What a contact is made of while it is worked on: its direction and its points, each with the name of
//! what made it (`docs/spec/MATH.md` 6.7).

use super::MAX_CONTACT_POINTS;
use crate::vector::{V3, ZERO};

/// Points that are less deep than the pair by more than this, in metres, are not where the two shapes
/// meet.
const DEEPEST: f64 = 1.0e-5;

/// Of the size of a pair: above what the rounding of a hull's corners does to its flat faces.
const DEEPEST_SHARE: f64 = 1.0e-6;

/// How much less deep than the pair its deepest point may be.
pub(super) fn deepest_room(size: f64) -> f64 {
    DEEPEST + DEEPEST_SHARE * size
}

/// A place where two shapes touch, or are about to.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    /// On the surface of A, in the frame of A.
    pub(super) on_a: V3,
    /// On the surface of B, in the frame of B.
    pub(super) on_b: V3,
    /// From the one to the other along the normal; below zero where the shapes overlap.
    pub(super) gap: f64,
    /// Its name.
    pub(super) id: u32,
}

/// The contact of a pair: its direction, and up to four places.
#[derive(Clone, Copy, Debug)]
pub(super) struct Manifold {
    /// Unit length, axes of A, from A to B.
    pub(super) normal: V3,
    spots: [Spot; MAX_CONTACT_POINTS],
    count: usize,
}

impl Manifold {
    /// With no point yet.
    pub(super) fn new(normal: V3) -> Manifold {
        let none = Spot {
            on_a: ZERO,
            on_b: ZERO,
            gap: 0.0,
            id: 0,
        };
        Manifold {
            normal,
            spots: [none; MAX_CONTACT_POINTS],
            count: 0,
        }
    }

    /// Whoever calls this has at most [`MAX_CONTACT_POINTS`] of them.
    pub(super) fn push(&mut self, spot: Spot) {
        self.spots[self.count] = spot;
        self.count += 1;
    }

    pub(super) fn spots(&self) -> &[Spot] {
        &self.spots[..self.count]
    }

    /// In the order of their names, so that the order says nothing about how they were found.
    pub(super) fn sort(&mut self) {
        self.spots[..self.count].sort_unstable_by_key(|spot| spot.id);
    }

    /// The gap of the deepest point; infinite if there is none.
    pub(super) fn least_gap(&self) -> f64 {
        let gaps = self.spots().iter().map(|spot| spot.gap);
        gaps.fold(f64::INFINITY, crate::vector::smaller)
    }
}

/// The names of the points of a pair with a sphere or a capsule in it: the lower end of the stretch
/// along which the two touch, its upper end, and a single point that is no end. "Lower" is towards the
/// lower end of the capsule, of two capsules towards that of the first.
pub(super) const SINGLE: u32 = 0;
pub(super) const LOWER_END: u32 = 1;
pub(super) const UPPER_END: u32 = 2;
