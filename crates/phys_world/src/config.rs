//! World settings and capacities (`docs/spec/ARCHITECTURE.md` sections 6 and 8).

use phys_math::Vec3;

/// The most bodies a world can have room for, the most shapes, and the most candidate
/// pairs: fixed limits (`ARCHITECTURE.md` section 8: "bodies and shapes (2^24)"; pairs:
/// `docs/DECISIONS.md` D-042, point 5). A configuration that asks for more is
/// `InvalidArgument`.
pub(crate) const MAX_SLOTS: u32 = 1 << 24;

/// How many of each thing a world has room for. Also the limits a loader of a portable
/// image is given (`docs/spec/NETCODE.md` 6, stage 2). Capacities never change a result and
/// are not hashed (`docs/spec/DETERMINISM.md` rule 17). Later phases add kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacities {
    pub bodies: u32,
    pub shapes: u32,
    pub assets: u32,
    /// Candidate pairs one step can hold (`ARCHITECTURE.md` section 8). A step that finds
    /// more is refused with `CapacityExceeded` and the count needed, and changes nothing.
    /// At most 2^24, as for bodies; more is `InvalidArgument` (`docs/DECISIONS.md` D-042).
    pub pairs: u32,
}

/// The engine's default capacities: 8,192 bodies, 16,384 shapes, 1,024 assets
/// (`docs/DECISIONS.md` D-038: the build run's choice; no document gave numbers). 65,536
/// candidate pairs (`docs/DECISIONS.md` D-042, point 5): four pairs for each shape of the
/// default shape capacity.
///
/// `World::new` takes all room at once. For these numbers it is 3,047,424 bytes for the
/// body and shape arrays and 3,178,456 bytes for the broad-phase, about 6.2 MB together (a
/// unit test of `world.rs` holds both numbers).
impl Default for Capacities {
    fn default() -> Self {
        Capacities {
            bodies: 8192,
            shapes: 16384,
            assets: 1024,
            pairs: 65536,
        }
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
        WorldConfig {
            tick_nanos: 16_666_667,
            substeps: 4,
            gravity: Vec3::new(0.0, -9.81, 0.0),
            capacities: Capacities::default(),
        }
    }
}

impl WorldConfig {
    /// Whether `World::new` takes these settings: a tick and a substep count that are not
    /// zero, a finite gravity, and room for at most 2^24 bodies, 2^24 shapes and 2^24
    /// candidate pairs. A capacity of zero is valid (`docs/DECISIONS.md` D-034).
    pub(crate) fn is_valid(&self) -> bool {
        self.tick_nanos != 0
            && self.substeps != 0
            && self.gravity.is_finite()
            && self.capacities.bodies <= MAX_SLOTS
            && self.capacities.shapes <= MAX_SLOTS
            && self.capacities.pairs <= MAX_SLOTS
    }

    /// The substep `h` in seconds: the tick in nanoseconds over `1e9 * substeps`, divided
    /// in `f64` and rounded to `f32` once (`docs/phases/phase-03/PLAN.md`, C1). Two IEEE
    /// operations and a conversion: the same bits on every platform.
    pub(crate) fn substep_seconds(&self) -> f32 {
        (self.tick_nanos as f64 / (1.0e9 * f64::from(self.substeps))) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_the_documents() {
        let config = WorldConfig::default();
        assert_eq!(config.tick_nanos, 16_666_667);
        assert_eq!(config.substeps, 4);
        assert_eq!(config.gravity, Vec3::new(0.0, -9.81, 0.0));
        assert!(config.is_valid());
        assert_eq!(
            config.capacities,
            Capacities {
                bodies: 8192,
                shapes: 16384,
                assets: 1024,
                pairs: 65536
            }
        );
    }

    #[test]
    fn the_substep_is_the_tick_over_the_substeps_rounded_once() {
        // 60 Hz with 4 substeps: the f32 nearest to 0.004166666750 s (PLAN.md, C1).
        let h = WorldConfig::default().substep_seconds();
        assert!((f64::from(h) - 0.004_166_666_75).abs() < 3.0e-10);
        // Over a range of ticks and counts: within half an f32 gap of the exact quotient,
        // and a whole second over one substep is exactly 1.
        for tick_nanos in [1u64, 999, 4_166_667, 8_333_333, 33_333_333, 1_000_000_000] {
            for substeps in [1u32, 2, 3, 4, 8, 64] {
                let config = WorldConfig {
                    tick_nanos,
                    substeps,
                    ..WorldConfig::default()
                };
                let exact = tick_nanos as f64 / 1.0e9 / f64::from(substeps);
                let h = f64::from(config.substep_seconds());
                assert!(
                    (h - exact).abs() <= exact * 6.0e-8,
                    "{tick_nanos} {substeps}"
                );
            }
        }
        let second = WorldConfig {
            tick_nanos: 1_000_000_000,
            substeps: 1,
            ..WorldConfig::default()
        };
        assert_eq!(second.substep_seconds(), 1.0);
    }

    #[test]
    fn settings_that_cannot_be_a_world_are_not_valid() {
        let good = WorldConfig::default();
        let with = |change: fn(&mut WorldConfig)| {
            let mut config = good;
            change(&mut config);
            config.is_valid()
        };
        assert!(!with(|c| c.tick_nanos = 0));
        assert!(!with(|c| c.substeps = 0));
        assert!(!with(|c| c.gravity.x = f32::NAN));
        assert!(!with(|c| c.gravity.y = f32::INFINITY));
        assert!(!with(|c| c.gravity.z = f32::NEG_INFINITY));
        assert!(!with(|c| c.capacities.bodies = MAX_SLOTS + 1));
        assert!(!with(|c| c.capacities.shapes = u32::MAX));
        assert!(!with(|c| c.capacities.pairs = MAX_SLOTS + 1));
        // The limits themselves, zero capacities and any gravity that is a number are.
        assert!(with(|c| c.capacities.bodies = MAX_SLOTS));
        assert!(with(|c| c.capacities.shapes = MAX_SLOTS));
        assert!(with(|c| c.capacities.pairs = MAX_SLOTS));
        assert!(with(|c| c.capacities = Capacities {
            bodies: 0,
            shapes: 0,
            assets: 0,
            pairs: 0
        }));
        assert!(with(|c| c.gravity = Vec3::new(1.0e30, -1.0e30, 0.0)));
        assert!(with(|c| c.tick_nanos = u64::MAX));
    }
}
