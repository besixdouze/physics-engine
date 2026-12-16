//! The geometry of a shape: its kind and its size data or asset slot
//! (`docs/spec/ARCHITECTURE.md` 4.1, the shape array; `docs/spec/SNAPSHOT.md` 4, section 6
//! of the image).
//!
//! Here: whether the numbers of a geometry are valid, its mass properties, and its place in
//! the portable image. Its boxes are in `bounds.rs`. Contacts arrive with Phases 6 and 7.

use crate::hull::HullAsset;
use phys_math::mass::{self, MassError, Solid};
use phys_math::{Aabb, Quat, Vec3};

/// What a shape is, in its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Geometry {
    Sphere {
        radius: f32,
    },
    /// Half of each full side.
    Box {
        half_extents: Vec3,
    },
    /// Along the shape's Y axis. The cylinder part is `2 * half_height` long.
    Capsule {
        half_height: f32,
        radius: f32,
    },
    /// A convex hull: the slot of its asset in the world's asset table.
    Hull {
        slot: u32,
    },
}

/// "No asset" in the image's `asset_slot` field (`SNAPSHOT.md` 4).
pub const NO_ASSET_SLOT: u32 = u32::MAX;

fn positive(x: f32) -> bool {
    x.is_finite() && x > 0.0
}

impl Geometry {
    /// Whether the size numbers can be a shape: a sphere's radius, a box's half sides and
    /// a capsule's radius are finite and above zero; a capsule's half height is finite and
    /// not negative (zero is a sphere). A hull has no numbers of its own: whether its slot
    /// holds an asset is the asset table's question.
    pub fn sizes_are_valid(&self) -> bool {
        match *self {
            Geometry::Sphere { radius } => positive(radius),
            Geometry::Box { half_extents: h } => positive(h.x) && positive(h.y) && positive(h.z),
            Geometry::Capsule {
                half_height,
                radius,
            } => half_height.is_finite() && half_height >= 0.0 && positive(radius),
            Geometry::Hull { .. } => true,
        }
    }

    /// Mass, centre and inertia at the given density, in the shape's own frame
    /// (`docs/spec/MATH.md` 4.1 to 4.3). `hulls` is the asset table a hull's slot refers
    /// to; a slot outside it is `BadIndex`.
    pub fn solid(&self, density: f32, hulls: &[HullAsset]) -> Result<Solid, MassError> {
        match *self {
            Geometry::Sphere { radius } => mass::sphere(radius, density),
            Geometry::Box { half_extents } => mass::cuboid(half_extents, density),
            Geometry::Capsule {
                half_height,
                radius,
            } => mass::capsule(half_height, radius, density),
            Geometry::Hull { slot } => {
                if !positive(density) {
                    return Err(MassError::InvalidInput);
                }
                let asset = hulls.get(slot as usize).ok_or(MassError::BadIndex)?;
                Ok(asset.unit_solid().scaled(f64::from(density)))
            }
        }
    }

    /// The `kind` field of the image: 0 sphere, 1 box, 2 capsule, 3 hull.
    pub fn kind_code(&self) -> u32 {
        match self {
            Geometry::Sphere { .. } => 0,
            Geometry::Box { .. } => 1,
            Geometry::Capsule { .. } => 2,
            Geometry::Hull { .. } => 3,
        }
    }

    /// The `size` field of the image: sphere `(radius, 0, 0)`; box: half extents; capsule
    /// `(half_height, radius, 0)`; hull: zeros.
    pub fn size(&self) -> Vec3 {
        match *self {
            Geometry::Sphere { radius } => Vec3::new(radius, 0.0, 0.0),
            Geometry::Box { half_extents } => half_extents,
            Geometry::Capsule {
                half_height,
                radius,
            } => Vec3::new(half_height, radius, 0.0),
            Geometry::Hull { .. } => Vec3::ZERO,
        }
    }

