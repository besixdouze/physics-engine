//! Helpers of the Phase 5 acceptance tests (`docs/spec/ACCEPTANCE.md` section 3, Phase 5).
//! A test file includes this file once:
//!
//! ```text
//! #[path = "support/p05.rs"]
//! mod p05;
//! ```
//!
//! `abi` is the C interface written down a second time, as a C caller would; `mirror` is the
//! map of the axes as the test's own table; `child` runs a part of a test in a process of its
//! own. None of them computes a physical value. The generator and the mass oracles are those
//! of Phase 3 (`support/p03.rs`).
//!
//! Each test binary uses only part of this folder, so unused items are allowed here.

#[allow(dead_code)]
#[path = "p05_abi.rs"]
pub mod abi;
#[allow(dead_code)]
#[path = "p05_child.rs"]
pub mod child;
#[allow(dead_code)]
#[path = "p05_mirror.rs"]
pub mod mirror;
