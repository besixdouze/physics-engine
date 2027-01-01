//! The narrow-phase for convex shapes (`docs/spec/MATH.md` 6; `docs/phases/phase-06/PLAN.md`):
//! the distance of two shapes, how deep they overlap, the contact points between them, and
//! where a moving shape first touches another.
//!
//! - `pair.rs`: two shapes in the frame of the first, and what is refused;
//! - `closest.rs`: the closest points; `again.rs`: the same with twice the digits, for the pairs that need
//!   them;
//! - `axes.rs` and `expand.rs`: the least depth, by the separating axes and by the expanding
//!   polytope;
//! - `cores.rs`: which of these answers for which pair;
//! - `round.rs`: the contact points of a sphere or a capsule with any shape;
//! - `solid.rs`: those of two boxes or hulls. `clip.rs` finds the polygon that two faces share, and
//!   `reduce.rs` takes four of its corners;
//! - `features.rs` finds the faces and edges that a normal belongs to, `manifold.rs` holds the points;
//! - `cast.rs`: the first touch of a moving shape;
//! - `on_mesh.rs`: a shape on a triangle mesh (Phase 7; signatures only until its build run).
//!
//! Every function here is a pure function of its arguments. What it gives does not depend on an
//! earlier call, so there is nothing to save, to hash or to restore. The counts of
//! [`LimitHits`] are the caller's.
//!
//! **Far from the origin.** Both frames are in `f64`, and the arithmetic is done in the frame of
//! the first shape (`MATH.md` 6.10). Points are given in the frame of the shape they lie on, so
//! they are small numbers wherever the pair is.
//!
//! **What is refused** (`MATH.md` 6.11). Every function looks at its numbers before anything
//! else. [`PairError::BadInput`] is the answer, and [`LimitHits::bad_input`] goes up by one, if
//! - a number of a frame, a size, a motion or a margin is NaN or infinite (the frame of a
//!   rotation of length zero is NaN),
//! - a size is not one of a shape (`Geometry::sizes_are_valid`), or a margin is below zero,
//! - the two shapes and the motion reach over more than an `f32` can hold.
//!
//! Such a pair is never "apart", never a contact, and never a panic.

mod again;
mod axes;
mod cast;
mod clip;
mod closest;
mod cores;
mod expand;
mod features;
mod manifold;
mod on_mesh;
#[cfg(test)]
mod oracle;
mod pair;
mod reduce;
mod round;
mod solid;
#[cfg(test)]
mod tests;

use crate::bounds::Frame;
use crate::hull::HullAsset;
use crate::shape::Geometry;
use crate::vector::{ZERO, along, larger, length, narrow, scaled, wide};
use axes::Axis;
use cast::{first_touch, rounded_down};
use closest::{Ended, closest};
use cores::{Cores, cores};
use manifold::Manifold;
pub use on_mesh::{MeshContact, MeshRoom, mesh_contacts};
use pair::{Checked, Pair, TOUCH, refused};
use phys_math::Vec3;
use round::round_contact;
use solid::solid_contact;

/// The most points a contact has (`MATH.md` 6.6).
pub const MAX_CONTACT_POINTS: usize = 4;

/// The most rounds of the distance search (`MATH.md` 1 and 6.3).
pub const GJK_MAX_ITER: u32 = 32;

/// The most rounds of a shape cast; each has at most two distance searches in it (`MATH.md` 1,
/// 10.3 and 14).
pub const TOI_MAX_ITER: u32 = 20;

/// The largest part of the motion that a cast may still have before it when it reports a hit
/// (`MATH.md` 14): 1 mm of a cast of 100 m. A hit is never late.
pub const CAST_LEFT: f64 = 1.0e-5;

/// Two shapes are proven to be farther apart than the margin if a direction says so with this share of
/// their size to spare. Rounding does less than a tenth of it to any direction, so no pair that has a
/// contact is ever taken for one that has none.
const SURE: f64 = 1.0e-8;

/// A shape and where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posed {
    pub geometry: Geometry,
    pub frame: Frame,
}

