//! The data of one body (`docs/spec/ARCHITECTURE.md` 4.1: "body, hot" and "body, cold").
//!
//! Two records per body slot, as the document's starting point has them: [`BodyHot`] is
//! what the step touches for every body, [`BodyCold`] the rest. `World` owns the two
//! arrays (`ARCHITECTURE.md` 2); this crate defines the records and what is done to them.
//! Every field here is state: it is in the portable image and in the state hash
//! (`docs/spec/SNAPSHOT.md` 4, section 4 of the image).

use phys_math::{Quat, Vec3};

/// How a body takes part in the simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyType {
    /// Never moves. Inverse mass 0.
    Static,
    /// Moves at the velocity it is given. Forces and gravity do nothing. Inverse mass 0.
    Kinematic,
    /// Moved by forces, gravity and impulses.
    Dynamic,
}

impl BodyType {
    /// The two type bits of the image's `flags` field: 0 static, 1 kinematic, 2 dynamic.
    pub const fn code(self) -> u32 {
        match self {
            BodyType::Static => 0,
            BodyType::Kinematic => 1,
            BodyType::Dynamic => 2,
        }
    }

    /// The type of two type bits, or `None` for 3, which is no type.
    pub const fn from_code(code: u32) -> Option<BodyType> {
        match code {
            0 => Some(BodyType::Static),
            1 => Some(BodyType::Kinematic),
            2 => Some(BodyType::Dynamic),
            _ => None,
        }
    }
}

/// Bits 0 and 1 of [`BodyHot::flags`]: the type.
pub const FLAG_TYPE_MASK: u32 = 0b0011;
/// Bit 2: the body is enabled.
pub const FLAG_ENABLED: u32 = 0b0100;
/// Bit 3: the body is asleep.
pub const FLAG_ASLEEP: u32 = 0b1000;
/// Every bit that has a meaning in image format 1. The others are 0.
pub const FLAG_ALL: u32 = FLAG_TYPE_MASK | FLAG_ENABLED | FLAG_ASLEEP;

/// What the step reads and writes for every body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyHot {
    /// The **centre of mass**, world axes (`docs/spec/MATH.md` 1).
    pub position: Vec3,
    /// Body axes to world axes. Unit length.
    pub orientation: Quat,
    /// Of the centre of mass.
    pub linear_velocity: Vec3,
    /// World axes (`MATH.md` 2.3).
    pub angular_velocity: Vec3,
    /// 0 for a static or kinematic body, and for a dynamic body with no shape.
    pub inverse_mass: f32,
    /// The inverse principal moments (`MATH.md` 2.4). Zeros where the inverse mass is 0.
    pub inverse_inertia: Vec3,
    /// The image's `flags` field: [`FLAG_TYPE_MASK`], [`FLAG_ENABLED`], [`FLAG_ASLEEP`].
    pub flags: u32,
}

impl BodyHot {
    /// A slot that is not in use: every field zero, as the image wants it
    /// (`SNAPSHOT.md` 1, "Canonical"). Its flags say "static, not enabled", so nothing
    /// that looks at flags alone ever moves it.
    pub const EMPTY: BodyHot = BodyHot {
        position: Vec3::ZERO,
        orientation: Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        linear_velocity: Vec3::ZERO,
        angular_velocity: Vec3::ZERO,
        inverse_mass: 0.0,
        inverse_inertia: Vec3::ZERO,
        flags: 0,
    };

    /// The type in the flags. The code 3 is no type; a record never holds it (the loader
    /// refuses it), and it reads as static, which does nothing.
    pub fn body_type(&self) -> BodyType {
        match BodyType::from_code(self.flags & FLAG_TYPE_MASK) {
            Some(body_type) => body_type,
            None => BodyType::Static,
        }
    }

    pub fn set_body_type(&mut self, body_type: BodyType) {
        self.flags = (self.flags & !FLAG_TYPE_MASK) | body_type.code();
    }

    pub fn enabled(&self) -> bool {
        self.flags & FLAG_ENABLED != 0
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.flags = if enabled {
            self.flags | FLAG_ENABLED
        } else {
            self.flags & !FLAG_ENABLED
        };
    }

