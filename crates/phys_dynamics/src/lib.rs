//! `phys_dynamics`: bodies, the solver, joints, islands and sleeping
//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
//!
//! What is here since Phase 3 (`docs/phases/phase-03/PLAN.md`, step 7): the two records of
//! a body ([`BodyHot`], [`BodyCold`]) and the integrator of `docs/spec/MATH.md` 3
//! ([`integrate`]: gravity and forces, damping, the drift, the free rotation by five
//! rational turns), with the pushes that act between ticks. **There is no solver yet**:
//! no contact, no joint, no island, no sleeping rule. Those are Phases 8 to 11.
//!
//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.

#![forbid(unsafe_code)]

mod body;
mod integrate;
mod wake;

pub use body::{
    BodyCold, BodyHot, BodyType, FLAG_ALL, FLAG_ASLEEP, FLAG_ENABLED, FLAG_TYPE_MASK,
    MIN_ORIENTATION_LENGTH_SQUARED, NO_SHAPE,
};
pub use integrate::{
    add_force, add_torque, apply_impulse, center_from_origin, integrate, move_center_of_mass,
    origin,
};
pub use wake::{LINEAR_SLOP, SLEEP_SPEED, state_differs};
