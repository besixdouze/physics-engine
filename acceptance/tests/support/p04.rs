//! Helpers and oracles of the Phase 4 acceptance tests (`docs/spec/ACCEPTANCE.md`
//! section 1). A test file includes this file once, after the Phase 3 one, which the
//! files here use (`crate::p03`):
//!
//! ```text
//! #[path = "support/p03.rs"]
//! mod p03;
//! #[path = "support/p04.rs"]
//! mod p04;
//! ```
//!
//! **Oracles** (`geom`, `bp`, `query`) are written from the mathematics and import nothing
//! from the engine: the exact box of a shape, the brute-force pair finder, the brute-force
//! ray and overlap tests, and the wrong models that the pass rules must reject.
//! **Helpers** (`stored`, `scene`) build worlds through the engine's public API and read
//! the bytes it wrote; they compute no expected value.
//!
//! Each test binary uses only part of this folder, so unused items are allowed here.

#[allow(dead_code)]
#[path = "p04_bp.rs"]
pub mod bp;
#[allow(dead_code)]
#[path = "p04_geom.rs"]
pub mod geom;
#[allow(dead_code)]
#[path = "p04_query.rs"]
pub mod query;
#[allow(dead_code)]
#[path = "p04_scene.rs"]
pub mod scene;
#[allow(dead_code)]
#[path = "p04_stored.rs"]
pub mod stored;