    pub fn asleep(&self) -> bool {
        self.flags & FLAG_ASLEEP != 0
    }

    pub fn set_asleep(&mut self, asleep: bool) {
        self.flags = if asleep {
            self.flags | FLAG_ASLEEP
        } else {
            self.flags & !FLAG_ASLEEP
        };
    }

    /// Whether the step moves this body: enabled, awake and not static.
    pub fn is_simulated(&self) -> bool {
        self.enabled() && !self.asleep() && self.body_type() != BodyType::Static
    }

    /// Whether a force, a torque or an impulse acts on this body: dynamic and enabled
    /// (`docs/DECISIONS.md` D-034 and D-035). Asleep or not: the caller wakes it.
    pub fn takes_pushes(&self) -> bool {
        self.enabled() && self.body_type() == BodyType::Dynamic
    }

    /// The check of stage 8 (`ARCHITECTURE.md` 5; `MATH.md` 2.2): every number of the
    /// motion state is finite, and the orientation still has a length (`|q|^2` finite and
    /// not below `1e-12`).
    pub fn state_is_finite(&self) -> bool {
        let length_squared = self.orientation.length_squared_f64();
        self.position.is_finite()
            && self.orientation.is_finite()
            && self.linear_velocity.is_finite()
            && self.angular_velocity.is_finite()
            && length_squared.is_finite()
            && length_squared >= MIN_ORIENTATION_LENGTH_SQUARED
    }
}

/// `MATH.md` 2.2: "If `|q|^2` is not finite or is below 1e-12 the world reports
/// `NonFinite`".
pub const MIN_ORIENTATION_LENGTH_SQUARED: f64 = 1.0e-12;

/// "No shape" in [`BodyCold::first_shape`], and "no next shape" in a shape's link.
pub const NO_SHAPE: u32 = u32::MAX;

/// What is touched rarely.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyCold {
    /// The force sum for the next tick, world axes. Cleared at the end of every tick.
    pub force: Vec3,
    /// The torque sum for the next tick, about the centre of mass, world axes.
    pub torque: Vec3,
    /// `q_p`: principal axes to body axes (`MATH.md` 2.4).
    pub principal_rotation: Quat,
    /// The centre of mass seen from the body's origin, body axes.
    pub center_of_mass: Vec3,
    pub gravity_scale: f32,
    /// Per second (`MATH.md` 3.5).
    pub linear_damping: f32,
    /// Per second.
    pub angular_damping: f32,
    /// The mass the host set, in kilograms, or 0 for "from the shapes"
    /// (`docs/spec/SNAPSHOT.md` 4, `set_mass`). It is the host's choice and not the mass the
    /// body moves with: that is `BodyHot::inverse_mass`, which a static or a kinematic body
    /// has as 0 whatever is set here. Nothing in this crate reads it; it stands here because
    /// it is per-body state that is touched rarely. The record keeps its 88 bytes.
    pub set_mass: f32,
    /// The head of the body's list of shapes, or [`NO_SHAPE`].
    pub first_shape: u32,
    pub user_tag: u64,
    /// The generation of the slot's handle (`ARCHITECTURE.md` 3). Never 0 once used.
    pub generation: u32,
    pub in_use: bool,
}