    /// The `asset_slot` field of the image: the slot for a hull, else [`NO_ASSET_SLOT`].
    pub fn asset_slot(&self) -> u32 {
        match *self {
            Geometry::Hull { slot } => slot,
            _ => NO_ASSET_SLOT,
        }
    }

    /// The geometry three fields of the image stand for, or `None` if they are not the
    /// one way this build writes a geometry (`SNAPSHOT.md` 1, "Canonical"): an unknown
    /// kind, a size component the kind does not use that is not `+0.0`, an asset slot on a
    /// shape that is not a hull, or no slot on a hull. The sizes that are used are not
    /// judged here: see [`Geometry::sizes_are_valid`].
    pub fn from_image(kind: u32, size: Vec3, asset_slot: u32) -> Option<Geometry> {
        let unused = |x: f32| x.to_bits() == 0;
        let no_asset = asset_slot == NO_ASSET_SLOT;
        match kind {
            0 if unused(size.y) && unused(size.z) && no_asset => {
                Some(Geometry::Sphere { radius: size.x })
            }
            1 if no_asset => Some(Geometry::Box { half_extents: size }),
            2 if unused(size.z) && no_asset => Some(Geometry::Capsule {
                half_height: size.x,
                radius: size.y,
            }),
            3 if unused(size.x) && unused(size.y) && unused(size.z) && !no_asset => {
                Some(Geometry::Hull { slot: asset_slot })
            }
            _ => None,
        }
    }
}

/// One slot of the world's shape array (`ARCHITECTURE.md` 4.1: "kind, size data or asset
/// slot, local pose, material, ... body index, generation"). Every field is state: it is
/// in the portable image and in the state hash (`SNAPSHOT.md` 4, section 6 of the image).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeRecord {
    pub geometry: Geometry,
    /// The shape's origin in the body's frame.
    pub local_position: Vec3,
    /// Shape axes to body axes. Unit length.
    pub local_rotation: Quat,
    /// kg/m^3. State, because a body's mass is recomputed from the shapes that are left
    /// when one is destroyed (`docs/DECISIONS.md` D-033).
    pub density: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub restitution: f32,
    /// The slot of the body the shape is attached to.
    pub body: u32,
    /// The next shape of the same body, or `u32::MAX`.
    pub next_shape: u32,
    /// The enlarged box as the last refit stored it (`docs/spec/MATH.md` 5.2). State,
    /// because it depends on where the shape was before.
    pub aabb: Aabb,
    /// The generation of the slot's handle. Never 0 once used.
    pub generation: u32,
    pub in_use: bool,
}

impl ShapeRecord {
    /// A slot that was never used. A slot that is free again holds this with its
    /// generation kept: the image writes such a slot as zeros after `in_use`.
    pub const EMPTY: ShapeRecord = ShapeRecord {
        geometry: Geometry::Sphere { radius: 0.0 },
        local_position: Vec3::ZERO,
        local_rotation: Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        density: 0.0,
        static_friction: 0.0,
        kinetic_friction: 0.0,
        restitution: 0.0,
        body: 0,
        next_shape: 0,
        aabb: Aabb::ZERO,
        generation: 0,
        in_use: false,
    };

