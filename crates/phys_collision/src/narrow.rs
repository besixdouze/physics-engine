//! The narrow-phase for convex shapes (`docs/spec/MATH.md` 6; `docs/phases/phase-06/PLAN.md`):
//! the distance of two shapes, how deep they overlap, the contact points between them, and
//! where a moving shape first touches another.
//!
//! **Signatures only** (Phase 6 plan run). Every body is `unimplemented!()`; the build run
//! writes them.
//!
//! Every function here is a pure function of its arguments. What it gives does not depend on an
//! earlier call, so there is nothing to save, to hash or to restore. The counts of
//! [`LimitHits`] are the caller's.
//!
//! **Far from the origin.** Both frames are in `f64`, and the arithmetic is done in the frame of
//! the first shape (`MATH.md` 6.10). Points are given in the frame of the shape they lie on, so
//! they are small numbers wherever the pair is.

use crate::bounds::Frame;
use crate::hull::HullAsset;
use crate::query::NoAsset;
use crate::shape::Geometry;
use phys_math::Vec3;

/// The most points a contact has (`MATH.md` 6.6).
pub const MAX_CONTACT_POINTS: usize = 4;

/// The most rounds of the distance search (`MATH.md` 1 and 6.3).
pub const GJK_MAX_ITER: u32 = 32;

/// The most rounds of a shape cast; each has one distance search in it (`MATH.md` 1, 10.3
/// and 14).
pub const TOI_MAX_ITER: u32 = 20;

/// A shape and where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posed {
    pub geometry: Geometry,
    pub frame: Frame,
}

/// How often a search stopped at its limit. Every function here adds to it and never clears
/// it. A result that such a search gave says so itself, too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LimitHits {
    /// Distance searches that stopped at [`GJK_MAX_ITER`], also those inside a contact or a cast.
    pub distance: u64,
    /// Casts that stopped at [`TOI_MAX_ITER`].
    pub cast: u64,
}

/// How a distance search ended (`MATH.md` 6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistanceStatus {
    /// The shapes are apart: the distance is above zero and the two points are the closest.
    Separated,
    /// The shapes touch or overlap. The distance is 0. The points say nothing.
    Overlapping,
    /// The search stopped at its limit. The points are points of the two shapes, so the distance
    /// is not less than the true one, but it may be more (`MATH.md` 6.9).
    IterationLimit,
}

/// The distance of two shapes and their closest points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Distance {
    pub status: DistanceStatus,
    pub distance: f32,
    /// The closest point of the first shape, in its own frame.
    pub on_a: Vec3,
    /// The closest point of the second shape, in its own frame.
    pub on_b: Vec3,
    /// Rounds used, at most [`GJK_MAX_ITER`]. 0 for a closed form.
    pub iterations: u32,
}

/// The shortest straight move that ends an overlap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penetration {
    /// The length of that move; 0 if the shapes only touch.
    pub depth: f32,
    /// Its direction: moving the second shape by `depth` along it ends the overlap. Unit length,
    /// world axes, from the first shape to the second.
    pub normal: Vec3,
    /// A distance search inside stopped at its limit; the true depth may be larger.
    pub limit_hit: bool,
}

/// One point of a contact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactPoint {
    /// On the surface of the first shape, in its own frame.
    pub on_a: Vec3,
    /// On the surface of the second shape, in its own frame. In the world it is `on_a` moved by
    /// `separation` along the normal.
    pub on_b: Vec3,
    /// The gap at this point along the normal; negative where the shapes overlap.
    pub separation: f32,
    /// What made the point (`MATH.md` 6.7): equal numbers in two calls mean the same features of
    /// the two shapes. It does not depend on the order of the points.
    pub feature: u32,
}

/// The points where two shapes touch or are about to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Unit length, world axes, from the first shape to the second.
    pub normal: Vec3,
    /// The first `count` are the contact's; the others say nothing.
    pub points: [ContactPoint; MAX_CONTACT_POINTS],
    pub count: u32,
    /// A distance search inside stopped at its limit. The points are then made from its last
    /// result; a contact is never left out for this reason without this mark.
    pub limit_hit: bool,
}

/// How a cast ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastStatus {
    Hit,
    Miss,
    /// The search stopped at its limit. Up to `fraction` the shapes do not touch; what comes
    /// after it is not known.
    IterationLimit,
}

/// Where a moving shape first touches another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    pub status: CastStatus,
    /// The part of the motion before the first touch, from 0 to 1. 0 if the shapes overlap at the
    /// start, 1 for a miss.
    pub fraction: f32,
    /// At the first touch: unit length, world axes, from the moving shape to the other one.
    pub normal: Vec3,
    /// Rounds used, at most [`TOI_MAX_ITER`].
    pub iterations: u32,
}

/// The distance of two shapes (`MATH.md` 6.3), for closest-point queries and for the sweep.
/// `NoAsset` if one is a hull and `hulls` has no asset in its slot.
pub fn distance(
    a: &Posed,
    b: &Posed,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Distance, NoAsset> {
    let _ = (a, b, hulls, hits);
    unimplemented!()
}

/// The least depth of two shapes that touch or overlap, over every direction (`MATH.md` 6.4,
/// without its preference for faces). `None` if they are apart.
pub fn penetration(
    a: &Posed,
    b: &Posed,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Option<Penetration>, NoAsset> {
    let _ = (a, b, hulls, hits);
    unimplemented!()
}

/// The contact points of two shapes that are closer than `margin` metres (`MATH.md` 6.1 to 6.9
/// and 10.1); none if they are farther apart.
pub fn contact(
    a: &Posed,
    b: &Posed,
    margin: f64,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Contact, NoAsset> {
    let _ = (a, b, margin, hulls, hits);
    unimplemented!()
}

/// Moves `a` by `motion` (metres, world axes) without turning it, and says where it first touches
/// `b` (`MATH.md` 14).
pub fn cast(
    a: &Posed,
    motion: Vec3,
    b: &Posed,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Cast, NoAsset> {
    let _ = (a, motion, b, hulls, hits);
    unimplemented!()
}