impl BodyCold {
    /// A slot that was never used.
    pub const EMPTY: BodyCold = BodyCold {
        force: Vec3::ZERO,
        torque: Vec3::ZERO,
        principal_rotation: Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
        center_of_mass: Vec3::ZERO,
        gravity_scale: 0.0,
        linear_damping: 0.0,
        angular_damping: 0.0,
        set_mass: 0.0,
        first_shape: 0,
        user_tag: 0,
        generation: 0,
        in_use: false,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_codes_are_the_image_s() {
        for (body_type, code) in [
            (BodyType::Static, 0),
            (BodyType::Kinematic, 1),
            (BodyType::Dynamic, 2),
        ] {
            assert_eq!(body_type.code(), code);
            assert_eq!(BodyType::from_code(code), Some(body_type));
        }
        for code in [3u32, 4, 255, u32::MAX] {
            assert_eq!(BodyType::from_code(code), None);
        }
    }

    #[test]
    fn the_flags_are_three_things_that_do_not_touch_each_other() {
        assert_eq!(FLAG_ALL, 0b1111);
        for body_type in [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic] {
            for enabled in [false, true] {
                for asleep in [false, true] {
                    let mut hot = BodyHot::EMPTY;
                    // Set in every order.
                    hot.set_asleep(asleep);
                    hot.set_body_type(body_type);
                    hot.set_enabled(enabled);
                    assert_eq!(hot.body_type(), body_type);
                    assert_eq!(hot.enabled(), enabled);
                    assert_eq!(hot.asleep(), asleep);
                    let want = body_type.code()
                        | if enabled { FLAG_ENABLED } else { 0 }
                        | if asleep { FLAG_ASLEEP } else { 0 };
                    assert_eq!(hot.flags, want);
                    assert_eq!(
                        hot.is_simulated(),
                        enabled && !asleep && body_type != BodyType::Static
                    );
                    assert_eq!(
                        hot.takes_pushes(),
                        enabled && body_type == BodyType::Dynamic
                    );
                    // And back.
                    hot.set_enabled(!enabled);
                    hot.set_asleep(!asleep);
                    hot.set_body_type(BodyType::Static);
                    assert_eq!(hot.enabled(), !enabled);
                    assert_eq!(hot.asleep(), !asleep);
                    assert_eq!(hot.body_type(), BodyType::Static);
                }
            }
        }
        // The code that is no type does nothing.
        let mut odd = BodyHot::EMPTY;
        odd.flags = 0b0111;
        assert_eq!(odd.body_type(), BodyType::Static);
        assert!(!odd.is_simulated() && !odd.takes_pushes());
    }

    #[test]
    fn an_empty_slot_is_zeros_and_is_not_simulated() {
        let hot = BodyHot::EMPTY;
        assert_eq!(hot.flags, 0);
        assert!(!hot.is_simulated() && !hot.takes_pushes());
        assert_eq!(hot.orientation.length_squared_f64(), 0.0);
        let cold = BodyCold::EMPTY;
        assert!(!cold.in_use);
        assert_eq!(cold.generation, 0);
    }

    #[test]
    fn a_state_with_a_number_that_is_not_finite_is_seen() {
        let good = BodyHot {
            orientation: Quat::IDENTITY,
            ..BodyHot::EMPTY
        };
        assert!(good.state_is_finite());
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for field in 0..13 {
                let mut hot = good;
                let slot = match field {
                    0 => &mut hot.position.x,
                    1 => &mut hot.position.y,
                    2 => &mut hot.position.z,
                    3 => &mut hot.orientation.x,
                    4 => &mut hot.orientation.y,
                    5 => &mut hot.orientation.z,
                    6 => &mut hot.orientation.w,
                    7 => &mut hot.linear_velocity.x,
                    8 => &mut hot.linear_velocity.y,
                    9 => &mut hot.linear_velocity.z,
                    10 => &mut hot.angular_velocity.x,
                    11 => &mut hot.angular_velocity.y,
                    _ => &mut hot.angular_velocity.z,
                };
                *slot = bad;
                assert!(!hot.state_is_finite(), "field {field} = {bad}");
            }
        }
        // An orientation with no length left: below 1e-12 squared, so below 1e-6.
        let mut hot = good;
        hot.orientation = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.9e-6,
        };
        assert!(!hot.state_is_finite());
        hot.orientation.w = 1.1e-6;
        assert!(hot.state_is_finite());
        hot.orientation = BodyHot::EMPTY.orientation;
        assert!(!hot.state_is_finite());
        // The largest numbers are finite.
        hot = good;
        hot.position = Vec3::new(f32::MAX, -f32::MAX, f32::MAX);
        hot.linear_velocity = Vec3::new(-f32::MAX, f32::MAX, 0.0);
        assert!(hot.state_is_finite());
    }
}
