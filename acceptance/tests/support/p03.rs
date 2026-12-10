//! Helpers and oracles of the Phase 3 acceptance tests (`docs/spec/ACCEPTANCE.md`
//! section 1). A test file includes this file once:
//!
//! ```text
//! #[path = "support/p03.rs"]
//! mod p03;
//! ```
//!
//! **Oracles** (`num`, `trig`, `mass`, `rigid`, `push`, `host`) are written from the
//! mathematics and import nothing from the engine. **Helpers** (`image`, `scenes`) build worlds through
//! the engine's public API and read the bytes it wrote; they compute no expected value.
//! `det_inputs` makes the input sets of the math functions and `layout` holds the byte
//! layout of `docs/spec/SNAPSHOT.md` as the test's own table; neither computes a physical
//! value.
//!
//! Each test binary uses only part of this folder, so unused items are allowed here.

#[allow(dead_code)]
#[path = "p03_det_inputs.rs"]
pub mod det_inputs;
#[allow(dead_code)]
#[path = "p03_host.rs"]
pub mod host;
#[allow(dead_code)]
#[path = "p03_image.rs"]
pub mod image;
#[allow(dead_code)]
#[path = "p03_layout.rs"]
pub mod layout;
#[allow(dead_code)]
#[path = "p03_mass.rs"]
pub mod mass;
#[allow(dead_code)]
#[path = "p03_num.rs"]
pub mod num;
#[allow(dead_code)]
#[path = "p03_push.rs"]
pub mod push;
#[allow(dead_code)]
#[path = "p03_rigid.rs"]
pub mod rigid;
#[allow(dead_code)]
#[path = "p03_rng.rs"]
pub mod rng;
#[allow(dead_code)]
#[path = "p03_scenes.rs"]
pub mod scenes;
#[allow(dead_code)]
#[path = "p03_trig.rs"]
pub mod trig;
