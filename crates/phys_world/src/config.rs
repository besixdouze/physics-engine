//! World settings and capacities (`docs/spec/ARCHITECTURE.md` sections 6 and 8).

use phys_math::Vec3;

/// How many of each thing a world has room for. Also the limits a loader of a portable
/// image is given (`docs/spec/NETCODE.md` 6, stage 2). Capacities never change a result and
/// are not hashed (`docs/spec/DETERMINISM.md` rule 17). Later phases add kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacities {
    pub bodies: u32,
    pub shapes: u32,
    pub assets: u32,
}

/// The engine's default capacities.
impl Default for Capacities {
    fn default() -> Self {
        unimplemented!()
    }
}

/// Every setting that affects results, and the capacities. The settings are state: they
/// are in section 2 of the portable image and in the state hash (`NETCODE.md` 3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldConfig {
    /// One tick in whole nanoseconds (`NETCODE.md` 3, row 2). Not zero.
    pub tick_nanos: u64,
    /// Substeps per tick, `n_sub` of `docs/spec/MATH.md` 1. Not zero.
    pub substeps: u32,
    /// Gravity in m/s^2, world axes, Y up.
    pub gravity: Vec3,
    pub capacities: Capacities,
}

/// The engine's defaults: a tick of 1/60 s as 16,666,667 ns, the default substep count of
/// `MATH.md` 8.6, gravity `(0, -9.81, 0)`.
impl Default for WorldConfig {
    fn default() -> Self {
        unimplemented!()
    }
}
