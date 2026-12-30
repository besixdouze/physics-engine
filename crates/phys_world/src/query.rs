//! Queries: ray casts and overlap tests against the shapes of a world
//! (`docs/spec/ARCHITECTURE.md` section 6; `docs/spec/MATH.md` 5.4 and 14). They read
//! state, change nothing and allocate nothing: the results go into the caller's buffer.
//!
//! The trees of the broad-phase choose which shapes to look at; the answer comes from the
//! real shapes (`phys_collision`, `query.rs`). No result depends on the shape of a tree:
//! the hits are put in the order of `MATH.md` 5.4 here, and the nearest one is chosen by
//! that order. The rules are `docs/phases/phase-04/PLAN.md`, C8 to C10
//! (`docs/DECISIONS.md` D-042, points 3 and 4; D-043).

use crate::body::{BodyHandle, ShapeHandle, ShapeKind, is_unit_within_tolerance};
use crate::error::PhysError;
use crate::world::World;
use core::cmp::Ordering;
use phys_collision::{
    Beam, DistanceStatus, Frame, Geometry, Group, LimitHits, NO_ASSET_SLOT, NoAsset, PairError,
    Posed, Visit, distance,
};
use phys_dynamics::BodyType;
use phys_math::{Aabb, Quat, Vec3};

#[cfg(test)]
mod tests;

/// A ray from `origin` along `direction`, `max_distance` metres long. The direction's
/// length must be within 1e-3 of 1 (it is then normalised), as for a rotation; the
/// length must be finite and not negative. Anything else is `InvalidArgument`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
    pub max_distance: f32,
}

/// Where a ray meets a shape. Shapes are solid: a ray that starts inside a shape hits it
/// at distance 0, at its origin, with the normal against the ray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub shape: ShapeHandle,
    pub body: BodyHandle,
    /// Metres along the ray, from 0 to `max_distance`.
    pub distance: f32,
    /// `origin + distance * direction`.
    pub point: Vec3,
    /// Unit length, pointing out of the shape.
    pub normal: Vec3,
}

/// Which bodies a query looks at. The shapes of a disabled body are never found. A
/// sleeping body is found like an awake one. Filters by layer come with the shape filter
/// (Phase 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueryFilter {
    pub statics: bool,
    pub kinematics: bool,
    pub dynamics: bool,
    /// The shapes of this body are skipped. `BodyHandle::NONE` skips nothing, and neither
    /// does the handle of a body that was destroyed.
    pub exclude_body: BodyHandle,
}

/// Every enabled body.
impl Default for QueryFilter {
    fn default() -> Self {
        QueryFilter {
            statics: true,
            kinematics: true,
            dynamics: true,
            exclude_body: BodyHandle::NONE,
        }
    }
}

impl QueryFilter {
    fn takes(&self, body_type: BodyType) -> bool {
        match body_type {
            BodyType::Static => self.statics,
            BodyType::Kinematic => self.kinematics,
            BodyType::Dynamic => self.dynamics,
        }
    }
}

/// The ray as the shapes are asked with it, or `None` if it is not one ([`Ray`]).
fn beam_of(ray: &Ray) -> Option<Beam> {
    let d = ray.direction;
    // The rule for a rotation, on the three numbers of a direction.
    let unit = is_unit_within_tolerance(Quat {
        x: d.x,
        y: d.y,
        z: d.z,
        w: 0.0,
    });
    let valid =
        unit && ray.origin.is_finite() && ray.max_distance.is_finite() && ray.max_distance >= 0.0;
    valid.then(|| Beam::new(ray.origin, d, ray.max_distance))
}

/// The order of hits (`MATH.md` 5.4): by distance, then by shape index. No two hits of one
/// ray are equal in it.
fn in_order(a: &RayHit, b: &RayHit) -> Ordering {
    a.distance
        .total_cmp(&b.distance)
        .then(a.shape.index().cmp(&b.shape.index()))
}

/// Puts an entry into a buffer if there is room, and counts it in any case.
fn note<T>(out: &mut [T], count: &mut usize, entry: T) {
    if let Some(slot) = out.get_mut(*count) {
        *slot = entry;
    }
    *count += 1;
}

/// The entries a buffer got, or `BufferTooSmall` if there are more than it has room for.
fn filled<T>(out: &mut [T], count: usize) -> Result<&mut [T], PhysError> {
    out.get_mut(..count).ok_or(PhysError::BufferTooSmall {
        needed: count as u64,
    })
}

/// A walk of a ray through a tree.
struct RayWalk<'a, F> {
    world: &'a World,
    filter: &'a QueryFilter,
    beam: &'a Beam,
    /// Boxes that begin farther along the ray than this are not looked into.
    limit: f64,
    /// What to do with a hit. It answers with the new limit.
    found: F,
    failed: Option<NoAsset>,
}