    /// The shape's mass, centre and inertia in the **body's** frame: the geometry's own
    /// (`Geometry::solid`) turned by the local rotation and moved to the local position
    /// (`MATH.md` 4.4).
    pub fn solid(&self, hulls: &[HullAsset]) -> Result<Solid, MassError> {
        Ok(self
            .geometry
            .solid(self.density, hulls)?
            .placed(self.local_rotation, self.local_position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    #[test]
    fn a_shape_s_solid_is_its_geometry_s_at_its_place_in_the_body() {
        // A box of 1 x 2 x 4 m (half sides 0.5, 1, 2), a quarter turn about Z, moved to
        // (10, 0, 0): its mass stays, its centre is the local position, and the quarter
        // turn exchanges the moments about X and Y.
        let record = ShapeRecord {
            geometry: Geometry::Box {
                half_extents: v(0.5, 1.0, 2.0),
            },
            local_position: v(10.0, 0.0, 0.0),
            local_rotation: Quat {
                x: 0.0,
                y: 0.0,
                z: core::f32::consts::FRAC_1_SQRT_2,
                w: core::f32::consts::FRAC_1_SQRT_2,
            },
            density: 100.0,
            body: 3,
            next_shape: u32::MAX,
            generation: 1,
            in_use: true,
            ..ShapeRecord::EMPTY
        };
        let own = record.geometry.solid(record.density, &[]).expect("a box");
        let placed = record.solid(&[]).expect("a box in a body");
        assert_eq!(placed.mass, own.mass);
        assert_eq!(placed.center, [10.0, 0.0, 0.0]);
        assert!((placed.inertia[0][0] - own.inertia[1][1]).abs() < 1.0e-6 * own.inertia[1][1]);
        assert!((placed.inertia[1][1] - own.inertia[0][0]).abs() < 1.0e-6 * own.inertia[0][0]);
        assert!((placed.inertia[2][2] - own.inertia[2][2]).abs() < 1.0e-6 * own.inertia[2][2]);
        // A hull whose slot has no asset, and a density that is no density, are errors.
        let lost = ShapeRecord {
            geometry: Geometry::Hull { slot: 0 },
            ..record
        };
        assert_eq!(lost.solid(&[]), Err(MassError::BadIndex));
        let weightless = ShapeRecord {
            density: 0.0,
            ..record
        };
        assert_eq!(weightless.solid(&[]), Err(MassError::InvalidInput));
        // The empty slot is the image's free slot: every number zero, so it has no solid.
        let empty = ShapeRecord::EMPTY;
        assert_eq!((empty.generation, empty.body, empty.next_shape), (0, 0, 0));
        assert_eq!(empty.geometry.size(), Vec3::ZERO);
        assert_eq!(empty.solid(&[]), Err(MassError::InvalidInput));
    }

    fn unit_cube() -> HullAsset {
        let corners: Vec<Vec3> = (0..8u32)
            .map(|k| v((k & 1) as f32, ((k >> 1) & 1) as f32, ((k >> 2) & 1) as f32))
            .collect();
        HullAsset::build(&corners).expect("a cube")
    }

    fn examples() -> [Geometry; 4] {
        [
            Geometry::Sphere { radius: 0.5 },
            Geometry::Box {
                half_extents: v(0.5, 0.25, 2.0),
            },
            Geometry::Capsule {
                half_height: 0.75,
                radius: 0.125,
            },
            Geometry::Hull { slot: 0 },
        ]
    }

    #[test]
    fn sizes_that_are_not_positive_numbers_are_not_valid() {
        for good in examples() {
            assert!(good.sizes_are_valid());
        }
        assert!(
            Geometry::Capsule {
                half_height: 0.0,
                radius: 1.0
            }
            .sizes_are_valid()
        );
        for bad in [
            0.0f32,
            -0.0,
            -1.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            assert!(!Geometry::Sphere { radius: bad }.sizes_are_valid());
            for axis in 0..3 {
                let mut half = v(1.0, 1.0, 1.0);
                match axis {
                    0 => half.x = bad,
                    1 => half.y = bad,
                    _ => half.z = bad,
                }
                assert!(!Geometry::Box { half_extents: half }.sizes_are_valid());
            }
            assert!(
                !Geometry::Capsule {
                    half_height: 1.0,
                    radius: bad
                }
                .sizes_are_valid()
            );
            if bad != 0.0 {
                assert!(
                    !Geometry::Capsule {
                        half_height: bad,
                        radius: 1.0
                    }
                    .sizes_are_valid()
                );
            }
        }
    }

    #[test]
    fn the_solid_is_the_one_of_the_mass_module() {
        let hulls = [unit_cube()];
        let rho = 750.0f32;
        assert_eq!(
            Geometry::Sphere { radius: 0.5 }.solid(rho, &hulls),
            mass::sphere(0.5, rho)
        );
        assert_eq!(
            Geometry::Box {
                half_extents: v(0.5, 0.25, 2.0)
            }
            .solid(rho, &hulls),
            mass::cuboid(v(0.5, 0.25, 2.0), rho)
        );
        assert_eq!(
            Geometry::Capsule {
                half_height: 0.75,
                radius: 0.125
            }
            .solid(rho, &hulls),
            mass::capsule(0.75, 0.125, rho)
        );
        // The unit cube from the origin: 750 kg at (0.5, 0.5, 0.5), I = m / 6.
        let cube = Geometry::Hull { slot: 0 }
            .solid(rho, &hulls)
            .expect("a cube");
        assert!((cube.mass - 750.0).abs() < 1.0e-9);
        for k in 0..3 {
            assert!((cube.center[k] - 0.5).abs() < 1.0e-12);
            assert!((cube.inertia[k][k] - 125.0).abs() < 1.0e-9);
        }
        // A slot with no asset, and densities that are not positive numbers.
        assert_eq!(
            Geometry::Hull { slot: 1 }.solid(rho, &hulls),
            Err(MassError::BadIndex)
        );
        assert_eq!(
            Geometry::Hull { slot: 0 }.solid(rho, &[]),
            Err(MassError::BadIndex)
        );
        for bad in [0.0f32, -1.0, f32::NAN, f32::INFINITY] {
            for geometry in examples() {
                assert_eq!(geometry.solid(bad, &hulls), Err(MassError::InvalidInput));
            }
        }
    }

    #[test]
    fn the_image_fields_and_back() {
        let wants = [
            (0u32, v(0.5, 0.0, 0.0), NO_ASSET_SLOT),
            (1, v(0.5, 0.25, 2.0), NO_ASSET_SLOT),
            (2, v(0.75, 0.125, 0.0), NO_ASSET_SLOT),
            (3, v(0.0, 0.0, 0.0), 0),
        ];
        for (geometry, (kind, size, slot)) in examples().into_iter().zip(wants) {
            assert_eq!(geometry.kind_code(), kind);
            assert_eq!(geometry.size(), size);
            assert_eq!(geometry.asset_slot(), slot);
            assert_eq!(Geometry::from_image(kind, size, slot), Some(geometry));
        }
        assert_eq!(
            Geometry::from_image(3, Vec3::ZERO, 7),
            Some(Geometry::Hull { slot: 7 })
        );
        // Not the one way to write it.
        for kind in [4u32, 5, 255, u32::MAX] {
            assert_eq!(Geometry::from_image(kind, Vec3::ZERO, NO_ASSET_SLOT), None);
        }
        let not_canonical = [
            (0u32, v(0.5, 1.0, 0.0), NO_ASSET_SLOT),
            (0, v(0.5, 0.0, 1.0), NO_ASSET_SLOT),
            (0, v(0.5, -0.0, 0.0), NO_ASSET_SLOT),
            (0, v(0.5, 0.0, 0.0), 0),
            (1, v(0.5, 0.25, 2.0), 3),
            (2, v(0.75, 0.125, 1.0), NO_ASSET_SLOT),
            (2, v(0.75, 0.125, -0.0), NO_ASSET_SLOT),
            (2, v(0.75, 0.125, 0.0), 0),
            (3, v(1.0, 0.0, 0.0), 0),
            (3, v(0.0, 1.0, 0.0), 0),
            (3, v(0.0, 0.0, -0.0), 0),
            (3, v(0.0, 0.0, 0.0), NO_ASSET_SLOT),
        ];
        for (kind, size, slot) in not_canonical {
            assert_eq!(
                Geometry::from_image(kind, size, slot),
                None,
                "{kind} {size:?} {slot}"
            );
        }
        // A size that is used is kept as it is, valid or not.
        let odd = Geometry::from_image(0, v(-1.0, 0.0, 0.0), NO_ASSET_SLOT).expect("a sphere");
        assert!(!odd.sizes_are_valid());
    }
}