/// Why a function here has no answer for a pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairError {
    /// A number that no pair of shapes has: see the head of this file. Counted in
    /// [`LimitHits::bad_input`]. It is looked for first, so a pair with both faults gives this.
    BadInput,
    /// One of the shapes is a hull, and the table has no asset in its slot.
    NoAsset,
    /// Only from [`mesh_contacts`]: the shape touches more triangles than its [`MeshRoom`] holds.
    /// Nothing was written. A room for `needed` triangles is enough for the same question, and one
    /// for fewer is not, however much room there was when this was said.
    NoRoom { needed: u32 },
}

/// What did not go the plain way. Every function here adds to it and never clears it. A result
/// that a search gave which stopped at its limit says so itself, too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LimitHits {
    /// Distance searches that stopped at [`GJK_MAX_ITER`], also those inside a contact or a cast.
    pub distance: u64,
    /// Casts that stopped at [`TOI_MAX_ITER`].
    pub cast: u64,
    /// Pairs whose depth and direction came from the separating axes, because the expanding
    /// polytope reached its limit or failed its own check (`MATH.md` 6.8). The answer is as
    /// good; it took longer.
    pub fallback: u64,
    /// Calls that were refused with [`PairError::BadInput`].
    pub bad_input: u64,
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
    /// What made the point (`MATH.md` 6.7): equal numbers in two calls with the same two shapes in
    /// the same order mean the same features. With the shapes in the other order the numbers may
    /// be others, but two that are equal in the one order are equal in the other. It does not
    /// depend on the order of the points.
    pub feature: u32,
    /// The part of a mesh that made the point together with `feature`: 0 if none did, else 1 and the
    /// number of a vertex or of an edge of the asset. 0 between two convex shapes. A point of a
    /// contact with a mesh has the same name in the next tick if both numbers are the same.
    pub part: u32,
}

/// The points where two shapes touch or are about to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Unit length, world axes, from the first shape to the second; zero if there is no point.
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
    /// The part of the motion before the first touch, from 0 to 1. For a hit the first touch is
    /// not before it, and at most [`CAST_LEFT`] after it. 0 if the shapes overlap at the start,
    /// 1 for a miss.
    pub fraction: f32,
    /// At the first touch: unit length, world axes, from the moving shape to the other one. For a cast
    /// that stopped at its limit, the direction between the two where it stopped; zero for a miss.
    pub normal: Vec3,
    /// Rounds used, at most [`TOI_MAX_ITER`].
    pub iterations: u32,
}