impl<F: FnMut(RayHit) -> f64> Visit for RayWalk<'_, F> {
    fn enters(&mut self, aabb: &Aabb) -> bool {
        self.beam.meets(aabb, self.limit)
    }

    fn shape(&mut self, slot: u32, _: &Aabb) {
        let Some(found) = self.world.candidate(slot, self.filter) else {
            return;
        };
        let hulls = self.world.assets.hulls();
        match found.geometry.ray_hit(&found.frame, self.beam, hulls) {
            Ok(Some(hit)) => {
                let point = self.beam.at(hit.distance);
                self.limit = (self.found)(RayHit {
                    shape: found.shape,
                    body: found.body,
                    // Not above `max_distance`, which is an `f32` too.
                    distance: hit.distance as f32,
                    point: narrow(point),
                    normal: narrow(hit.normal),
                });
            }
            Ok(None) => {}
            Err(why) => self.failed = Some(why),
        }
    }
}

fn narrow(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

/// The solid an overlap is asked for.
enum Volume {
    Ball {
        center: [f64; 3],
        radius: f64,
    },
    Box {
        at: Frame,
        half: [f64; 3],
    },
    /// A capsule or a hull: asked with the distance search of the narrow-phase (`MATH.md` 14).
    Solid(Posed),
}

/// A walk of a volume through a tree.
struct VolumeWalk<'a, F> {
    world: &'a World,
    filter: &'a QueryFilter,
    volume: Volume,
    /// A box around the volume.
    around: Aabb,
    found: F,
    /// A shape had no asset.
    no_asset: bool,
    /// The volume and a shape together are larger than an `f32` can say.
    too_large: bool,
}

impl<F: FnMut(ShapeHandle)> Visit for VolumeWalk<'_, F> {
    fn enters(&mut self, aabb: &Aabb) -> bool {
        self.around.overlaps(aabb)
    }

    fn shape(&mut self, slot: u32, _: &Aabb) {
        let Some(found) = self.world.candidate(slot, self.filter) else {
            return;
        };
        let hulls = self.world.assets.hulls();
        let (shape, frame) = (found.geometry, found.frame);
        let no_asset = |_: NoAsset| PairError::NoAsset;
        let answer = match &self.volume {
            Volume::Ball { center, radius } => shape
                .meets_ball(&frame, *center, *radius, hulls)
                .map_err(no_asset),
            Volume::Box { at, half } => shape.meets_box(&frame, at, *half, hulls).map_err(no_asset),
            Volume::Solid(solid) => {
                let other = Posed {
                    geometry: shape,
                    frame,
                };
                // A search that stopped at its limit does not know whether they touch. Then the shape is
                // in the set: what is not known is not left out in silence.
                distance(solid, &other, hulls, &mut LimitHits::default())
                    .map(|answer| answer.status != DistanceStatus::Separated)
            }
        };
        match answer {
            Ok(true) => (self.found)(found.shape),
            Ok(false) => {}
            Err(PairError::NoAsset) => self.no_asset = true,
            // `NoRoom` comes from `mesh_contacts` only, which no query calls.
            Err(PairError::BadInput | PairError::NoRoom { .. }) => self.too_large = true,
        }
    }
}

/// A shape a query looks at.
struct Candidate {
    shape: ShapeHandle,
    body: BodyHandle,
    geometry: Geometry,
    frame: Frame,
}

impl World {
    /// The shape in a slot, if its body is enabled and the filter takes it.
    fn candidate(&self, slot: u32, filter: &QueryFilter) -> Option<Candidate> {
        let record = self.shapes.get(slot as usize).filter(|r| r.in_use)?;
        let index = record.body as usize;
        let (hot, cold) = (&self.hot[index], &self.cold[index]);
        let body = BodyHandle::new(record.body, cold.generation);
        let looked_at =
            hot.enabled() && filter.takes(hot.body_type()) && body != filter.exclude_body;
        looked_at.then(|| Candidate {
            shape: ShapeHandle::new(slot, record.generation),
            body,
            geometry: record.geometry,
            frame: self.shape_frame(record),
        })
    }

    /// Walks the trees that can hold a body the filter takes.
    fn walk_for<V: Visit>(&self, filter: &QueryFilter, visitor: &mut V) -> Result<(), PhysError> {
        if filter.statics {
            self.walk_tree(Group::Static, visitor)?;
        }
        if filter.kinematics || filter.dynamics {
            self.walk_tree(Group::Moving, visitor)?;
        }
        Ok(())
    }

    /// Asks every shape the ray may meet. `found` gets each hit, in no order, and answers
    /// how far along the ray the walk still has to look.
    fn each_hit<F: FnMut(RayHit) -> f64>(
        &self,
        beam: &Beam,
        filter: &QueryFilter,
        found: F,
    ) -> Result<(), PhysError> {
        let mut walk = RayWalk {
            world: self,
            filter,
            beam,
            limit: beam.length,
            found,
            failed: None,
        };
        self.walk_for(filter, &mut walk)?;
        // No world holds a hull shape with no asset. If one did, the query must not answer
        // as if the shape were not there.
        walk.failed.map_or(Ok(()), |_| Err(PhysError::AssetMissing))
    }

