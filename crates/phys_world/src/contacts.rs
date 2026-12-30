//! What touches what in a world, to look at (`docs/spec/ARCHITECTURE.md` section 6;
//! `docs/phases/phase-06/PLAN.md` sections 3 and 7).
//!
//! No step uses a contact before the solver of Phase 8: bodies pass through each other. So this is
//! a view and nothing else. It is made from the state as it stands, with the functions that Phase 8
//! will call, and it is gone when the call returns.

use crate::broadphase::ShapePair;
use crate::error::PhysError;
use crate::world::World;
use phys_collision::{
    Contact, ContactPoint, LimitHits, MAX_CONTACT_POINTS, NO_TRIANGLE, PairError, Posed,
    SPECULATIVE_MARGIN, contact,
};
use phys_math::Vec3;

#[cfg(test)]
mod tests;

/// Two shapes that touch or are about to, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebugContact {
    /// `a` has the lower shape index, and it is the first shape of [`DebugContact::contact`], whichever
    /// of the two moved or was made first (`MATH.md` 6.7, D-059). So the normal points from `a` to
    /// `b`, and the numbers of the features stay comparable from tick to tick.
    pub pair: ShapePair,
    /// Which part of a mesh (`phys_collision::MeshContact::child`): with `pair` the key of the
    /// contact. 0 between two convex shapes. The contacts of one pair stand together, in ascending
    /// order of it. Until the build run of Phase 7 there are no meshes, and it is always 0.
    pub child: u32,
    /// The number, in the host's list, of the mesh's triangle with the deepest point;
    /// [`crate::NO_TRIANGLE`] between two convex shapes.
    pub triangle: u32,
    /// Its points are in the frames of the two shapes.
    pub contact: Contact,
    /// The same points in the world, on the surface of `a`; those on `b` are `separation` farther
    /// along the normal. As coarse as an `f32` is out there: 0.25 mm at 4,000 m.
    pub places: [Vec3; MAX_CONTACT_POINTS],
}

impl DebugContact {
    /// Names no shape and has no point: what a host fills a buffer with.
    pub const NONE: DebugContact = DebugContact {
        pair: ShapePair {
            a: crate::body::ShapeHandle::NONE,
            b: crate::body::ShapeHandle::NONE,
        },
        child: 0,
        triangle: NO_TRIANGLE,
        contact: Contact {
            normal: Vec3::ZERO,
            points: [ContactPoint {
                on_a: Vec3::ZERO,
                on_b: Vec3::ZERO,
                separation: 0.0,
                feature: 0,
                part: 0,
            }; MAX_CONTACT_POINTS],
            count: 0,
            limit_hit: false,
        },
        places: [Vec3::ZERO; MAX_CONTACT_POINTS],
    };
}

impl World {
    /// The contacts of the world as it stands now, in ascending order of the pair key, and how
    /// many there are: of every pair that stage 1 of the next step will find (`MATH.md` 5.3), the
    /// points that are nearer than `SPECULATIVE_MARGIN`. So a pair of two bodies that rest or
    /// sleep, or of a disabled one, has none here. If `out` is too small: `BufferTooSmall` with the
    /// count, and what is in `out` then must not be used.
    ///
    /// A debug view: it changes nothing. Unlike [`World::debug_pairs`] it is not about the last
    /// step but about now, so it answers after a restore and after a command too. It costs what the
    /// pairs and the contacts of a step cost, and takes memory for its lists while it runs:
    /// `OutOfMemory` if the system has none.
    ///
    /// `Unsupported` if two shapes are so large that no `f32` holds how far they reach together.
    pub fn debug_contacts(&self, out: &mut [DebugContact]) -> Result<usize, PhysError> {
        self.usable()?;
        let hulls = self.assets.hulls();
        let mut limits = LimitHits::default();
        let mut count = 0;
        for key in self.pairs_now()? {
            // The key has the lower index in its upper half, so the lower one is always first.
            let (a, b) = ((key >> 32) as u32, key as u32);
            let (first, second) = (self.posed(a), self.posed(b));
            let found = contact(&first, &second, SPECULATIVE_MARGIN, hulls, &mut limits);
            let found = found.map_err(|why| match why {
                PairError::NoAsset => PhysError::AssetMissing,
                // Two convex shapes need no room.
                PairError::BadInput | PairError::NoRoom { .. } => PhysError::Unsupported,
            })?;
            if found.count == 0 {
                continue;
            }
            if let Some(entry) = out.get_mut(count) {
                *entry = DebugContact {
                    pair: ShapePair {
                        a: self.shape_at(a),
                        b: self.shape_at(b),
                    },
                    child: 0,
                    triangle: NO_TRIANGLE,
                    contact: found,
                    places: found.points.map(|point| {
                        let on_a = [point.on_a.x, point.on_a.y, point.on_a.z].map(f64::from);
                        let [x, y, z] = first.frame.to_world(on_a);
                        Vec3::new(x as f32, y as f32, z as f32)
                    }),
                };
            }
            count += 1;
        }
        if count > out.len() {
            return Err(PhysError::BufferTooSmall {
                needed: count as u64,
            });
        }
        Ok(count)
    }

    fn posed(&self, slot: u32) -> Posed {
        let record = &self.shapes[slot as usize];
        Posed {
            geometry: record.geometry,
            frame: self.shape_frame(record),
        }
    }
}