/// The distance of two shapes (`MATH.md` 6.3), for closest-point queries and for the sweep.
pub fn distance(
    a: &Posed,
    b: &Posed,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Distance, PairError> {
    let pair = Pair::new(a, b, 0.0, hulls, hits)?;
    let found = closest(&pair, hits);
    let gap = found.distance - pair.a.radius - pair.b.radius;
    // A gap that is too small for an `f32` is none, too. A search that stopped at its limit says
    // "overlapping" if the radii reach over what it found: the true distance is no larger.
    let none = gap <= TOUCH * pair.size || gap as f32 <= 0.0;
    let status = match found.ended {
        Ended::Touching => DistanceStatus::Overlapping,
        _ if none => DistanceStatus::Overlapping,
        Ended::Apart | Ended::Beyond => DistanceStatus::Separated,
        Ended::AtTheLimit => DistanceStatus::IterationLimit,
    };
    if status == DistanceStatus::Overlapping {
        return Ok(Distance {
            status,
            distance: 0.0,
            on_a: narrow(found.on_a),
            on_b: narrow(found.on_b),
            iterations: found.rounds,
        });
    }
    // From the cores out to the surfaces, along the line between the two points.
    let to_a = scaled(found.from_b, 1.0 / found.distance);
    Ok(Distance {
        status,
        distance: gap as f32,
        on_a: narrow(along(found.on_a, to_a, -pair.a.radius)),
        on_b: narrow(along(
            found.on_b,
            pair.between.turn_back(to_a),
            pair.b.radius,
        )),
        iterations: found.rounds,
    })
}

/// The least depth of two shapes that touch or overlap, over every direction (`MATH.md` 6.4 and
/// 6.8, without the preference for faces). `None` if they are apart.
pub fn penetration(
    a: &Posed,
    b: &Posed,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Option<Penetration>, PairError> {
    let pair = Pair::new(a, b, 0.0, hulls, hits)?;
    let before = hits.distance;
    let radii = pair.a.radius + pair.b.radius;
    let (depth, normal) = match cores(&pair, hits) {
        Cores::Apart(found) => (
            radii - found.distance,
            scaled(found.from_b, -1.0 / found.distance),
        ),
        Cores::Meet(axes) => {
            let Axis { normal, depth } = axes.least();
            (radii + larger(depth, 0.0), normal)
        }
    };
    if depth < -TOUCH * pair.size {
        return Ok(None);
    }
    Ok(Some(Penetration {
        depth: larger(depth, 0.0) as f32,
        normal: narrow(a.frame.turn(normal)),
        limit_hit: hits.distance > before,
    }))
}

/// The contact points of two shapes that are closer than `margin` metres (`MATH.md` 6.1 to 6.9
/// and 10.1); none if they are farther apart.
pub fn contact(
    a: &Posed,
    b: &Posed,
    margin: f64,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Contact, PairError> {
    if !(margin.is_finite() && margin >= 0.0) {
        return Err(refused(hits));
    }
    let checked = Checked::new(a, b, 0.0, hulls, hits)?;
    let before = hits.distance;
    // Most pairs that the broad-phase finds are farther apart than the margin. One direction that proves
    // it is enough, and the line between the two origins with a ball around each shape is the first.
    let beyond = margin + SURE * checked.size;
    let found = if checked.between_the_balls() > beyond {
        Manifold::new(ZERO)
    } else {
        let pair = checked.pair();
        manifold(&pair, margin, beyond + pair.a.radius + pair.b.radius, hits)
    };
    let mut points = [ContactPoint {
        on_a: Vec3::ZERO,
        on_b: Vec3::ZERO,
        separation: 0.0,
        feature: 0,
        part: 0,
    }; MAX_CONTACT_POINTS];
    for (point, spot) in points.iter_mut().zip(found.spots()) {
        *point = ContactPoint {
            on_a: narrow(spot.on_a),
            on_b: narrow(spot.on_b),
            separation: spot.gap as f32,
            feature: spot.id,
            part: 0,
        };
    }
    Ok(Contact {
        // How far a pair without points was looked at must not show.
        normal: if found.spots().is_empty() {
            Vec3::ZERO
        } else {
            narrow(a.frame.turn(found.normal))
        },
        points,
        count: found.spots().len() as u32,
        limit_hit: hits.distance > before,
    })
}

/// The contact in the frame of A. The search may leave when the cores are proven to be farther apart than
/// `enough`, which is more than the margin and the radii together; with `f64::INFINITY` it never does.
fn manifold(pair: &Pair, margin: f64, enough: f64, hits: &mut LimitHits) -> Manifold {
    match (pair.a.core.faces(), pair.b.core.faces()) {
        (Some(of_a), Some(of_b)) => solid_contact(pair, [of_a, of_b], margin, enough, hits),
        _ => round_contact(pair, margin, enough, hits),
    }
}

/// Moves `a` by `motion` (metres, world axes) without turning it, and says where it first touches
/// `b` (`MATH.md` 14). A motion of length zero is allowed: a hit at 0 if the shapes touch or
/// overlap, else a miss.
pub fn cast(
    a: &Posed,
    motion: Vec3,
    b: &Posed,
    hulls: &[HullAsset],
    hits: &mut LimitHits,
) -> Result<Cast, PairError> {
    let way = wide(motion);
    let pair = Pair::new(a, b, length(way), hulls, hits)?;
    let found = first_touch(&pair, a.frame.turn_back(way), hits);
    Ok(Cast {
        status: found.status,
        fraction: rounded_down(found.part),
        normal: if found.status == CastStatus::Miss {
            Vec3::ZERO
        } else {
            narrow(a.frame.turn(found.normal))
        },
        iterations: found.rounds,
    })
}