    /// The nearest hit of the ray, or `None`. Of two hits at the same distance the one
    /// with the lower shape index wins (`MATH.md` 5.4): the same hit that comes first in
    /// [`World::ray_cast_all`].
    pub fn ray_cast(&self, ray: &Ray, filter: &QueryFilter) -> Result<Option<RayHit>, PhysError> {
        self.usable()?;
        let beam = beam_of(ray).ok_or(PhysError::InvalidArgument)?;
        let mut best: Option<RayHit> = None;
        self.each_hit(&beam, filter, |hit| {
            let nearest = match best {
                Some(old) if in_order(&old, &hit).is_lt() => old,
                _ => hit,
            };
            best = Some(nearest);
            // Distances are compared as `f32`, so a shape that is a little farther can
            // still tie: the walk goes on to the next `f32`.
            f64::from(nearest.distance.next_up())
        })?;
        Ok(best)
    }

    /// Every shape the ray meets, once, sorted by distance and then by shape index, and
    /// how many there are. If `out` is too small: `BufferTooSmall` with the count; no hit
    /// is left out in silence, and what is in `out` then must not be used.
    pub fn ray_cast_all(
        &self,
        ray: &Ray,
        filter: &QueryFilter,
        out: &mut [RayHit],
    ) -> Result<u32, PhysError> {
        self.usable()?;
        let beam = beam_of(ray).ok_or(PhysError::InvalidArgument)?;
        let mut count = 0;
        self.each_hit(&beam, filter, |hit| {
            note(out, &mut count, hit);
            beam.length
        })?;
        // In place. No two hits are equal, so an unstable sort has one result.
        filled(out, count)?.sort_unstable_by(in_order);
        Ok(count as u32)
    }

    /// Every shape that the given solid shape touches or overlaps when it is placed at
    /// `position` with `rotation`, in ascending shape index, and how many there are. The
    /// test is against the real shapes, never against their boxes. If `out` is too small:
    /// `BufferTooSmall` with the count, and what is in `out` then must not be used.
    ///
    /// All four kinds are taken (`MATH.md` 14). A capsule with half height 0 is a sphere, here too.
    /// A size that is not a shape's, a position that is not finite or a rotation whose length is
    /// not within 1e-3 of 1 is `InvalidArgument`, and so is a capsule or a hull that is so large that
    /// it and a shape near it reach over more than an `f32` holds. A hull that is not registered is
    /// `AssetMissing`; of a call with both faults the bad number is reported, as in `create_shape`.
    pub fn overlap(
        &self,
        shape: &ShapeKind,
        position: Vec3,
        rotation: Quat,
        filter: &QueryFilter,
        out: &mut [ShapeHandle],
    ) -> Result<u32, PhysError> {
        self.usable()?;
        let geometry = match *shape {
            ShapeKind::Sphere { radius } => Geometry::Sphere { radius },
            ShapeKind::Box { half_extents } => Geometry::Box { half_extents },
            // The set of the sphere, to the last shape: so it is asked as one.
            ShapeKind::Capsule {
                half_height: 0.0,
                radius,
            } => Geometry::Sphere { radius },
            ShapeKind::Capsule {
                half_height,
                radius,
            } => Geometry::Capsule {
                half_height,
                radius,
            },
            ShapeKind::Hull { asset } => Geometry::Hull {
                slot: self.assets.find(asset).unwrap_or(NO_ASSET_SLOT),
            },
        };
        let valid = geometry.sizes_are_valid()
            && position.is_finite()
            && is_unit_within_tolerance(rotation);
        if !valid {
            return Err(PhysError::InvalidArgument);
        }
        let at = Frame::new(position, rotation);
        // Only a hull without its asset has no box.
        let around = geometry
            .tight_box(&at, self.assets.hulls())
            .ok_or(PhysError::AssetMissing)?
            .outward();
        let volume = match geometry {
            Geometry::Sphere { radius } => Volume::Ball {
                center: at.origin(),
                radius: f64::from(radius),
            },
            Geometry::Box { half_extents: h } => Volume::Box {
                at,
                half: [f64::from(h.x), f64::from(h.y), f64::from(h.z)],
            },
            Geometry::Capsule { .. } | Geometry::Hull { .. } => Volume::Solid(Posed {
                geometry,
                frame: at,
            }),
        };
        let mut count = 0;
        let mut walk = VolumeWalk {
            world: self,
            filter,
            volume,
            around,
            found: |handle| note(out, &mut count, handle),
            no_asset: false,
            too_large: false,
        };
        self.walk_for(filter, &mut walk)?;
        if walk.no_asset {
            return Err(PhysError::AssetMissing);
        }
        if walk.too_large {
            return Err(PhysError::InvalidArgument);
        }
        filled(out, count)?.sort_unstable_by_key(|handle| handle.index());
        Ok(count as u32)
    }
}
