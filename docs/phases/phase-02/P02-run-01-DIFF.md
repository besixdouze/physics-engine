# Source diff

````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
new file mode 100644
index 0000000..013d5bf
--- /dev/null
+++ b/.github/workflows/ci.yml
@@ -0,0 +1,73 @@
+# CI: format, lint and tests on Windows, Linux and macOS, the wasm32 build, and the gate's
+# self-test (docs/ROADMAP.md G2.5). The cargo commands are the ones in tools/gate/gate.json,
+# so CI and the gate measure the same thing.
+#
+# Protected file (.github/workflows/** in tools/gate/gate.json). Once the user has locked it,
+# only the user changes it.
+#
+# Both actions are pinned to a full commit hash, so a moved tag cannot change what runs.
+name: ci
+
+on:
+  push:
+  pull_request:
+  workflow_dispatch:
+
+permissions:
+  contents: read
+
+env:
+  CARGO_TERM_COLOR: never
+
+jobs:
+  checks:
+    name: checks (${{ matrix.os }})
+    runs-on: ${{ matrix.os }}
+    timeout-minutes: 30
+    strategy:
+      # One system failing must not hide the result of the others.
+      fail-fast: false
+      matrix:
+        # windows-latest and ubuntu-latest are x86_64; macos-latest is arm64.
+        os: [windows-latest, ubuntu-latest, macos-latest]
+    steps:
+      - name: Check out
+        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+
+      # With no argument, rustup installs the toolchain that rust-toolchain.toml names:
+      # the exact version, rustfmt, clippy and the wasm32 target.
+      - name: Install the pinned toolchain
+        run: rustup toolchain install
+
+      - name: Show versions
+        shell: bash
+        run: |
+          rustup show
+          rustc --version --verbose
+          cargo --version
+          cargo clippy --version
+          cargo fmt --version
+
+      - name: Format
+        run: cargo fmt --all --check
+
+      - name: Lint
+        run: cargo clippy --workspace --all-targets --locked -- -D warnings
+
+      - name: Tests (debug)
+        run: cargo test --workspace --locked --no-fail-fast
+
+      # Gate item E2: all tests pass in debug and in release.
+      - name: Tests (release)
+        run: cargo test --workspace --release --locked --no-fail-fast
+
+      - name: Build for wasm32
+        run: cargo build -p phys_wasm --target wasm32-unknown-unknown --locked
+
+      - name: Set up Python
+        uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0
+        with:
+          python-version: "3.15"
+
+      - name: Gate self-test
+        run: python tools/gate/selftest.py
diff --git a/CLAUDE.md b/CLAUDE.md
index 580789a..014d0ad 100644
--- a/CLAUDE.md
+++ b/CLAUDE.md
@@ -1,7 +1,6 @@
 # Rigid-body physics engine in Rust
 
 A from-scratch 3D rigid-body engine for developers of co-op games (Unity first, Unreal later).
-The user must be able to explain every part of it.
 
 ## Start of every session
 1. Read `docs/STATUS.md`, the current phase and "Every gate" in `docs/ROADMAP.md`, that phase's
diff --git a/Cargo.toml b/Cargo.toml
new file mode 100644
index 0000000..045fd87
--- /dev/null
+++ b/Cargo.toml
@@ -0,0 +1,28 @@
+# Rust workspace of the physics engine. The layout is fixed by docs/BRIEF.md section 12.
+#
+# tools/comparison is NOT a member. It is a separate Cargo workspace, the only place where
+# other physics engines may appear (BRIEF section 11), and it never ships. The folder does
+# not exist yet; the "exclude" line keeps it out from the day it does.
+[workspace]
+resolver = "3"
+members = [
+    "crates/phys_math",
+    "crates/phys_collision",
+    "crates/phys_dynamics",
+    "crates/phys_world",
+    "crates/phys_toolkit",
+    "crates/phys_ffi",
+    "crates/phys_wasm",
+    "acceptance",
+]
+exclude = ["tools/comparison"]
+
+# Shared by the seven crates under crates/. The acceptance package states its own values,
+# because its Cargo.toml is a locked file and must not take its meaning from this one.
+# License: MIT OR Apache-2.0, the user's decision of 2026-12-08 (docs/DECISIONS.md D-027).
+# The texts are LICENSE-MIT and LICENSE-APACHE in this folder.
+[workspace.package]
+version = "0.0.0"
+edition = "2024"
+license = "MIT OR Apache-2.0"
+publish = false
diff --git a/LICENSE-APACHE b/LICENSE-APACHE
new file mode 100644
index 0000000..21417cd
--- /dev/null
+++ b/LICENSE-APACHE
@@ -0,0 +1,201 @@
+                              Apache License
+                        Version 2.0, January 2004
+                     http://www.apache.org/licenses/
+
+TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION
+
+1. Definitions.
+
+   "License" shall mean the terms and conditions for use, reproduction,
+   and distribution as defined by Sections 1 through 9 of this document.
+
+   "Licensor" shall mean the copyright owner or entity authorized by
+   the copyright owner that is granting the License.
+
+   "Legal Entity" shall mean the union of the acting entity and all
+   other entities that control, are controlled by, or are under common
+   control with that entity. For the purposes of this definition,
+   "control" means (i) the power, direct or indirect, to cause the
+   direction or management of such entity, whether by contract or
+   otherwise, or (ii) ownership of fifty percent (50%) or more of the
+   outstanding shares, or (iii) beneficial ownership of such entity.
+
+   "You" (or "Your") shall mean an individual or Legal Entity
+   exercising permissions granted by this License.
+
+   "Source" form shall mean the preferred form for making modifications,
+   including but not limited to software source code, documentation
+   source, and configuration files.
+
+   "Object" form shall mean any form resulting from mechanical
+   transformation or translation of a Source form, including but
+   not limited to compiled object code, generated documentation,
+   and conversions to other media types.
+
+   "Work" shall mean the work of authorship, whether in Source or
+   Object form, made available under the License, as indicated by a
+   copyright notice that is included in or attached to the work
+   (an example is provided in the Appendix below).
+
+   "Derivative Works" shall mean any work, whether in Source or Object
+   form, that is based on (or derived from) the Work and for which the
+   editorial revisions, annotations, elaborations, or other modifications
+   represent, as a whole, an original work of authorship. For the purposes
+   of this License, Derivative Works shall not include works that remain
+   separable from, or merely link (or bind by name) to the interfaces of,
+   the Work and Derivative Works thereof.
+
+   "Contribution" shall mean any work of authorship, including
+   the original version of the Work and any modifications or additions
+   to that Work or Derivative Works thereof, that is intentionally
+   submitted to Licensor for inclusion in the Work by the copyright owner
+   or by an individual or Legal Entity authorized to submit on behalf of
+   the copyright owner. For the purposes of this definition, "submitted"
+   means any form of electronic, verbal, or written communication sent
+   to the Licensor or its representatives, including but not limited to
+   communication on electronic mailing lists, source code control systems,
+   and issue tracking systems that are managed by, or on behalf of, the
+   Licensor for the purpose of discussing and improving the Work, but
+   excluding communication that is conspicuously marked or otherwise
+   designated in writing by the copyright owner as "Not a Contribution."
+
+   "Contributor" shall mean Licensor and any individual or Legal Entity
+   on behalf of whom a Contribution has been received by Licensor and
+   subsequently incorporated within the Work.
+
+2. Grant of Copyright License. Subject to the terms and conditions of
+   this License, each Contributor hereby grants to You a perpetual,
+   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
+   copyright license to reproduce, prepare Derivative Works of,
+   publicly display, publicly perform, sublicense, and distribute the
+   Work and such Derivative Works in Source or Object form.
+
+3. Grant of Patent License. Subject to the terms and conditions of
+   this License, each Contributor hereby grants to You a perpetual,
+   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
+   (except as stated in this section) patent license to make, have made,
+   use, offer to sell, sell, import, and otherwise transfer the Work,
+   where such license applies only to those patent claims licensable
+   by such Contributor that are necessarily infringed by their
+   Contribution(s) alone or by combination of their Contribution(s)
+   with the Work to which such Contribution(s) was submitted. If You
+   institute patent litigation against any entity (including a
+   cross-claim or counterclaim in a lawsuit) alleging that the Work
+   or a Contribution incorporated within the Work constitutes direct
+   or contributory patent infringement, then any patent licenses
+   granted to You under this License for that Work shall terminate
+   as of the date such litigation is filed.
+
+4. Redistribution. You may reproduce and distribute copies of the
+   Work or Derivative Works thereof in any medium, with or without
+   modifications, and in Source or Object form, provided that You
+   meet the following conditions:
+
+   (a) You must give any other recipients of the Work or
+       Derivative Works a copy of this License; and
+
+   (b) You must cause any modified files to carry prominent notices
+       stating that You changed the files; and
+
+   (c) You must retain, in the Source form of any Derivative Works
+       that You distribute, all copyright, patent, trademark, and
+       attribution notices from the Source form of the Work,
+       excluding those notices that do not pertain to any part of
+       the Derivative Works; and
+
+   (d) If the Work includes a "NOTICE" text file as part of its
+       distribution, then any Derivative Works that You distribute must
+       include a readable copy of the attribution notices contained
+       within such NOTICE file, excluding those notices that do not
+       pertain to any part of the Derivative Works, in at least one
+       of the following places: within a NOTICE text file distributed
+       as part of the Derivative Works; within the Source form or
+       documentation, if provided along with the Derivative Works; or,
+       within a display generated by the Derivative Works, if and
+       wherever such third-party notices normally appear. The contents
+       of the NOTICE file are for informational purposes only and
+       do not modify the License. You may add Your own attribution
+       notices within Derivative Works that You distribute, alongside
+       or as an addendum to the NOTICE text from the Work, provided
+       that such additional attribution notices cannot be construed
+       as modifying the License.
+
+   You may add Your own copyright statement to Your modifications and
+   may provide additional or different license terms and conditions
+   for use, reproduction, or distribution of Your modifications, or
+   for any such Derivative Works as a whole, provided Your use,
+   reproduction, and distribution of the Work otherwise complies with
+   the conditions stated in this License.
+
+5. Submission of Contributions. Unless You explicitly state otherwise,
+   any Contribution intentionally submitted for inclusion in the Work
+   by You to the Licensor shall be under the terms and conditions of
+   this License, without any additional terms or conditions.
+   Notwithstanding the above, nothing herein shall supersede or modify
+   the terms of any separate license agreement you may have executed
+   with Licensor regarding such Contributions.
+
+6. Trademarks. This License does not grant permission to use the trade
+   names, trademarks, service marks, or product names of the Licensor,
+   except as required for reasonable and customary use in describing the
+   origin of the Work and reproducing the content of the NOTICE file.
+
+7. Disclaimer of Warranty. Unless required by applicable law or
+   agreed to in writing, Licensor provides the Work (and each
+   Contributor provides its Contributions) on an "AS IS" BASIS,
+   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
+   implied, including, without limitation, any warranties or conditions
+   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
+   PARTICULAR PURPOSE. You are solely responsible for determining the
+   appropriateness of using or redistributing the Work and assume any
+   risks associated with Your exercise of permissions under this License.
+
+8. Limitation of Liability. In no event and under no legal theory,
+   whether in tort (including negligence), contract, or otherwise,
+   unless required by applicable law (such as deliberate and grossly
+   negligent acts) or agreed to in writing, shall any Contributor be
+   liable to You for damages, including any direct, indirect, special,
+   incidental, or consequential damages of any character arising as a
+   result of this License or out of the use or inability to use the
+   Work (including but not limited to damages for loss of goodwill,
+   work stoppage, computer failure or malfunction, or any and all
+   other commercial damages or losses), even if such Contributor
+   has been advised of the possibility of such damages.
+
+9. Accepting Warranty or Additional Liability. While redistributing
+   the Work or Derivative Works thereof, You may choose to offer,
+   and charge a fee for, acceptance of support, warranty, indemnity,
+   or other liability obligations and/or rights consistent with this
+   License. However, in accepting such obligations, You may act only
+   on Your own behalf and on Your sole responsibility, not on behalf
+   of any other Contributor, and only if You agree to indemnify,
+   defend, and hold each Contributor harmless for any liability
+   incurred by, or claims asserted against, such Contributor by reason
+   of your accepting any such warranty or additional liability.
+
+END OF TERMS AND CONDITIONS
+
+APPENDIX: How to apply the Apache License to your work.
+
+   To apply the Apache License to your work, attach the following
+   boilerplate notice, with the fields enclosed by brackets "[]"
+   replaced with your own identifying information. (Don't include
+   the brackets!)  The text should be enclosed in the appropriate
+   comment syntax for the file format. We also recommend that a
+   file or class name and description of purpose be included on the
+   same "printed page" as the copyright notice for easier
+   identification within third-party archives.
+
+Copyright 2026 Andrés Moreau Sierra
+
+Licensed under the Apache License, Version 2.0 (the "License");
+you may not use this file except in compliance with the License.
+You may obtain a copy of the License at
+
+	http://www.apache.org/licenses/LICENSE-2.0
+
+Unless required by applicable law or agreed to in writing, software
+distributed under the License is distributed on an "AS IS" BASIS,
+WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
+See the License for the specific language governing permissions and
+limitations under the License.
diff --git a/LICENSE-MIT b/LICENSE-MIT
new file mode 100644
index 0000000..34b84a4
--- /dev/null
+++ b/LICENSE-MIT
@@ -0,0 +1,25 @@
+Copyright (c) 2026 Andrés Moreau Sierra
+
+Permission is hereby granted, free of charge, to any
+person obtaining a copy of this software and associated
+documentation files (the "Software"), to deal in the
+Software without restriction, including without
+limitation the rights to use, copy, modify, merge,
+publish, distribute, sublicense, and/or sell copies of
+the Software, and to permit persons to whom the Software
+is furnished to do so, subject to the following
+conditions:
+
+The above copyright notice and this permission notice
+shall be included in all copies or substantial portions
+of the Software.
+
+THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
+ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
+TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
+PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
+SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
+CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
+OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
+IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
+DEALINGS IN THE SOFTWARE.
diff --git a/README.md b/README.md
index d868e43..7feeb49 100644
--- a/README.md
+++ b/README.md
@@ -49,4 +49,5 @@ There is nothing to install yet. This section will be written with the first Uni
 
 ## License
 
-Not chosen yet. The proposal is MIT or Apache-2.0, at your choice.
+MIT OR Apache-2.0, at your choice (decided on 2026-12-08). The texts are in `LICENSE-MIT`
+and `LICENSE-APACHE`.
diff --git a/acceptance/Cargo.toml b/acceptance/Cargo.toml
new file mode 100644
index 0000000..7b82872
--- /dev/null
+++ b/acceptance/Cargo.toml
@@ -0,0 +1,27 @@
+# Package phys_acceptance: the acceptance tests, approved before the code is written.
+#
+# The whole acceptance/ folder is protected by the gate. This file lists every core crate,
+# phys_ffi and the property-testing crate from the start, so that later phases can add
+# tests without changing a locked file (ROADMAP G2.6).
+#
+# Version, edition, license and publish are written out here and are not inherited from
+# the workspace: a locked file must not take its meaning from a file that is not locked.
+[package]
+name = "phys_acceptance"
+description = "Acceptance tests of the physics engine. There are no tests yet."
+version = "0.0.0"
+edition = "2024"
+# The user's decision of 2026-12-08 (docs/DECISIONS.md D-027); the same as the workspace.
+license = "MIT OR Apache-2.0"
+publish = false
+
+[dev-dependencies]
+phys_math = { path = "../crates/phys_math" }
+phys_collision = { path = "../crates/phys_collision" }
+phys_dynamics = { path = "../crates/phys_dynamics" }
+phys_world = { path = "../crates/phys_world" }
+phys_toolkit = { path = "../crates/phys_toolkit" }
+phys_ffi = { path = "../crates/phys_ffi" }
+# Property tests (docs/DECISIONS.md D-016). License: MIT OR Apache-2.0.
+# An exact version: with "=" no cargo command can move it without an edit of this file.
+proptest = "=1.12.0"
diff --git a/acceptance/src/lib.rs b/acceptance/src/lib.rs
new file mode 100644
index 0000000..89ad03a
--- /dev/null
+++ b/acceptance/src/lib.rs
@@ -0,0 +1,6 @@
+//! Package `phys_acceptance`. Cargo needs this file; it stays almost empty
+//! (`docs/BRIEF.md` section 12).
+//!
+//! The acceptance tests are the top-level files `tests/pNN_name.rs`. A plan run writes them
+//! before the code, and they are locked after the user approves them (`README.md` in this
+//! folder). There are none yet: Phase 2 creates only the package.
diff --git a/crates/phys_collision/Cargo.toml b/crates/phys_collision/Cargo.toml
new file mode 100644
index 0000000..b034973
--- /dev/null
+++ b/crates/phys_collision/Cargo.toml
@@ -0,0 +1,19 @@
+[package]
+name = "phys_collision"
+description = "Shapes, broad-phase, narrow-phase, manifolds, continuous collision and queries. Empty scaffold."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
+# is declared and not used. Each one is added with the first code that needs it.
+# docs/spec/ARCHITECTURE.md section 1 allows: phys_math.
+[dependencies]
+
+# Clippy refuses `#[cfg(not(test))]` in this core crate: the code that the tests run is the
+# code that ships (CLAUDE.md, "Never" 8 and 15; docs/spec/ACCEPTANCE.md section 7;
+# docs/DECISIONS.md D-030). The gate's Clippy command runs with `-D warnings`, so a use of it
+# turns the gate RED. The lint does not see a `#[cfg(test)]` item outside a test module.
+[lints.clippy]
+cfg_not_test = "deny"
diff --git a/crates/phys_collision/clippy.toml b/crates/phys_collision/clippy.toml
new file mode 100644
index 0000000..91c048d
--- /dev/null
+++ b/crates/phys_collision/clippy.toml
@@ -0,0 +1,91 @@
+# Copy this file, unchanged, to every core crate as clippy.toml.
+# The gate fails if a copy is missing or different.
+disallowed-types = [
+  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::hash::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::collections::hash_map::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::hash::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "std::collections::hash_map::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "hashbrown::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::DefaultHashBuilder", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::time::Instant", reason = "simulation must not read the clock" },
+  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
+]
+disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+]
diff --git a/crates/phys_collision/src/lib.rs b/crates/phys_collision/src/lib.rs
new file mode 100644
index 0000000..4a858a5
--- /dev/null
+++ b/crates/phys_collision/src/lib.rs
@@ -0,0 +1,11 @@
+//! `phys_collision`: shapes, broad-phase, narrow-phase, manifolds, continuous collision and
+//! queries (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
+//!
+//! **Phase 2 scaffold. This crate is empty.** It has no types and no functions, and nothing
+//! in it may be said to work. Code arrives with the phase that first needs it
+//! (`docs/ROADMAP.md`).
+//!
+//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
+//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
+
+#![forbid(unsafe_code)]
diff --git a/crates/phys_dynamics/Cargo.toml b/crates/phys_dynamics/Cargo.toml
new file mode 100644
index 0000000..410b0b4
--- /dev/null
+++ b/crates/phys_dynamics/Cargo.toml
@@ -0,0 +1,19 @@
+[package]
+name = "phys_dynamics"
+description = "Bodies, the solver, joints, islands and sleeping. Empty scaffold."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
+# is declared and not used. Each one is added with the first code that needs it.
+# docs/spec/ARCHITECTURE.md section 1 allows: phys_math, phys_collision.
+[dependencies]
+
+# Clippy refuses `#[cfg(not(test))]` in this core crate: the code that the tests run is the
+# code that ships (CLAUDE.md, "Never" 8 and 15; docs/spec/ACCEPTANCE.md section 7;
+# docs/DECISIONS.md D-030). The gate's Clippy command runs with `-D warnings`, so a use of it
+# turns the gate RED. The lint does not see a `#[cfg(test)]` item outside a test module.
+[lints.clippy]
+cfg_not_test = "deny"
diff --git a/crates/phys_dynamics/clippy.toml b/crates/phys_dynamics/clippy.toml
new file mode 100644
index 0000000..91c048d
--- /dev/null
+++ b/crates/phys_dynamics/clippy.toml
@@ -0,0 +1,91 @@
+# Copy this file, unchanged, to every core crate as clippy.toml.
+# The gate fails if a copy is missing or different.
+disallowed-types = [
+  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::hash::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::collections::hash_map::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::hash::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "std::collections::hash_map::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "hashbrown::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::DefaultHashBuilder", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::time::Instant", reason = "simulation must not read the clock" },
+  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
+]
+disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+]
diff --git a/crates/phys_dynamics/src/lib.rs b/crates/phys_dynamics/src/lib.rs
new file mode 100644
index 0000000..acc1ca5
--- /dev/null
+++ b/crates/phys_dynamics/src/lib.rs
@@ -0,0 +1,11 @@
+//! `phys_dynamics`: bodies, the solver, joints, islands and sleeping
+//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
+//!
+//! **Phase 2 scaffold. This crate is empty.** It has no types and no functions, and nothing
+//! in it may be said to work. Code arrives with the phase that first needs it
+//! (`docs/ROADMAP.md`).
+//!
+//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
+//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
+
+#![forbid(unsafe_code)]
diff --git a/crates/phys_ffi/Cargo.toml b/crates/phys_ffi/Cargo.toml
new file mode 100644
index 0000000..7719f63
--- /dev/null
+++ b/crates/phys_ffi/Cargo.toml
@@ -0,0 +1,16 @@
+[package]
+name = "phys_ffi"
+description = "The C ABI of the engine. Empty scaffold: it exports nothing."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# cdylib: the C library that Unity loads. rlib: so that the acceptance tests can link it.
+[lib]
+crate-type = ["cdylib", "rlib"]
+
+# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
+# is declared and not used. Each one is added with the first code that needs it.
+# docs/spec/ARCHITECTURE.md section 1 allows: phys_world, phys_toolkit.
+[dependencies]
diff --git a/crates/phys_ffi/src/lib.rs b/crates/phys_ffi/src/lib.rs
new file mode 100644
index 0000000..e6db8ed
--- /dev/null
+++ b/crates/phys_ffi/src/lib.rs
@@ -0,0 +1,8 @@
+//! `phys_ffi`: the C ABI of the engine (`docs/BRIEF.md` section 12, `docs/spec/FFI.md`).
+//!
+//! **Phase 2 scaffold. This crate is empty.** The library it builds exports no symbol, so
+//! there is nothing yet for Unity or any other host to call.
+//!
+//! Not a core crate. A C ABI needs `unsafe` code for raw pointers
+//! (`docs/spec/ARCHITECTURE.md` section 1), so this crate does not forbid it and has no copy
+//! of the core lint list.
diff --git a/crates/phys_math/Cargo.toml b/crates/phys_math/Cargo.toml
new file mode 100644
index 0000000..422be0b
--- /dev/null
+++ b/crates/phys_math/Cargo.toml
@@ -0,0 +1,18 @@
+[package]
+name = "phys_math"
+description = "Vectors, quaternions, matrices, AABB, mass properties and the deterministic math module. Empty scaffold."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# No dependencies, now or later: phys_math is the bottom of the dependency order
+# (docs/spec/ARCHITECTURE.md section 1).
+[dependencies]
+
+# Clippy refuses `#[cfg(not(test))]` in this core crate: the code that the tests run is the
+# code that ships (CLAUDE.md, "Never" 8 and 15; docs/spec/ACCEPTANCE.md section 7;
+# docs/DECISIONS.md D-030). The gate's Clippy command runs with `-D warnings`, so a use of it
+# turns the gate RED. The lint does not see a `#[cfg(test)]` item outside a test module.
+[lints.clippy]
+cfg_not_test = "deny"
diff --git a/crates/phys_math/clippy.toml b/crates/phys_math/clippy.toml
new file mode 100644
index 0000000..91c048d
--- /dev/null
+++ b/crates/phys_math/clippy.toml
@@ -0,0 +1,91 @@
+# Copy this file, unchanged, to every core crate as clippy.toml.
+# The gate fails if a copy is missing or different.
+disallowed-types = [
+  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::hash::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::collections::hash_map::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::hash::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "std::collections::hash_map::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "hashbrown::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::DefaultHashBuilder", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::time::Instant", reason = "simulation must not read the clock" },
+  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
+]
+disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+]
diff --git a/crates/phys_math/src/lib.rs b/crates/phys_math/src/lib.rs
new file mode 100644
index 0000000..89e3626
--- /dev/null
+++ b/crates/phys_math/src/lib.rs
@@ -0,0 +1,11 @@
+//! `phys_math`: vectors, quaternions, matrices, AABB, mass properties and the deterministic
+//! math module (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
+//!
+//! **Phase 2 scaffold. This crate is empty.** It has no types and no functions, and nothing
+//! in it may be said to work. Code arrives with the phase that first needs it
+//! (`docs/ROADMAP.md`).
+//!
+//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
+//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
+
+#![forbid(unsafe_code)]
diff --git a/crates/phys_toolkit/Cargo.toml b/crates/phys_toolkit/Cargo.toml
new file mode 100644
index 0000000..22ecfda
--- /dev/null
+++ b/crates/phys_toolkit/Cargo.toml
@@ -0,0 +1,19 @@
+[package]
+name = "phys_toolkit"
+description = "Grab, carry, rope, ragdoll and character helpers for co-op games. Empty scaffold."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
+# is declared and not used. Each one is added with the first code that needs it.
+# docs/spec/ARCHITECTURE.md section 1 allows: phys_world, and only its public API.
+[dependencies]
+
+# Clippy refuses `#[cfg(not(test))]` in this core crate: the code that the tests run is the
+# code that ships (CLAUDE.md, "Never" 8 and 15; docs/spec/ACCEPTANCE.md section 7;
+# docs/DECISIONS.md D-030). The gate's Clippy command runs with `-D warnings`, so a use of it
+# turns the gate RED. The lint does not see a `#[cfg(test)]` item outside a test module.
+[lints.clippy]
+cfg_not_test = "deny"
diff --git a/crates/phys_toolkit/clippy.toml b/crates/phys_toolkit/clippy.toml
new file mode 100644
index 0000000..91c048d
--- /dev/null
+++ b/crates/phys_toolkit/clippy.toml
@@ -0,0 +1,91 @@
+# Copy this file, unchanged, to every core crate as clippy.toml.
+# The gate fails if a copy is missing or different.
+disallowed-types = [
+  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::hash::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::collections::hash_map::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::hash::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "std::collections::hash_map::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "hashbrown::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::DefaultHashBuilder", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::time::Instant", reason = "simulation must not read the clock" },
+  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
+]
+disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+]
diff --git a/crates/phys_toolkit/src/lib.rs b/crates/phys_toolkit/src/lib.rs
new file mode 100644
index 0000000..a50ad79
--- /dev/null
+++ b/crates/phys_toolkit/src/lib.rs
@@ -0,0 +1,14 @@
+//! `phys_toolkit`: grab, carry, rope, ragdoll and character helpers for co-op games
+//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` sections 1 and 1.1).
+//!
+//! **Phase 2 scaffold. This crate is empty.** It has no types and no functions, and nothing
+//! in it may be said to work. Code arrives with the phase that first needs it
+//! (`docs/ROADMAP.md`).
+//!
+//! When it has code, it may depend on `phys_world` only, and may use only that crate's
+//! public API (`docs/spec/ARCHITECTURE.md` section 1.1).
+//!
+//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
+//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
+
+#![forbid(unsafe_code)]
diff --git a/crates/phys_wasm/Cargo.toml b/crates/phys_wasm/Cargo.toml
new file mode 100644
index 0000000..cf07a02
--- /dev/null
+++ b/crates/phys_wasm/Cargo.toml
@@ -0,0 +1,16 @@
+[package]
+name = "phys_wasm"
+description = "Browser bindings of the engine. Empty scaffold: it exports nothing."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# cdylib: so that a wasm32 build produces a .wasm module. rlib: for native builds and tests.
+[lib]
+crate-type = ["cdylib", "rlib"]
+
+# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
+# is declared and not used. Each one is added with the first code that needs it.
+# docs/spec/ARCHITECTURE.md section 1 allows: phys_world, phys_toolkit.
+[dependencies]
diff --git a/crates/phys_wasm/src/lib.rs b/crates/phys_wasm/src/lib.rs
new file mode 100644
index 0000000..61f61df
--- /dev/null
+++ b/crates/phys_wasm/src/lib.rs
@@ -0,0 +1,8 @@
+//! `phys_wasm`: browser bindings of the engine (`docs/BRIEF.md` section 12).
+//!
+//! **Phase 2 scaffold. This crate is empty.** A wasm32 build of it produces a module with
+//! no exports of its own. That build shows only that the workspace compiles for
+//! `wasm32-unknown-unknown`. It does not show that anything runs in a browser.
+//!
+//! Not a core crate. Browser limits never weaken the core or the C ABI
+//! (`docs/BRIEF.md` section 10, rule 12).
diff --git a/crates/phys_world/Cargo.toml b/crates/phys_world/Cargo.toml
new file mode 100644
index 0000000..40f05ce
--- /dev/null
+++ b/crates/phys_world/Cargo.toml
@@ -0,0 +1,19 @@
+[package]
+name = "phys_world"
+description = "The public API: world, fixed step, events, snapshots and the state hash. Empty scaffold."
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish.workspace = true
+
+# No dependencies yet: an empty crate uses none, and Cargo warns about a dependency that
+# is declared and not used. Each one is added with the first code that needs it.
+# docs/spec/ARCHITECTURE.md section 1 allows: phys_math, phys_collision, phys_dynamics.
+[dependencies]
+
+# Clippy refuses `#[cfg(not(test))]` in this core crate: the code that the tests run is the
+# code that ships (CLAUDE.md, "Never" 8 and 15; docs/spec/ACCEPTANCE.md section 7;
+# docs/DECISIONS.md D-030). The gate's Clippy command runs with `-D warnings`, so a use of it
+# turns the gate RED. The lint does not see a `#[cfg(test)]` item outside a test module.
+[lints.clippy]
+cfg_not_test = "deny"
diff --git a/crates/phys_world/clippy.toml b/crates/phys_world/clippy.toml
new file mode 100644
index 0000000..91c048d
--- /dev/null
+++ b/crates/phys_world/clippy.toml
@@ -0,0 +1,91 @@
+# Copy this file, unchanged, to every core crate as clippy.toml.
+# The gate fails if a copy is missing or different.
+disallowed-types = [
+  { path = "std::collections::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::collections::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "std::hash::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::collections::hash_map::RandomState", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::hash::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "std::collections::hash_map::DefaultHasher", reason = "its algorithm is not specified and may change with the Rust version; use the hash that docs/spec/DETERMINISM.md defines" },
+  { path = "hashbrown::HashMap", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::HashSet", reason = "iteration order is not deterministic; use an ordered or index-based structure" },
+  { path = "hashbrown::DefaultHashBuilder", reason = "seeds a hasher differently in every run, so a hash table's order changes from run to run; use an ordered or index-based structure" },
+  { path = "std::time::Instant", reason = "simulation must not read the clock" },
+  { path = "std::time::SystemTime", reason = "simulation must not read the clock" },
+]
+disallowed-methods = [
+  { path = "f32::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f32::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f32::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+  { path = "f64::powi", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::powf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::log10", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::abs_sub", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cbrt", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::hypot", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asin", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atan2", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sin_cos", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::exp_m1", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_1p", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::sinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::cosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::tanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::asinh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::acosh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::atanh", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::ln_gamma", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erf", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::erfc", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_degrees", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::to_radians", reason = "route math through the deterministic math module in phys_math" },
+  { path = "f64::min", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::max", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::clamp", reason = "may return either +0.0 or -0.0; use the fixed-rule version in phys_math" },
+  { path = "f64::mul_add", reason = "gives a different result from a separate multiply and add; the core uses one form only" },
+]
diff --git a/crates/phys_world/src/lib.rs b/crates/phys_world/src/lib.rs
new file mode 100644
index 0000000..408615c
--- /dev/null
+++ b/crates/phys_world/src/lib.rs
@@ -0,0 +1,11 @@
+//! `phys_world`: the public API, the fixed step, events, snapshots and the state hash
+//! (`docs/BRIEF.md` section 12, `docs/spec/ARCHITECTURE.md` section 1).
+//!
+//! **Phase 2 scaffold. This crate is empty.** It has no types and no functions, and nothing
+//! in it may be said to work. There is no `World` and no `World::step()` yet. Code arrives
+//! with the phase that first needs it (`docs/ROADMAP.md`).
+//!
+//! Core crate: it forbids `unsafe` code, and the `clippy.toml` next to its `Cargo.toml` is an
+//! unchanged copy of `tools/gate/core-clippy.toml`. The gate checks both.
+
+#![forbid(unsafe_code)]
diff --git a/docs/DECISIONS.md b/docs/DECISIONS.md
index e3aa0b8..59cf2a4 100644
--- a/docs/DECISIONS.md
+++ b/docs/DECISIONS.md
@@ -187,6 +187,8 @@ Newest last. A decision is final only when "Approved" has a date.
   - **Path A** (this project's own engine) or **Path B** (build on Box3D or Rapier) is decided
     by the user after the BC-32 results.
   - The user's priorities are in D-006.
+  - **Decided on 2026-12-08: Path A** (D-031, point 1), after the BC-32 results (D-028).
+    This line was added in the Phase 2 wrap-up run; the text above it is unchanged.
 - Notes at approval. These are Claude Code's reading on 2026-12-02. They are not part of what
   the user accepted, and the user has not confirmed them:
   - Until that decision the work follows Path A: "from scratch" is a requirement, and the next
@@ -421,6 +423,20 @@ is about the lab, not the engine.**
   not touch the file.
   - NOT TESTED: whether Clippy accepts the list. Rust is not installed on this PC.
   - Still to do: the 8 deferred entries, when the toolchain is pinned in Phase 2 (below).
+- **Phase 2 result (build run, part A, 2026-12-08; the evidence is in D-025, point e).**
+  Tested with the pinned toolchain, Rust 1.100.1 and Clippy 0.1.100:
+  - The 66 locked entries and the 4 banned types all work: each was used once in a core
+    crate of a throwaway copy, and Clippy refused all 70. "NOT TESTED" above is closed.
+  - Clippy accepts the 8 deferred entries with no error and no warning, without
+    `allow-invalid`. By the user's order of 2026-12-08 they are therefore in
+    `docs/phases/phase-02/P02-locked-files.patch`. **Applied by the user on 2026-12-08**
+    (commit 709545e): the locked list has 74 methods, and the five copies in the core
+    crates are identical to it.
+  - The INFERENCE above is tested: the pinned stable compiler refuses a call of any of
+    the four methods (error E0658).
+  - New: Clippy does not report an `f32::` or `f64::` path that does not exist. A misspelt
+    entry in this list would be accepted in silence. Only a test that calls each entry
+    shows that the list works.
 - What would make us change it: Phase 2 finds that Clippy rejects an entry; or the solver needs
   one of these methods and no deterministic replacement can be written.
 - Approved by user: yes. The list on 2026-12-01 ("Accept the clippy ban list"). On 2026-12-02:
@@ -2115,6 +2131,839 @@ is about the lab, not the engine.**
 - Approved by user: yes, 2026-12-05 (the user's own decision; recorded in the approval
   run).
 
+### D-025: Housekeeping from the Phase 1 approval, the toolchain pin and the 8 deferred lint entries (the user's decisions of 2026-12-08; Phase 2 build run, part A)
+- Phase: 2 (build run, part A; 2026-12-08). The order is the user's of that day. Points a
+  to d are its item 0 ("record as D-025"). Point e is its items 1 and 3, recorded here
+  because the order says so for the lint entries and because the pin belongs with them.
+- Decision (the user's; words in quotation marks are the user's):
+  - **a. "BC-37 accepted".** `CLAUDE.md` line 4, "The user must be able to explain every
+    part of it.", goes (the requirement itself was dropped on 2026-12-02, D-008). "Write
+    the exact CLAUDE.md change as docs/phases/phase-02/P02-locked-files.patch for me to
+    apply by hand (CLAUDE.md is locked). Do not edit CLAUDE.md." The patch is written; its
+    first block removes that one line. **Not applied.** The run did not edit CLAUDE.md.
+  - **b. "BC-25 and BC-17: mark 'decided' in docs/research/BRIEF_CHANGES.md, citing D-010
+    and D-013."** Done: BC-25 is decided by D-010, against that item's own proposal (a
+    full pair or contact buffer refuses the step; nothing is dropped). BC-17 is decided by
+    D-013, which takes the split it proposes (two snapshot formats). The brief's text is
+    not changed for either; the order names no brief change.
+  - **c. "Known-limits table in STATUS.md: give each of the six rows that have no settling
+    phase the phase that will settle it, with one line why."** The six rows and a phase
+    for each are chosen (table below). **Which six rows, and which phase for each, is the
+    run's choice under this order.** The user has not seen the choices yet.
+    **NOT DONE: the table in `docs/STATUS.md` does not have them yet.** The run stopped on
+    a guard block before that edit (`docs/phases/phase-02/NOTES.md`, BLOCKED 1). Until the
+    run is continued, this entry is the only place where the six phases are written.
+  - **d. "D-024's gap: keep my wording and the more precise note under it."** D-024 is
+    unchanged, word for word. This answers question 2 of the approval run's report: the
+    gap stays as the user worded it, and the note on what the review files say stays under
+    it. Row K11 of the table in `docs/STATUS.md` is unchanged too.
+  - **e. The toolchain and the lint list.** "Pin the current stable toolchain in
+    rust-toolchain.toml (exact version, components rustfmt and clippy, target
+    wasm32-unknown-unknown)." Pinned: **1.100.1** (`rustc 1.100.1 (20ddd0171 2026-11-25)`,
+    host `x86_64-pc-windows-msvc`; `rustup check` on 2026-12-08: "up to date"). And for
+    the 8 deferred lint entries of D-004: "with the pinned toolchain, test in a throwaway
+    copy whether clippy accepts them in disallowed-methods without error or warning. If it
+    does, add them to the same patch file (P02-locked-files.patch) for
+    tools/gate/core-clippy.toml". **It does.** They are the second block of the patch.
+    **Not applied.** The five copies `crates/*/clippy.toml` are identical to the locked
+    list with 66 entries, as ordered ("I will apply the patch and you copy again in
+    part B").
+- The six rows of point c. "Settles" means what the table in `docs/STATUS.md` says: the
+  user decides it there, and this file records it.
+
+  | Row | The limit, in short | Phase that settles it | Why |
+  |---|---|---|---|
+  | K4 | KT-2's settle check misses any movement that ends before tick 60 | **Phase 2** (G2.7) | KT-2's verdict is used for one decision: Path A or Path B, after G2.7. That is where a pass that hides an early slide, lean or sink would mislead. G2.7 reports, next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (a measurement; not judged), and the user decides with that in view. For this engine, how deep a stack rests is judged in Phase 9 (AT-09-01) |
+  | K5 | KT-2's 10-cube margins are one model's, and near the speed limit with contacts at 60 Hz | **Phase 8** | The prototypes of gate G8.1 are the first running code of this engine's contacts, and scene 1 of the solver comparison is this stack. They replace the model's margins with measured ones, and G8.1 fixes the contact frequency the margins depend on. Phase 2 (G2.7) shows the same run on outside engines first |
+  | K13 | A swept ball reports an impact speed above the ideal fall's | **Phase 13** | AT-13-07 is judged at the Phase 13 gate (G13.7), against the derived bound. There the engine either stays inside the bound, or the user decides on the fix that needs new snapshot state. Phase 10 builds the sweep and shows the number first |
+  | K14 | Soft contacts rest a few millimetres deep; three limits leave little room | **Phase 8** | The depth follows from the contact softness by `MATH.md` 8.3, and the solver comparison of G8.1 decides the softness (row K10). The three margins are settled there, computed for each candidate softness. The gates of Phases 9, 12 and 14 then judge AT-09-01, AT-12-02 and KT-3 part D as written |
+  | K15 | The model script's audit for checks that cannot fail: the count does not match review 4's | **Phase 3** | The Phase 3 plan run writes the first oracles of the acceptance tests. They are written anew from the formulas (`ACCEPTANCE.md` section 7), so they check the numbers of the script's sections A to D a second time. If an oracle disagrees with a number the script passed, that is the evidence for a second audit, and the user decides there |
+  | K16 | Five smaller gaps in tests | **Phases 7, 8, 10 and 13**: the plan run of each gap's own phase | Each gap belongs to one test. AT-07-05's largest mesh: Phase 7. AT-08-06's ratio rule at one substep, and a snapshot restored between the two ticks in which a point turns kinetic (the slip flag is Phase 8 state, and gate item E4 wants the restore test to cover it): Phase 8. A body that is turned and pushed by a kinematic plate (AT-10-08's scene): Phase 10. AT-13-09's one kind of pull: Phase 13. The plan run names the gap in its PLAN.md before the user locks that phase's tests. A new case changes the locked `ACCEPTANCE.md`, so it is the user's decision |
+
+  The table in `docs/STATUS.md` names no settling phase for exactly these six: K4 ("None"),
+  K5 ("No decision names one"), K13 ("None planned"), K14 (it names the gates that run the
+  tests, not a phase that settles the limit), K15 ("None") and K16 ("No phase is named").
+  The approval run's report counted six without listing them (its question 6).
+  **Two of the choices ask something of a later run, and so need the user's yes:** for K4,
+  one more number in the G2.7 report; for K16, one paragraph in four plan runs.
+- Options considered:
+  - Point a: BC-37 as proposed (the sentence goes) or the alternative that BC-36 named for
+    the brief ("documented well enough for an independent review"). The user accepted
+    BC-37 as written.
+  - Point c, K4: Phase 9 or Phase 14, where this engine runs the same scene. Not chosen:
+    by then the Path A or B decision that KT-2 feeds has been made. K13: Phase 10, where
+    the sweep is built. Not chosen: the test that judges the number is a Phase 13 test,
+    and Phase 10 has no gate item for it. K15: "none", as before. Not chosen: the order
+    asks for a phase.
+  - Point e, the entries: add them with an `allow-invalid` field; leave them deferred. Not
+    needed and not chosen: Clippy accepts them as they are, and the user's rule for that
+    case is to add them.
+- Why: the user's order. For point c the reasons are in the table.
+- Evidence (all of 2026-12-08; the real output is in `docs/phases/phase-02/NOTES.md`):
+  - Point a and the entries of point e: `git apply --check` of the patch passes on a
+    throwaway clone of commit fd8a4fb. Applied there, CLAUDE.md loses one line and the
+    lint list gains 8. The header of the patch has the hashes the two files will have.
+  - Point e, VERIFIED with the pinned toolchain, in throwaway copies outside the project:
+    1. With the 8 entries in the list of all five core crates, Clippy 0.1.100 passes on
+       the seven crates with no error and no warning.
+    2. **That alone shows little.** Clippy also accepts an entry for a method that does
+       not exist (`f32::no_such_method`): no error, no warning. It reports a path that
+       does not exist only when the path starts with a crate name
+       (`std::f32::no_such_function` gave a warning, and even then exit code 0). So a
+       misspelt name in this list would never be reported.
+    3. The pinned stable compiler refuses a call of any of the four methods: error E0658,
+       the library features `float_gamma` and `float_erf` are unstable. D-004 had this as
+       INFERENCE; it is tested now. No core code can call them today.
+    4. Where unstable features are switched on by force (`RUSTC_BOOTSTRAP=1` and two
+       feature gates; a demonstration, not a supported build), Clippy refuses all 8 calls
+       because of these entries.
+    5. The 66 entries that are locked today, and the 4 banned types, all work: each of
+       the 70 was used once in a core crate and Clippy refused all 70. D-004 said "NOT
+       TESTED: whether Clippy accepts the list"; that is closed.
+    6. The Rust documentation installed with 1.100.1 marks 33 methods of `f32` and 33 of
+       `f64` with "Unspecified precision". 29 of each are in the locked list; the other 4
+       of each are these 8. No further method carries the mark.
+  - NOT TESTED: the list under the full command `cargo clippy --workspace --all-targets`.
+    On this PC that command cannot finish: no MSVC linker is installed, and the build
+    scripts of proptest's dependencies need one (BLOCKED in NOTES.md). The seven crates
+    were linted with `--workspace --exclude phys_acceptance`.
+- What would make us change it: the user, for any phase of point c; a later toolchain that
+  makes one of the four methods stable (the entries then start to matter, and the pin's
+  change is the moment to run the test of item 5 again for the whole list); a Clippy
+  version that starts to reject a path of the list.
+- **Added in the continuation of part A (2026-12-08, the same day, on the user's second
+  order). What changed since the text above was written. Where it says "Not applied",
+  "NOT DONE", "NOT TESTED" or "not yet", it is the record of the first half of the run.**
+  - **Points a and e: the patch is applied.** The user applied
+    `docs/phases/phase-02/P02-locked-files.patch` and locked (commit 709545e, "P02
+    locked-file changes: BC-37 and 8 lint entries"). CLAUDE.md and
+    `tools/gate/core-clippy.toml` have the two hashes the patch's header predicted
+    (`2b631580…339a1` and `e292579f…ecdf`). The locked list has 74 methods.
+  - **Point c: accepted.** The user's words: "The D-025 phase assignments are accepted as
+    you wrote them." The six rows of the table in `docs/STATUS.md` now name these phases.
+    The two that ask something of a later run are therefore ordered: G2.7's report gives,
+    next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (K4);
+    and the plan runs of Phases 7, 8, 10 and 13 name their test gap in PLAN.md (K16).
+  - **The five copies of the lint list.** The user's lock of 709545e recorded the five
+    files `crates/<name>/clippy.toml` with the old list (66 methods), so they were locked,
+    and the run could not copy as ordered. The user then gave the copy command itself
+    (`for %c in (...) do copy /Y tools\gate\core-clippy.toml crates\%c\clippy.toml`), and
+    the run executed it as typed. The six files are byte-identical (`e292579f…ecdf`).
+    **The lock still holds the old hashes of the five copies**, so `gate.py check` is RED
+    with "Locked files were modified" for exactly these five until the user locks again.
+  - **The test that was missing is done.** The MSVC linker is installed (the user,
+    2026-12-08). With the list of 74 methods in all five core crates,
+    `cargo clippy --workspace --all-targets -- -D warnings` passes on the whole workspace,
+    `phys_acceptance` and proptest included: exit code 0, no warning. A HashMap in a core
+    crate of a throwaway copy fails that same command (exit code 101), in each of the
+    five core crates. The list that the 78-of-78 test of item 4 used is byte-identical to
+    the list that is locked now.
+- Approved by user: points a, b, d and e are the user's own decisions of 2026-12-08.
+  Point c: **yes, 2026-12-08** (the user's second order of that day: "accepted as you
+  wrote them").
+
+### D-026: Scaffold choices of Phase 2, part A (proposed)
+- Phase: 2 (build run, part A; 2026-12-08). Prompt 2 of `docs/prompts/PROMPTS.md` and
+  BRIEF section 12 fix what is created. This entry lists what they leave open and what
+  the run chose.
+- Decision (proposed):
+  1. **Edition 2024 and resolver "3"** for every package. These are what `cargo new`
+     writes with the pinned Cargo 1.100.1.
+  2. **Version 0.0.0 and `publish = false`** for every package. **No `license` field:**
+     the engine's license is [PROPOSED] in BRIEF section 11 and "not chosen yet" in
+     README.md. Writing it into the manifests would decide it by the back door.
+  3. **The seven crates declare no dependencies on each other yet.** Cargo 1.100.1 has a
+     lint that is on by default, `cargo::unused_dependencies`: it warns about a dependency
+     that a crate declares and does not use, and an empty crate uses none. The direction
+     that `ARCHITECTURE.md` section 1 allows is written as a comment in each `Cargo.toml`.
+     Each dependency is added with the first code that needs it.
+  4. **`phys_ffi` builds a `cdylib` and an `rlib`** (Prompt 2, step 1). **`phys_wasm` too:**
+     with `cdylib`, a wasm32 build produces a `.wasm` module, so the build of gate G2.5
+     shows more than a type check.
+  5. **`phys_ffi` and `phys_wasm` do not forbid `unsafe` code and have no copy of the lint
+     list.** They are not core crates (BRIEF section 12), and a C ABI needs raw pointers
+     (`ARCHITECTURE.md` section 1). Tested: a HashMap in `phys_ffi` passes lint.
+  6. **`acceptance/Cargo.toml` states its own version, edition and `publish`,** and does
+     not inherit them from the workspace: it is a locked file, and a locked file should
+     not take its meaning from a file that is not locked.
+  7. **`proptest = "=1.12.0"`, with its default features.** An exact version, so that no
+     cargo command can move it without an edit of the locked manifest. Default features,
+     because the manifest is meant not to change again and the defaults include running a
+     case in a child process with a time limit. It is a dev-dependency of the acceptance
+     package only. `Cargo.lock` holds 50 third-party packages because of it; 25 are built
+     on Windows and macOS and 26 on Linux; none is part of an engine crate. Every one has
+     a license field that offers MIT or Apache-2.0 (the list is in NOTES.md).
+  8. **`rust-toolchain.toml` uses `profile = "minimal"`** with the two components and the
+     target the user named. The local documentation is left out, which CI does not need.
+  9. **CI is one job per system** (Windows, Linux, macOS), with the cargo commands of
+     `tools/gate/gate.json` word for word, the tests in release as well (gate item E2),
+     the wasm32 build and the gate's self-test. The two GitHub actions are pinned to full
+     commit hashes (`actions/checkout` v7.0.1, `actions/setup-python` v7.1.0), and Python
+     to 3.15, the series this PC runs.
+  10. **No folder that nothing needs yet:** no `acceptance/tests/`, no `tools/comparison/`,
+      no `apps/`, no `integrations/`. The workspace's `exclude` line names
+      `tools/comparison` already.
+- Options considered:
+  - Item 3: declare the dependencies now and switch the lint off for them. Rejected: it
+    turns a warning off to keep a line that does nothing. Declare them and live with seven
+    warnings on every cargo command: rejected, a build that always warns hides new warnings.
+  - Item 2: `license = "MIT OR Apache-2.0"` now. Rejected: not decided.
+  - Item 7: a caret version (`"1.12"`), where `Cargo.lock` alone holds the version.
+    Rejected: `Cargo.lock` is not a protected file. `default-features = false` with `std`
+    only: fewer packages, and no child process or time limit for a test that hangs.
+    Possible; the user's to say before the file is locked.
+  - Item 9: one job that runs `gate.py check`. Not chosen: Prompt 2 lists the steps, and
+    the check needs a phase number that would have to change in a locked file every phase.
+- Why: each item keeps the scaffold empty and honest, or keeps a locked file from
+  depending on an unlocked one.
+- Evidence: `docs/phases/phase-02/NOTES.md` (the commands and their output). VERIFIED on
+  2026-12-08: `cargo new` writes edition 2024; `cargo info proptest` gives 1.12.0, MIT OR
+  Apache-2.0, rust-version 1.88; the two action hashes are what `git ls-remote --tags`
+  returned for those tags. UNVERIFIED: that the workflow file runs. It has never run:
+  the project has no git remote. I did not read the release notes of the two actions.
+- **Not done, and it is in the locked spec:** `ACCEPTANCE.md` section 7 says "no
+  `cfg(test)` in core crates outside unit-test modules (lint in Phase 2)". Prompt 2 has no
+  step for it, and this run did not add one. Tested in a throwaway copy: as the scaffold
+  stands, a core crate with one function under `#[cfg(not(test))]` and another of the same
+  name under `#[cfg(test)]` passes Clippy; with the Clippy lint `cfg_not_test` set to
+  deny in that crate's `Cargo.toml`, it fails. The gate's own marker looks for
+  `cfg!(test)` only, and only warns. Question in NOTES.md.
+- What would make us change it: the user; a later Cargo that drops the lint of item 3; a
+  test that needs a proptest feature the choice of item 7 lacks.
+- Added in the continuation of part A (2026-12-08):
+  - The user locked `rust-toolchain.toml`, `acceptance/Cargo.toml`, `acceptance/src/lib.rs`
+    and `.github/workflows/ci.yml` as this entry describes them (commit 709545e). **The
+    lock is not written down here as a yes to this entry:** the user has not answered it,
+    and items 2, 7 and 9 are questions in NOTES.md. Changing the proptest features
+    (item 7) or the CI file (item 9) now means a change of a locked file.
+  - With the MSVC linker installed, proptest 1.12.0 with its default features compiles on
+    this PC, and the whole workspace passes lint and tests, in debug and in release.
+- Approved by user: **yes, 2026-12-08** (the order for part B of the Phase 2 build run:
+  "D-026 approved"). Item 2's "no `license` field" is replaced the same day by D-027,
+  point 2. Items 7 and 9 stand as written (D-027, point 4). Until that order this line
+  read "not yet".
+
+### D-027: The user's decisions that open part B of Phase 2: D-026, the licence, the Phase 1 text-check script, proptest's features and the hook's form (2026-12-08)
+- Phase: 2 (build run, part B; 2026-12-08). The order is the user's of that day ("Decisions
+  to record as D-027 (2026-12-08)"). Words in quotation marks are the user's.
+- Decision:
+  1. **"D-026 approved."** D-026's approval line says so now.
+  2. **"Licence MIT OR Apache-2.0 (set it in every Cargo.toml and add both licence
+     files)."** This decides what BRIEF section 11 has as [PROPOSED] and replaces D-026,
+     item 2 ("no `license` field"). Carried out:
+     - `license = "MIT OR Apache-2.0"` is in the root `Cargo.toml` under
+       `[workspace.package]`, and each of the seven crates under `crates/` has
+       `license.workspace = true`, next to its version and edition.
+     - **`acceptance/Cargo.toml` does not have it yet.** That file is locked, and the run
+       did not touch it. The line is block 3 of `docs/phases/phase-02/P02-guard.patch`,
+       for the user to apply. Written out there and not inherited, as D-026 item 6 wants.
+     - `LICENSE-APACHE` is the Apache License 2.0 text, an unchanged copy of the file of
+       that name in the crate `proptest` 1.12.0 as cargo downloaded it (201 lines, sha256
+       `a60eea81…`; the crates `bitflags` 2.13.2 and `fastrand` 2.5.0 carry the same
+       bytes). `LICENSE-MIT` is the MIT text of the same crate with the copyright line
+       replaced.
+     - **Chosen by me, for the user to correct:** the copyright line of `LICENSE-MIT`
+       reads "Copyright (c) 2026 The physics-engine contributors". The order names no
+       holder, and the engine has no name yet. A person's name there is the user's to
+       write.
+     - `README.md`, "License", says MIT OR Apache-2.0 and names the two files.
+     - The manifests of `tools/comparison` carry the same field. That folder never ships
+       (BRIEF section 11).
+     - **Not changed: `docs/BRIEF.md`** (locked). Sections 11 and 12 still mark the
+       licence and the two files [PROPOSED]. `docs/research/BRIEF_CHANGES.md` has it as
+       BC-38; no patch is written for it, because the order names none.
+  3. **"Phase 1 text-check script retired (keep the file, say so in STATUS.md)."**
+     `docs/phases/phase-01/check_spec_docs.py` stays in the project, unedited, with its
+     saved outputs. No run executes it any more, and no run adapts it. It pinned the
+     documents as Phase 1 left them; since Phase 2 it stops with an error (D-026's notes;
+     `docs/STATUS.md`). It was never a gate item. The model script
+     `docs/spec/check_spec_math.py` is **not** retired: part B uses its models.
+  4. **"Proptest features and hook exec form: your choice, recorded."** Both choices are
+     mine:
+     - **proptest keeps its default features** (D-026, item 7, unchanged). Why: the
+       defaults bring the child process and the time limit for a case that hangs, which
+       a physics test can do (a solver loop that does not end). The cost is packages that
+       are built for the acceptance package only and are no part of an engine crate. And
+       `acceptance/Cargo.toml` is locked: leaving it as it is needs no change of a locked
+       file. What stays open is the seed (D-026's note for Phase 3): the Phase 3 plan run
+       says how proptest is seeded and where it keeps failing cases.
+     - **The guard hook keeps the shell form** in `.claude/settings.json` (D-026's
+       evidence, "Step 6", point a). Why: it works on this PC; with `onFailure: "block"`
+       it fails closed if it ever does not start; and the exec form would change a file
+       that only the user edits, for no change in what the guard does. I have not run the
+       exec form, so I cannot say it works here. What would change the choice: Git Bash
+       removed from this PC (the shell form then runs in PowerShell, where the path
+       variable does not expand, and every matched tool call is blocked until the form is
+       changed).
+- Options considered: point 2, each manifest with the field written out (not taken: the
+  seven crates already inherit version and edition from the workspace, and one line then
+  decides all seven); point 4, `default-features = false` with `std` for proptest, and the
+  exec form for the hook (both in D-026).
+- Why: the user's order. For point 4 the reasons are with each choice.
+- Evidence: `cargo metadata` after the change gives "MIT OR Apache-2.0" for the seven
+  crates and no licence for `phys_acceptance` (the locked manifest);
+  `docs/phases/phase-02/NOTES.md`.
+- What would make us change it: the user.
+- Approved by user: points 1 to 3 are the user's own decisions of 2026-12-08. Point 4
+  and the copyright line of point 2 are choices the order left to the run: **not yet**
+  seen by the user.
+  Added in the wrap-up run (2026-12-08): the user set the copyright line the same day
+  (D-031, point 3), and applied block 3 of the patch, so `acceptance/Cargo.toml` has the
+  licence field (commit b974d15). The two choices of point 4 stand as recorded: the order
+  left them to the run ("your choice, recorded").
+
+### D-028: G2.7 results: the kill tests KT-2 and KT-3 on Rapier, Jolt Physics and Box3D (recorded 2026-12-08; Path A or Path B is NOT decided here)
+- Phase: 2 (build run, part B; 2026-12-08). The order's item 3 ("G2.7"). Gate item G2.7 of
+  `docs/ROADMAP.md`; the tests are `docs/spec/ACCEPTANCE.md` section 2 as locked (D-015,
+  D-022, D-023, D-025). No number and no rule of them was changed.
+- **What this entry is.** A record of measured results, with this engine's expected result
+  from the Phase 1 models next to them. It decides nothing. Path A against Path B is the
+  user's decision (D-001); what the results mean for each path is listed at the end and in
+  `docs/phases/phase-02/G2.7-RESULTS.md`, section 9.
+- What ran: `rapier3d` 0.36.1 (crates.io, default features, `f32`); Jolt Physics `v5.7.0`
+  (commit `cf16769b`); Box3D `v0.1.0` (commit `8441b4a0`, its only release tag). One driver
+  and one set of pass rules for all three (`tools/comparison/kt`), one thin harness per
+  engine. The rules' negative checks hold, 39 of 39, before every run. Both tests were run
+  twice on every engine, with the same numbers both times.
+- **Result: no outside engine passes KT-2, and no outside engine passes KT-3.**
+
+  | Engine | KT-2, 10 cubes | KT-2, 20 cubes | KT-2 | KT-3 A | KT-3 B (0.90 to 1.01 of n x 400 N) | KT-3 C (< 0.1 J) | KT-3 D (<= 5 mm) | KT-3 |
+  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
+  | Rapier 0.36.1 | passes at G0, G1, G2: rule 1 at most 1.06 mm (limit 2.0) | fails at all three: did not settle at G0 (0.0105 m/s at tick 600) and G2 (0.0178 m/s); at G1 rule 1 is 23.5 mm (K = 1) and 440 mm (K = 6, rules 1, 2, 3) | **FAIL** | pass, 12 of 12 points | `spring`: pass, 1.0000. `motors`: FAIL, 1.41 to 1.73 | `spring`: FAIL at 12 of 12, up to 5.4 J. `motors`: pass at 8 of 12 | pass, 12 of 12; at most 2.07 mm | **FAIL** |
+  | Jolt 5.7.0 | passes at G2 only (0.58 mm). G0: did not settle (0.26 m/s at tick 600). G1: rule 1 is 43 mm | fails at all three: fell over at G0 (13 m); did not settle at G1; at G2 rule 1 is 3.69 mm (K = 1) and 19.97 mm (K = 6) | **FAIL** | pass, 12 of 12 | `sixdof`: FAIL at 12 of 12, 1.41 to 1.74 | pass, 12 of 12; at most 1.8e-8 J | pass at 6 of 12; 16.6 to 27.4 mm at the other 6 | **FAIL** |
+  | Box3D 0.1.0 | passes at G0, G1, G2: at most 0.75 mm | settles at all three and fails rule 1 at all three: 14.9 mm (K = 1) and 409 mm (K = 6) at G0; 6.95 and 6.28 mm at G1; 9.55 and 8.76 mm at G2 | **FAIL** | pass, 6 of 6 | `motor`: pass, 0.93 to 1.00. `distance`: pass, 1.0000 | `motor`: FAIL at 6 of 6 in one case of six (two opposing grabbers, 2.7 to 3.1 J). `distance`: FAIL, up to 4.0 J | pass, 6 of 6; at most 0.59 mm | **FAIL** |
+  | **This engine: a MODEL, not a run** | settles (16.3 mm of 50); rules 1 to 4 under corrections are not modelled | **expected to FAIL**: tips, "did not settle" (5.6 m at tick 300; D-023) | **expected FAIL** | not modelled; a fixed step is the design | 0.9997 to 1.0000 | at most 2.5e-3 J | not modelled | **not known** |
+
+  "Largest value seen" for each rule, every grid point, and the full outputs:
+  `docs/phases/phase-02/G2.7-RESULTS.md`.
+- What it means for D-002, stated narrowly:
+  - Candidate 2 (an awake stack under rounded states): **not removed** (no outside engine
+    passes the same procedure). **Not shown either:** this design is expected to fail the
+    20-cube run itself, before any correction, and the 10-cube run under corrections is not
+    modelled. Two outside engines pass the 10-cube half at their defaults.
+  - Candidate 3 (several players carrying one object): **not removed** (no standard joint of
+    an outside engine passes parts B and C together). The Phase 1 model of this design passes
+    B and C. Part A is passed by everything, as D-002 expected.
+  - D-001's first condition for "STOP as a tool for others" (outside engines pass tests 2 and
+    3) is not met. The verdict NOT SHOWN stands: D-001 already said that the kill tests
+    cannot by themselves turn it into "shown".
+- Why each engine failed, in one line each (the evidence is in the results file):
+  - KT-2, 20 cubes: Box3D's and Rapier's stacks stand; with corrections they leave the
+    uncorrected run by millimetres to decimetres. Jolt's stack at its defaults falls over
+    with sleeping disabled.
+  - KT-3 part B: Jolt's and Rapier's motor limits are per axis, so a diagonal pull reaches
+    1.41 or 1.73 times 400 N. No setting of the grid changes that.
+  - KT-3 part C: Rapier's spring joint and Box3D's distance joint are springs along one line
+    and do not damp a swing across it. Box3D's motor joint clamps an impulse that was solved
+    with the effective-mass matrix, so at the limit the force does not point at the target
+    (VERIFIED in `src/motor_joint.c`); with two opposing grabbers the cube bobs for seconds.
+    This is variant (a) of review finding R2 in the Phase 1 model.
+- **One observation against this design** (a model against engines, so not a proof): the
+  model's 20-cube stack falls over, and it says a stack stands up to 12 cubes at 30 Hz. The
+  20-cube stacks of Box3D and Rapier, which report the same 30 Hz softness between moving
+  bodies, stand. Why, I did not find out. It bears on the Phase 9 limit of D-023.
+- What an engine could not do (none is counted as a pass; details in the results file,
+  section 7): Box3D has no slop setting, so its KT-3 grid has 6 points and not 12; Box3D's
+  distance joint has a smallest length of 5 mm; Jolt's and Rapier's per-axis limits (run as
+  candidates, failed by part B); Rapier gives no joint force to read (part B measures the
+  cube's acceleration, so the verdict does not need it); no engine documents a
+  stable-stacking option, so KT-2 ran without one; Box3D's and Jolt's velocity setters have
+  no "do not wake" option (sleeping is disabled in KT-2).
+- Choices of the run that the test leaves open (the same for every engine; results file,
+  section 8): which joints count as grabber candidates (every standard joint that leaves
+  rotation free and limits the pull: two in Rapier, one in Jolt, two in Box3D, each with
+  both forms of the world end); how each engine's settings map onto the grid; a state "at
+  tick k" is the state after k steps and an input "at tick k" is applied before the next
+  step; the host loops of part A; Rapier's spring as stiffness and damping, Jolt's and
+  Box3D's as frequency and ratio.
+- One run outside the grid, **not counted**: KT-2 on Rapier with `num_solver_iterations`
+  alone at 8 and 12 (its documentation's advice for stacks). Ten cubes would pass; twenty
+  settle and fail rule 1 by 13.0 to 14.3 mm.
+- For the user's decision, not decided here (results file, section 9, has the full lists):
+  - Both paths: nothing passed, so no differentiator is removed and none is shown. KT-2's
+    20-cube half is failed by all three engines and, in its model, by this design.
+  - Path A: candidate 3 keeps a specific, small reason (one rule for the grab's force at its
+    limit, MATH 11.5). Candidate 2 has none yet: to be better at KT-2 than Rapier and Box3D
+    this engine would have to pass the 20-cube run, which its own specification says it will
+    not. Part D and the 10-cube corrected runs are open.
+  - Path B: neither Box3D nor Rapier passes either test as it comes. The 20-cube failure
+    would be theirs ("reported and not fixable here", ACCEPTANCE section 9). The carry
+    feature would need the toolkit's own grabber on top of the engine. Box3D is the nearer
+    one on both tests and is at its first release tag.
+- Options considered: Box3D's `main` branch instead of its release tag (not taken: the order
+  says "name the exact version or commit", and a tag is a fixed point; `main` was 54 commits
+  ahead); Jolt or Box3D alone (both built, so both ran); settings beyond the grid until
+  something passes (not taken: the kill tests fix the grid so that nothing is tuned
+  afterwards, D-002; the one extra run is labelled and not counted).
+- Why: the order; ROADMAP G2.7; D-001 and D-002 name these results as the next evidence.
+- Evidence (2026-12-08; this PC, D-003): `docs/phases/phase-02/G2.7-RESULTS.md` (commands,
+  tables, full outputs); `tools/comparison/results/*.txt` and `*.json`; the model output of
+  `python -I -B docs/spec/check_spec_math.py o v` in the same file.
+  - NOT RUN: this project's engine (it has no code); double-precision builds, Rapier's
+    `enhanced-determinism`, Jolt's cross-platform determinism option, Box3D's `main`;
+    Rapier's candidates with the `AccelerationBased` motor model; Linux and macOS; a second
+    machine.
+  - Least sure: Jolt's KT-2 result at its defaults (a ten-cube stack that never rests is a
+    strong result; the harness follows Jolt's HelloWorld and the numbers repeat exactly, but
+    I am not that engine's author); and whether a grabber built from several joints, or a
+    user-written constraint, would pass where the standard joints do not (not tried: the
+    test asks for the engine's own constraint).
+- What would make us change it: a new release of one of the engines (the harnesses can be
+  run again as they are); a set-up by someone who knows an engine better, inside the grid; a
+  grabber candidate that was missed; the user changing a kill test.
+- Approved by user: this entry is a record, made on the user's order of 2026-12-08. The
+  choices of the run named above are **not yet** seen by the user. **The decision that these
+  results feed, Path A or Path B, is open and is the user's.**
+  Added in the wrap-up run (2026-12-08): **the user decided Path A the same day** (D-031,
+  point 1), with two conditions that come from these results. The kill tests were run a
+  third time in the wrap-up run, with the same recorded numbers.
+  Added in the fix run (2026-12-09; D-032, points 3 and 4): **all three harnesses ran KT-3
+  with sleeping disabled.** This entry and `G2.7-RESULTS.md` did not say so (the gate
+  review's finding F3); section 8 of that file does now, in item 7. The kill tests were
+  run a fourth time, with rule 4 of KT-2 also reading the reference runs (finding F4):
+  the three `results/*.json` files are byte for byte the same.
+
+### D-029: The guard reads shell commands (proposed; it takes effect when the user applies `P02-guard.patch`)
+- Phase: 2 (build run, part B; 2026-12-08). The order's item 1 ("GUARD HOLE"). The number
+  D-028 is kept for the G2.7 results, as the order names it.
+- Decision (proposed): the guard hook `tools/guard/protect_files.py` also reads the text
+  of every Bash and PowerShell command and refuses the command when the text shows that it
+  could write a protected file. "Protected" is what the file tools are refused today: the
+  files of the lock, and everything under `.claude/`, `tools/gate/` and `tools/guard/`.
+  The four rules:
+  1. S1: output redirected into a protected file is refused.
+  2. S2: a line that names a protected file may use it only in commands from a fixed list
+     of commands known not to write file contents. Any other command of the line is
+     refused if it names the file itself, is in the same pipeline as a command that does,
+     or uses a variable while a word of the line names the file.
+  3. S3: a copy, move, delete or unpack on a folder that holds protected files is refused.
+  4. S4: a git command that rewrites working files is refused, unless every path it names
+     stands after `--` and none is protected.
+  Where the text does not make the working folder certain, a relative name counts if it
+  could be the end of a protected path. A command the guard cannot read is blocked. The
+  two checks the guard has today (the gate's owner-only commands, the trusted folder's
+  name) are unchanged and run first.
+- The guard is locked, so the change is a patch for the user:
+  `docs/phases/phase-02/P02-guard.patch`, block 1 (the guard, 96 to 786 lines) and block 2
+  (44 new checks in `tools/gate/selftest.py`, 37 to 81). Block 3 of the same file is the
+  licence line of D-027. The run did not touch any of the three files in the project.
+- **What it does not do, stated plainly.** No guard that reads command text can catch a
+  script, batch file or program that writes later; a name put together at run time; a
+  tool that chooses its own targets (an archive, `cargo fmt` without `--check`, a build
+  script); anything that is not a Bash or PowerShell tool call. Eight such writes are in
+  the test, and all eight pass the patched guard. **The gate's lock check is the
+  backstop:** it hashes every locked file whatever changed it, and the check goes RED and
+  names the file. The guard makes the honest path loud and early; it is not the proof.
+- The price: the guard refuses some commands that write nothing (reading a locked file
+  with `python -c` or `sed -n`, `cp x docs/`, `git checkout <branch>`, `git stash`,
+  `git apply`, work on copies of locked files in a folder reached through a variable).
+  The list is in the patch file. A refused run stops and reports BLOCKED (CLAUDE.md).
+- Options considered:
+  - A list of forbidden commands (cp, copy, mv, ...) next to a locked name. Not taken:
+    part A's hole was exactly a command nobody had listed. The rule is turned round: with
+    a locked file named, only listed read commands pass.
+  - Block every shell command that names a locked file, reads included. Not taken: the
+    gate check itself, `git diff`, `sha256sum` and `cat` on locked files are ordinary work
+    of a run.
+  - No text reading; rely on the lock check alone. Not taken: the order asks for the fix,
+    and the check reports a change only after it happened.
+  - Take a snapshot of the locked files before each shell command and restore after
+    (a PostToolUse hook). Not taken: it changes `.claude/settings.json`, hides the event
+    instead of stopping it, and a restore is itself a write to a locked file.
+- Why: in part A a `cmd /c "for %c in (...) do copy ..."` overwrote five locked files and
+  the guard was silent (D-025, STATUS). Measured in this run in a throwaway copy: with
+  today's guard 0 of 100 writing commands are blocked and all 100 changed or deleted a
+  locked file.
+- Evidence (2026-12-08; two throwaway copies of the project at commit 27296a9, outside
+  the project; full outputs in `docs/phases/phase-02/logs/part-b/1-guard-*.txt`, the
+  summary in `docs/phases/phase-02/NOTES.md`):
+  - 175 commands (117 as Bash, 58 as PowerShell). Guard today: 0 blocked; 108 really
+    changed a locked file. Patched guard: 100 of 100 writing commands blocked, 55 of 55
+    ordinary commands allowed, 12 harmless commands refused (the price), 8 uncatchable
+    writes allowed and they changed a file.
+  - Selftest as locked today with the patched guard: 37/37. Selftest with block 2: 81/81
+    with the patched guard, 52/81 with today's guard (the 29 failures are new checks).
+  - 120,000 random command texts through the shell check: no exception.
+  - One uncaught write, then the copy's gate check: RED, "Locked files were modified:
+    ... docs/BRIEF.md".
+  - The patch file applied to a fresh copy gives the three tested files byte for byte,
+    and 81/81.
+  - NOT RUN: the patched guard as a live hook in a Claude Code session; Linux and macOS.
+- What would make us change it: a write route that the text does show and the guard
+  misses (add a case to the selftest, then fix); a refused command that a run needs
+  often (add it to the read list, with a check); the lock check ever missing a change
+  (that would be a gate fault, far worse than any guard gap).
+- Approved by user: **yes, 2026-12-08.** "Guard patch applied by me; selftest 81/81;
+  locked." (D-031, point 2; the user's commit b974d15.) The heading above is the record of
+  the day the entry was written. Checked in the wrap-up run: the three files have the
+  patch's "after" hashes, the self-test gives 81/81 in the run as well, and **one live
+  shell write to a locked file was refused by the hook** (`cmd` copying a blank file over
+  `docs/BRIEF.md`; the file's hash did not change). That closes the line "NOT RUN: the
+  patched guard as a live hook" for Windows and for this one command; Linux and macOS are
+  still not run.
+
+### D-030: The Clippy lint `cfg_not_test` is on in the five core crates (2026-12-08)
+- Phase: 2 (build run, part B; 2026-12-08). The order's item 2: "add cfg_not_test = "deny"
+  for the core crates where it belongs. If that needs a locked file, put it in the patch
+  above and say so."
+- Decision: each of the five core crates (`phys_math`, `phys_collision`, `phys_dynamics`,
+  `phys_world`, `phys_toolkit`) has in its own `Cargo.toml`:
+  `[lints.clippy]` with `cfg_not_test = "deny"`, and a comment that says why. Clippy then
+  refuses `#[cfg(not(test))]` in that crate. The gate's Clippy command already runs with
+  `-D warnings` over the whole workspace, so a use of it turns the gate RED.
+- **It needed no locked file.** The five manifests are not locked. Nothing about it is in
+  `P02-guard.patch`.
+- What it does not do, stated plainly:
+  1. It does not see a `#[cfg(test)]` item outside a test module (measured, see Evidence).
+     `ACCEPTANCE.md` section 7 says "no `cfg(test)` in core crates outside unit-test
+     modules (lint in Phase 2)"; this lint covers the `not(test)` half of that sentence.
+     I know of no Clippy or rustc lint for the other half (INFERENCE: I did not go through
+     the lint list of the pinned Clippy for it in this run). The gate has a WARN marker
+     for `cfg!(test)` only.
+  2. **The gate does not check that the line stays.** A later run could take the two
+     lines out of a manifest and the gate would not say so (CLAUDE.md "Never" 15 forbids
+     it; nothing measures it). Making the gate measure it needs `tools/gate/gate.json`,
+     which is locked: for example a FAIL marker with the pattern
+     `cfg\s*\(\s*not\s*\(\s*test` on the five `src` folders, which would not depend on
+     any manifest. That is a change of what the gate measures, so it is a question for
+     the user and not in the patch.
+  3. `phys_ffi` and `phys_wasm` do not have the line. The order and `ACCEPTANCE.md` name
+     the core crates.
+- Options considered:
+  - `[workspace.lints.clippy]` in the root `Cargo.toml` with `lints.workspace = true` in
+    each crate. Not taken: it would also bind `phys_ffi`, `phys_wasm` and, once its
+    manifest says so, the locked `acceptance` package, which the order does not name; and
+    a crate's own manifest then no longer shows its own rule.
+  - `#![deny(clippy::cfg_not_test)]` in each `lib.rs`. Not taken: the gate's marker
+    "lint allowed locally" watches the source for `allow`; lint levels are in one place,
+    the manifest, where `disallowed_*` already may not be switched off (marker "clippy
+    ban switched off").
+  - `-D clippy::cfg_not_test` in the gate's Clippy command (`gate.json`, locked). Not
+    taken now: see point 2.
+- Why: the user's order; CLAUDE.md "Never" 8 and 15 (the same engine code under test).
+- Evidence (2026-12-08, clippy 0.1.100, throwaway copy of the project at commit b7e05cf;
+  full output `docs/phases/phase-02/logs/part-b/2-cfg-not-test.txt`):
+  - Without the line, a function under `#[cfg(not(test))]` and one of the same name under
+    `#[cfg(test)]` in `phys_math` pass Clippy (exit 0).
+  - With the line, the same two functions fail Clippy in each of the five crates in turn:
+    "error: code is excluded from test builds", exit 101, five times.
+  - With the line and no probe, `cargo clippy --workspace --all-targets --locked -- -D
+    warnings` passes, in the copy and in the project.
+  - With the line, an item under `#[cfg(test)]` alone, outside a test module, passes
+    (exit 0): limit 1 above.
+  - The copy's gate check with one probe in `phys_world`: "VERDICT: RED", "[red] Command
+    'clippy' failed with exit code 101".
+- What would make us change it: a real need for `#[cfg(not(test))]` in a core crate (none
+  is known; it would be a decision of its own); the user's answer on point 2 or 3.
+- Approved by user: the lint is the user's order of 2026-12-08. Its place (each crate's
+  own manifest, five crates) is the run's choice: **not yet** seen by the user.
+  Added in the fix run (2026-12-09): point 2 is answered by D-032, point 5: a gate marker,
+  in `docs/phases/phase-02/P02-fix.patch`, not applied yet. **A fourth limit, measured in
+  that run:** the lint does not see `#[cfg(not(any(test, debug_assertions)))]`. With the
+  lint line in the manifest, Clippy gives exit code 0 for a function under it. The marker
+  of D-032 matches that form.
+
+### D-031: The user's decisions that close the build run of Phase 2: Path A with two conditions, the guard patch, the copyright holder, the layout of `tools/comparison`, G2.5 waived (2026-12-08)
+- Phase: 2 (wrap-up run of the build run; 2026-12-08). The order says "Record as D-029
+  (2026-12-08), my decisions". **The numbers D-029 and D-030 were already taken** in part B
+  (the guard patch and the lint), so this entry has the next free number. No entry was
+  renumbered. Words in quotation marks are the user's.
+- Decision:
+  1. **"PATH A: this project builds its own engine (from scratch, as D-006 requires)."**
+     This is the decision D-001 left to the user "after the BC-32 results"; the results
+     are D-028. "Conditions:"
+     - a) "Before the Phase 8 plan run, investigate why the Phase 1 model's 20-cube stack
+       tips over, and whether a second, stiffer contact softness for contacts with static
+       bodies (as Rapier and Box3D use, G2.7-RESULTS section 9) fixes it. Add this as a
+       required item in STATUS.md for the Phase 8 plan run, with Box3D v0.1.0's measured
+       20-cube numbers as the minimum to reach."
+     - b) "The KT-3 grab-force rule (MATH 11.5) is the toolkit's headline feature; note it
+       in STATUS.md for Phases 12 to 14."
+  2. **"Guard patch applied by me; selftest 81/81; locked."** This approves D-029.
+  3. **"LICENSE-MIT copyright line: "Andrés Moreau Sierra". Add it to both licence files
+     where a name belongs."**
+  4. **"tools/comparison layout accepted."**
+  5. **G2.5: "waived for Phase 2; CI runs when I publish the repo".** The order's point 5
+     arrived with both of its alternatives and none chosen. Asked in the run, the user
+     chose this one.
+- What point 1 changes, and what it leaves alone:
+  - The open question of D-001 and D-006 is closed: priority 2 ("from scratch") stands,
+    and the Phase 1 specifications are the ones that get built. The sections "Under Path
+    B" in the Phase 1 documents are unused from now on. They were not edited: they are
+    the record, and `ACCEPTANCE.md` is locked.
+  - A Phase 3 plan run no longer waits for this decision. It waits for the Phase 2 gate.
+  - **D-001's verdict for adoption stays NOT SHOWN.** Choosing a path is a decision, not
+    evidence. What could change the verdict is unchanged: a pre-registered comparison
+    that this engine wins, or developers' answers (D-001). The five developer questions
+    are still not posted.
+  - No number and no rule of KT-2, KT-3, AT-09-01, AT-14-04 or `MATH.md` is changed by
+    this entry. The known limits K1 and K2 of `docs/STATUS.md` stand as written.
+- Condition a, carried out as a **required item in `docs/STATUS.md`** ("Reminders by
+  phase", before Phase 8). Nothing was investigated in this run. What the item holds:
+  - The two questions, in the user's words.
+  - **Box3D v0.1.0's measured 20-cube numbers** (KT-2 as locked; 20 cubes of 125 kg;
+    `docs/phases/phase-02/G2.7-RESULTS.md`, section 4; measured three times with the same
+    values, the third time in the wrap-up run):
+
+    | Grid point (`subStepCount`) | Settle | At the end of the settle: largest speed; distance from the settled pose | Rule 1, K = 1 / K = 6 (KT-2's limit: 2.0 mm) | Rule 2, E_first to E_last, K = 1 / K = 6 | Rule 3, largest speed, K = 1 / K = 6 (limit 0.05 m/s) | Rules broken, K = 1 / K = 6 |
+    | --- | --- | --- | --- | --- | --- | --- |
+    | G0 (4, the default) | first try, 300 ticks | 0.0082 m/s; 6.28 mm | 14.87 mm / 409.14 mm | 12.22 to 7.85 mm / 8.82 to 409.14 mm | 0.0090 / 0.1106 m/s | 1 / 1, 2, 3 |
+    | G1 (8) | first try, 300 ticks | 0.0033 m/s; 3.03 mm | 6.95 mm / 6.28 mm | 5.29 to 2.58 mm / 4.38 to 3.38 mm | 0.0053 / 0.0043 m/s | 1 / 1 |
+    | G2 (16) | first try, 300 ticks | 0.0044 m/s; 2.70 mm | 9.55 mm / 8.76 mm | 6.99 to 2.77 mm / 6.02 to 3.57 mm | 0.0058 / 0.0052 m/s | 1 / 1 |
+
+    Reported and not judged: the top cube moves 106.1, 105.6 and 105.2 mm between tick 0
+    and tick 60 (the sink into soft contacts).
+    Against it, this design's model (check script V; a model, not a run): the 20 cubes
+    tip and "did not settle", 5.6 m from the settled pose at tick 300.
+  - **Box3D fails KT-2 with these numbers** (rule 1 at every grid point). Reaching them
+    is not passing KT-2. KT-2's own limits stay what they are.
+  - What the order leaves open. These three readings are **mine and not confirmed**:
+    1. Which grid point is "the minimum". The item lists all three. My reading: G0 is the
+       floor (Box3D at its defaults against this engine at its defaults), and G1, Box3D's
+       best, is reported next to it.
+    2. What can be compared before the Phase 8 plan run. No solver code of this engine
+       exists before Phase 8, so the investigation works on a model. Today's model has the
+       settle and no corrections ("rules 1 to 4 under corrections are not modelled",
+       D-028). So the settle columns can be compared with the model as it is; rules 1 to
+       3 need the model extended by KT-2's correction procedure, or they wait for the
+       Phase 8 prototypes. The investigation must say which it did.
+    3. A second contact softness is **not decided here**. It would change `MATH.md`
+       sections 1 and 8.3 and perhaps the fixed value lists of 8.7 (D-014): a change of
+       the solver's design, which needs its own decision (CLAUDE.md "Never" 13) once the
+       investigation has reported.
+  - One thing the investigation should not assume (INFERENCE from `G2.7-RESULTS.md`
+    section 9; nothing was run for it): in a stack only the lowest cube touches a static
+    body. A stiffer contact against static bodies changes one interface of twenty. Box3D
+    and Rapier report 30 Hz between moving bodies, the value `MATH.md` has, and their
+    stacks stand. So the cause may be the model itself, or a part of the solver other
+    than the softness.
+- Condition b, carried out as a note in `docs/STATUS.md` ("Reminders by phase", Phases 12
+  to 14). The rule is one sentence of `MATH.md` 11.5: when the grab's force is over its
+  limit, the joint applies exactly `F_max` along the direction of the spring and damper
+  force, not along the solved impulse. What stands behind "headline" today: the Phase 1
+  model passes KT-3 part B (0.9997 to 1.0000 of n x 400 N) and part C (at most 2.5e-3 J
+  against 0.1 J), and no standard joint of Rapier, Jolt or Box3D passes B and C together
+  (D-028). What does not: part D is not modelled, and there is no engine. **`README.md`
+  is not changed:** it lists a capability only with a passing test (CLAUDE.md "Never"
+  18), and the tests are AT-13-01 to AT-13-03 at the Phase 13 gate.
+- Point 2, checked in the run (the patch is the user's commit b974d15, "P02: guard reads
+  shell commands, licence line"): the sha256 of `tools/guard/protect_files.py`,
+  `tools/gate/selftest.py` and `acceptance/Cargo.toml` are the patch file's three "after"
+  hashes; the self-test gives 81/81 in the run too; the gate check is GREEN with lock code
+  9c3e12b8346d; and the one live shell write the order asked for was refused by the hook
+  (D-029's approval line has the detail).
+- Point 3, carried out:
+  - `LICENSE-MIT`, line 1: "Copyright (c) 2026 Andrés Moreau Sierra".
+  - `LICENSE-APACHE`: the one place in it where a name belongs is the notice in its
+    appendix, after "END OF TERMS AND CONDITIONS": "Copyright [yyyy] [name of copyright
+    owner]" is now "Copyright 2026 Andrés Moreau Sierra", as the appendix itself asks
+    ("replaced with your own identifying information"). The licence terms are untouched.
+    **The file is therefore no longer the unchanged copy that D-027 describes:** it
+    differs from it in that one line.
+  - The year 2026 is the run's: it is the year `LICENSE-MIT` already had.
+  - Not added: an `authors` field in the manifests. The order names the licence files.
+- Point 4: Deviation 1 of part B is closed. `tools/comparison` stays as it is: the Rapier
+  harness as a Cargo workspace of its own in `tools/comparison/rapier`, next to the C and
+  C++ harnesses and the Python driver.
+- Point 5: **G2.5 is not met and is waived by the user for Phase 2.**
+  `.github/workflows/ci.yml` is written and locked and has never run; the project has no
+  git remote. "CI runs when I publish the repo": the first push is the user's, and the
+  first run is reported then. Until then every platform but this PC is unmeasured. From
+  Phase 3, gate item E5 asks that state hashes match on every CI platform and that
+  missing platforms are listed: without CI, all of them are listed as missing.
+- Options considered: Path B (build on Box3D or Rapier; `G2.7-RESULTS.md` section 9 lists
+  it next to Path A): not taken by the user. For this entry's number, renumbering part
+  B's D-029 and D-030: not taken, because NOTES, STATUS, the patch file and two commit
+  messages (b7e05cf, a7cd07a) name them. For `LICENSE-APACHE`, leaving it an unchanged copy: not taken,
+  because the order says both files.
+- Why: the user's order of 2026-12-08.
+- Evidence (2026-12-08): `docs/phases/phase-02/NOTES.md` of the wrap-up run; full outputs
+  in `docs/phases/phase-02/logs/wrap-up/` (not committed, by the layout).
+- What would make us change it: the user. For Path A, D-001's own line for the other
+  option ("you decide "from scratch" matters less than helping developers soon"). For
+  condition a, what the investigation finds.
+- Approved by user: yes, 2026-12-08: the five points are the user's own decisions. **Not
+  yet** seen by the user: the three readings under condition a, the INFERENCE below them,
+  the year in the Apache notice, and the choice of the number D-031.
+  Added in the fix run (2026-12-09): **point 5 is replaced by D-032, point 6: G2.5 is
+  MET.** The user published the repository and CI passed on all three systems.
+
+### D-032: The gate review's findings F1 to F4, a gate marker for `cfg(not(test))`, and G2.5 MET (2026-12-08; the gate changes take effect when the user applies `P02-fix.patch`)
+- Phase: 2 (fix run on `docs/phases/phase-02/P02-gate-REVIEW.md`). The order is dated
+  2026-12-08 ("Record as D-032 (2026-12-08)"); the run was made on 2026-12-09. Words in
+  quotation marks are the user's.
+- Decision:
+  1. **F1 (major): "close it two ways."**
+     - a) "The gate checks that every core crate's [dependencies] lists only workspace
+       core crates (D-016: no outside code in the core); any other dependency is RED."
+     - b) "Add to the lint list: std::hash::RandomState,
+       std::collections::hash_map::RandomState, std::hash::DefaultHasher,
+       std::collections::hash_map::DefaultHasher, and hashbrown's HashMap, HashSet and
+       DefaultHashBuilder (types)."
+  2. **F2:** "the gate finds #![forbid(unsafe_code)] as a real crate attribute at the top
+     of lib.rs, not as text anywhere."
+  3. **F3:** "add one line to KT-3 in ACCEPTANCE.md: sleeping is off, as in KT-2. Record
+     that the results were already seen, that the harness already ran with sleeping off,
+     and that the review measured the Box3D and Rapier verdicts unchanged with sleeping
+     on. This is a clarification, not a tuning."
+  4. **F4:** "the KT-2 judge checks the reference run for NaN (tools/comparison, not
+     locked: edit directly)."
+  5. **"5a from D-031: the gate marker for cfg(not(test)) in gate.json."** (Question 5a of
+     the wrap-up run's NOTES; D-030, point 2.)
+  6. **"G2.5 is now MET.** The repo is published privately at
+     github.com/besixdouze/physics-engine and CI run 48210162422 passed on Windows, Linux
+     and macOS (no tests exist yet)." **This replaces the waiver of D-031, point 5.**
+- **How points 1, 2, 3 and 5 are carried out: one patch, for the user to apply.** All five
+  files are locked: `tools/gate/gate.py`, `tools/gate/gate.json`,
+  `tools/gate/core-clippy.toml`, `tools/gate/selftest.py` and `docs/spec/ACCEPTANCE.md`.
+  The patch is `docs/phases/phase-02/P02-fix.patch` (sha256 of the five files before and
+  after are at its top, with the apply steps). **It is NOT APPLIED.** Until the user
+  applies it, copies the lint list to the five crates, replaces the outside copy of the
+  gate script and locks, the gate has the old rules, and F1, F2 and 5a are open. No run
+  wrote a locked file: the patch was written and tested in clones outside the project.
+- Point 1 a, as built (the rule is in `gate.py`, function `core_dependencies`):
+  - The gate asks cargo itself: `cargo metadata --format-version 1 --no-deps` (the command
+    is a new line of `gate.json`). So a table for one target, a renamed crate and a crate
+    taken from `[workspace.dependencies]` are all seen. A command that fails, or prints
+    something else, is RED.
+  - A dependency passes only if it is given by its path and that path is one of the five
+    core crates. Everything else is RED, with the crate's name:
+    `crates/phys_math: dependency 'hashbrown' is not a core crate of this workspace. The
+    core takes no outside code (D-016).`
+  - **The run's reading, not the order's words:** the order names `[dependencies]`. The
+    rule also refuses build-dependencies and dev-dependencies. Reason: D-016 says "No
+    third-party crates in the five core crates" and keeps proptest and the other tools
+    "outside the core crates". A test tool inside a core crate would be a new decision,
+    and the rule would change with it.
+  - Not checked: the order among the core crates (`ARCHITECTURE.md` section 1). A core
+    crate may depend on any other core crate as far as this rule goes.
+- Point 1 b, as built: the seven paths are new entries of `disallowed-types` in
+  `core-clippy.toml` (4 entries become 11), each with a reason. The five
+  `crates/<name>/clippy.toml` are copies of that file and change with it, by the user's
+  copy command (step 3 of the patch). The two `std` spellings of each type are one type;
+  for a use written `std::hash::RandomState` Clippy's message names
+  `std::collections::hash_map::RandomState`.
+- Point 2, as built (function `top_attributes`): the gate reads the top of `src/lib.rs`:
+  blank lines, `//` comments, and attributes made only of names, blanks and `( ) : , =`.
+  It stops at the first thing that is none of these. The required attribute must be among
+  what was read.
+  - So the words do not count inside a string, a comment, another attribute, a raw
+    string, under `cfg_attr`, below the first item, or as an attribute of one item.
+  - **The price, chosen by the run:** the check refuses four shapes that Rust accepts: the
+    attribute below a block comment, below an attribute with a string in it (such as
+    `#![doc = "..."]`), below a first line that starts with `#!`, and in one list with
+    another lint. The five `lib.rs` files of today pass.
+  - Added for the same finding: the crate's library must be built from `src/lib.rs`
+    (read from the same cargo metadata). Without that, `[lib] path = "..."` in a
+    manifest would move the crate's root to a file the gate does not read.
+  - Not taken: the review's other suggestion, a `[lints.rust] unsafe_code = "forbid"` line
+    in each manifest. It would be a second place for the rule, in unlocked files.
+- Point 3, the record the order asks for:
+  - The line, in KT-3 at the end of its first paragraph:
+    `Sleeping is **disabled**, as in KT-2 (added after the G2.7 runs, which ran this way; D-032).`
+    The words in brackets are the run's. `docs/research/BRIEF_CHANGES.md` BC-39 explains
+    the change.
+  - **The G2.7 results were already seen** when the line was ordered (D-028 is of
+    2026-12-08, and the gate review read it).
+  - **All three harnesses already ran KT-3 with sleeping disabled:**
+    `bodyDef.enableSleep = false` (`box3d/main.c`), `can_sleep(false)`
+    (`rapier/src/main.rs`), `mAllowSleeping = false` (`jolt/main.cpp`), for every dynamic
+    cube whatever the test. `G2.7-RESULTS.md` did not say so; its section 8 does now
+    (item 7).
+  - **The gate review measured the verdicts with sleeping on** (its section 6.3, in a
+    copy): Box3D and Rapier still FAIL KT-3, with 0 passing grid points as before. **Jolt
+    was not run that way.** Several part C cases then read exactly 0 J; that the cube is
+    asleep there is the review's INFERENCE.
+  - **A clarification, not a tuning.** D-015 fixed the kill tests' numbers and rules
+    before any engine result existed. This line comes after the results. It changes no
+    number and no rule, it describes the runs as they were made, and no result of
+    `G2.7-RESULTS.md` or D-028 changes with it.
+  - Also done, in unlocked files: the wrong comment in `rapier/src/main.rs` ("KT-3 never
+    rests long enough to matter") is corrected. A comment only; no harness was rebuilt.
+- Point 4, carried out in the run (`tools/comparison/kt/judge.py`, `driver.py`): rule 4 of
+  KT-2 ("No value is NaN or infinite") now reads the centres of the reference run and
+  every other value of both reference runs, next to the corrected run's. A new negative
+  check puts one NaN into the reference: the unfixed rule accepted that run (39 of 40
+  checks held), the fixed rule rejects it by rule 4 alone (40 of 40). All three engines
+  were run again: `results/box3d.json`, `rapier.json` and `jolt.json` are byte for byte
+  the same (sha256 5960cff6..., aa4ded42..., 1555f901...). The three `.txt` files differ
+  in the new check's line, the count "40 of 40" and the run time. So the reference runs
+  hold no NaN, which the review could only infer.
+- Point 5, as built: a FAIL marker "code left out of test builds" in `gate.json`, on the
+  five core `src` folders, with the pattern `\bnot\s*\([^)]*\btest\b`: the word `test`
+  inside `not(`, before the first closing bracket.
+  - **Wider than the example in D-030, by the run's choice.** It also matches
+    `cfg_attr`, `cfg!` and `not(any(test, ...))`.
+  - **A limit of D-030 found on the way, measured:** the Clippy lint `cfg_not_test` does
+    not see `#[cfg(not(any(test, debug_assertions)))]` (exit code 0 with the lint line in
+    the manifest). The marker does.
+  - It misses: `test` after an inner closing bracket, as in
+    `not(any(all(a, b), test))`; a cfg alias or a feature that stands for "not test"; and
+    `not(` at the end of one line with `test` on the next. It also matches a comment or
+    a string that quotes such a form.
+- Point 6, G2.5, read in the run with `gh run view 48210162422`: workflow `ci`, event
+  push, branch main, commit 802351c (the gate review's commit), created
+  2026-12-09T02:05:09Z, conclusion **success**. Three jobs, `checks (windows-latest)`,
+  `checks (ubuntu-latest)` and `checks (macos-latest)`, each with the steps Format, Lint,
+  Tests (debug), Tests (release), Build for wasm32 and Gate self-test, every step
+  success. What that does and does not show:
+  - It is the first measurement on Linux and macOS: the workspace builds and lints there,
+    wasm32 builds, and the gate's self-test (81 checks) passes on all three systems.
+  - "Tests pass" says nothing about physics: there are no tests yet.
+  - CI does not run `gate.py check`. A change that only the gate catches is not caught
+    by CI.
+  - From Phase 3, gate item E5 (state hashes equal on every CI platform) has its
+    platforms.
+  - The fix run's own commits were pushed at the end of the run, as ordered; the result
+    of their CI run is in `docs/phases/phase-02/NOTES.md`.
+- Options considered:
+  - For F1, the review's "approved list" of dependencies per crate: not taken. The
+    order's rule needs no list: the five core crates are already named in `gate.json`.
+  - For F1 a, reading the manifests' text: not taken. cargo's own answer covers the
+    forms a text search would miss.
+  - For F2, parsing Rust in full: not taken. A reader that refuses anything it cannot
+    be sure about is shorter and cannot be fooled by text; its price is named above.
+  - For the dev-dependency: a warning in place of RED. First built that way, then
+    changed in the run: D-016's words leave no room for it.
+- Why: the user's order of 2026-12-08; `P02-gate-REVIEW.md`, findings F1 to F4; CLAUDE.md
+  "Never" 10 and 15.
+- Evidence (2026-12-09; Windows 11, rustc 1.100.1, clippy 0.1.100, Python 3.15.2; clones
+  of commit 802351c outside the project; `docs/phases/phase-02/NOTES.md` has the
+  outputs):
+  - The final patch file in a fresh clone: `git apply --check` exit code 0; after the
+    copy step the ten files have the hashes the patch names; the self-test gives 113/113
+    (81 old checks and 32 new ones).
+  - The new self-test against the unpatched gate: 86/113. Of the 27 new checks that
+    fail, 19 show the old gate not RED where the new one is.
+  - The patched gate's check in that clone, with no new lock: RED with two lines only,
+    "The gate script that ran is not the locked version." and "Locked files were
+    modified:" with exactly the ten files. Format, Clippy, the tests and the new rules
+    raised nothing on the project as it is.
+  - F1, the review's probe D: unpatched, Clippy exit code 0 and gate GREEN, with three
+    different key orders in three runs; patched, Clippy exit code 101 naming both types,
+    and the gate adds "dependency 'hashbrown' is not a core crate".
+  - F2, the review's probe C2: unpatched, GREEN with one warning; patched, the gate adds
+    "src/lib.rs must have #![forbid(unsafe_code)] as a crate attribute at its top".
+  - Each of the seven new lint entries, alone in the list, refuses one use of its type
+    (exit code 101, the message names that path). A misspelt path gives the warning
+    "does not refer to a reachable type"; none of the seven gives it.
+- **NOT RUN:** a GREEN check of the patched project, and the lock. The lock is the
+  user's alone, and the user chose "No lock in the clone" when asked in the run. The
+  ten CHANGED lines and the new lock code in the patch's header (42a011a2a90b) are worked
+  out with the gate's own formula, not printed by a lock. Linux and macOS for the patched
+  gate and self-test: NOT RUN; CI runs the self-test there once the applied patch is
+  pushed.
+- What would make us change it: a real need for a test tool or another outside crate in
+  a core crate (a decision of its own; point 1 a changes with it); a `lib.rs` that needs
+  one of the four refused shapes; a false RED of the new marker on a comment that cannot
+  be reworded; a later Clippy that warns about the three `hashbrown` entries (today it
+  does not, although no core crate depends on hashbrown; I did not find out why).
+- Approved by user: points 1 to 6 are the user's order of 2026-12-08. **Not yet** seen by
+  the user: the patch itself; build- and dev-dependencies under point 1 a; the four
+  refused shapes and the library-file check under point 2; the words in brackets on the
+  new line of KT-3; the marker's pattern; the reasons printed with the seven lint
+  entries. The gate changes take effect when the user applies the patch and locks.
+
 ---
 
 ## Questions to post to developers of co-op games
diff --git a/docs/STATUS.md b/docs/STATUS.md
index ac8e068..e70eddb 100644
--- a/docs/STATUS.md
+++ b/docs/STATUS.md
@@ -1,104 +1,231 @@
 # Status
 
-- Current phase: 1 (architecture, math and acceptance specs; documents only).
-  **Phase 1 is ready for you to lock.**
-- Last run: Phase 1 **approval run** (a small docs run), on your order dated 2026-12-05.
-  It ran on 2026-12-07 by this PC's clock; every approval is recorded with your date,
-  2026-12-05. It recorded your approvals, wrote D-024, added wording for review 5's
-  minor findings n1 to n4 and brought this file up to date. **It changed no number,
-  range, limit or rule of any test.** It locked nothing, edited no locked file and ran no
-  gate command but `check`. Its report is `docs/phases/phase-01/NOTES.md`.
-  The runs before it: the docs run and the first fix run (2026-12-02); review 2 and fix
-  runs 2 and 3 (2026-12-03); fix run 4, review 3, fix run 5 and review 4 (2026-12-04);
-  fix run 6 (2026-12-04 and 2026-12-05, on D-023); review 5 (2026-12-05).
-- **Review 5** (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`): **PASS with known
-  limits.** No blocker and no major finding. It rebuilt KT-2's stack and AT-08-03's box in
-  models of its own and got fix run 6's numbers. Five minor findings: n1 to n4 are
-  wording and are closed in the text by the approval run; n5 (the sub-agent's patch) is
-  answered by D-024.
-- **What the approval run recorded** (each line is in `docs/DECISIONS.md` with the date
-  2026-12-05):
-  - **Approved:** D-009; D-010; D-011, "with caution: AT-03-06 in Phase 3 checks it";
-    D-012; D-013; D-014; D-015 with its twenty-one differences from D-002's text; D-016,
-    "cbindgen licence decided in Phase 5"; D-017, "cost measured in Phase 10"; D-018 in
-    full.
-  - **Approved:** every choice the runs made inside D-019 to D-023. Among them: the
-    derived impact-speed bound of AT-13-07 (D-019), tick 60 for KT-2's settled pose and
-    the three readings of the O-1 group (D-023).
-  - **BC-36 accepted.** `docs/research/BRIEF_CHANGES.md` and the header of
-    `docs/phases/phase-01/P01-brief.patch` say so. The patch's diff is byte for byte what
-    it was, and it still fits `docs/BRIEF.md` (`git apply --check`). **Not applied:** the
-    brief is locked and applying it is yours.
-  - **D-024 (yours):** gate item G1.8 is met by the series of fresh-context reviews 1 to
-    5. The gap you stated: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
-    second read; Phases 2 and 3 test them in code. The sub-agent's patch of fix run 6 is
-    accepted. From now on, if the guard blocks a sub-agent, the run stops and reports.
-  - **Wording only, for review 5's n1 to n4** (`docs/spec/ACCEPTANCE.md`; each added
-    piece is marked "unreviewed (approval run)", and nothing was taken out):
-    - n1: KT-2 says that its settle check misses any movement that ends before tick 60,
-      a slide or a lean as well as a deep sink.
-    - n2: KT-2 says that with contacts at 20 Hz the stack is still sinking at tick 60
-      (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the 0.01 m/s limit. A
-      known limit for Phase 9.
-    - n3: AT-08-03 says that `b` is the smaller side of a base that is not square, as
-      the models used it, and that the failing cases C[94] and D2[15] sit 0.003 and
-      0.006 inside the group's edges.
-    - n4: KT-2 says that the margins of its 10-cube run (16 mm, 48.8 mm) come from one
-      model, and gives review 5's numbers next to them (24.6 mm, 54.7 mm).
-- Waiting on: you. **What is yours to do now, in the order I suggest** (gate items E1
-  and E11):
-  1. **Lock `docs/spec/ACCEPTANCE.md`** with your outside copy of the gate. It is
-     protected and **not locked**; `gate.py check` says "NEEDS YOUR APPROVAL" until it
-     is. **G2.7 must not run before this file is locked.**
-  2. **Apply `docs/phases/phase-01/P01-brief.patch`**, all four blocks, and lock again.
-     Its first lines say how, and what the lock step must print. The lock code changes.
-  3. **BC-37** is still proposed, and your order did not name it: `CLAUDE.md` line 4
-     still says "The user must be able to explain every part of it." If you accept it,
-     it is a one-line edit by hand before the same lock. Until then CLAUDE.md and D-008
-     disagree, and Claude Code follows D-008.
-  4. **Make the report** with your outside copy of the gate (phase 1; gate item E1).
-     The gate's DIFF file leaves out `docs/phases/`, so attach the patch file, NOTES.md
-     and the check scripts yourself if a reviewer should see them.
-  5. **Approve Phase 1:** lock, commit "P01 approved", tag `phase-01-approved`
-     (`docs/prompts/PROMPTS.md`, Part 2, "Approving a phase").
-  Not needed for the lock, still yours:
-  - README.md (gate item E8). Review 5: it claims nothing that does not exist, and by
-    its own rule it lists only work that passed its phase gate. A line for the Phase 1
-    specs can follow the approval, if you want one. It was not edited.
+- Current phase: 2 (workspace, tools, guardrails, kill tests). **The build run, the gate
+  review (PASS) and the fix run on its findings are done.** There is no physics code.
+  **What is left of Phase 2 is yours: apply and lock
+  `docs/phases/phase-02/P02-fix.patch`, then your approval (E11).**
+- Last run: Phase 2 **fix run** on `docs/phases/phase-02/P02-gate-REVIEW.md`, on your
+  order of 2026-12-08, made on 2026-12-09. Its report is `docs/phases/phase-02/NOTES.md`.
+  Earlier reports: the wrap-up run, `git show 962fa63:docs/phases/phase-02/NOTES.md`;
+  part B, `git show edbe620:docs/phases/phase-02/NOTES.md`; part A,
+  `git show e8c040c:docs/phases/phase-02/NOTES.md`.
+- **The gate review** (`P02-gate-REVIEW.md`, commit 802351c) says **PASS**, with one major
+  finding (F1) and three minor ones (F2 to F4). It read commit 962fa63. It did not see
+  the fix run or its patch.
+- **What the fix run did** (D-032; the evidence is in NOTES.md):
+  - **One patch for five locked files: `docs/phases/phase-02/P02-fix.patch`. It is NOT
+    APPLIED.** Until you apply it and lock, the gate has its old rules, and F1, F2 and
+    the marker are open. What it holds:
+    - F1 (a): a gate rule. Every dependency of a core crate must be another core crate
+      of the workspace, as cargo itself lists them. Anything else is RED (D-016).
+    - F1 (b): seven new banned types in the lint list (`RandomState` and `DefaultHasher`
+      under both `std` paths; hashbrown's `HashMap`, `HashSet`, `DefaultHashBuilder`).
+    - F2: the gate reads `#![forbid(unsafe_code)]` as a crate attribute at the top of
+      `src/lib.rs`, not as text anywhere, and checks that the library is built from
+      that file.
+    - F3: one line in KT-3 of `ACCEPTANCE.md`: "Sleeping is **disabled**, as in KT-2".
+      A clarification, not a tuning: the record is D-032, point 3, and BC-39.
+    - The marker you ordered (question 5a of the wrap-up run): the gate itself now sees
+      `not(test)` in the core crates' source.
+    - The self-test grows from 81 to 113 checks.
+  - **It was tested in clones outside the project.** `git apply --check` passes. The
+    patched self-test gives 113/113. The review's hashbrown and RandomState case, GREEN
+    before, now fails Clippy and the gate. The review's string-constant trick, GREEN
+    before, is now RED. The project as it is raises nothing new.
+  - **Not shown: a GREEN check of the patched project.** A lock is yours alone, and you
+    chose "No lock in the clone". In the patched clone the check is RED with two lines,
+    both about the missing lock: the gate script, and exactly the ten changed locked
+    files. The first GREEN is step 7 of the patch, on your PC.
+  - **F4 is fixed directly** (`tools/comparison/kt/judge.py`): rule 4 of KT-2 reads the
+    reference runs too. All three engines were run again; the three `results/*.json`
+    files are byte for byte the same.
+  - **G2.5 is MET** (your statement, read back in the run with `gh`): CI run 48210162422
+    passed on Windows, Linux and macOS, on commit 802351c. It replaces the waiver.
+  - **The fix run's commit was pushed, as you ordered, and CI passed on it:** run
+    48327205335, commit 7a45d03, all three systems, every step. That is the project
+    with the unpatched gate; CI does not apply a patch file.
+  - New limits found: the Clippy lint of D-030 does not see
+    `#[cfg(not(any(test, ...)))]` (the new marker does); the new forbid check refuses
+    four shapes of `lib.rs` that Rust accepts (NOTES.md, "Known limits").
+  - **The guard refused four of my commands.** None was aimed at a locked file. Three
+    were my mistake: a second `cd` in one command. Each time the run stopped and asked
+    you. The rule is below.
+- **Your decisions of 2026-12-08, recorded as D-031.** (Your order said "D-029". That
+  number and D-030 were taken in part B, so the entry has the next free one.)
+  1. **Path A: this project builds its own engine, from scratch** (D-001, D-006). Two
+     conditions:
+     - a) Before the Phase 8 plan run, the 20-cube stack of the Phase 1 model is
+       investigated, with Box3D v0.1.0's measured 20-cube numbers as the minimum to
+       reach. It is a **required item**: see "Reminders by phase", before Phase 8.
+     - b) The grab-force rule of `MATH.md` 11.5 is the toolkit's headline feature: see
+       "Reminders by phase", Phases 12 to 14.
+  2. **The guard patch is applied and locked by you** (commit b974d15). That approves
+     D-029.
+  3. The copyright holder in both licence files is Andrés Moreau Sierra.
+  4. The layout of `tools/comparison` is accepted as it is.
+  5. G2.5 was waived for Phase 2 until you published the repository. **Replaced on
+     2026-12-08 by D-032, point 6: G2.5 is MET.**
+- **What the wrap-up run did besides:**
+  - **The live guard test: one shell write to a locked file was tried, and the guard
+    BLOCKED it.** The command was `cmd` copying a blank file over `docs/BRIEF.md`. The
+    file's hash is the same before and after, and the gate check is GREEN. The guard's
+    message is in NOTES.md.
+  - The six questions that part B left open and your order did not answer: three are
+    answered in NOTES.md, and three are yours (below, under "Waiting on").
+  - G2.1 to G2.7 were checked again. The kill tests were run a third time on the three
+    outside engines, with the same recorded numbers.
+- **What part B produced** (unchanged; the details are in D-028, D-029, D-030 and
+  `docs/phases/phase-02/G2.7-RESULTS.md`):
+  - **G2.7: the kill tests KT-2 and KT-3 were run on Rapier 0.36.1, Jolt Physics v5.7.0 and
+    Box3D v0.1.0. No outside engine passes KT-2, and none passes KT-3.** The code is in
+    `tools/comparison`.
+    - KT-2: all three fail on the 20-cube half. On the 10-cube half Rapier and Box3D pass at
+      every grid point and Jolt at one.
+    - KT-3: no standard joint passes the force limit (part B) and the energy check (part C)
+      together. Every candidate passes part A.
+    - **This engine's expected result, a model and not a run, stands next to them: KT-2 is
+      expected to FAIL on the 20 cubes, by tipping** (D-023). The model passes KT-3 parts B
+      and C. KT-3 part D and the 10-cube run under corrections are not modelled.
+    - By ROADMAP G2.7 and D-002 no differentiator is removed. Nothing is shown for this
+      engine either.
+  - **The guard reads shell commands** (D-029; applied by you). In throwaway copies the
+    guard before the patch blocked 0 of 100 shell commands that write a locked file, and
+    the patched guard blocks 100 of 100. No guard that reads command text can catch a
+    script that writes later; **the gate's lock check is the backstop.**
+  - The Clippy lint `cfg_not_test = "deny"` is on in the five core crates (D-030).
+  - D-027: D-026 approved; licence MIT OR Apache-2.0 in all eight packages (the acceptance
+    package since your commit b974d15), with both licence files; the Phase 1 text-check
+    script retired.
+- **Gate items of Phase 2, as they stand** (the table with evidence is in NOTES.md):
+  - G2.1 MET (the layout of `tools/comparison` is accepted, D-031). G2.6 MET.
+  - G2.2 MET: 81/81 on this PC, 81/81 in your run, and the self-test passed in CI on all
+    three systems. With the patch it has 113 checks (113/113 in a clone, on Windows).
+  - G2.3 **MET**: the edit tool was refused in part A, and a live shell write was refused
+    in the wrap-up run. The limit stays: some writes cannot be caught by any guard that
+    reads command text, and the lock check finds those.
+  - G2.4 **MET as worded.** The gaps beyond the wording that the review found (F1, F2)
+    are closed by the patch, **which is not applied yet**.
+  - G2.5 **MET** (D-032, point 6): CI run 48210162422, three systems, format, lint,
+    tests in debug and release, the wasm32 build and the gate's self-test. There are no
+    tests yet, and CI does not run `gate.py check`.
+  - G2.7 **MET** (D-028). The review reproduced Box3D byte for byte. What it found (F3,
+    F4) is handled: `G2.7-RESULTS.md` section 8, item 7, and the judge.
+  - E1: `gate.py check --phase 2 --type fix` is **GREEN** on the project as it is. Lock
+    code 9c3e12b8346d. **After you apply the patch, your outside copy of the gate script
+    must be the patched one**, or its check and report are RED.
+  - E9: **PASS** (the gate review). E11 (your approval) is next.
+- Waiting on: you. **What is yours to do now, in the order I suggest:**
+  1. **Read `docs/phases/phase-02/P02-fix.patch`**, above all block 4: it changes the
+     gate script itself, and nobody but me has read it. Five questions about it are in
+     NOTES.md (Q1 to Q5): dev- and build-dependencies RED; the four refused shapes of
+     `lib.rs`; the marker's pattern; the words in brackets on the new line of KT-3;
+     whether another model reads the patch first.
+  2. **Apply it.** The steps are at the top of the patch file:
+     `git apply --check`, `git apply`, the one-line copy of the lint list to the five
+     crates, `python tools/gate/selftest.py` ("113/113 checks passed"), the patched
+     `tools/gate/gate.py` in the place of your outside copy, the lock (ten CHANGED
+     lines, "Locked 21 files and 0 acceptance tests"; the code I worked out is
+     42a011a2a90b), `gate.py check --phase 2 --type fix` (GREEN), commit, push.
+  3. **Your approval** (E11): tag and lock, following PROMPTS.md.
+  4. **Still open from the wrap-up run** (D-031): which of Box3D's three grid points is
+     "the minimum to reach"; the name in the appendix of `LICENSE-APACHE`; the number
+     D-031.
+  5. **Order the investigation of the 20-cube stack** when you want it. It must be done
+     before the Phase 8 plan run. Nothing of it is done.
+  Still yours from before:
   - Post the five developer questions at the end of `docs/DECISIONS.md` and bring back
     the answers, or the fact that nobody answered. (Open since Phase 0.)
-  - The questions in `docs/phases/phase-01/NOTES.md`.
-- Open BLOCKED items: **none.** The guard stopped nothing in the approval run. The two
-  things it stopped in fix run 6 are answered: applying the sub-agent's patch is accepted
-  (D-024), and **from now on a run stops and reports when the guard blocks a sub-agent.**
-  A command that only carries the words of the gate's lock command inside text is still
-  refused by the guard; such a sentence is written with the edit tool. The one BLOCKED
-  item of fix run 3 (AT-10-08's upper speed bound for a box, a capsule and a hull: O-4)
-  is PROVISIONAL by D-021, point 1, and Phase 8 has to set it.
-- **Gate items of Phase 1, as they stand** (the table with evidence is in NOTES.md):
-  - G1.1 to G1.7: the documents exist with the listed content. Review 5 rated G1.2 MET
-    and G1.6 MET in form, and could not tell for the documents it was not ordered to
-    read (G1.1, G1.3, G1.4, G1.5, G1.7).
-  - G1.8: **met by your decision D-024**, with the gap stated there.
-  - E3: met. E8: met (review 5), and the two gaps it found in KT-2's text are closed.
-  - E1 and E11: **yours.** Your yes to the decisions is recorded. Nothing is locked,
-    reported or tagged yet.
-- Approved phases: 0 (commit 527368d, tag `phase-00-approved`). Lock code at the start and
-  at the end of every Phase 1 run so far, the approval run included: 31e24c88135d.
+- Open BLOCKED items: **none.** The fix run was stopped four times by the guard and went
+  on each time on your answer (NOTES.md, "BLOCKED"). Parts A and B and the wrap-up run
+  have none open.
+  From Phase 1, unchanged: AT-10-08's upper speed bound for a box, a capsule and a hull
+  (O-4) is PROVISIONAL by D-021, point 1, and Phase 8 has to set it.
+- **Rules that came out of the runs so far** (they are not in CLAUDE.md):
+  - If the guard blocks anything, the run stops and reports (D-024 for sub-agents; your
+    orders of 2026-12-08 for the run itself). A block that your order asks for, as a test,
+    is the exception: it is shown and the run goes on.
+  - The guard refuses any shell command that contains the name of your trusted gate
+    folder, or the words of the gate's owner-only commands after the gate script's name,
+    even inside quoted text. Such a sentence is written with the edit tool, and a commit
+    message goes through a file. **That folder's name is never put in any command, not
+    even in a search pattern** (your rule).
+  - **A locked file is never written by any means: not by cmd, PowerShell, copy or git.**
+    If a step needs it, the run stops and gives you the exact command (your orders of
+    2026-12-08).
+  - A lock records every protected file as it is at that moment. Files named
+    `clippy.toml`, everything under `acceptance/` and `.github/workflows/`, and
+    `rust-toolchain.toml` are protected. After a lock, Claude Code cannot change them.
+  - **The guard patch is in.** The guard also refuses some harmless shell commands that
+    name a locked file (for example `sed -n` or `python -c` on one, `git stash`,
+    `git checkout <branch>`). The list is in `docs/phases/phase-02/P02-guard.patch`. A
+    refused run stops and reports BLOCKED. A locked file is read with the Read or Grep
+    tool. What the wrap-up run used without a refusal: the gate's two scripts;
+    `sha256sum`, `grep` and `wc` on locked files; the cargo commands; `git archive HEAD`
+    piped to `tar` into a folder outside the project; `git checkout -- <paths>` with
+    paths that are not locked.
+  - **A shell command has at most one `cd`, and it is the first thing in the command**
+    (the fix run; three of its four refusals). With a second `cd` the guard cannot know
+    the folder, takes every name as the project's, and refuses: a clone's
+    `tools/gate/selftest.py`, or `git apply` in a clone. The folder after `cd` is
+    written out in full. Rust or C text with `/*` in it does not go into a command: it
+    goes into a file, written with the Write tool.
+  - **Work on locked files is done in a clone outside the project and comes back as a
+    patch.** What the fix run used there without a refusal, each command with one
+    `cd` into the clone: the clone's gate check and self-test; `git apply --check` and
+    `git apply` with the patch's full path; `cp` of the lint list to the five crates;
+    `git checkout -- <paths>`. The gate's owner-only commands are refused in every
+    folder, a clone included: a lock in a clone is yours too.
+  - **A patch that changes `tools/gate/gate.py` needs one more step from you:** the
+    patched script goes in the place of your outside copy before you lock.
+  - `cmake`, `ninja` and `cl` are reached through `vcvars64.bat`, called inside the same
+    command. Your PATH is not changed. `tools/comparison/build_cpp.bat` does it.
+- Approved phases: 0 (tag `phase-00-approved`; git shows the tag at commit 72022f8, and
+  this file named 527368d before); 1 (tag `phase-01-approved` at commit fd8a4fb, "P01
+  approved: brief patch, ACCEPTANCE.md locked"). Lock codes: 2981a3e5d9a2 at the end of
+  Phase 1; 5912c359291d since the lock of commit 709545e; 125ec7d06695 since your lock of
+  commit 822ad00; **9c3e12b8346d since your lock of commit b974d15** (printed by the
+  check, and named in your order for the fix run). The lock after `P02-fix.patch` should
+  print 42a011a2a90b: worked out with the gate's formula in the fix run, not printed by
+  a lock.
+- **Phase 1, in short.** Review 5 (`docs/phases/phase-01/P01-fresh-context-REVIEW-5.md`):
+  PASS with known limits. Your approvals of 2026-12-05 are in `docs/DECISIONS.md` (D-009
+  to D-024; BC-36). You applied the brief patch and locked `docs/spec/ACCEPTANCE.md` on
+  2026-12-08. The last Phase 1 report is `docs/phases/phase-01/NOTES.md`; this file as
+  the approval run left it is `git show fd8a4fb:docs/STATUS.md`.
 - **Your priorities** (D-006, set on 2026-12-02), in this order:
   1. Developer adoption: usable and fully functional for big indie co-op games, Unity first.
   2. The engine must be written from scratch.
   3. Your resume is not a goal. Plans are not made around your hours.
-  The requirement that you can explain every part is dropped (D-008). Reviews carry that job.
+  The requirement that you can explain every part is dropped (D-008). Reviews carry that
+  job. CLAUDE.md no longer states it (BC-37, applied in commit 709545e).
 - **Where the project stands on them:**
-  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). It stays that
-    until the kill tests have run (gate G2.7, in Phase 2).
-  - **Path A** (own engine) or **Path B** (build on Box3D or Rapier) is **open** until the
-    G2.7 results (D-001, D-006). The Phase 1 specs describe Path A. Each document has a
-    section "Under Path B" that says which parts would be unused.
-  - Nothing has been compiled or run. No engine code exists. Rust is not installed on this
-    PC, so Clippy has never run on the lint list. Every number in the specs that is not a
-    formula comes from a Python model or from statics.
+  - As a product that studios would adopt, the case is **NOT SHOWN** (D-001). The kill
+    tests have run (D-028): no outside engine passed, so neither differentiator candidate
+    is removed, and nothing is shown. D-001 said in advance that the kill tests cannot by
+    themselves turn NOT SHOWN into shown. Choosing Path A does not change the verdict
+    either: it is a decision, not evidence. The developer answers are still missing.
+  - **Path A is decided** (your decision of 2026-12-08, D-031): this project builds its
+    own engine, as priority 2 requires. The Phase 1 specs describe Path A, so they are the
+    ones that get built. Each of them has a section "Under Path B"; those sections are
+    unused from now on and were not edited. **A Phase 3 plan run no longer waits for this
+    decision.** It waits for the Phase 2 gate (E9 and E11).
+  - **Three results of G2.7 that bear on this design** (details in `G2.7-RESULTS.md`,
+    sections 6 and 9). Your two conditions answer them:
+    1. Our own model fails KT-2's 20-cube run by falling over. The 20-cube stacks of
+       Box3D and Rapier stand, and fail later, under the corrections. A model against
+       engines proves nothing yet, but it is not in this design's favour. **Condition a:
+       investigated before the Phase 8 plan run.**
+    2. For the carry (KT-3) the model of this design passes the two parts that no outside
+       joint passes together. The reason is one rule of `MATH.md` 11.5: at its limit, the
+       grab's force points at the target. **Condition b: the toolkit's headline feature.**
+    3. Rapier and Box3D rest 0.14 to 2.07 mm inside the wall in KT-3 part D, so the 5 mm
+       is reachable. Both use a second, stiffer softness against static bodies (60 Hz
+       against 30 Hz between moving bodies); `MATH.md` has one. **Condition a asks
+       whether such a second softness fixes the stack.**
+  - **The workspace compiles, and there is still no engine.** Every crate is empty. What
+    has run for real is the toolchain, the lint list, the gate, the guard, and three
+    outside engines. Every number about this engine comes from a Python model or from
+    statics.
 
 ## PROVISIONAL items and known limits, each with the phase that settles it
 
@@ -106,6 +233,10 @@
 locked and has no line for any of these. They live in this table, in the lists under
 "Reminders by phase" below and in the decisions named.
 
+Six rows of the known limits had no settling phase until 2026-12-08: K4, K5, K13, K14,
+K15 and K16. D-025 (point c) gives each one a phase, with one line why, and you accepted
+them as written the same day. Row K11 is unchanged, by your decision (D-025, point d).
+
 **PROVISIONAL** (`docs/spec/ACCEPTANCE.md` section 1 has the table: three rows). Until
 settled, each is measured and reported, and is neither a pass nor a failure.
 
@@ -120,22 +251,22 @@ settled, each is measured and reported, and is neither a pass nor a failure.
 | # | Limit | Where it is written | Phase that settles it |
 |---|---|---|---|
 | K1 | O-5: AT-09-01, the stack of 15 cubes (gate G9.1), is **expected to FAIL** by tipping. A stack of 0.5 m cubes stands up to 12 cubes with contacts at 30 Hz | AT-09-01's note; D-023, point 3 | **Phase 9.** The Phase 8 prototypes show it first (scene 1 of the solver comparison) |
-| K2 | KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4), is **expected to FAIL** at the settle check, by tipping | KT-2, "Expected result of this engine"; D-015; D-023, point 1 c | **Phase 9.** Phase 2 reports it first: G2.7 states this engine's expected result next to the outside engines' |
+| K2 | KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4), is **expected to FAIL** at the settle check, by tipping | KT-2, "Expected result of this engine"; D-015; D-023, point 1 c | **Phase 9.** Phase 2 reported it first (D-028): G2.7 states this engine's expected result next to the outside engines'. All three outside engines fail the 20-cube run too; the stacks of Box3D and Rapier stand and fail under the corrections, where the model's stack falls over. **Before the Phase 8 plan run the cause is investigated** (your condition of 2026-12-08, D-031, point 1 a; the required item under "Reminders by phase") |
 | K3 | KT-2's settle check with contacts at 20 Hz: the stack is still sinking at tick 60 (0.0117 m/s for 10 cubes, 0.037 m/s for 20), faster than the check's 0.01 m/s. 20 Hz is not a default | KT-2, "Why tick 60"; the start of Phase 9 in ACCEPTANCE.md | **Phase 9** (your order of 2026-12-05) |
-| K4 | KT-2's settle check misses any movement that ends before tick 60: a slide or a lean, not only a deep sink. No kill test judges how deep a stack sinks | KT-2, "What the check still catches, and what it no longer does" | None. It comes with a reference taken at a fixed tick, which you ordered and approved (D-023) |
-| K5 | KT-2's run with 10 cubes: its margins are one model's (16 mm from the settled pose and 48.8 mm from the start; review 5's model: 24.6 mm and 54.7 mm). With contacts at 60 Hz, not a default, the 10 cubes move near the 0.01 m/s limit (0.0095, 0.0110 and 0.0092 m/s in three models) | KT-2, "Expected result of this engine"; ACCEPTANCE.md section 10, item 21 | No decision names one. An engine shows it first in Phase 2 (G2.7, outside engines) and in Phase 8 (prototypes) |
+| K4 | KT-2's settle check misses any movement that ends before tick 60: a slide or a lean, not only a deep sink. No kill test judges how deep a stack sinks | KT-2, "What the check still catches, and what it no longer does" | **Phase 2** (G2.7; D-025). KT-2's verdict feeds one decision, Path A or Path B, and that is where a pass that hides an early slide, lean or sink would mislead. G2.7 reports, next to each KT-2 verdict, how far each cube moved between tick 0 and tick 60 (measured, not judged), and you decide with that in view. **Reported** (D-028; `G2.7-RESULTS.md` section 4): no outside engine passed KT-2, so no pass hides anything; the seven 10-cube cells that pass moved 0.5 to 32 mm before tick 60 |
+| K5 | KT-2's run with 10 cubes: its margins are one model's (16 mm from the settled pose and 48.8 mm from the start; review 5's model: 24.6 mm and 54.7 mm). With contacts at 60 Hz, not a default, the 10 cubes move near the 0.01 m/s limit (0.0095, 0.0110 and 0.0092 m/s in three models) | KT-2, "Expected result of this engine"; ACCEPTANCE.md section 10, item 21 | **Phase 8** (D-025). The prototypes of gate G8.1 are the first running code of this engine's contacts, and scene 1 of the solver comparison is this stack: they replace the model's margins with measured ones, and G8.1 fixes the contact frequency the margins depend on. Phase 2 (G2.7) showed the run on outside engines first: Rapier and Box3D pass the 10-cube run at every grid point (rule 1 at most 1.06 mm), Jolt at one of three (D-028) |
 | K6 | D-011, free rotation by a splitting rule: approved "with caution". The literature for the method was not opened | D-011 | **Phase 3:** AT-03-06 checks it (your words) |
 | K7 | D-016: `cbindgen` is under MPL-2.0. A build tool under that licence, or a header written by hand | D-016 | **Phase 5** decides the licence |
 | K8 | D-017, continuous collision: the cost is not measured. At 60 Hz almost every body faster than 1.2 m/s is swept | D-017 | **Phase 10** measures it |
 | K9 | D-018, friction at the limit: the cost is counted (166 arithmetic operations per pass for a point at the limit), not timed. The error table gives the largest of each sample, not a bound | D-018; `MATH.md` 9.1; benchmark row B9 | **Phase 8** times it (the prototypes of G8.1) |
-| K10 | The contact softness and slop defaults (`MATH.md` 1 and 8.3) are [PROPOSED] | D-014; `MATH.md` 8.7 | **Phase 8:** the solver comparison decides them with the solver |
+| K10 | The contact softness and slop defaults (`MATH.md` 1 and 8.3) are [PROPOSED] | D-014; `MATH.md` 8.7 | **Phase 8:** the solver comparison decides them with the solver. Before its plan run, the investigation of D-031, point 1 a, says whether a second, stiffer softness for contacts with static bodies fixes the 20-cube stack; taking one would be a decision of its own |
 | K11 | D-024's gap: the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read | D-024 | **Phases 2 and 3** test them in code |
 | K12 | A body too slow to be swept is held by its contact rows only. That the rows hold it is INFERENCE; no model has a row and a sweep together | `MATH.md` 10.2 | **Phase 10** |
-| K13 | A swept ball reports an impact speed above the ideal fall's. AT-13-07 has the derived bound, `v + (1 - 1/(2 n_sub)) g h_tick`; the fix you first preferred needs new snapshot state and was not taken | D-019 (approved 2026-12-05); `MATH.md` 9.6 | None planned. AT-13-07 runs at the Phase 13 gate |
-| K14 | Soft contacts rest a few millimetres deep under load, and joints sag by the same formula. AT-09-01's 10 mm for 15 boxes (9.73 mm on paper), KT-3 part D's 5 mm and AT-12-02's 100:1 chain (14.9 mm against 20 mm) leave little room | `MATH.md` 8.3; "Results you should know", item 2, below | The gates that run them: **Phase 2** (KT-3, outside engines), **Phases 9, 12 and 14** |
-| K15 | The model script's audit for checks that cannot fail (review 4, m5): 13 found and fixed and 12 partly vacuous fixed, against the review's 34 and 10 with no list. Review 5: fixed for every defect review 4 named; the count of 34 cannot be reconciled | NOTES.md, "Known limits" | None. Another fix run only if you order one |
-| K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | NOTES.md, "Known limits" | No phase is named for any of them |
-| K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; NOTES.md | **Phase 2** (toolchain; G2.7 on outside engines); **Phase 3** on (this engine) |
+| K13 | A swept ball reports an impact speed above the ideal fall's. AT-13-07 has the derived bound, `v + (1 - 1/(2 n_sub)) g h_tick`; the fix you first preferred needs new snapshot state and was not taken | D-019 (approved 2026-12-05); `MATH.md` 9.6 | **Phase 13** (D-025). AT-13-07 is judged at that gate (G13.7) against the derived bound: the engine stays inside it, or you decide there on the fix that needs new snapshot state. Phase 10 builds the sweep and shows the number first |
+| K14 | Soft contacts rest a few millimetres deep under load, and joints sag by the same formula. AT-09-01's 10 mm for 15 boxes (9.73 mm on paper), KT-3 part D's 5 mm and AT-12-02's 100:1 chain (14.9 mm against 20 mm) leave little room | `MATH.md` 8.3; "Results you should know", item 2, below | **Phase 8** (D-025). The depth follows from the contact softness (`MATH.md` 8.3), and the solver comparison of G8.1 decides the softness (K10); the three margins are computed there for each candidate softness. The gates of Phases 9, 12 and 14 then judge AT-09-01, AT-12-02 and KT-3 part D as written. Phase 2 ran KT-3 on outside engines (D-028): Rapier and Box3D rest 0.14 to 2.07 mm deep in part D, with a stiffer contact (60 Hz) against static bodies; Jolt rests up to 27 mm deep at half of its grid points |
+| K15 | The model script's audit for checks that cannot fail (review 4, m5): 13 found and fixed and 12 partly vacuous fixed, against the review's 34 and 10 with no list. Review 5: fixed for every defect review 4 named; the count of 34 cannot be reconciled | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phase 3** (D-025). The Phase 3 plan run writes the first oracles of the acceptance tests anew from the formulas (`ACCEPTANCE.md` section 7), which checks the numbers of the script's sections A to D a second time. An oracle that disagrees with a number the script passed is the evidence for a second audit, and you decide there |
+| K16 | Smaller gaps in tests, as fix runs 3 and 4 left them: a body that is turned and pushed by a kinematic plate is in no test; no test restores a snapshot between the two ticks in which a contact point turns kinetic; AT-08-06's ratio rule at one substep; AT-13-09's one kind of pull; AT-07-05's largest mesh | `docs/phases/phase-01/NOTES.md`, "Known limits" | **Phases 7, 8, 10 and 13** (D-025): the plan run of each gap's own phase names the gap in its PLAN.md before you lock that phase's tests. AT-07-05's largest mesh: Phase 7. AT-08-06's ratio rule at one substep, and the snapshot restored between the two ticks: Phase 8. The body turned and pushed by a plate: Phase 10. AT-13-09's one kind of pull: Phase 13. A new case changes the locked `ACCEPTANCE.md`, so it is your decision |
+| K17 | Everything is a model: one box on four corner points, one sphere, one pushed body, one stack of cubes, in Python. There is no engine | every spec; `docs/phases/phase-01/NOTES.md` | **Phase 2** (the toolchain: pinned in part A; G2.7 on outside engines: run in part B, D-028); **Phase 3** on (this engine) |
 
 ## Reminders by phase
 
@@ -143,40 +274,108 @@ The marks "unreviewed (fix run ...)" that these lists carried are gone from this
 reviews 3 and 4 read fix runs 2 to 5, review 5 read fix run 6, and you approved the
 decisions behind them on 2026-12-05. What the approval run added is unreviewed.
 
-- Before Phase 2:
-  - **G2.7 must report this engine's expected result next to the outside engines'
-    results** (your decision of 2026-12-04, D-023, point 1 c; repeated in your order of
-    2026-12-05).
-    **The engine as `MATH.md` specifies it is expected to FAIL KT-2's run with 20 cubes,
-    by tipping over at the settle check** (review 4's model and statics: a stack of
-    0.5 m cubes stands up to 12 cubes with contacts at 30 Hz and up to 19 at 60 Hz; the
-    project's model, check script V, agrees; in review 5's model the 20 cubes tip at
-    every contact frequency of the list). The run with 10 cubes settles in the model.
-    It is a known limit for Phase 9. **The G2.7 decision between Path A and Path B must
-    take into account that our own design is expected to fail this run too.**
-  - **Install Rust on this PC and pin the toolchain** (`rustc` and `cargo` were not found
-    on 2026-12-02). Pinned means a `rust-toolchain.toml` with an exact version, so that
-    every run and every reviewer builds with the same compiler.
-  - **Add the 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32`
-    and `f64`). Once the toolchain is pinned, the run tests whether Clippy takes them,
-    with or without `allow-invalid`, and brings you the result. The entries go into the
-    locked lint file `tools/gate/core-clippy.toml`, so the change itself is yours to
-    make or to unlock. No roadmap item and no prompt says this, so it lives here (D-004).
-  - Prompt 2 in `docs/prompts/PROMPTS.md` has no step for G2.7 yet. Name it when you start
-    the Phase 2 runs, or point to this line.
+- In Phase 2, after the fix run (the build run and the gate review are done):
+  - **G2.7 is reported** (D-028; `docs/phases/phase-02/G2.7-RESULTS.md`). It has this
+    engine's expected result next to the outside engines' results, as your decision of
+    2026-12-04 asked (D-023, point 1 c): **expected to FAIL KT-2's run with 20 cubes, by
+    tipping.** All three outside engines fail that run too, each in its own way. The
+    decision between Path A and Path B had to take into account that our own design is
+    expected to fail this run as well. **You decided Path A on 2026-12-08 with that in
+    view** (D-031): its condition a is the required item before Phase 8, below.
+  - It also has, next to each KT-2 verdict, how far each cube moved between tick 0 and
+    tick 60 (D-025, row K4): 25 to 32 mm for the top cube of ten in Rapier and Box3D, 105
+    to 106 mm for the top cube of twenty. Measured, not judged.
+  - **To run the kill tests again** (a new release of an engine, or this engine once it
+    exists): `tools/comparison/README.md` has the commands. The pass rules are in
+    `tools/comparison/kt/judge.py`, once, for every engine; a harness for this engine
+    would speak the same line protocol as the three that exist.
+  - **Waiting for you:** the fix patch (apply and lock) and your approval (E11). The
+    guard patch is in (D-029, approved). The gate review said PASS.
+  - **KT-3 runs with sleeping disabled** on every engine, as KT-2 does. The three
+    harnesses always did; the text says so once you apply block 1 of the fix patch
+    (D-032, point 3; BC-39). AT-13-01 to AT-13-03 are KT-3 on this engine: the Phase 13
+    plan run reads the new line with them.
+  - **G2.5 is MET** (D-032, point 6). The repository is published privately on GitHub,
+    and CI runs on every push: format, lint, tests in debug and release, the wasm32
+    build and the gate's self-test, on Windows, Linux and macOS. **CI does not run
+    `gate.py check`.** From Phase 3, gate item E5 asks that state hashes match on every
+    CI platform; the platforms are there now.
+  - **`ACCEPTANCE.md` section 7** says "no `cfg(test)` in core crates outside unit-test
+    modules (lint in Phase 2)". Done for the `not(test)` half (D-030), and the gate gets
+    its own marker for it with the fix patch (D-032, point 5). Two limits stay: no lint
+    is known for a `#[cfg(test)]` item outside a test module, and the lint of D-030 does
+    not see `#[cfg(not(any(test, ...)))]` (measured in the fix run; the marker does).
+  - **From Phase 3, with the fix patch locked: a core crate may depend on core crates
+    only, of any kind of dependency** (D-032, point 1 a). A plan run that wants proptest
+    or another tool inside a core crate needs your decision first; `acceptance` is where
+    proptest lives (D-016). **Each core `lib.rs` keeps its shape:** `//!` lines, a blank
+    line, `#![forbid(unsafe_code)]`, and no block comment or `#![doc = "..."]` above it.
   - **D-024's gap:** the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no
     second read. Phases 2 and 3 test them in code; a plan run that builds on those
-    sections should say so in its PLAN.md.
+    sections should say so in its PLAN.md. Phase 2 built on `ARCHITECTURE.md` section 1
+    and tested only this much of it: the crate names exist, and proptest's version and
+    license are as its table says. The dependency direction is not tested yet, because
+    no crate depends on another.
   - The tests found missing in Phase 1 (ACCEPTANCE.md section 6), and the five tests added
     in the fix run, have no gate number. If you want the gate to enforce them, the roadmap
     (locked) needs lines for them.
 - In Phase 3: AT-03-06 checks the rotation rule of D-011, which you approved "with
-  caution" (2026-12-05).
+  caution" (2026-12-05). Also for Phase 3:
+  - Row K15 (D-025): the plan run's oracles check the numbers of the model script's
+    sections A to D a second time. A disagreement is reported to you.
+  - The plan run says how proptest is seeded and where it keeps failing cases. CLAUDE.md
+    forbids unseeded randomness. By default proptest takes a new random seed for each
+    run and writes failing cases to files next to the tests (INFERENCE, from memory: its
+    documentation was not opened in part A).
+  - The first code in the crates brings the first dependencies between them. That is
+    when the direction of `ARCHITECTURE.md` section 1 is first tested (D-026, item 3).
+- In Phase 7: the plan run names, in its PLAN.md, the gap of row K16 for AT-07-05's
+  largest mesh (D-025).
 - Before Phase 5: Unity 6000.6.3f1 is not installed, by your decision (D-007). On 6000.3
   alone the backend spike will most likely end in "registers but cannot be selected"
   (BRIEF_CHANGES.md BC-21, not decided). The question comes back then. Also in Phase 5:
   the `cbindgen` licence question of D-016 (your words of 2026-12-05: "cbindgen licence
   decided in Phase 5").
+- **Before the Phase 8 plan run: REQUIRED, the 20-cube stack** (your condition of
+  2026-12-08; D-031, point 1 a). The Phase 8 plan run does not start until this is done
+  and reported to you. Nothing of it is done yet; you order it when you want it.
+  1. **Find out why the Phase 1 model's 20-cube stack tips over.** The model (check script
+     V of `docs/spec/check_spec_math.py`) has the 20 cubes 5.6 m from their settled pose
+     at tick 300; by statics a stack of 0.5 m cubes stands up to 12 cubes at 30 Hz. The
+     20-cube stacks of Box3D and Rapier stand (D-028).
+  2. **Find out whether a second, stiffer contact softness for contacts with static bodies
+     fixes it.** Rapier and Box3D use 60 Hz against static bodies and 30 Hz between moving
+     ones (`G2.7-RESULTS.md` section 9). `MATH.md` has one softness, `CONTACT_HERTZ`.
+  3. **The minimum to reach: Box3D v0.1.0's measured 20-cube numbers** (KT-2 as locked;
+     `G2.7-RESULTS.md` section 4; the same values in three runs):
+
+     | Grid point (`subStepCount`) | Settle | At the end of the settle: largest speed; distance from the settled pose | Rule 1, K = 1 / K = 6 | Rule 2, E_first to E_last, K = 1 / K = 6 | Rule 3, largest speed, K = 1 / K = 6 | Rules broken, K = 1 / K = 6 |
+     | --- | --- | --- | --- | --- | --- | --- |
+     | G0 (4, the default) | first try, 300 ticks | 0.0082 m/s; 6.28 mm | 14.87 mm / 409.14 mm | 12.22 to 7.85 mm / 8.82 to 409.14 mm | 0.0090 / 0.1106 m/s | 1 / 1, 2, 3 |
+     | G1 (8) | first try, 300 ticks | 0.0033 m/s; 3.03 mm | 6.95 mm / 6.28 mm | 5.29 to 2.58 mm / 4.38 to 3.38 mm | 0.0053 / 0.0043 m/s | 1 / 1 |
+     | G2 (16) | first try, 300 ticks | 0.0044 m/s; 2.70 mm | 9.55 mm / 8.76 mm | 6.99 to 2.77 mm / 6.02 to 3.57 mm | 0.0058 / 0.0052 m/s | 1 / 1 |
+
+     KT-2's own limits, for comparison: at the end of the settle every cube below
+     0.01 m/s and 0.01 rad/s and within 50 mm of its settled pose; rule 1 at most 2.0 mm;
+     rule 2 `E_last <= E_first + 0.1 mm`; rule 3 no cube faster than 0.05 m/s. **Box3D fails KT-2 with
+     these numbers. Reaching them is not passing KT-2**, and no limit of KT-2, AT-09-01 or
+     AT-14-04 is changed. The known limits K1 and K2 stand.
+  What your order leaves open, with my readings (D-031; **not confirmed by you**):
+  - Which grid point is "the minimum". My reading: G0 is the floor (Box3D at its defaults
+    against this engine at its defaults), and G1, Box3D's best, is reported next to it.
+  - What can be compared before the plan run. This engine has no solver code before
+    Phase 8, so the investigation works on a model. Today's model has the settle and no
+    corrections. The settle columns can be compared as the model is. Rules 1 to 3 need the
+    model extended by KT-2's correction procedure, or they wait for the Phase 8
+    prototypes. The investigation says which it did, and the Phase 8 plan run carries the
+    rest of the table into its PLAN.md as the minimum for the prototypes.
+  - A second softness is not decided. It would change `MATH.md` 1 and 8.3 and perhaps the
+    fixed value lists of 8.7 (D-014): a change of the solver's design, which needs your
+    decision after the investigation has reported (CLAUDE.md "Never" 13).
+  - Not to be assumed (INFERENCE; nothing was run for it): in a stack only the lowest cube
+    touches a static body, so a second softness changes one interface of twenty. Box3D
+    and Rapier have 30 Hz between moving bodies, as `MATH.md` has, and their stacks stand.
+    The cause may be the model itself, or a part of the solver other than the softness.
 - Before Phase 8: the contact softness and slop defaults (MATH.md 1 and 8.3) are
   [PROPOSED]. The solver comparison (MATH.md 8.7) decides them together with the solver.
   Its value lists and its 4 ms budget are fixed now (D-014, approved 2026-12-05). If you
@@ -211,6 +410,11 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
      group's edges (review 5, n3).
   Also for Phase 8, from the table above: the prototypes time the friction rule of
   D-018 (K9), and the solver comparison decides the contact softness (K10).
+  By D-025 (accepted on 2026-12-08): the prototypes give measured margins for KT-2's run
+  with 10 cubes (K5); the three margins of K14 are computed for each candidate softness;
+  and the Phase 8 plan run names, in its PLAN.md, two gaps of K16 (AT-08-06's ratio rule
+  at one substep; a snapshot restored between the two ticks in which a contact point
+  turns kinetic).
   An item is settled when you have decided it and DECISIONS.md records it. Until then
   it is measured and reported, and it is neither a pass nor a failure.
 - **In Phase 9: deal with the known limits** (your decisions of 2026-12-04, D-023, and
@@ -242,7 +446,29 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
      10.6 mm of the sink are still to come. 20 Hz is the softest value of the list in
      `MATH.md` 8.7 and not a default. The tick, 60, is approved and unchanged.
 - In Phase 10: measure the cost of continuous collision (D-017; your words of 2026-12-05:
-  "cost measured in Phase 10").
+  "cost measured in Phase 10"). By D-025: Phase 10 builds the sweep and shows the impact
+  speed of row K13 first, and its plan run names, in its PLAN.md, the gap of K16 for a
+  body that is turned and pushed by a kinematic plate.
+- **In Phases 12 to 14: the grab-force rule is the toolkit's headline feature** (your
+  decision of 2026-12-08; D-031, point 1 b). The rule is one sentence of `MATH.md` 11.5:
+  when the grab's force is over its limit, the joint applies exactly `F_max` along the
+  direction of the spring and damper force, not along the solved impulse. It is what
+  KT-3 tests.
+  - Phase 12 (joints): `MATH.md` 11.5 puts the grab joint with the joints, and gate item
+    G12.1 does not name it. The Phase 12 plan run says whether the grab joint is built
+    there or in Phase 13. Phase 13 (the co-op toolkit): its gate judges AT-13-01 to
+    AT-13-03, which are KT-3 parts A to D on this engine, built through `phys_toolkit`
+    (G13.1 to G13.3). Phase 14 (netcode readiness): the network lab runs a two-player
+    carry (G14.5). The plan run of each of the three phases names the rule in its PLAN.md.
+  - What stands behind "headline" today: the Phase 1 model passes KT-3 part B (0.9997 to
+    1.0000 of n x 400 N) and part C (at most 2.5e-3 J against 0.1 J), and no standard
+    joint of Rapier, Jolt Physics or Box3D passes B and C together (D-028).
+  - What does not: KT-3 part D (the cube pressed into a wall, 5 mm) is not modelled, and
+    there is no engine. **`README.md` does not name the feature** until a passing test
+    shows it (CLAUDE.md "Never" 18). To run KT-3 on this engine next to the three outside
+    engines, a harness that speaks the line protocol of `tools/comparison` is enough.
+- In Phase 13: AT-13-07 settles row K13 at gate G13.7; the plan run names, in its
+  PLAN.md, the gap of K16 for AT-13-09's one kind of pull (D-025).
 - Later (your list of 2026-12-02; not part of Phase 0 or 1):
   - P25: LEGO Voyagers as a numbered problem in PROBLEMS.md.
   - A proper assessment of Klotho (only its README was read).
@@ -251,12 +477,13 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
 
 ## What Phase 1 has produced
 
-- The documents (all approved in their decisions on 2026-12-05; none is locked yet):
+- The documents (all approved in their decisions on 2026-12-05; `ACCEPTANCE.md` is locked
+  since commit fd8a4fb, and the others are not protected files):
   - `docs/spec/ARCHITECTURE.md`, `MATH.md`, `DETERMINISM.md`, `NETCODE.md`, `FFI.md`,
     `ACCEPTANCE.md`; `docs/benchmarks/BENCHMARKS.md` (a plan; every result says NOT RUN).
   - `docs/spec/ACCEPTANCE.md` has the two kill tests (section 2) and 93 tests (section 3):
     88 from the docs run and 5 added in the first fix run. No run since added or removed
-    a test. It is protected and **not locked**. Its section 10 has the open points:
+    a test. It is **locked** (commit fd8a4fb). Its section 10 has the open points:
     item 13 (O-1), item 14 (O-2), item 17 (O-3 and O-4), item 20 (O-5) and item 21
     (KT-2). The end of its section 1 has the three PROVISIONAL rows.
   - `docs/spec/check_spec_math.py` and its saved output
@@ -282,11 +509,24 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
     `check_spec_docs.numbers.txt` to `check_spec_docs.numbers7.txt` list every number
     that a test lost or gained since the docs run, since the text that review 2 read,
     and since the end of each fix run.
+    **Since Phase 2 this script no longer runs to its end. That is expected, and the
+    script was not edited.** It pins the documents as Phase 1 left them. Before part A
+    of Phase 2 it printed 744 ok and 6 FAIL; all six came from your approval steps (the
+    brief patch and the lock). After part A it prints 558 ok and 7 FAIL and then stops
+    with an error in its group KT6, because it reads this file by its Phase 1 headings
+    ("- Before Phase 2:"). The 7 are: the brief and CLAUDE.md are no longer what the fix
+    runs left (your two patches); D-004 has its Phase 2 result; this file no longer
+    counts D-015's differences. It is not a gate item.
+    **The script is retired** (your decision of 2026-12-08, D-027, point 3). The file
+    and its saved outputs stay where they are, unedited, as the record of Phase 1. No
+    run executes it or adapts it any more. The model script
+    `docs/spec/check_spec_math.py` is not retired.
   - `docs/phases/phase-01/DECISIONS-FOR-ANDREW.md`: D-009 to D-023 in plain language, as
     fix run 6 left it, with one line that all were answered with yes on 2026-12-05. A
     summary; `docs/DECISIONS.md` is right where the two differ.
   - `docs/phases/phase-01/P01-brief.patch`: the brief wording for BC-01 to BC-04 and
-    BC-36, all accepted. **Not applied.**
+    BC-36, all accepted. **Applied by you** (commit fd8a4fb): `git apply --check
+    --reverse` passes on it, so all four blocks are in `docs/BRIEF.md`.
   - `docs/phases/phase-01/P01-fresh-context-REVIEW.md`: the review of the first text.
     `P01-fresh-context-REVIEW-2.md`: the first fix run (FAIL).
     `P01-fresh-context-REVIEW-3.md`: fix runs 2 to 4 (FAIL).
@@ -349,27 +589,51 @@ decisions behind them on 2026-12-05. What the approval run added is unreviewed.
   CLAUDE.md rule 13 asks for. The headings of D-009 to D-018 still say "(proposed)":
   they are the record of the day each was written, and the approval line under each
   entry is what counts (the file's first lines say so).
-- **Locked files: none was touched,** in any Phase 1 run. Changes that wait for you to
-  make by hand:
-  - `docs/BRIEF.md`: apply `docs/phases/phase-01/P01-brief.patch` (all four blocks are
-    accepted now; its first lines say how), then lock again. The lock code changes.
-  - `CLAUDE.md` line 4 still says "The user must be able to explain every part of it."
-    (BC-37, proposed, no patch). Until you change it, CLAUDE.md and D-008 disagree, and
-    Claude Code follows D-008.
+  Since Phase 1, all of 2026-12-08: **D-025** records your decisions of that day, and you
+  accepted its point c (the six phases). **D-026** (the scaffold choices of part A) is
+  approved (D-027, point 1). **D-027** opens part B. **D-028** is the record of the G2.7
+  results. **D-029** (the guard reads shell commands) is approved: you applied the patch.
+  **D-030** is the lint `cfg_not_test`. **D-031** records the decisions that close the
+  build run: Path A with two conditions, the guard patch, the copyright holder, the
+  layout of `tools/comparison`, G2.5 waived. **D-032** (the fix run) records your order on
+  the gate review's findings F1 to F4, the gate marker for `cfg(not(test))`, and G2.5
+  MET in place of the waiver. Choices that the runs made inside D-027 to D-032 and that
+  you have not seen are named in each entry's approval line.
+- **Locked files.** No Phase 1 run touched one. The two changes that waited for you are
+  made: the brief patch (commit fd8a4fb), and CLAUDE.md line 4 together with the 8 lint
+  entries (`docs/phases/phase-02/P02-locked-files.patch`, commit 709545e). The lock of
+  commit 709545e holds 21 files and no tests. New in it: `rust-toolchain.toml`, the five
+  `crates/<name>/clippy.toml`, `acceptance/Cargo.toml`, `acceptance/src/lib.rs` and
+  `.github/workflows/ci.yml`. The five `clippy.toml` copies were changed after that
+  lock, by the copy command you gave in the second half of part A, and your lock of
+  commit 822ad00 took them in. **Your lock of commit b974d15 is the current one:** the
+  same 21 files and no tests, with the patched guard, the self-test with 81 checks and
+  the licence line of `acceptance/Cargo.toml` (lock code 9c3e12b8346d). No run wrote a
+  locked file since. **One change waits for you:** `docs/phases/phase-02/P02-fix.patch`
+  (the fix run, D-032) changes five locked files, and its copy step changes the five
+  `crates/<name>/clippy.toml`: ten CHANGED lines at the next lock, and the same 21 files.
 - The Phase 0 patch (`docs/phases/phase-00/P00-locked-files.patch`) is **applied and
-  locked** (commit ae58d3d). Its header says so. The lint list in the locked file has
-  66 entries.
-- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31, BC-33 (on hold) and
-  BC-34; BC-37 is proposed. BC-36 is accepted (2026-12-05) and not applied. Two of the
-  open items are decided in substance by decisions you approved on 2026-12-05, and the
-  brief's own text has no change for them: BC-25 (D-010 takes the option the brief
-  allows and Phase 0 did not suggest) and BC-17 (D-013 takes the split it proposes).
-  Whether the brief should say so is a question in NOTES.md.
+  locked** (commit ae58d3d). Its header says so. The lint list in the locked file had
+  66 methods then. It has 74 since commit 709545e.
+- Still open in `docs/research/BRIEF_CHANGES.md`: BC-05 to BC-31 except BC-17 and BC-25,
+  BC-33 (on hold) and BC-34. **BC-17 and BC-25 are decided** (your decision of
+  2026-12-08; D-025, point b): BC-17 by D-013, which takes the split it proposes, and
+  BC-25 by D-010, against its own proposal. The brief's text has no change for either.
+  Applied: BC-01 to BC-04 and BC-36 (commit fd8a4fb), BC-37 and the 8 entries of BC-35
+  (commit 709545e). **BC-38** (the brief still marks the licence [PROPOSED] in sections
+  11 and 12) is decided by D-027 and not applied: no patch is written for it now, and it
+  joins the next patch of the brief (the wrap-up run's answer). **BC-39** (KT-3:
+  "Sleeping is disabled"; a change of `ACCEPTANCE.md`, ordered by you, D-032) is block 1
+  of `P02-fix.patch` and not applied yet.
 - Evidence that is not in the project: the first Phase 0 run's saved page copies and its
   reviewer's full report are in Windows temp folders (paths in
   `docs/phases/phase-00/P00-run-03-REVIEW.md`). The throwaway clones used to check
   `P01-brief.patch` are in a temp folder too; the scripts that made them are in
-  `docs/phases/phase-01/logs/`, which git ignores. Copy what you want to keep.
+  `docs/phases/phase-01/logs/`, which git ignores. The throwaway copies and clones of
+  Phase 2, part A, are in the session's temp folder; the scripts that made them and the
+  saved outputs are in `docs/phases/phase-02/logs/`, which git ignores too. The clones of
+  the fix run are in its session's temp folder; the probe files, the two scripts and the
+  saved outputs are in `docs/phases/phase-02/logs/fix/`. Copy what you want to keep.
 
 ## The record of the fix runs, in short
 
diff --git a/docs/research/BRIEF_CHANGES.md b/docs/research/BRIEF_CHANGES.md
index 168db1c..855dd90 100644
--- a/docs/research/BRIEF_CHANGES.md
+++ b/docs/research/BRIEF_CHANGES.md
@@ -27,9 +27,29 @@ updated in the Phase 1 approval run of 2026-12-05):
   old line. The exact wording is block 1 of `docs/phases/phase-01/P01-brief.patch`, for
   the user to apply by hand together with BC-01 to BC-04.
 - BC-37 (new, section 9): `CLAUDE.md` line 4 still states the "explain" requirement.
-  **Proposed.** No patch written.
-- BC-05 to BC-31: not decided. Phase 1 writes its specifications as if the brief were
-  unchanged on these points, and says so where one of them matters.
+  **Accepted by the user on 2026-12-08** (`docs/DECISIONS.md`, D-025, point a), and
+  **applied and locked by the user the same day** (commit 709545e): the sentence is gone
+  from CLAUDE.md. The change was the first block of
+  `docs/phases/phase-02/P02-locked-files.patch`.
+- BC-38 (new, section 9): the licence is **decided by the user on 2026-12-08** (MIT OR
+  Apache-2.0; `docs/DECISIONS.md`, D-027). The brief still marks it [PROPOSED] in
+  sections 11 and 12. No patch is written for the brief.
+- BC-05 to BC-31: not decided, **except BC-17 and BC-25, which are decided** (the user,
+  2026-12-08; D-025, point b): BC-17 by D-013, BC-25 by D-010. Phase 1 writes its
+  specifications as if the brief were unchanged on the others, and says so where one of them
+  matters.
+- **Added in the Phase 2 build run, part A (2026-12-08). What changed since the lines above
+  were written:**
+  - BC-01 to BC-04 and BC-36 are **applied and locked**. The user applied
+    `docs/phases/phase-01/P01-brief.patch` on 2026-12-08 (commit fd8a4fb, "P01 approved").
+    `git apply --check --reverse` of that patch passes, so all four blocks are in
+    `docs/BRIEF.md`. Where a line above says that BRIEF.md "still has the old text" or
+    "the old line", it is the record of its day.
+  - BC-35's 8 deferred entries were tested with the pinned toolchain (Rust 1.100.1,
+    Clippy 0.1.100): Clippy accepts them with no error and no warning. They are the second
+    block of `docs/phases/phase-02/P02-locked-files.patch`. **Applied and locked by the
+    user on 2026-12-08** (commit 709545e): the lint list has 74 methods, and the five
+    copies in the core crates are identical to it. D-025, point e.
 - Wording corrected in the fix run of 2026-12-01: BC-01, BC-02, BC-07 and item 1 of section 6.
 
 Evidence files: `PROBLEMS.md`, `COMPARISON.md`, `RESEARCH.md` in this folder. "R" plus a number
@@ -190,6 +210,11 @@ No formula in section 9 is wrong. Five are incomplete as test definitions.
   untrusted bytes applies to this one." Reason: R11; unified-box3d does this split. Its plain
   memory copy saves 1,000 boxes in 58 µs, where the original Box3D's serializer takes 105 µs in
   the same test.
+- **Decided (the user, 2026-12-08; `docs/DECISIONS.md` D-025, point b): by D-013.** D-013
+  takes the split this item proposes (an in-process rollback snapshot and a portable,
+  versioned image), and the user approved D-013 on 2026-12-05. The design is in
+  `docs/spec/NETCODE.md`. The brief's own text was not changed for this item: the user's
+  order names no brief change, and the sentence above is not in `docs/BRIEF.md`.
 
 ### BC-18. Section 6: divergence sources to add to the list
 - History-dependent containers (broad-phase tree order; Box3D issue 186), floating-point
@@ -242,6 +267,13 @@ No formula in section 9 is wrong. Five are incomplete as test definitions.
   proposes the other option BRIEF 8.1 allows: a full pair or contact buffer refuses the step
   with the state unchanged, and nothing is ever dropped. The reasons are there and in
   DECISIONS.md D-010. It waits for the user's decision.
+- **Decided (the user, 2026-12-08; `docs/DECISIONS.md` D-025, point b): by D-010, against
+  this item's proposal.** D-010 is the rule: a full pair or contact buffer refuses the step
+  with the world unchanged, and nothing is dropped. The user approved D-010 on 2026-12-05.
+  The default proposed in the first bullet above (drop contacts in a fixed order and finish
+  the step) is **not** taken. The sentence "It waits for the user's decision" is the record
+  of 2026-12-02. The brief's own text was not changed: BRIEF section 8.1 lets Phase 1
+  choose "per limit" between the two, and D-010 is that choice.
 
 ### BC-26. ROADMAP: compare against other engines as each feature lands
 - Today `tools/comparison` first matters in phase 14. Each differentiator in D-002 is disproved
@@ -498,7 +530,14 @@ until the user applies the patch.
   project, so ..." was removed on 2026-12-02 in Phase 0, and "I must be able to explain every
   part" on 2026-12-02 in the Phase 1 run.
 
-### BC-37. `CLAUDE.md` line 4: the "explain" requirement (new; proposed, no patch)
+### BC-37. `CLAUDE.md` line 4: the "explain" requirement (accepted and applied on 2026-12-08)
+- **Accepted by the user on 2026-12-08** ("BC-37 accepted"; `docs/DECISIONS.md` D-025,
+  point a). The change is the one given below, word for word: the sentence goes and nothing
+  takes its place. It was the first block of `docs/phases/phase-02/P02-locked-files.patch`,
+  written in the Phase 2 build run, part A. **The user applied the patch and locked
+  (commit 709545e);** Claude Code did not edit the file. CLAUDE.md now has the hash the
+  patch's header predicted. The lines below are as they were written while the item was a
+  proposal.
 - What is wrong: `CLAUDE.md` says, under its title: "The user must be able to explain every
   part of it." The user dropped that requirement on 2026-12-02 (DECISIONS.md D-008).
   CLAUDE.md is locked, and Claude Code reads it at the start of every session.
@@ -508,3 +547,57 @@ until the user applies the patch.
   accepts this, it is a one-line edit by hand, followed by a new lock.
 - Until then: CLAUDE.md and D-008 disagree on this sentence. Claude Code follows D-008, the
   later statement, and does nothing that the sentence alone would require.
+
+### BC-38. Sections 11 and 12: the licence is decided (the user's decision of 2026-12-08; the brief's text is not changed)
+- **Decided by the user on 2026-12-08:** "Licence MIT OR Apache-2.0 (set it in every
+  Cargo.toml and add both licence files)" (`docs/DECISIONS.md` D-027, point 2). Written in
+  the Phase 2 build run, part B.
+- What the brief still says: section 11, "[PROPOSED] License the engine MIT OR Apache-2.0.";
+  section 12, in the layout, "LICENSE-MIT, LICENSE-APACHE  [PROPOSED]".
+- Change, exact text, if the user wants the brief to follow: remove the mark "[PROPOSED] "
+  from the line in section 11, and the mark "[PROPOSED]" after the two file names in
+  section 12. Nothing else.
+- Not in any patch: the order names none, and BRIEF.md is locked. Until it is changed, the
+  brief and D-027 differ in these two marks only, and D-027 is the later statement. The two
+  files exist, and the manifests carry the field (`acceptance/Cargo.toml` after the user
+  applies block 3 of `docs/phases/phase-02/P02-guard.patch`).
+- Added in the Phase 2 wrap-up run (2026-12-08): the user applied block 3 (commit
+  b974d15), so all eight manifests carry the field, and named the copyright holder
+  (`docs/DECISIONS.md` D-031, point 3). **No patch for the brief is written now** (the
+  run's answer to its own question; the user can ask for one at any time): nothing reads
+  the two marks, D-027 is the statement that counts, and a patch of the brief costs the
+  user an unlock, an apply and a new lock. The two marks join the next patch of the
+  brief.
+
+### BC-39. `docs/spec/ACCEPTANCE.md`, KT-3: "Sleeping is disabled" (the user's order of 2026-12-08; in a patch, not applied)
+- **Ordered by the user** (`docs/DECISIONS.md` D-032, finding F3 of
+  `docs/phases/phase-02/P02-gate-REVIEW.md`): "add one line to KT-3 in ACCEPTANCE.md:
+  sleeping is off, as in KT-2." This is a change of the acceptance document, not of the
+  brief; it is listed here because this file is where changes to locked documents are
+  explained (CLAUDE.md). Written in the Phase 2 fix run (2026-12-09).
+- What is wrong: KT-2 says "Sleeping is **disabled**". KT-3 names sleeping nowhere and
+  says "Body settings not named here (linear and angular damping, speed limits) stay at
+  the engine's defaults". All three harnesses of `tools/comparison` ran KT-3 with
+  sleeping disabled, and `G2.7-RESULTS.md` did not say so. Read literally, KT-3 lets a
+  cube fall asleep: an engine at its defaults could then pass part C with a cube that
+  does not move (the review's section 6.3: several part C cases read exactly 0 J on
+  Box3D and Rapier with sleeping allowed).
+- Change, exact text. In KT-3, at the end of its first paragraph ("Common to all four
+  parts"), after the line that ends "from their standard joints. 60 Hz ticks.", one new
+  line:
+  `Sleeping is **disabled**, as in KT-2 (added after the G2.7 runs, which ran this way; D-032).`
+  Nothing else: no number, no rule and no other word of KT-3.
+- **A clarification, not a tuning.** The kill tests' numbers and rules were fixed before
+  any engine result existed (D-015). This line is added after the results were seen, so
+  the record says what it could and could not have changed:
+  - The G2.7 results (D-028) were already seen when the line was ordered.
+  - The runs behind those results already had sleeping disabled in KT-3. The line
+    describes them. No result of `G2.7-RESULTS.md` changes.
+  - The gate review ran KT-3 on Box3D and Rapier with sleeping at the engine's default:
+    both still FAIL. Jolt was not run that way.
+  - The words in brackets on the new line say when it was added and why.
+- For this engine: AT-13-01 to AT-13-03 are KT-3 on this engine (G13.1 to G13.3). I did
+  not check how each of them takes KT-3's setup over; the Phase 13 plan run reads the new
+  line with them (INFERENCE that it applies to them).
+- In a patch: block 1 of `docs/phases/phase-02/P02-fix.patch`. `ACCEPTANCE.md` is locked;
+  the user applies the patch and locks. **Not applied yet.**
diff --git a/docs/spec/ACCEPTANCE.md b/docs/spec/ACCEPTANCE.md
index 9b9400f..e10082b 100644
--- a/docs/spec/ACCEPTANCE.md
+++ b/docs/spec/ACCEPTANCE.md
@@ -489,6 +489,7 @@ point fixed on the cube toward a target point in the world, with its force limit
 **400 N**. Where the engine's constraint takes spring settings, they are 5 Hz and damping
 ratio 1. Otherwise its defaults are used and recorded. Outside engines build the grabber
 from their standard joints. 60 Hz ticks.
+Sleeping is **disabled**, as in KT-2 (added after the G2.7 runs, which ran this way; D-032).
 
 **Spring settings as a stiffness** (fix run 2, review 2 finding N11; unreviewed (fix run
 2)). "Spring settings" above means a frequency and a damping ratio. Where an engine's
diff --git a/rust-toolchain.toml b/rust-toolchain.toml
new file mode 100644
index 0000000..a590cb9
--- /dev/null
+++ b/rust-toolchain.toml
@@ -0,0 +1,9 @@
+# The one compiler that every run, every reviewer and CI builds with.
+# An exact version, not "stable": "stable" moves every six weeks, and a new compiler may
+# change float code generation, lints and formatting.
+# Protected by the gate. Once the user has locked this file, only the user changes it.
+[toolchain]
+channel = "1.100.1"
+profile = "minimal"
+components = ["rustfmt", "clippy"]
+targets = ["wasm32-unknown-unknown"]
diff --git a/tools/comparison/README.md b/tools/comparison/README.md
new file mode 100644
index 0000000..ed8aaf5
--- /dev/null
+++ b/tools/comparison/README.md
@@ -0,0 +1,81 @@
+# tools/comparison: the kill tests on outside engines
+
+This folder runs the two kill tests of `docs/spec/ACCEPTANCE.md` section 2 (KT-2 and KT-3) on
+other physics engines. It answers gate G2.7 of `docs/ROADMAP.md`. Results:
+`docs/phases/phase-02/G2.7-RESULTS.md` and `docs/DECISIONS.md` D-028.
+
+It is **not** part of the engine. The root `Cargo.toml` excludes it, so no physics library
+reaches the engine's workspace or its `Cargo.lock` (CLAUDE.md, "Never" 16). Nothing here is
+used by the engine's tests.
+
+## What is where
+
+| Path | What it is |
+| --- | --- |
+| `kt/judge.py` | The pass rules of KT-2 and KT-3, once, for every engine. Its negative checks give the rules made-up traces that must be rejected. |
+| `kt/driver.py` | The scenes, the inputs per tick, the rounding of KT-2 and the host loops of KT-3 part A. |
+| `kt/run.py` | Runs both tests on one engine and prints every measured value. |
+| `kt/summary.py` | Makes the tables of the results file from `results/*.json`. |
+| `kt/extra.py` | One run outside the kill test's grid, labelled and not counted: KT-2 on Rapier with its solver iterations alone at 8 and 12. |
+| `rapier/` | Harness for Rapier: its own Cargo workspace, `rapier3d = "=0.36.1"` from crates.io. |
+| `jolt/` | Harness for Jolt Physics, release tag `v5.7.0` (commit `cf16769bb0ede9c45d57d06068ff0689e9702f5c`). |
+| `box3d/` | Harness for Box3D, release tag `v0.1.0` (commit `8441b4a06d6d09dcfb0b0f704df4d847d1437b92`). |
+| `build_cpp.bat` | Builds the Jolt or the Box3D harness with the Visual Studio Build Tools. |
+| `results/` | The report (`.txt`) and the numbers (`.json`) of the last run of each engine. |
+| `target/` | Not in git: the two engines' sources, the C and C++ builds, logs. |
+
+A harness is a thin shell. It builds bodies and joints through the engine's public API, steps,
+and prints states as raw float bit patterns. It applies no force and no impulse of its own, and
+it holds no scene and no rule. All three harnesses read the same commands.
+
+## Run it
+
+```
+rem 1. engine sources (once)
+git clone --depth 1 --branch v5.7.0 https://github.com/jrouwe/JoltPhysics tools/comparison/target/src/JoltPhysics
+git clone https://github.com/erincatto/box3d tools/comparison/target/src/box3d
+git -C tools/comparison/target/src/box3d checkout v0.1.0
+
+rem 2. build (cmake, ninja and cl come from vcvars64.bat, called inside build_cpp.bat)
+cargo build --release --manifest-path tools/comparison/rapier/Cargo.toml
+tools\comparison\build_cpp.bat jolt
+tools\comparison\build_cpp.bat box3d
+
+rem 3. run
+python -I tools/comparison/kt/judge.py
+python -I tools/comparison/kt/run.py rapier
+python -I tools/comparison/kt/run.py jolt
+python -I tools/comparison/kt/run.py box3d
+python -I tools/comparison/kt/extra.py
+python -I tools/comparison/kt/summary.py
+```
+
+`build_cpp.bat` finds `vcvars64.bat` under the Visual Studio Build Tools and calls it in its
+own `cmd` process, so the shell's PATH is not changed. From Git Bash, call the batch file by
+its full Windows path: `cmd //c "$(cygpath -w "$PWD/tools/comparison/build_cpp.bat")" jolt`.
+
+`run.py` runs the pass rules' negative checks first. If one fails, it runs no engine and
+records nothing. Each run rewrites `results/<engine>.txt` and `results/<engine>.json`.
+
+## The harness commands
+
+One command per line on stdin. Only `info`, `world`, `get` and `force` answer, with one line.
+
+| Command | Meaning |
+| --- | --- |
+| `info` | Engine, version, and the defaults the harness leaves alone. |
+| `world gx gy gz mult slop ccd candidate mode` | A new, empty world. `mult`: every solver count times 1, 2 or 4. `slop`: `default` or metres. `ccd`: `default`, `off` or `on`. `candidate`: which of the engine's constraints is the grabber. `mode`: `anchor` or `kinematic`. The Rapier harness also takes one more word, `iters=N`, used by `kt/extra.py` only. |
+| `static hx hy hz px py pz friction restitution` | A static box. |
+| `cube id side mass px py pz friction restitution` | A dynamic cube, sleeping disabled. |
+| `step` | One tick of 1/60 s. |
+| `get` | Every cube's position, rotation (x y z w), linear and angular velocity, as hex `f32` bits. |
+| `set id p(3) q(4) v(3) w(3)` | Writes a cube's state, with the engine's "do not wake" option where it has one. |
+| `grab gid cube ax ay az tx ty tz` | A grabber from the cube's local point `a` to the world target `t`. |
+| `target gid tx ty tz` | Moves the grabber's world end. |
+| `release gid` | Removes the grabber. |
+| `force gid` | The joint force the engine reports, if it reports one. |
+
+## Tick numbers
+
+The state "at tick k" is the state after k steps. An input "at tick k" is applied to the state
+at tick k, before the step that leads to tick k + 1.
diff --git a/tools/comparison/box3d/CMakeLists.txt b/tools/comparison/box3d/CMakeLists.txt
new file mode 100644
index 0000000..c3a9a5f
--- /dev/null
+++ b/tools/comparison/box3d/CMakeLists.txt
@@ -0,0 +1,24 @@
+# Kill-test harness for Box3D (docs/ROADMAP.md G2.7). Not part of the engine.
+# Built by tools/comparison/build_cpp.bat, which passes BOX3D_SRC: a checkout of
+# https://github.com/erincatto/box3d at the release tag v0.1.0.
+cmake_minimum_required(VERSION 3.22)
+project(kt_box3d LANGUAGES C CXX)
+
+set(BOX3D_SRC "" CACHE PATH "Box3D source folder")
+if(NOT EXISTS "${BOX3D_SRC}/CMakeLists.txt")
+	message(FATAL_ERROR "BOX3D_SRC does not point at a Box3D checkout: '${BOX3D_SRC}'")
+endif()
+
+# Box3D's own build options stay at their defaults (single precision, SIMD on). As a
+# sub-project it builds the library only: no samples, no tests, no heavy validation.
+add_subdirectory("${BOX3D_SRC}" box3d)
+
+set(CMAKE_C_STANDARD 17)
+set(CMAKE_C_STANDARD_REQUIRED ON)
+
+add_executable(kt_box3d main.c)
+target_link_libraries(kt_box3d PRIVATE box3d)
+if(MSVC)
+	# The same C runtime as the Box3D library (it links the static one).
+	set_property(TARGET kt_box3d PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
+endif()
diff --git a/tools/comparison/box3d/main.c b/tools/comparison/box3d/main.c
new file mode 100644
index 0000000..1242e6d
--- /dev/null
+++ b/tools/comparison/box3d/main.c
@@ -0,0 +1,509 @@
+// Kill-test harness for Box3D (docs/ROADMAP.md G2.7, docs/spec/ACCEPTANCE.md KT-2 and KT-3).
+//
+// NOT engine code. A thin shell around Box3D's public API: it builds what the driver
+// (tools/comparison/kt/driver.py) asks for, steps, and prints body states as raw float bit
+// patterns. The scenes, the rounding, the host loops and every pass rule live in the Python
+// driver and judge, once, for all engines. Nothing here applies a force or an impulse: a grabber
+// is Box3D's own motor joint (KT-3, "What counts as a grabber on an outside engine").
+//
+// Candidate "motor" follows Box3D's own mouse grab (samples/sample.cpp, release v0.1.0, MIT
+// licence, Erin Catto): a motor joint with a linear spring and a largest spring force. The
+// sample's angular friction (maxVelocityTorque) is left out, because a grabber has no angular
+// part. Candidate "distance" is the distance joint as a spring with a force range.
+//
+// Protocol: one command per line on stdin (see tools/comparison/README.md). Only `info`, `world`,
+// `get` and `force` answer with one line on stdout.
+
+#include "box3d/box3d.h"
+
+#include <stdbool.h>
+#include <stdint.h>
+#include <stdio.h>
+#include <stdlib.h>
+#include <string.h>
+
+// The tick of every kill test: 60 Hz.
+#define TICK ( 1.0f / 60.0f )
+// "Usually 4" (box3d.h, b3World_Step) and the value of docs/hello.md.
+#define DEFAULT_SUB_STEPS 4
+// KT-3: "its force limited to 400 N"; "Where the engine's constraint takes spring settings, they
+// are 5 Hz and damping ratio 1." Box3D's motor joint takes a frequency and a damping ratio.
+#define GRAB_MAX_FORCE 400.0f
+#define GRAB_HERTZ 5.0f
+#define GRAB_RATIO 1.0f
+
+#define MAX_CUBES 64
+#define MAX_GRABS 16
+#define MAX_WORDS 32
+
+typedef struct Grab
+{
+	bool used;
+	b3JointId joint;
+	bool hasMover;
+	b3BodyId mover;
+} Grab;
+
+static b3WorldId s_world;
+static bool s_hasWorld = false;
+static b3BodyId s_cubes[MAX_CUBES];
+static bool s_cubeUsed[MAX_CUBES];
+static Grab s_grabs[MAX_GRABS];
+static b3BodyId s_fixed;
+static bool s_hasFixed = false;
+static int s_subSteps = DEFAULT_SUB_STEPS;
+// 0: no grabber in this world (KT-2). 1: motor joint. 2: distance joint as a spring.
+static int s_candidate = 0;
+static bool s_kinematicMode = false;
+
+static void Fail( const char* message )
+{
+	fprintf( stderr, "kt_box3d: %s\n", message );
+	exit( 2 );
+}
+
+static double Num( char** words, int count, int index )
+{
+	if ( index >= count )
+	{
+		Fail( "missing number" );
+	}
+	char* end = NULL;
+	double v = strtod( words[index], &end );
+	if ( end == words[index] || *end != 0 )
+	{
+		Fail( "bad number" );
+	}
+	return v;
+}
+
+static b3Vec3 V3( char** words, int count, int index )
+{
+	b3Vec3 v = { (float)Num( words, count, index ), (float)Num( words, count, index + 1 ), (float)Num( words, count, index + 2 ) };
+	return v;
+}
+
+static void Hex( float value )
+{
+	uint32_t bits;
+	memcpy( &bits, &value, sizeof( bits ) );
+	printf( " %08x", bits );
+}
+
+static void Hex3( b3Vec3 v )
+{
+	Hex( v.x );
+	Hex( v.y );
+	Hex( v.z );
+}
+
+static int CubeIndex( char** words, int count, int index )
+{
+	int id = (int)Num( words, count, index );
+	if ( id < 0 || id >= MAX_CUBES )
+	{
+		Fail( "cube id out of range" );
+	}
+	return id;
+}
+
+static int GrabIndex( char** words, int count, int index )
+{
+	int id = (int)Num( words, count, index );
+	if ( id < 0 || id >= MAX_GRABS )
+	{
+		Fail( "grabber id out of range" );
+	}
+	return id;
+}
+
+static void NewWorld( char** words, int count )
+{
+	// world gx gy gz mult slop ccd candidate mode
+	if ( count < 9 )
+	{
+		Fail( "world: too few words" );
+	}
+	if ( s_hasWorld )
+	{
+		b3DestroyWorld( s_world );
+	}
+	memset( s_cubeUsed, 0, sizeof( s_cubeUsed ) );
+	memset( s_grabs, 0, sizeof( s_grabs ) );
+	s_hasFixed = false;
+
+	b3WorldDef def = b3DefaultWorldDef();
+	def.gravity = V3( words, count, 1 );
+	// "Every solver count the engine has ... at twice its default; at four times."
+	// The sub-step count is the only solver count in Box3D's API.
+	s_subSteps = DEFAULT_SUB_STEPS * (int)Num( words, count, 4 );
+	if ( strcmp( words[5], "default" ) != 0 )
+	{
+		// B3_LINEAR_SLOP is a constant of the library (constants.h); there is no setting.
+		Fail( "Box3D has no setting for the contact slop" );
+	}
+	const char* continuous = "default(true)";
+	if ( strcmp( words[6], "off" ) == 0 )
+	{
+		def.enableContinuous = false;
+		continuous = "false";
+	}
+	else if ( strcmp( words[6], "on" ) == 0 )
+	{
+		def.enableContinuous = true;
+		continuous = "true";
+	}
+	else if ( strcmp( words[6], "default" ) != 0 )
+	{
+		Fail( "unknown ccd setting" );
+	}
+	if ( strcmp( words[7], "motor" ) == 0 )
+	{
+		s_candidate = 1;
+	}
+	else if ( strcmp( words[7], "distance" ) == 0 )
+	{
+		s_candidate = 2;
+	}
+	else if ( strcmp( words[7], "none" ) == 0 )
+	{
+		s_candidate = 0;
+	}
+	else
+	{
+		Fail( "unknown candidate" );
+	}
+	if ( strcmp( words[8], "anchor" ) == 0 )
+	{
+		s_kinematicMode = false;
+	}
+	else if ( strcmp( words[8], "kinematic" ) == 0 )
+	{
+		s_kinematicMode = true;
+	}
+	else
+	{
+		Fail( "unknown target mode" );
+	}
+
+	s_world = b3CreateWorld( &def );
+	s_hasWorld = true;
+	printf( "ok dt=%.9g subStepCount=%d enableContinuous=%s linear_slop=%.9g(constant) contactHertz=%.9g "
+			"contactDampingRatio=%.9g contactSpeed=%.9g maximumLinearSpeed=%.9g restitutionThreshold=%.9g "
+			"world_enableSleep=%d workerCount=%u\n",
+			(double)TICK, s_subSteps, continuous, (double)B3_LINEAR_SLOP, (double)def.contactHertz, (double)def.contactDampingRatio,
+			(double)def.contactSpeed, (double)def.maximumLinearSpeed, (double)def.restitutionThreshold, (int)def.enableSleep,
+			(unsigned)def.workerCount );
+	fflush( stdout );
+}
+
+static void AddStatic( char** words, int count )
+{
+	// static hx hy hz px py pz friction restitution
+	b3BodyDef bodyDef = b3DefaultBodyDef(); // the default type is static
+	bodyDef.position = V3( words, count, 4 );
+	b3BodyId body = b3CreateBody( s_world, &bodyDef );
+	b3Vec3 h = V3( words, count, 1 );
+	b3BoxHull hull = b3MakeBoxHull( h.x, h.y, h.z );
+	b3ShapeDef shapeDef = b3DefaultShapeDef();
+	shapeDef.baseMaterial.friction = (float)Num( words, count, 7 );
+	shapeDef.baseMaterial.restitution = (float)Num( words, count, 8 );
+	b3CreateHullShape( body, &shapeDef, &hull.base );
+}
+
+static void AddCube( char** words, int count )
+{
+	// cube id side mass px py pz friction restitution
+	int id = CubeIndex( words, count, 1 );
+	double side = Num( words, count, 2 );
+	b3BodyDef bodyDef = b3DefaultBodyDef();
+	bodyDef.type = b3_dynamicBody;
+	bodyDef.position = V3( words, count, 4 );
+	bodyDef.enableSleep = false; // "sleeping disabled" (KT-2)
+	b3BodyId body = b3CreateBody( s_world, &bodyDef );
+	b3BoxHull hull = b3MakeCubeHull( (float)( side / 2.0 ) );
+	b3ShapeDef shapeDef = b3DefaultShapeDef();
+	// Box3D takes a density. mass / side^3 gives the mass asked for, and the hull's own inertia:
+	// m s^2 / 6 for a cube.
+	shapeDef.density = (float)( Num( words, count, 3 ) / ( side * side * side ) );
+	shapeDef.baseMaterial.friction = (float)Num( words, count, 7 );
+	shapeDef.baseMaterial.restitution = (float)Num( words, count, 8 );
+	b3CreateHullShape( body, &shapeDef, &hull.base );
+	s_cubes[id] = body;
+	s_cubeUsed[id] = true;
+}
+
+static void Get( void )
+{
+	printf( "s" );
+	for ( int i = 0; i < MAX_CUBES; ++i )
+	{
+		if ( s_cubeUsed[i] == false )
+		{
+			continue;
+		}
+		b3Pos p = b3Body_GetPosition( s_cubes[i] );
+		b3Quat q = b3Body_GetRotation( s_cubes[i] );
+		Hex( (float)p.x );
+		Hex( (float)p.y );
+		Hex( (float)p.z );
+		Hex( q.v.x );
+		Hex( q.v.y );
+		Hex( q.v.z );
+		Hex( q.s );
+		Hex3( b3Body_GetLinearVelocity( s_cubes[i] ) );
+		Hex3( b3Body_GetAngularVelocity( s_cubes[i] ) );
+	}
+	printf( "\n" );
+	fflush( stdout );
+}
+
+static void Set( char** words, int count )
+{
+	// set id px py pz qx qy qz qw vx vy vz wx wy wz
+	// Box3D's setters have no "do not wake" option.
+	int id = CubeIndex( words, count, 1 );
+	if ( s_cubeUsed[id] == false )
+	{
+		Fail( "set: unknown cube" );
+	}
+	b3Pos p = { (float)Num( words, count, 2 ), (float)Num( words, count, 3 ), (float)Num( words, count, 4 ) };
+	b3Quat q;
+	q.v = V3( words, count, 5 );
+	q.s = (float)Num( words, count, 8 );
+	b3Body_SetTransform( s_cubes[id], p, q );
+	b3Body_SetLinearVelocity( s_cubes[id], V3( words, count, 9 ) );
+	b3Body_SetAngularVelocity( s_cubes[id], V3( words, count, 12 ) );
+}
+
+static void AddGrab( char** words, int count )
+{
+	// grab gid cube ax ay az tx ty tz
+	if ( s_candidate == 0 )
+	{
+		Fail( "grab: this world has no grabber candidate" );
+	}
+	int gid = GrabIndex( words, count, 1 );
+	int cube = CubeIndex( words, count, 2 );
+	if ( s_cubeUsed[cube] == false )
+	{
+		Fail( "grab: unknown cube" );
+	}
+	b3Vec3 anchor = V3( words, count, 3 );
+	b3Vec3 target = V3( words, count, 6 );
+
+	Grab grab = { 0 };
+	grab.used = true;
+	b3MotorJointDef jointDef = b3DefaultMotorJointDef();
+	b3Vec3 worldEnd = b3Vec3_zero;
+	if ( s_kinematicMode )
+	{
+		b3BodyDef bodyDef = b3DefaultBodyDef();
+		bodyDef.type = b3_kinematicBody;
+		bodyDef.position = target;
+		bodyDef.enableSleep = false;
+		grab.mover = b3CreateBody( s_world, &bodyDef );
+		grab.hasMover = true;
+		jointDef.base.bodyIdA = grab.mover;
+	}
+	else
+	{
+		if ( s_hasFixed == false )
+		{
+			// One static body at the origin: its local frame is the world frame.
+			b3BodyDef bodyDef = b3DefaultBodyDef();
+			s_fixed = b3CreateBody( s_world, &bodyDef );
+			s_hasFixed = true;
+		}
+		jointDef.base.bodyIdA = s_fixed;
+		worldEnd = target;
+	}
+	jointDef.base.localFrameA.p = worldEnd;
+	jointDef.base.bodyIdB = s_cubes[cube];
+	jointDef.base.localFrameB.p = anchor;
+	if ( s_candidate == 1 )
+	{
+		jointDef.linearHertz = GRAB_HERTZ;
+		jointDef.linearDampingRatio = GRAB_RATIO;
+		jointDef.maxSpringForce = GRAB_MAX_FORCE;
+		// Everything else stays at b3DefaultMotorJointDef: no angular spring, no velocity motor.
+		grab.joint = b3CreateMotorJoint( s_world, &jointDef );
+	}
+	else
+	{
+		b3DistanceJointDef distanceDef = b3DefaultDistanceJointDef();
+		distanceDef.base.bodyIdA = jointDef.base.bodyIdA;
+		distanceDef.base.bodyIdB = jointDef.base.bodyIdB;
+		distanceDef.base.localFrameA.p = worldEnd;
+		distanceDef.base.localFrameB.p = anchor;
+		// A grabber pulls a point to a point: rest length 0. Box3D raises a length to its
+		// smallest one, B3_LINEAR_SLOP (5 mm); the harness asks for 0 and takes what it gets.
+		distanceDef.length = 0.0f;
+		distanceDef.enableSpring = true;
+		distanceDef.hertz = GRAB_HERTZ;
+		distanceDef.dampingRatio = GRAB_RATIO;
+		distanceDef.lowerSpringForce = -GRAB_MAX_FORCE;
+		distanceDef.upperSpringForce = GRAB_MAX_FORCE;
+		// Everything else stays at b3DefaultDistanceJointDef: no length limit, no motor.
+		grab.joint = b3CreateDistanceJoint( s_world, &distanceDef );
+	}
+	s_grabs[gid] = grab;
+}
+
+static void SetTarget( char** words, int count )
+{
+	// target gid tx ty tz
+	int gid = GrabIndex( words, count, 1 );
+	if ( s_grabs[gid].used == false )
+	{
+		Fail( "target: unknown grabber" );
+	}
+	b3Vec3 target = V3( words, count, 2 );
+	if ( s_grabs[gid].hasMover )
+	{
+		b3WorldTransform xf;
+		xf.p = target;
+		xf.q = b3Quat_identity;
+		b3Body_SetTargetTransform( s_grabs[gid].mover, xf, TICK, true );
+	}
+	else
+	{
+		b3Transform frame;
+		frame.p = target;
+		frame.q = b3Quat_identity;
+		b3Joint_SetLocalFrameA( s_grabs[gid].joint, frame );
+	}
+}
+
+static void Release( char** words, int count )
+{
+	int gid = GrabIndex( words, count, 1 );
+	if ( s_grabs[gid].used == false )
+	{
+		Fail( "release: unknown grabber" );
+	}
+	b3DestroyJoint( s_grabs[gid].joint, true );
+	if ( s_grabs[gid].hasMover )
+	{
+		b3DestroyBody( s_grabs[gid].mover );
+	}
+	s_grabs[gid].used = false;
+}
+
+static void Force( char** words, int count )
+{
+	int gid = GrabIndex( words, count, 1 );
+	if ( s_grabs[gid].used == false )
+	{
+		Fail( "force: unknown grabber" );
+	}
+	printf( "f" );
+	Hex3( b3Joint_GetConstraintForce( s_grabs[gid].joint ) );
+	printf( "\n" );
+	fflush( stdout );
+}
+
+static void Info( void )
+{
+	b3Version version = b3GetVersion();
+	b3WorldDef worldDef = b3DefaultWorldDef();
+	b3BodyDef bodyDef = b3DefaultBodyDef();
+	printf( "info engine=Box3D version=%d.%d.%d real=%s default_subStepCount=%d linear_slop=%.9g(constant,no_setting) "
+			"default_enableContinuous=%d body_linearDamping=%.9g body_angularDamping=%.9g body_isBullet_default=%d "
+			"body_allowFastRotation=%d body_enableContactRecycling=%d friction_combine=sqrt(f1*f2) restitution_combine=max "
+			"grab_spring_form=frequency_and_damping_ratio grab_hertz=%.9g grab_ratio=%.9g grab_max_force=%.9g "
+			"joint_force_unit=N(b3Joint_GetConstraintForce) threads=1 workerCount_default=%u\n",
+			version.major, version.minor, version.revision,
+#if defined( BOX3D_DOUBLE_PRECISION )
+			"f64_positions",
+#else
+			"f32",
+#endif
+			DEFAULT_SUB_STEPS, (double)B3_LINEAR_SLOP, (int)worldDef.enableContinuous, (double)bodyDef.linearDamping,
+			(double)bodyDef.angularDamping, (int)bodyDef.isBullet, (int)bodyDef.allowFastRotation, (int)bodyDef.enableContactRecycling,
+			(double)GRAB_HERTZ, (double)GRAB_RATIO, (double)GRAB_MAX_FORCE, (unsigned)worldDef.workerCount );
+	fflush( stdout );
+}
+
+int main( void )
+{
+	static char line[4096];
+	while ( fgets( line, sizeof( line ), stdin ) != NULL )
+	{
+		char* words[MAX_WORDS];
+		int count = 0;
+		for ( char* word = strtok( line, " \t\r\n" ); word != NULL && count < MAX_WORDS; word = strtok( NULL, " \t\r\n" ) )
+		{
+			words[count++] = word;
+		}
+		if ( count == 0 )
+		{
+			continue;
+		}
+		const char* cmd = words[0];
+		if ( strcmp( cmd, "info" ) == 0 )
+		{
+			Info();
+		}
+		else if ( strcmp( cmd, "world" ) == 0 )
+		{
+			NewWorld( words, count );
+		}
+		else if ( strcmp( cmd, "quit" ) == 0 )
+		{
+			break;
+		}
+		else
+		{
+			if ( s_hasWorld == false )
+			{
+				Fail( "no world yet" );
+			}
+			if ( strcmp( cmd, "static" ) == 0 )
+			{
+				AddStatic( words, count );
+			}
+			else if ( strcmp( cmd, "cube" ) == 0 )
+			{
+				AddCube( words, count );
+			}
+			else if ( strcmp( cmd, "step" ) == 0 )
+			{
+				b3World_Step( s_world, TICK, s_subSteps );
+			}
+			else if ( strcmp( cmd, "get" ) == 0 )
+			{
+				Get();
+			}
+			else if ( strcmp( cmd, "set" ) == 0 )
+			{
+				Set( words, count );
+			}
+			else if ( strcmp( cmd, "grab" ) == 0 )
+			{
+				AddGrab( words, count );
+			}
+			else if ( strcmp( cmd, "target" ) == 0 )
+			{
+				SetTarget( words, count );
+			}
+			else if ( strcmp( cmd, "release" ) == 0 )
+			{
+				Release( words, count );
+			}
+			else if ( strcmp( cmd, "force" ) == 0 )
+			{
+				Force( words, count );
+			}
+			else
+			{
+				Fail( "unknown command" );
+			}
+		}
+	}
+	if ( s_hasWorld )
+	{
+		b3DestroyWorld( s_world );
+	}
+	return 0;
+}
diff --git a/tools/comparison/build_cpp.bat b/tools/comparison/build_cpp.bat
new file mode 100644
index 0000000..e42c3b1
--- /dev/null
+++ b/tools/comparison/build_cpp.bat
@@ -0,0 +1,35 @@
+@echo off
+rem Builds one C or C++ kill-test harness (docs/ROADMAP.md G2.7):   build_cpp.bat jolt|box3d
+rem
+rem cmake, ninja and cl come from the Visual Studio Build Tools. This file calls vcvars64.bat
+rem inside its own cmd process, so the PATH of the user's shell is not changed.
+setlocal
+
+set "ENGINE=%~1"
+if "%ENGINE%"=="jolt" set "SRCVAR=JOLT_SRC" & set "SRCDIR=JoltPhysics" & goto :known
+if "%ENGINE%"=="box3d" set "SRCVAR=BOX3D_SRC" & set "SRCDIR=box3d" & goto :known
+echo usage: build_cpp.bat jolt^|box3d
+exit /b 2
+:known
+
+set "VCVARS=%ProgramFiles(x86)%\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
+if exist "%VCVARS%" goto :found
+set "VCVARS=%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
+if exist "%VCVARS%" goto :found
+echo vcvars64.bat was not found under the Visual Studio Build Tools install.
+exit /b 1
+:found
+echo build_cpp.bat: using "%VCVARS%"
+call "%VCVARS%" >nul
+if errorlevel 1 exit /b 1
+
+set "HERE=%~dp0"
+set "SRC=%HERE%target\src\%SRCDIR%"
+set "OUT=%HERE%target\build\%ENGINE%"
+if not exist "%SRC%" echo The engine source is missing: "%SRC%" (see tools\comparison\README.md) & exit /b 1
+
+cmake -S "%HERE%%ENGINE%" -B "%OUT%" -G Ninja -DCMAKE_BUILD_TYPE=Release "-D%SRCVAR%=%SRC%" "-DFETCHCONTENT_BASE_DIR=%OUT%\_deps"
+if errorlevel 1 exit /b 1
+cmake --build "%OUT%"
+if errorlevel 1 exit /b 1
+echo build_cpp.bat: built %ENGINE% in "%OUT%"
diff --git a/tools/comparison/jolt/CMakeLists.txt b/tools/comparison/jolt/CMakeLists.txt
new file mode 100644
index 0000000..f6dc193
--- /dev/null
+++ b/tools/comparison/jolt/CMakeLists.txt
@@ -0,0 +1,32 @@
+# Kill-test harness for Jolt Physics (docs/ROADMAP.md G2.7). Not part of the engine.
+# Built by tools/comparison/build_cpp.bat, which passes JOLT_SRC: a checkout of
+# https://github.com/jrouwe/JoltPhysics at the release tag v5.7.0.
+cmake_minimum_required(VERSION 3.22)
+project(kt_jolt LANGUAGES CXX)
+
+set(JOLT_SRC "" CACHE PATH "Jolt Physics source folder")
+if(NOT EXISTS "${JOLT_SRC}/Build/CMakeLists.txt")
+	message(FATAL_ERROR "JOLT_SRC does not point at a Jolt Physics checkout: '${JOLT_SRC}'")
+endif()
+
+# Jolt's own build options stay at their defaults (single precision, no cross-platform
+# determinism mode, AVX2, link-time optimisation). Only the programs this harness does not
+# need are switched off.
+set(TARGET_UNIT_TESTS OFF CACHE BOOL "" FORCE)
+set(TARGET_HELLO_WORLD OFF CACHE BOOL "" FORCE)
+set(TARGET_PERFORMANCE_TEST OFF CACHE BOOL "" FORCE)
+set(TARGET_SAMPLES OFF CACHE BOOL "" FORCE)
+set(TARGET_VIEWER OFF CACHE BOOL "" FORCE)
+set(ENABLE_INSTALL OFF CACHE BOOL "" FORCE)
+
+add_subdirectory("${JOLT_SRC}/Build" jolt)
+
+set(CMAKE_CXX_STANDARD 17)
+set(CMAKE_CXX_STANDARD_REQUIRED ON)
+
+add_executable(kt_jolt main.cpp)
+target_link_libraries(kt_jolt PRIVATE Jolt)
+if(MSVC)
+	# The same C runtime as the Jolt library (its default is the static one).
+	set_property(TARGET kt_jolt PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
+endif()
diff --git a/tools/comparison/jolt/main.cpp b/tools/comparison/jolt/main.cpp
new file mode 100644
index 0000000..e333c8d
--- /dev/null
+++ b/tools/comparison/jolt/main.cpp
@@ -0,0 +1,542 @@
+// Kill-test harness for Jolt Physics (docs/ROADMAP.md G2.7, docs/spec/ACCEPTANCE.md KT-2 and KT-3).
+//
+// NOT engine code. A thin shell around Jolt's public API: it builds what the driver
+// (tools/comparison/kt/driver.py) asks for, steps, and prints body states as raw float bit
+// patterns. The scenes, the rounding, the host loops and every pass rule live in the Python
+// driver and judge, once, for all engines. Nothing here applies a force or an impulse: a grabber
+// is one of Jolt's own constraints (KT-3, "What counts as a grabber on an outside engine").
+//
+// The set-up code (layers, filters, allocator, job system) follows Jolt's own
+// HelloWorld/HelloWorld.cpp (MIT licence, Jorrit Rouwe), release v5.7.0.
+//
+// Protocol: one command per line on stdin (see tools/comparison/README.md). Only `info`, `world`,
+// `get` and `force` answer with one line on stdout.
+
+#include <Jolt/Jolt.h>
+
+#include <Jolt/Core/Factory.h>
+#include <Jolt/Core/JobSystemThreadPool.h>
+#include <Jolt/Core/TempAllocator.h>
+#include <Jolt/Physics/Body/BodyCreationSettings.h>
+#include <Jolt/Physics/Body/BodyLockMulti.h>
+#include <Jolt/Physics/Collision/Shape/BoxShape.h>
+#include <Jolt/Physics/Collision/Shape/SphereShape.h>
+#include <Jolt/Physics/Constraints/SixDOFConstraint.h>
+#include <Jolt/Physics/PhysicsSettings.h>
+#include <Jolt/Physics/PhysicsSystem.h>
+#include <Jolt/RegisterTypes.h>
+
+#include <cstdarg>
+#include <cstdio>
+#include <cstdlib>
+#include <cstring>
+#include <iostream>
+#include <map>
+#include <memory>
+#include <sstream>
+#include <string>
+#include <thread>
+#include <vector>
+
+JPH_SUPPRESS_WARNINGS
+
+using namespace JPH;
+
+// The tick of every kill test: 60 Hz.
+static const float cTick = 1.0f / 60.0f;
+// KT-3: "its force limited to 400 N"; "Where the engine's constraint takes spring settings, they
+// are 5 Hz and damping ratio 1." Jolt's motor takes a frequency and a damping ratio.
+static const float cGrabMaxForce = 400.0f;
+static const float cGrabHertz = 5.0f;
+static const float cGrabRatio = 1.0f;
+
+[[noreturn]] static void Fail(const std::string &inMessage)
+{
+	std::fprintf(stderr, "kt_jolt: %s\n", inMessage.c_str());
+	std::exit(2);
+}
+
+static void TraceImpl(const char *inFMT, ...)
+{
+	va_list list;
+	va_start(list, inFMT);
+	char buffer[1024];
+	vsnprintf(buffer, sizeof(buffer), inFMT, list);
+	va_end(list);
+	std::fprintf(stderr, "kt_jolt trace: %s\n", buffer);
+}
+
+#ifdef JPH_ENABLE_ASSERTS
+static bool AssertFailedImpl(const char *inExpression, const char *inMessage, const char *inFile, uint inLine)
+{
+	std::fprintf(stderr, "kt_jolt assert: %s:%u: (%s) %s\n", inFile, inLine, inExpression, inMessage != nullptr ? inMessage : "");
+	return true;
+}
+#endif
+
+namespace Layers
+{
+	static constexpr ObjectLayer NON_MOVING = 0;
+	static constexpr ObjectLayer MOVING = 1;
+	// The kinematic bodies that carry a grabber's world end. They touch nothing.
+	static constexpr ObjectLayer NO_COLLIDE = 2;
+	static constexpr ObjectLayer NUM_LAYERS = 3;
+}
+
+class ObjectLayerPairFilterImpl : public ObjectLayerPairFilter
+{
+public:
+	virtual bool ShouldCollide(ObjectLayer inObject1, ObjectLayer inObject2) const override
+	{
+		switch (inObject1)
+		{
+		case Layers::NON_MOVING:
+			return inObject2 == Layers::MOVING;
+		case Layers::MOVING:
+			return inObject2 != Layers::NO_COLLIDE;
+		default:
+			return false;
+		}
+	}
+};
+
+namespace BroadPhaseLayers
+{
+	static constexpr BroadPhaseLayer NON_MOVING(0);
+	static constexpr BroadPhaseLayer MOVING(1);
+	static constexpr uint NUM_LAYERS(2);
+}
+
+class BPLayerInterfaceImpl final : public BroadPhaseLayerInterface
+{
+public:
+	virtual uint GetNumBroadPhaseLayers() const override { return BroadPhaseLayers::NUM_LAYERS; }
+	virtual BroadPhaseLayer GetBroadPhaseLayer(ObjectLayer inLayer) const override
+	{
+		return inLayer == Layers::NON_MOVING ? BroadPhaseLayers::NON_MOVING : BroadPhaseLayers::MOVING;
+	}
+#if defined(JPH_EXTERNAL_PROFILE) || defined(JPH_PROFILE_ENABLED)
+	virtual const char *GetBroadPhaseLayerName(BroadPhaseLayer inLayer) const override
+	{
+		return inLayer == BroadPhaseLayers::NON_MOVING ? "NON_MOVING" : "MOVING";
+	}
+#endif
+};
+
+class ObjectVsBroadPhaseLayerFilterImpl : public ObjectVsBroadPhaseLayerFilter
+{
+public:
+	virtual bool ShouldCollide(ObjectLayer inLayer1, BroadPhaseLayer inLayer2) const override
+	{
+		switch (inLayer1)
+		{
+		case Layers::NON_MOVING:
+			return inLayer2 == BroadPhaseLayers::MOVING;
+		case Layers::MOVING:
+			return true;
+		default:
+			return false;
+		}
+	}
+};
+
+enum class ETargetMode
+{
+	// The world end is Body::sFixedToWorld; the driver moves the motor's target position.
+	Anchor,
+	// The world end is a kinematic body; the driver moves it with BodyInterface::MoveKinematic.
+	Kinematic,
+};
+
+struct Grab
+{
+	Ref<SixDOFConstraint> mConstraint;
+	BodyID mMover;	   // invalid in anchor mode
+	Vec3 mFirstTarget; // anchor mode: the target the constraint was created with
+};
+
+struct Sim
+{
+	BPLayerInterfaceImpl mBroadPhaseLayers;
+	ObjectVsBroadPhaseLayerFilterImpl mObjectVsBroadPhase;
+	ObjectLayerPairFilterImpl mObjectVsObject;
+	PhysicsSystem mSystem;
+	std::map<unsigned, BodyID> mCubes;
+	std::map<unsigned, Grab> mGrabs;
+	int mCollisionSteps = 1;
+	bool mHasCandidate = false;
+	ETargetMode mMode = ETargetMode::Anchor;
+	EMotionQuality mCubeQuality = EMotionQuality::Discrete;
+};
+
+static double Num(const std::vector<std::string> &inWords, size_t inIndex)
+{
+	if (inIndex >= inWords.size())
+		Fail("missing number in: " + inWords[0]);
+	char *end = nullptr;
+	double v = std::strtod(inWords[inIndex].c_str(), &end);
+	if (end == inWords[inIndex].c_str() || *end != 0)
+		Fail("bad number '" + inWords[inIndex] + "' in: " + inWords[0]);
+	return v;
+}
+
+static Vec3 V3(const std::vector<std::string> &inWords, size_t inIndex)
+{
+	return Vec3(float(Num(inWords, inIndex)), float(Num(inWords, inIndex + 1)), float(Num(inWords, inIndex + 2)));
+}
+
+static void Hex(std::string &ioOut, float inValue)
+{
+	uint32 bits;
+	std::memcpy(&bits, &inValue, sizeof(bits));
+	char buffer[16];
+	std::snprintf(buffer, sizeof(buffer), " %08x", bits);
+	ioOut += buffer;
+}
+
+static void Hex3(std::string &ioOut, Vec3Arg inValue)
+{
+	Hex(ioOut, inValue.GetX());
+	Hex(ioOut, inValue.GetY());
+	Hex(ioOut, inValue.GetZ());
+}
+
+static std::unique_ptr<Sim> NewWorld(const std::vector<std::string> &inWords, std::string &outReply)
+{
+	// world gx gy gz mult slop ccd candidate mode
+	std::unique_ptr<Sim> sim(new Sim);
+	// Capacities as in HelloWorld; the kill tests use at most 21 bodies.
+	sim->mSystem.Init(1024, 0, 1024, 1024, sim->mBroadPhaseLayers, sim->mObjectVsBroadPhase, sim->mObjectVsObject);
+	sim->mSystem.SetGravity(V3(inWords, 1));
+
+	int mult = int(Num(inWords, 4));
+	PhysicsSettings defaults;
+	PhysicsSettings settings;
+	// "Every solver count the engine has ... at twice its default; at four times."
+	settings.mNumVelocitySteps = defaults.mNumVelocitySteps * uint(mult);
+	settings.mNumPositionSteps = defaults.mNumPositionSteps * uint(mult);
+	sim->mCollisionSteps = 1 * mult; // HelloWorld's cCollisionSteps = 1 is Jolt's documented default
+	if (inWords[5] != "default")
+		settings.mPenetrationSlop = float(Num(inWords, 5));
+	sim->mSystem.SetPhysicsSettings(settings);
+
+	const char *quality = "default(Discrete)";
+	if (inWords[6] == "off")
+	{
+		sim->mCubeQuality = EMotionQuality::Discrete;
+		quality = "Discrete";
+	}
+	else if (inWords[6] == "on")
+	{
+		sim->mCubeQuality = EMotionQuality::LinearCast;
+		quality = "LinearCast";
+	}
+	else if (inWords[6] != "default")
+		Fail("unknown ccd setting " + inWords[6]);
+
+	if (inWords[7] == "sixdof")
+		sim->mHasCandidate = true;
+	else if (inWords[7] != "none")
+		Fail("unknown candidate " + inWords[7]);
+
+	if (inWords[8] == "anchor")
+		sim->mMode = ETargetMode::Anchor;
+	else if (inWords[8] == "kinematic")
+		sim->mMode = ETargetMode::Kinematic;
+	else
+		Fail("unknown target mode " + inWords[8]);
+
+	char buffer[1024];
+	std::snprintf(buffer, sizeof(buffer),
+		"ok dt=%.9g collision_steps=%d mNumVelocitySteps=%u mNumPositionSteps=%u mPenetrationSlop=%.9g "
+		"mBaumgarte=%.9g mSpeculativeContactDistance=%.9g mLinearCastThreshold=%.9g mLinearCastMaxPenetration=%.9g "
+		"mMinVelocityForRestitution=%.9g mConstraintWarmStart=%d mUseBodyPairContactCache=%d mUseManifoldReduction=%d "
+		"mUseLargeIslandSplitter=%d cube_motion_quality=%s",
+		double(cTick), sim->mCollisionSteps, settings.mNumVelocitySteps, settings.mNumPositionSteps, double(settings.mPenetrationSlop),
+		double(settings.mBaumgarte), double(settings.mSpeculativeContactDistance), double(settings.mLinearCastThreshold),
+		double(settings.mLinearCastMaxPenetration), double(settings.mMinVelocityForRestitution), int(settings.mConstraintWarmStart),
+		int(settings.mUseBodyPairContactCache), int(settings.mUseManifoldReduction), int(settings.mUseLargeIslandSplitter), quality);
+	outReply = buffer;
+	return sim;
+}
+
+static ShapeRefC MakeBox(Vec3Arg inHalfExtent)
+{
+	// Default convex radius (cDefaultConvexRadius = 0.05 m): Jolt rounds the box's edges inside
+	// the given half extent, the outer size is unchanged.
+	BoxShapeSettings settings(inHalfExtent);
+	ShapeSettings::ShapeResult result = settings.Create();
+	if (result.HasError())
+		Fail(std::string("box shape: ") + result.GetError().c_str());
+	return result.Get();
+}
+
+static void AddStatic(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	// static hx hy hz px py pz friction restitution
+	BodyCreationSettings settings(MakeBox(V3(inWords, 1)), RVec3(V3(inWords, 4)), Quat::sIdentity(), EMotionType::Static, Layers::NON_MOVING);
+	settings.mFriction = float(Num(inWords, 7));
+	settings.mRestitution = float(Num(inWords, 8));
+	BodyID id = ioSim.mSystem.GetBodyInterface().CreateAndAddBody(settings, EActivation::DontActivate);
+	if (id.IsInvalid())
+		Fail("could not create a static body");
+}
+
+static void AddCube(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	// cube id side mass px py pz friction restitution
+	unsigned id = unsigned(Num(inWords, 1));
+	float half = float(Num(inWords, 2) / 2.0);
+	BodyCreationSettings settings(MakeBox(Vec3::sReplicate(half)), RVec3(V3(inWords, 4)), Quat::sIdentity(), EMotionType::Dynamic, Layers::MOVING);
+	// Mass as given; Jolt scales the box's own inertia to it: m s^2 / 6 for a cube.
+	settings.mOverrideMassProperties = EOverrideMassProperties::CalculateInertia;
+	settings.mMassPropertiesOverride.mMass = float(Num(inWords, 3));
+	settings.mFriction = float(Num(inWords, 7));
+	settings.mRestitution = float(Num(inWords, 8));
+	settings.mAllowSleeping = false; // "sleeping disabled" (KT-2)
+	settings.mMotionQuality = ioSim.mCubeQuality;
+	BodyID body = ioSim.mSystem.GetBodyInterface().CreateAndAddBody(settings, EActivation::Activate);
+	if (body.IsInvalid())
+		Fail("could not create a cube");
+	ioSim.mCubes[id] = body;
+}
+
+static std::string Get(Sim &ioSim)
+{
+	std::string out = "s";
+	BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
+	for (const auto &entry : ioSim.mCubes)
+	{
+		RVec3 position;
+		Quat rotation;
+		Vec3 linear, angular;
+		bi.GetPositionAndRotation(entry.second, position, rotation);
+		bi.GetLinearAndAngularVelocity(entry.second, linear, angular);
+		Hex3(out, Vec3(position));
+		Hex(out, rotation.GetX());
+		Hex(out, rotation.GetY());
+		Hex(out, rotation.GetZ());
+		Hex(out, rotation.GetW());
+		Hex3(out, linear);
+		Hex3(out, angular);
+	}
+	return out;
+}
+
+static void Set(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	// set id px py pz qx qy qz qw vx vy vz wx wy wz
+	auto found = ioSim.mCubes.find(unsigned(Num(inWords, 1)));
+	if (found == ioSim.mCubes.end())
+		Fail("set: unknown cube");
+	BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
+	Quat rotation(float(Num(inWords, 5)), float(Num(inWords, 6)), float(Num(inWords, 7)), float(Num(inWords, 8)));
+	// Position and rotation have Jolt's "do not wake" option. The velocity setter has none.
+	bi.SetPositionAndRotation(found->second, RVec3(V3(inWords, 2)), rotation, EActivation::DontActivate);
+	bi.SetLinearAndAngularVelocity(found->second, V3(inWords, 9), V3(inWords, 12));
+}
+
+static void AddGrab(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	// grab gid cube ax ay az tx ty tz
+	if (!ioSim.mHasCandidate)
+		Fail("grab: this world has no grabber candidate");
+	unsigned gid = unsigned(Num(inWords, 1));
+	auto cube = ioSim.mCubes.find(unsigned(Num(inWords, 2)));
+	if (cube == ioSim.mCubes.end())
+		Fail("grab: unknown cube");
+	Vec3 anchor = V3(inWords, 3);
+	Vec3 target = V3(inWords, 6);
+	BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
+
+	Grab grab;
+	grab.mFirstTarget = target;
+	SixDOFConstraintSettings settings;
+	// Every axis is free by default; nothing is locked or limited. The three translation axes
+	// get a position motor each. No rotation motor: the grabber has no angular part.
+	settings.mSpace = EConstraintSpace::LocalToBodyCOM;
+	settings.mPosition2 = RVec3(anchor);
+	for (int axis = SixDOFConstraintSettings::TranslationX; axis <= SixDOFConstraintSettings::TranslationZ; ++axis)
+	{
+		settings.mMotorSettings[axis] = MotorSettings(cGrabHertz, cGrabRatio);
+		settings.mMotorSettings[axis].SetForceLimit(cGrabMaxForce);
+	}
+
+	const BodyLockInterface &locks = ioSim.mSystem.GetBodyLockInterface();
+	if (ioSim.mMode == ETargetMode::Anchor)
+	{
+		// Body::sFixedToWorld sits at the origin, so its local frame is the world frame.
+		settings.mPosition1 = RVec3(target);
+		BodyLockWrite lock(locks, cube->second);
+		if (!lock.Succeeded())
+			Fail("grab: could not lock the cube");
+		grab.mConstraint = static_cast<SixDOFConstraint *>(settings.Create(Body::sFixedToWorld, lock.GetBody()));
+	}
+	else
+	{
+		BodyCreationSettings mover(new SphereShape(0.01f), RVec3(target), Quat::sIdentity(), EMotionType::Kinematic, Layers::NO_COLLIDE);
+		mover.mAllowSleeping = false;
+		grab.mMover = bi.CreateAndAddBody(mover, EActivation::Activate);
+		if (grab.mMover.IsInvalid())
+			Fail("grab: could not create the kinematic body");
+		settings.mPosition1 = RVec3::sZero();
+		BodyID ids[2] = { grab.mMover, cube->second };
+		BodyLockMultiWrite lock(locks, ids, 2);
+		Body *mover_body = lock.GetBody(0);
+		Body *cube_body = lock.GetBody(1);
+		if (mover_body == nullptr || cube_body == nullptr)
+			Fail("grab: could not lock the bodies");
+		grab.mConstraint = static_cast<SixDOFConstraint *>(settings.Create(*mover_body, *cube_body));
+	}
+	for (int axis = SixDOFConstraintSettings::TranslationX; axis <= SixDOFConstraintSettings::TranslationZ; ++axis)
+		grab.mConstraint->SetMotorState(SixDOFConstraintSettings::EAxis(axis), EMotorState::Position);
+	grab.mConstraint->SetTargetPositionCS(Vec3::sZero());
+	ioSim.mSystem.AddConstraint(grab.mConstraint);
+	ioSim.mGrabs[gid] = grab;
+}
+
+static void SetTarget(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	// target gid tx ty tz
+	auto found = ioSim.mGrabs.find(unsigned(Num(inWords, 1)));
+	if (found == ioSim.mGrabs.end())
+		Fail("target: unknown grabber");
+	Vec3 target = V3(inWords, 2);
+	if (ioSim.mMode == ETargetMode::Anchor)
+		// The motor drives (anchor on the cube) - (anchor in the world) to this offset.
+		found->second.mConstraint->SetTargetPositionCS(target - found->second.mFirstTarget);
+	else
+		ioSim.mSystem.GetBodyInterface().MoveKinematic(found->second.mMover, RVec3(target), Quat::sIdentity(), cTick);
+}
+
+static void Release(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	auto found = ioSim.mGrabs.find(unsigned(Num(inWords, 1)));
+	if (found == ioSim.mGrabs.end())
+		Fail("release: unknown grabber");
+	ioSim.mSystem.RemoveConstraint(found->second.mConstraint);
+	if (!found->second.mMover.IsInvalid())
+	{
+		BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
+		bi.RemoveBody(found->second.mMover);
+		bi.DestroyBody(found->second.mMover);
+	}
+	ioSim.mGrabs.erase(found);
+}
+
+static std::string Force(Sim &ioSim, const std::vector<std::string> &inWords)
+{
+	// Jolt reports the motor's impulse of the last (sub)step; force = impulse / (sub)step length.
+	auto found = ioSim.mGrabs.find(unsigned(Num(inWords, 1)));
+	if (found == ioSim.mGrabs.end())
+		Fail("force: unknown grabber");
+	Vec3 lambda = found->second.mConstraint->GetTotalLambdaMotorTranslation();
+	std::string out = "f";
+	Hex3(out, lambda / (cTick / float(ioSim.mCollisionSteps)));
+	return out;
+}
+
+static std::string Info(unsigned inThreads)
+{
+	PhysicsSettings settings;
+	BodyCreationSettings body;
+	char buffer[1536];
+	std::snprintf(buffer, sizeof(buffer),
+		"info engine=JoltPhysics version=%d.%d.%d real=%s default_collision_steps=1 default_mNumVelocitySteps=%u default_mNumPositionSteps=%u "
+		"default_mPenetrationSlop=%.9g body_mLinearDamping=%.9g body_mAngularDamping=%.9g body_mMaxLinearVelocity=%.9g "
+		"body_mMaxAngularVelocity=%.9g body_mApplyGyroscopicForce=%d body_mMotionQuality_default=Discrete "
+		"box_convex_radius=%.9g friction_combine=sqrt(f1*f2) restitution_combine=max "
+		"grab_spring_form=frequency_and_damping_ratio grab_hertz=%.9g grab_ratio=%.9g grab_max_force=%.9g "
+		"joint_force_unit=N(motor_lambda/substep) threads=%u job_system=JobSystemThreadPool",
+		JPH_VERSION_MAJOR, JPH_VERSION_MINOR, JPH_VERSION_PATCH,
+#ifdef JPH_DOUBLE_PRECISION
+		"f64_positions",
+#else
+		"f32",
+#endif
+		settings.mNumVelocitySteps, settings.mNumPositionSteps, double(settings.mPenetrationSlop), double(body.mLinearDamping),
+		double(body.mAngularDamping), double(body.mMaxLinearVelocity), double(body.mMaxAngularVelocity), int(body.mApplyGyroscopicForce),
+		double(cDefaultConvexRadius), double(cGrabHertz), double(cGrabRatio), double(cGrabMaxForce), inThreads);
+	return buffer;
+}
+
+int main()
+{
+	RegisterDefaultAllocator();
+	Trace = TraceImpl;
+	JPH_IF_ENABLE_ASSERTS(AssertFailed = AssertFailedImpl;)
+	Factory::sInstance = new Factory();
+	RegisterTypes();
+
+	// As HelloWorld: a 10 MB temp allocator and a thread pool with one thread less than the
+	// machine has. Jolt documents its simulation as deterministic for any thread count.
+	TempAllocatorImpl temp_allocator(10 * 1024 * 1024);
+	unsigned threads = std::thread::hardware_concurrency() > 1 ? std::thread::hardware_concurrency() - 1 : 1;
+	JobSystemThreadPool job_system(cMaxPhysicsJobs, cMaxPhysicsBarriers, int(threads));
+
+	std::unique_ptr<Sim> sim;
+	std::string line;
+	while (std::getline(std::cin, line))
+	{
+		std::istringstream stream(line);
+		std::vector<std::string> words;
+		for (std::string word; stream >> word;)
+			words.push_back(word);
+		if (words.empty())
+			continue;
+		const std::string &cmd = words[0];
+		std::string reply;
+		if (cmd == "info")
+			reply = Info(threads);
+		else if (cmd == "world")
+		{
+			if (words.size() < 9)
+				Fail("world: too few words");
+			sim.reset();
+			sim = NewWorld(words, reply);
+		}
+		else if (cmd == "quit")
+			break;
+		else
+		{
+			if (!sim)
+				Fail("no world yet");
+			if (cmd == "static")
+				AddStatic(*sim, words);
+			else if (cmd == "cube")
+				AddCube(*sim, words);
+			else if (cmd == "step")
+			{
+				EPhysicsUpdateError error = sim->mSystem.Update(cTick, sim->mCollisionSteps, &temp_allocator, &job_system);
+				if (error != EPhysicsUpdateError::None)
+					Fail("PhysicsSystem::Update reported an error (a buffer was full)");
+			}
+			else if (cmd == "get")
+				reply = Get(*sim);
+			else if (cmd == "set")
+				Set(*sim, words);
+			else if (cmd == "grab")
+				AddGrab(*sim, words);
+			else if (cmd == "target")
+				SetTarget(*sim, words);
+			else if (cmd == "release")
+				Release(*sim, words);
+			else if (cmd == "force")
+				reply = Force(*sim, words);
+			else
+				Fail("unknown command " + cmd);
+		}
+		if (!reply.empty())
+		{
+			std::fputs(reply.c_str(), stdout);
+			std::fputc('\n', stdout);
+			std::fflush(stdout);
+		}
+	}
+
+	sim.reset();
+	UnregisterTypes();
+	delete Factory::sInstance;
+	Factory::sInstance = nullptr;
+	return 0;
+}
diff --git a/tools/comparison/kt/driver.py b/tools/comparison/kt/driver.py
new file mode 100644
index 0000000..b06020f
--- /dev/null
+++ b/tools/comparison/kt/driver.py
@@ -0,0 +1,473 @@
+"""The scenes of the two kill tests, KT-2 and KT-3, run on a harness. One copy for every engine.
+
+Source of every scene, number and input here: docs/spec/ACCEPTANCE.md section 2 (locked).
+A harness (tools/comparison/rapier, jolt, box3d) only builds bodies and joints, steps, and
+prints raw states. This file decides what is built and when, does the rounding of KT-2 and the
+host loops of KT-3 part A, and hands the traces to judge.py.
+
+Tick numbers: the state "at tick k" is the state after k steps; tick 0 is the scene as built.
+An input "at tick k" (attach, release, a target's place) is applied to the state at tick k,
+before the step that leads to tick k + 1.
+
+Plain Python, standard library only.
+"""
+import math
+import os
+import subprocess
+
+import judge
+
+HERE = os.path.dirname(os.path.abspath(__file__))
+ROOT = os.path.normpath(os.path.join(HERE, ".."))                       # tools/comparison
+LOGS = os.path.join(ROOT, "target", "logs")
+
+ENGINES = {
+    "rapier": {
+        "title": "Rapier (crate rapier3d 0.36.1)",
+        "exe": os.path.join(ROOT, "rapier", "target", "release", "kt_rapier.exe"),
+        "slop": True,
+        "candidates": (("spring", "SpringJoint with rest length 0 (three linear axes coupled, force-based position motor), motor max_force 400 N"),
+                       ("motors", "GenericJoint with no locked axis and a force-based position motor on each linear axis, each max_force 400 N")),
+    },
+    "jolt": {
+        "title": "Jolt Physics v5.7.0",
+        "exe": os.path.join(ROOT, "target", "build", "jolt", "kt_jolt.exe"),
+        "slop": True,
+        "candidates": (("sixdof", "SixDOFConstraint with every axis free and a position motor on each translation axis, each force limit 400 N"),),
+    },
+    "box3d": {
+        "title": "Box3D v0.1.0",
+        "exe": os.path.join(ROOT, "target", "build", "box3d", "kt_box3d.exe"),
+        "slop": False,                                                  # B3_LINEAR_SLOP is a constant of the library
+        "candidates": (("motor", "motor joint with a linear spring (5 Hz, ratio 1), maxSpringForce 400 N, no angular part"),
+                       ("distance", "distance joint as a spring (5 Hz, ratio 1), length 0 asked (the engine's smallest length is 5 mm), spring force range -400 N to 400 N")),
+    },
+}
+# How the test moves a grabber's world end (KT-3, "What counts as a grabber", point (a)).
+MODES = (("anchor", "a point fixed in the world: the joint's anchor on a fixed body, moved to the target each tick"),
+         ("kinematic", "a kinematic body that the test moves to the target each tick"))
+
+FRICTION, RESTITUTION = 0.6, 0.0
+GROUND = ("static", 10.0, 0.5, 10.0, 0.0, -0.5, 0.0, FRICTION, RESTITUTION)     # top face at y = 0
+
+
+class HarnessError(Exception):
+    pass
+
+
+def fmt(word):
+    return repr(word) if isinstance(word, float) else str(word)
+
+
+class Harness:
+    """One harness process. Commands are queued and sent when an answer is needed."""
+
+    def __init__(self, engine, tag):
+        os.makedirs(LOGS, exist_ok=True)
+        self.err_path = os.path.join(LOGS, f"stderr-{engine}-{tag}.txt")
+        self.err = open(self.err_path, "w", encoding="utf-8")
+        exe = ENGINES[engine]["exe"]
+        if not os.path.isfile(exe):
+            raise HarnessError(f"the harness is not built: {exe}")
+        self.proc = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err)
+        self.pending = []
+
+    def send(self, *words):
+        self.pending.append(" ".join(fmt(w) for w in words))
+
+    def ask(self, *words):
+        self.send(*words)
+        data = ("\n".join(self.pending) + "\n").encode("ascii")
+        self.pending = []
+        try:
+            self.proc.stdin.write(data)
+            self.proc.stdin.flush()
+            line = self.proc.stdout.readline()
+        except OSError as error:
+            raise HarnessError(f"the harness stopped ({error}); see {self.err_path}")
+        if not line:
+            raise HarnessError(f"the harness stopped with exit code {self.proc.wait()}: {self.stderr_text()}")
+        return line.decode("ascii").strip()
+
+    def stderr_text(self):
+        self.err.flush()
+        with open(self.err_path, encoding="utf-8", errors="replace") as f:
+            return " ".join(f.read().split())[:400] or "(nothing on stderr)"
+
+    def get(self, count):
+        """Returns (the raw line, one 13-value state per cube)."""
+        line = self.ask("get")
+        words = line.split()
+        if words[0] != "s" or len(words) != 1 + 13 * count:
+            raise HarnessError(f"unexpected answer to get: {line[:80]}")
+        values = judge.hex_to_floats(words[1:])
+        return line, [values[13 * i:13 * i + 13] for i in range(count)]
+
+    def force(self, gid):
+        words = self.ask("force", gid).split()
+        return judge.hex_to_floats(words[1:4])
+
+    def close(self):
+        try:
+            self.proc.stdin.write(b"quit\n")
+            self.proc.stdin.flush()
+            self.proc.stdin.close()
+            self.proc.wait(timeout=20)
+        except (OSError, subprocess.TimeoutExpired):
+            self.proc.kill()
+        self.err.close()
+
+
+def add(a, b): return (a[0] + b[0], a[1] + b[1], a[2] + b[2])
+def mul(a, s): return (a[0] * s, a[1] * s, a[2] * s)
+def dist(a, b): return judge.norm(judge.sub(a, b))
+
+
+# ================================================================= KT-2
+def kt2_run(h, mult, n, settle_ticks, every, extra=()):
+    """One run of KT-2: build, settle, then 600 ticks. every = None: reference run, no corrections.
+    every = K: after every K-th step each cube's state is read, rounded and written back.
+    extra: more words for the harness's `world` command; empty for every run of the kill test."""
+    world = h.ask("world", 0.0, -9.81, 0.0, mult, "default", "default", "none", "anchor", *extra)
+    h.send(*GROUND)
+    for i in range(n):
+        # side 0.5 m, 125 kg (density 1000 kg/m^3), centre (0, 0.25 + 0.5 i, 0), no rotation, no gap
+        h.send("cube", i, 0.5, 125.0, 0.0, 0.25 + 0.5 * i, 0.0, FRICTION, RESTITUTION)
+    _, start = h.get(n)
+    pose, states, raw = None, start, ""
+    for tick in range(1, settle_ticks + 1):
+        h.send("step")
+        raw, states = h.get(n)
+        if tick == judge.KT2_SETTLED_POSE_TICK:
+            pose = [s[0:3] for s in states]
+    settle = judge.kt2_settle(states, pose)
+    moved = [dist(a[0:3], b) for a, b in zip(start, pose)]             # tick 0 to tick 60 (D-025, K4): reported, not judged
+    centres, speeds, quats, values = [], [], [], []
+    for tick in range(1, 601):
+        h.send("step")
+        _, states = h.get(n)
+        speeds.append([judge.norm(s[7:10]) for s in states])           # rule 3: after the step, before the correction
+        for s in states:
+            values.extend(s)
+        if every and tick % every == 0:
+            for i, s in enumerate(states):
+                h.send("set", i, *judge.round_state(s))
+            _, states = h.get(n)                                        # rule 1: the state a player would be shown
+            for s in states:
+                values.extend(s)
+        centres.append([s[0:3] for s in states])
+        quats.append([s[3:7] for s in states])
+    return {"world": world, "settle": settle, "settle_raw": raw, "moved": moved, "centres": centres, "speeds": speeds,
+            "quats": quats, "values": values}
+
+
+def kt2_case(h, mult, n, extra=()):
+    """KT-2 for one stack height at one grid point: the settle, two reference runs, K = 1 and 6."""
+    out = {"n": n}
+    ref = kt2_run(h, mult, n, 300, None, extra)
+    out["world"] = ref["world"]
+    out["settle_300"] = ref["settle"]
+    out["settle_ticks"] = 300
+    if not ref["settle"]["ok"]:
+        # "the whole run is repeated once with 600 settle ticks"
+        ref = kt2_run(h, mult, n, 600, None, extra)
+        out["settle_600"] = ref["settle"]
+        out["settle_ticks"] = 600
+    out["settled"] = ref["settle"]["ok"]
+    out["moved_0_60"] = ref["moved"]
+    second = kt2_run(h, mult, n, out["settle_ticks"], None, extra)      # "Run it twice."
+    out["repeat"] = judge.kt2_repeatable(ref["centres"], second["centres"])
+    out["runs"] = {}
+    for every in (1, 6):
+        run = kt2_run(h, mult, n, out["settle_ticks"], every, extra)
+        # rule 4 reads both reference runs too (gate review of Phase 2, finding F4)
+        rule = judge.kt2_rule(ref["centres"], run["centres"], run["speeds"], run["values"], ref["values"] + second["values"])
+        rule["same_settle_as_reference"] = run["settle_raw"] == ref["settle_raw"]
+        rule["settle_ok"] = run["settle"]["ok"]
+        if 4 not in rule["broken"]:
+            rule["max_angle"] = max(judge.quat_angle(a, b) for r, c in zip(ref["quats"], run["quats"]) for a, b in zip(r, c))
+            rule["ref_max_speed"] = max(max(tick) for tick in ref["speeds"])
+        rule["pass"] = out["settled"] and run["settle"]["ok"] and not rule["broken"]
+        out["runs"][every] = rule
+    out["pass"] = out["settled"] and all(r["pass"] for r in out["runs"].values())
+    return out
+
+
+# ================================================================= KT-3
+KT3_TOP = ((0.25, 0.25, 0.25), (-0.25, 0.25, -0.25), (0.25, 0.25, -0.25), (-0.25, 0.25, 0.25))      # T1 to T4
+KT3_CARRY = {1: ((0.0, 0.0, 0.0),), 2: ((0.25, 0.0, 0.25), (-0.25, 0.0, -0.25)), 3: KT3_TOP[:3], 4: KT3_TOP}
+KT3_DIRS = ((1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 0.0, -1.0), (0.0, 0.0, 1.0))                  # opposing pulls of part C
+KT3_WALL = ("static", 0.1, 2.0, 2.0, 1.1, 0.0, 0.0, FRICTION, RESTITUTION)                         # near face: the plane x = 1.0
+KT3_D_CASES = (("one grabber at the centre", ((0.0, 0.0, 0.0),)),
+               ("one grabber at (-0.25, 0.25, 0.25)", ((-0.25, 0.25, 0.25),)),
+               ("four grabbers at (-0.25, +-0.25, +-0.25)", ((-0.25, 0.25, 0.25), (-0.25, 0.25, -0.25), (-0.25, -0.25, 0.25), (-0.25, -0.25, -0.25))))
+TICK_NS = 16_666_667
+
+
+class World:
+    """One grid point of KT-3 for one candidate: the arguments of the harness's `world` command."""
+
+    def __init__(self, mult, slop, ccd, candidate, mode):
+        self.mult, self.slop, self.ccd, self.candidate, self.mode = mult, slop, ccd, candidate, mode
+
+    def build(self, h, gravity):
+        return h.ask("world", *gravity, self.mult, self.slop, self.ccd, self.candidate, self.mode)
+
+
+def kt3_cube(h, centre):
+    # one cube of side 0.5 m and mass 20 kg, friction 0.6, restitution 0
+    h.send("cube", 0, 0.5, 20.0, *centre, FRICTION, RESTITUTION)
+
+
+def run_ticks(h, last_tick, inputs, after_step=None):
+    """Steps to last_tick. inputs(k): the commands applied at tick k. Returns the raw line and
+    the cube's state at every tick 0..last_tick."""
+    raw, states = h.get(1)
+    raws, trace = [raw], [states[0]]
+    for k in range(last_tick):
+        for command in inputs(k):
+            h.send(*command)
+        h.send("step")
+        raw, states = h.get(1)
+        raws.append(raw)
+        trace.append(states[0])
+        if after_step:
+            after_step(k)
+    return raws, trace
+
+
+def p1(k):
+    """Part A, target 1 at tick k (30 to 400), computed in f64."""
+    if k <= 90:
+        return (0.25, 0.5 + (k - 30) / 60, 0.25)
+    a = 2 * math.pi * (k - 90) / 120
+    return (-0.75 + math.cos(a), 1.5, 0.25 + math.sin(a))
+
+
+def p2(k):
+    """Part A, target 2 at tick k (150 to 400)."""
+    b = 2 * (k - 150) / 60
+    return add(p1(k), (0.7 * math.cos(b), 0.0, 0.7 * math.sin(b)))
+
+
+def inputs_a(k):
+    out = []
+    if k == 30:
+        out.append(("grab", 0, 0, *KT3_TOP[0], *p1(30)))
+    elif 30 < k < 400:
+        out.append(("target", 0, *p1(k)))
+    if k == 150:
+        out.append(("grab", 1, 0, *KT3_TOP[1], *p2(150)))
+    elif 150 < k < 400:
+        out.append(("target", 1, *p2(k)))
+    if k == 400:
+        out += [("release", 0), ("release", 1)]
+    return out
+
+
+def frames_fixed(ns):
+    while True:
+        yield ns
+
+
+def frames_irregular():
+    """Frame length in ms = 2 + (x mod 49), x from x' = (1103515245 x + 12345) mod 2^31, start
+    12345, plus one 250 ms frame at frame 100 (frames are counted from 0; the long frame is an
+    extra frame and does not use up a number of the sequence)."""
+    x, frame = 12345, 0
+    while True:
+        if frame == 100:
+            yield 250_000_000
+        else:
+            x = (1103515245 * x + 12345) % 2 ** 31
+            yield (2 + x % 49) * 1_000_000
+        frame += 1
+
+
+HOST_LOOPS = (("600 steps, no host loop", None),
+              ("frames of 1/30 s", lambda: frames_fixed(33_333_333)),
+              ("frames of 1/60 s", lambda: frames_fixed(16_666_667)),
+              ("frames of 1/144 s", lambda: frames_fixed(6_944_444)),
+              ("irregular frames", frames_irregular))
+
+
+def part_a(h, world):
+    """Same inputs, same state at any host frame rate. Five runs in one process."""
+    runs, loops, lifted = [], [], None
+    for name, frames in HOST_LOOPS:
+        world.build(h, judge.GRAVITY)
+        h.send(*GROUND)
+        kt3_cube(h, (0.0, 0.25, 0.0))
+        raw, states = h.get(1)
+        raws, trace = [raw], [states[0]]
+
+        def tick(k):
+            for command in inputs_a(k):
+                h.send(*command)
+            h.send("step")
+            line, st = h.get(1)
+            raws.append(line)
+            trace.append(st[0])
+
+        info = {"loop": name, "frames": 0, "most_ticks_in_a_frame": 0, "ticks_dropped": 0}
+        if frames is None:
+            for k in range(600):
+                tick(k)
+        else:
+            # The loop adds frame time in whole nanoseconds, runs whole ticks, at most 4 per
+            # frame, and drops the rest of a backlog.
+            acc, done = 0, 0
+            for ns in frames():
+                acc += ns
+                info["frames"] += 1
+                owed = acc // TICK_NS
+                run = min(owed, 4, 600 - done)
+                for _ in range(run):
+                    tick(done)
+                    done += 1
+                acc -= owed * TICK_NS
+                info["ticks_dropped"] += max(0, owed - 4)
+                info["most_ticks_in_a_frame"] = max(info["most_ticks_in_a_frame"], run)
+                if done == 600:
+                    break
+        runs.append(raws)
+        loops.append(info)
+        if lifted is None:
+            lifted = {"height_at_tick_300": trace[300][1], "largest_height": max(s[1] for s in trace),
+                      "end": list(trace[600][0:3]), "nonfinite": any(judge.is_bad(x) for s in trace for x in s)}
+    verdict = judge.kt3_a(runs)
+    verdict["loops"] = loops
+    verdict["cube"] = lifted
+    verdict["ok"] = verdict["ok"] and not lifted["nonfinite"]
+    return verdict
+
+
+def part_b(h, world, n):
+    """The force limit holds: n grabbers, every target jumps by (+3, +1, 0) m at tick 60."""
+    world.build(h, judge.GRAVITY)
+    kt3_cube(h, (0.0, 5.0, 0.0))
+    base = [add((0.0, 5.0, 0.0), a) for a in KT3_CARRY[n]]
+
+    def inputs(k):
+        if k == 0:
+            return [("grab", i, 0, *a, *base[i]) for i, a in enumerate(KT3_CARRY[n])]
+        jump = (3.0, 1.0, 0.0) if k >= 60 else (0.0, 0.0, 0.0)
+        return [("target", i, *add(p, jump)) for i, p in enumerate(base)]
+
+    _, trace = run_ticks(h, 180, inputs)
+    out = judge.kt3_b([s[7:10] for s in trace], n)
+    out["n"] = n
+    out["moved"] = dist(trace[180][0:3], trace[0][0:3])
+    return out
+
+
+def part_b_opposing(h, world):
+    """Two grabbers pull apart with 3 m jumps at tick 60; grabber 2 is removed at tick 180."""
+    world.build(h, judge.GRAVITY)
+    kt3_cube(h, (0.0, 5.0, 0.0))
+    base = [add((0.0, 5.0, 0.0), a) for a in KT3_CARRY[2]]
+    jumps = ((3.0, 0.0, 0.0), (-3.0, 0.0, 0.0))
+    joint = [0.0, 0.0]
+
+    def inputs(k):
+        if k == 0:
+            return [("grab", i, 0, *a, *base[i]) for i, a in enumerate(KT3_CARRY[2])]
+        out = [("release", 1)] if k == 180 else []
+        for i in ((0, 1) if k < 180 else (0,)):
+            out.append(("target", i, *(add(base[i], jumps[i]) if k >= 60 else base[i])))
+        return out
+
+    def after_step(k):
+        if 60 <= k < 180:                                   # "it is recorded for ticks 60 to 179 as well"
+            for i in (0, 1):
+                joint[i] = max(joint[i], judge.norm(h.force(i)))
+
+    _, trace = run_ticks(h, 240, inputs, after_step)
+    vels = [s[7:10] for s in trace]
+    out = judge.kt3_b(vels, 1, 180, 240)
+    out["while_both_pull"] = judge.kt3_b(vels, 2, 61, 180)["max_force"]
+    out["joint_reported"] = joint
+    return out
+
+
+def part_c(h, world, kind, n):
+    """No energy blow-up. kind 'coop': every target moves +x at 1 m/s for 120 ticks. kind 'opp':
+    the targets move apart at 1 m/s for 60 ticks."""
+    world.build(h, judge.GRAVITY)
+    kt3_cube(h, (0.0, 5.0, 0.0))
+    base = [add((0.0, 5.0, 0.0), a) for a in KT3_CARRY[n]]
+    stop = 180 if kind == "coop" else 120
+
+    def inputs(k):
+        if k == 0:
+            return [("grab", i, 0, *a, *base[i]) for i, a in enumerate(KT3_CARRY[n])]
+        d = min(max((k - 60) / 60, 0.0), (stop - 60) / 60)            # 1 m/s from tick 60 to the stop
+        if kind == "coop":
+            return [("target", i, *add(p, (d, 0.0, 0.0))) for i, p in enumerate(base)]
+        return [("target", i, *add(p, mul(KT3_DIRS[i], d))) for i, p in enumerate(base)]
+
+    _, trace = run_ticks(h, stop + 720, inputs)
+    ke = [judge.kinetic_energy(s[7:10], s[10:13]) for s in trace]
+    out = judge.kt3_c(ke, [judge.norm(s[7:10]) for s in trace], stop)
+    out["kind"], out["n"], out["stop"] = kind, n, stop
+    # Reported, not judged: the first tick from which the kinetic energy stays under the limit.
+    over = [k for k, e in enumerate(ke) if not e < judge.KT3_C_KE]
+    out["under_from"] = (over[-1] + 1 if over else 0) if (not over or over[-1] < stop + 720) else None
+    return out
+
+
+def part_d(h, world, anchors):
+    """Pressed into a wall at maximum force. Gravity off."""
+    world.build(h, (0.0, 0.0, 0.0))
+    h.send(*KT3_WALL)
+    kt3_cube(h, (0.5, 0.0, 0.0))
+    targets = [add(add((0.5, 0.0, 0.0), a), (2.0, 0.0, 0.0)) for a in anchors]
+
+    def inputs(k):
+        if k == 0:
+            return [("grab", i, 0, *a, *targets[i]) for i, a in enumerate(anchors)]
+        return [("target", i, *t) for i, t in enumerate(targets)]
+
+    _, trace = run_ticks(h, 600, inputs)
+    if any(judge.is_bad(x) for s in trace for x in s):
+        return {"ok": False, "late": float("nan"), "early": float("nan"), "centre_x": float("nan")}
+    out = judge.kt3_d([judge.cube_overlap(s[0:3], s[3:7]) for s in trace], [s[0] for s in trace])
+    out["end_x"] = trace[600][0]
+    return out
+
+
+def kt3_point(engine, world, tag):
+    """KT-3, parts A to D, at one grid point for one candidate. Each part in its own process, so
+    a harness that stops in one part does not take the others with it."""
+    out = {"parts": {}, "failed": []}
+
+    def guarded(name, fn):
+        h = None
+        try:
+            h = Harness(engine, f"{tag}-{name}")
+            out["world"] = world.build(h, judge.GRAVITY)
+            return fn(h)
+        except HarnessError as error:
+            return {"error": str(error)}
+        finally:
+            if h:
+                h.close()
+
+    a = guarded("A", lambda h: part_a(h, world))
+    out["parts"]["A"] = a
+    if not a.get("ok"):
+        out["failed"].append("A")
+    b = guarded("B", lambda h: [part_b(h, world, n) for n in (1, 2, 3, 4)] + [part_b_opposing(h, world)])
+    out["parts"]["B"] = b
+    if isinstance(b, dict) or any(r["verdict"] != "pass" for r in b):
+        out["failed"].append("B")
+    c = guarded("C", lambda h: [part_c(h, world, "coop", n) for n in (1, 2, 3, 4)] + [part_c(h, world, "opp", n) for n in (2, 4)])
+    out["parts"]["C"] = c
+    if isinstance(c, dict) or any(not r["ok"] for r in c):
+        out["failed"].append("C")
+    d = guarded("D", lambda h: [dict(part_d(h, world, anchors), case=name) for name, anchors in KT3_D_CASES])
+    out["parts"]["D"] = d
+    if isinstance(d, dict) or any(not r["ok"] for r in d):
+        out["failed"].append("D")
+    out["pass"] = not out["failed"]
+    return out
diff --git a/tools/comparison/kt/extra.py b/tools/comparison/kt/extra.py
new file mode 100644
index 0000000..5594d91
--- /dev/null
+++ b/tools/comparison/kt/extra.py
@@ -0,0 +1,72 @@
+"""An extra run that is OUTSIDE the kill test's settings grid. It is not counted as a result.
+
+    python -I tools/comparison/kt/extra.py
+
+Rapier's documentation of `IntegrationParameters::num_solver_iterations` says: "8-12: Use for
+demanding scenarios (stacks of objects, complex machinery)". KT-2's grid already has 8 and 16
+solver iterations, but with the engine's two other solver counts doubled and quadrupled as well
+(ACCEPTANCE: "every solver count the engine has"). This run answers one question for the reader:
+does KT-2 come out differently with that advice taken alone, 8 or 12 solver iterations and every
+other setting at its default? The scene and the pass rules are the kill test's own.
+"""
+import json
+import os
+import sys
+
+sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
+
+import driver  # noqa: E402
+import judge   # noqa: E402
+import run     # noqa: E402
+
+
+def main():
+    lines = []
+
+    def out(text=""):
+        print(text, flush=True)
+        lines.append(text)
+
+    out("EXTRA RUN, OUTSIDE THE KILL TEST'S GRID, NOT COUNTED: KT-2 on Rapier (rapier3d 0.36.1)")
+    out("with num_solver_iterations alone raised to 8 and to 12 (its documentation's advice for stacks)")
+    out(run.machine())
+    if not judge.negative_checks(lambda text: None):
+        out("THE PASS RULES FAILED THEIR NEGATIVE CHECKS. Nothing was run.")
+        return 1
+    results = []
+    for iters in (8, 12):
+        out(f"  num_solver_iterations = {iters}, every other setting at its default")
+        for n in (10, 20):
+            h = driver.Harness("rapier", f"extra-i{iters}-n{n}")
+            try:
+                case = driver.kt2_case(h, 1, n, (f"iters={iters}",))
+            finally:
+                h.close()
+            if n == 10:
+                out(f"    settings: {case['world']}")
+            first = case["settle_300"]
+            out(f"    n = {n}: settle, 300 ticks: {run.settle_text(first)}: {'settled' if first['ok'] else 'NOT settled'}")
+            if "settle_600" in case:
+                out(f"      settle repeated with 600 ticks: {run.settle_text(case['settle_600'])}: {'settled' if case['settle_600']['ok'] else 'DID NOT SETTLE'}")
+            for every in (1, 6):
+                r = case["runs"][every]
+                if 4 in r["broken"]:
+                    out(f"      K = {every}: a value is NaN or infinite")
+                    continue
+                out(f"      K = {every}: largest distance from the reference {run.mm(r['max_dist'])} (limit 2.0 mm); E_first {run.mm(r['e_first'])}, "
+                    f"E_last {run.mm(r['e_last'])}; largest speed {r['max_speed']:.6f} m/s (limit 0.05): "
+                    f"{'would pass' if r['pass'] else 'would fail' + (' (rules ' + ', '.join(map(str, r['broken'])) + ')' if r['broken'] else ' (did not settle)')}")
+            results.append({"iters": iters, "n": n, "case": case})
+        both = all(r["case"]["pass"] for r in results if r["iters"] == iters)
+        out(f"    with {iters} solver iterations all four runs {'WOULD PASS' if both else 'would not pass'}")
+    folder = os.path.join(driver.ROOT, "results")
+    with open(os.path.join(folder, "rapier-extra.txt"), "w", encoding="utf-8", newline="\n") as f:
+        f.write("\n".join(lines) + "\n")
+    with open(os.path.join(folder, "rapier-extra.json"), "w", encoding="utf-8", newline="\n") as f:
+        json.dump(results, f, indent=1, default=str)
+        f.write("\n")
+    return 0
+
+
+if __name__ == "__main__":
+    sys.exit(main())
diff --git a/tools/comparison/kt/judge.py b/tools/comparison/kt/judge.py
new file mode 100644
index 0000000..89aff27
--- /dev/null
+++ b/tools/comparison/kt/judge.py
@@ -0,0 +1,362 @@
+"""The pass rules of the two kill tests, KT-2 and KT-3, written out once for every engine.
+
+Source of every number and rule here: docs/spec/ACCEPTANCE.md section 2 (locked). Nothing in
+this file knows which engine produced a trace. The harnesses only build scenes and print raw
+states; the driver (driver.py) runs the scenes; this file judges.
+
+`negative_checks()` is ACCEPTANCE's "Negative check" for both tests: the rules are given
+made-up traces that must be rejected, and good ones that must be accepted. The made-up KT-3
+traces come from the Python models of docs/spec/check_spec_math.py, sections O and P. run.py
+calls it before any engine is started, and records no result if it fails.
+
+Plain Python, standard library only.  Self-check:  python -I tools/comparison/kt/judge.py
+"""
+import importlib.util
+import math
+import os
+import random
+import struct
+import sys
+
+TICK = 1.0 / 60.0                      # every kill test steps at 60 Hz
+GRAVITY = (0.0, -9.81, 0.0)
+
+# KT-2
+KT2_SETTLE_SPEED = 0.01                # m/s, "linear speed below 0.01 m/s"
+KT2_SETTLE_SPIN = 0.01                 # rad/s, "angular speed below 0.01 rad/s"
+KT2_SETTLE_DIST = 0.05                 # m, "its centre within 0.05 m of its settled pose"
+KT2_SETTLED_POSE_TICK = 60             # "its centre at the end of tick 60 of the settle"
+KT2_MAX_DIST = 2.0e-3                  # rule 1: "within 2.0 mm of the reference run"
+KT2_CREEP = 0.1e-3                     # rule 2: "E_last <= E_first + 0.1 mm"
+KT2_MAX_SPEED = 0.05                   # rule 3: "No cube is faster than 0.05 m/s"
+KT2_REPEAT = 0.1e-3                    # "differ by more than 0.1 mm anywhere": not repeatable
+KT2_Q = 0.001                          # rounding step of position, rotation and both velocities
+
+# KT-3
+KT3_M = 20.0
+KT3_SIDE = 0.5
+KT3_I = KT3_M * KT3_SIDE ** 2 / 6      # "inertia m s^2 / 6 = 0.8333 kg m^2"
+KT3_FMAX = 400.0
+KT3_B_PASS = 1.01                      # "max F <= 1.01 * n * 400 N"
+KT3_B_VALID = 0.90                     # "max F >= 0.90 * n * 400 N", else "invalid"
+KT3_C_KE = 0.1                         # J, "KE < 0.1 J at every tick from T + 120 to T + 720"
+KT3_C_SPEED = 25.0                     # m/s, "the cube's speed never exceeds 25 m/s"
+KT3_D_OVERLAP = 5.0e-3                 # m, "overlap <= 5 mm at every tick from 120 on"
+KT3_D_FROM = 120
+KT3_D_PLANE = 1.0                      # the wall's near face, x = 1.0
+
+
+def sub(a, b): return (a[0] - b[0], a[1] - b[1], a[2] - b[2])
+def norm(a): return math.sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
+
+
+def is_bad(x):
+    return math.isnan(x) or math.isinf(x)
+
+
+# ----------------------------------------------------------------- KT-2: rounding
+def rnd(x, q):
+    """ACCEPTANCE KT-2: round(x, q) = floor(x / q + 0.5) * q, done in f64."""
+    return math.floor(x / q + 0.5) * q
+
+
+def round_state(state):
+    """One cube's state (px py pz, qx qy qz qw, vx vy vz, wx wy wz) rounded as KT-2 says.
+    Position q = 0.001 m per component. Rotation: if w < 0 negate; round each component with
+    q = 0.001; normalise. Linear velocity q = 0.001 m/s. Angular velocity q = 0.001 rad/s."""
+    pos = [rnd(c, KT2_Q) for c in state[0:3]]
+    quat = list(state[3:7])
+    if quat[3] < 0.0:
+        quat = [-c for c in quat]
+    quat = [rnd(c, KT2_Q) for c in quat]
+    size = math.sqrt(sum(c * c for c in quat))
+    quat = [c / size for c in quat]
+    lin = [rnd(c, KT2_Q) for c in state[7:10]]
+    ang = [rnd(c, KT2_Q) for c in state[10:13]]
+    return pos + quat + lin + ang
+
+
+# ----------------------------------------------------------------- KT-2: rules
+def kt2_settle(end_states, settled_centres):
+    """The settle check at the end of the settle. end_states: one 13-value state per cube.
+    settled_centres: each cube's centre at the end of tick 60. Returns the three largest values
+    and whether all three limits hold for every cube."""
+    speed = max(norm(s[7:10]) for s in end_states)
+    spin = max(norm(s[10:13]) for s in end_states)
+    dist = max(norm(sub(s[0:3], c)) for s, c in zip(end_states, settled_centres))
+    bad = any(is_bad(x) for s in end_states for x in s)
+    ok = (not bad) and speed < KT2_SETTLE_SPEED and spin < KT2_SETTLE_SPIN and dist <= KT2_SETTLE_DIST
+    return {"ok": ok, "speed": speed, "spin": spin, "dist": dist, "nonfinite": bad}
+
+
+def kt2_rule(ref, run, speed, values=(), ref_values=()):
+    """KT-2's pass rule for one corrected run.
+    ref, run: centres [tick 1..600][cube] of the reference and the corrected run.
+    speed:    linear speed [tick 1..600][cube] of the corrected run, read after the step and
+              before the correction.
+    values:   every other number the run produced (rotations, velocities), for rule 4.
+    ref_values: every other number the reference runs produced, for rule 4.
+    Returns the rules broken and the numbers each rule names.
+
+    Rule 4 reads the reference as well as the corrected run (gate review of Phase 2, finding
+    F4). Without that a NaN in the reference passed: Python's max() skips a NaN that is not
+    its first value, and "NaN > limit" is false, so rules 1 and 2 did not fire."""
+    flat = ([c for tick in run for p in tick for c in p] + [s for tick in speed for s in tick] + list(values)
+            + [c for tick in ref for p in tick for c in p] + list(ref_values))
+    out = {"broken": [], "max_dist": None, "e_first": None, "e_last": None, "max_speed": None}
+    if any(is_bad(c) for c in flat):
+        out["broken"] = [4]
+        return out
+    dist = [max(norm(sub(a, b)) for a, b in zip(r, c)) for r, c in zip(ref, run)]
+    out["max_dist"] = max(dist)
+    out["e_first"] = max(dist[0:100])        # ticks 1 to 100
+    out["e_last"] = max(dist[500:600])       # ticks 501 to 600
+    out["max_speed"] = max(max(tick) for tick in speed)
+    if out["max_dist"] > KT2_MAX_DIST:
+        out["broken"].append(1)
+    if out["e_last"] > out["e_first"] + KT2_CREEP:
+        out["broken"].append(2)
+    if out["max_speed"] > KT2_MAX_SPEED:
+        out["broken"].append(3)
+    return out
+
+
+def kt2_repeatable(first, second):
+    """Largest distance between the two reference runs, and whether it is within 0.1 mm."""
+    worst = max(norm(sub(a, b)) for r, c in zip(first, second) for a, b in zip(r, c))
+    return {"ok": worst <= KT2_REPEAT, "worst": worst}
+
+
+def quat_angle(a, b):
+    """Angle between two orientations (x, y, z, w), in radians."""
+    d = abs(sum(x * y for x, y in zip(a, b)))
+    na = math.sqrt(sum(x * x for x in a))
+    nb = math.sqrt(sum(x * x for x in b))
+    return 2.0 * math.acos(min(1.0, d / (na * nb)))
+
+
+# ----------------------------------------------------------------- KT-3: rules
+def kt3_a(runs):
+    """Part A. runs: the same scene's raw state per tick 0..600, as the harness printed it (the
+    bit patterns of position, rotation and both velocities), once per host loop. Pass: every
+    tick is identical in every run."""
+    first = runs[0]
+    for index, run in enumerate(runs[1:], start=1):
+        if len(run) != len(first):
+            return {"ok": False, "run": index, "tick": min(len(run), len(first))}
+        for tick, (a, b) in enumerate(zip(first, run)):
+            if a != b:
+                return {"ok": False, "run": index, "tick": tick}
+    return {"ok": True, "run": None, "tick": None}
+
+
+def kt3_forces(vels):
+    """F(t) = m * |(v(t+1) - v(t)) / tick - g|: the total grab force averaged over one tick."""
+    out = []
+    for t in range(len(vels) - 1):
+        a = tuple((vels[t + 1][i] - vels[t][i]) / TICK - GRAVITY[i] for i in range(3))
+        out.append(KT3_M * norm(a))
+    return out
+
+
+def kt3_b(vels, n, first=0, last=None):
+    """Part B. vels: the cube's linear velocity per tick. n: how many grabbers pull.
+    Judged over the ticks first..last-1. Returns 'pass', 'fail' or 'invalid' and max F."""
+    flat = [c for v in vels for c in v]
+    if any(is_bad(c) for c in flat):
+        return {"verdict": "fail", "max_force": float("nan"), "share": float("nan"), "tick": None}
+    forces = kt3_forces(vels)[first:last]
+    top = max(forces)
+    tick = first + forces.index(top)
+    limit = n * KT3_FMAX
+    if top > KT3_B_PASS * limit:
+        verdict = "fail"
+    elif top < KT3_B_VALID * limit:
+        verdict = "invalid"
+    else:
+        verdict = "pass"
+    return {"verdict": verdict, "max_force": top, "share": top / limit, "tick": tick}
+
+
+def kinetic_energy(v, w):
+    """KE = m |v|^2 / 2 + (m s^2 / 6) |w|^2 / 2."""
+    return 0.5 * KT3_M * sum(c * c for c in v) + 0.5 * KT3_I * sum(c * c for c in w)
+
+
+def kt3_c(ke, speed, stop_tick):
+    """Part C. ke, speed: kinetic energy and linear speed per tick. stop_tick: T, the tick the
+    targets stop. Pass: KE < 0.1 J at every tick from T + 120 to T + 720, and the speed never
+    over 25 m/s at any tick."""
+    if any(is_bad(x) for x in ke) or any(is_bad(x) for x in speed):
+        return {"ok": False, "window_ke": float("nan"), "max_speed": float("nan"), "peak_ke": float("nan")}
+    if len(ke) < stop_tick + 721:
+        raise ValueError("part C needs every tick up to T + 720")
+    window = max(ke[stop_tick + 120:stop_tick + 721])
+    top = max(speed)
+    return {"ok": window < KT3_C_KE and top <= KT3_C_SPEED, "window_ke": window, "max_speed": top, "peak_ke": max(ke)}
+
+
+def quat_rotate(q, v):
+    """v rotated by the quaternion q = (x, y, z, w)."""
+    x, y, z, w = q
+    tx = 2.0 * (y * v[2] - z * v[1])
+    ty = 2.0 * (z * v[0] - x * v[2])
+    tz = 2.0 * (x * v[1] - y * v[0])
+    return (v[0] + w * tx + (y * tz - z * ty), v[1] + w * ty + (z * tx - x * tz), v[2] + w * tz + (x * ty - y * tx))
+
+
+def cube_overlap(pos, quat, side=KT3_SIDE, plane=KT3_D_PLANE):
+    """overlap = max(0, max over the cube's 8 corners of (x - 1.0)), from the cube's centre and
+    rotation alone: the independent checker of part D."""
+    h = side / 2.0
+    size = math.sqrt(sum(c * c for c in quat))
+    q = tuple(c / size for c in quat)
+    deepest = max(pos[0] + quat_rotate(q, (sx * h, sy * h, sz * h))[0]
+                  for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1))
+    return max(0.0, deepest - plane)
+
+
+def kt3_d(overlaps, centre_x):
+    """Part D. overlaps and the centre's x per tick 0..600. Pass: overlap <= 5 mm at every tick
+    from 120 on, and the centre never has x > 1.0. Reported: the largest overlap in ticks 0 to 119."""
+    if any(is_bad(x) for x in overlaps) or any(is_bad(x) for x in centre_x):
+        return {"ok": False, "late": float("nan"), "early": float("nan"), "centre_x": float("nan")}
+    late = max(overlaps[KT3_D_FROM:])
+    early = max(overlaps[:KT3_D_FROM])
+    top_x = max(centre_x)
+    return {"ok": late <= KT3_D_OVERLAP and top_x <= KT3_D_PLANE, "late": late, "early": early, "centre_x": top_x}
+
+
+# ----------------------------------------------------------------- the negative checks
+def load_models():
+    """The Phase 1 check script, as a module. It is locked; it is only read. Python writes no
+    byte-code file next to it."""
+    here = os.path.dirname(os.path.abspath(__file__))
+    path = os.path.normpath(os.path.join(here, "..", "..", "..", "docs", "spec", "check_spec_math.py"))
+    before = sys.dont_write_bytecode
+    sys.dont_write_bytecode = True
+    try:
+        spec = importlib.util.spec_from_file_location("check_spec_math", path)
+        module = importlib.util.module_from_spec(spec)
+        spec.loader.exec_module(module)
+    finally:
+        sys.dont_write_bytecode = before
+    return module
+
+
+def negative_checks(out=print):
+    """Returns True if every rule rejects what it must reject and accepts what it must accept."""
+    results = []
+
+    def check(name, ok, detail=""):
+        results.append(ok)
+        out(f"  {'ok  ' if ok else 'FAIL'} {name}{(': ' + detail) if detail else ''}")
+
+    out("Negative checks of the pass rules (ACCEPTANCE 2, 'Negative check'), before any engine is run")
+    out(" KT-2: a made-up reference, 10 cubes at rest, each centre off its place by up to 0.5 mm per axis")
+    rng = random.Random(1602)
+    n, ticks = 10, 600
+    rest = [(rng.uniform(-5e-4, 5e-4), 0.25 + 0.5 * i + rng.uniform(-5e-4, 5e-4), rng.uniform(-5e-4, 5e-4)) for i in range(n)]
+    ref = [list(rest) for _ in range(ticks)]
+    still = [[0.0] * n for _ in range(ticks)]
+    rounded = [[tuple(rnd(c, 1e-3) for c in p) for p in tick] for tick in ref]
+    pop = [list(tick) for tick in ref]
+    for t in range(49, 59):
+        pop[t][5] = (pop[t][5][0] + 3.0e-3, pop[t][5][1], pop[t][5][2])
+    creep = [list(tick) for tick in ref]
+    for t in range(ticks):
+        creep[t][3] = (creep[t][3][0] + 2.0e-6 * (t + 1), creep[t][3][1], creep[t][3][2])
+    fast = [list(row) for row in still]
+    fast[200][7] = 0.06
+    nan = [list(tick) for tick in ref]
+    nan[300][2] = (float("nan"), 1.25, 0.0)
+    cases = (("every centre rounded to 1 mm, nothing else", rounded, still, []),
+             ("one cube 3 mm to the side for ten ticks", pop, still, [1]),
+             ("one cube drifting 0.002 mm per tick", creep, still, [2]),
+             ("one cube at 0.06 m/s for one tick", rounded, fast, [3]),
+             ("one NaN", nan, still, [4]))
+    for name, run, speed, want in cases:
+        got = kt2_rule(ref, run, speed)["broken"]
+        check(f"KT-2 {name}: {'accepted' if not got else 'rejected by rule ' + ', '.join(map(str, got))}", got == want,
+              f"must be {'accepted' if not want else 'rejected by rule ' + str(want[0]) + ' alone'}")
+    # Gate review of Phase 2, finding F4: rule 4 ("No value is NaN or infinite") holds for the
+    # reference run too. A NaN there must not pass as a small distance.
+    nan_ref = [list(tick) for tick in ref]
+    nan_ref[300][2] = (float("nan"), 1.25, 0.0)
+    got = kt2_rule(nan_ref, rounded, still)["broken"]
+    check(f"KT-2 one NaN in the reference run: {'accepted' if not got else 'rejected by rule ' + ', '.join(map(str, got))}", got == [4],
+          "must be rejected by rule 4 alone")
+
+    out(" KT-3: made-up traces from the scene models of docs/spec/check_spec_math.py (sections O and P)")
+    m = load_models()
+    a = [format(i, "08x") for i in range(601)]
+    b = list(a)
+    b[417] = format(417 ^ 1, "08x")                                    # one bit, one tick
+    check("part A accepts five identical runs", kt3_a([a, list(a), list(a), list(a), list(a)])["ok"])
+    got = kt3_a([a, list(a), b, list(a), list(a)])
+    check("part A rejects a run that differs in one bit at one tick", (not got["ok"]) and got["tick"] == 417, f"found at tick {got['tick']}")
+
+    def vels(samples): return [v for _, v in samples]
+    def kes(samples): return [k for k, _ in samples]
+    def speeds(samples): return [norm(v) for _, v in samples]
+
+    carry, top = m.KT3_CARRY, m.KT3_TOP
+    got = kt3_b(vels(m.kt3_run_continuous("jump", carry[1], 180, limit="none")), 1)
+    check("part B rejects a grab with no force limit", got["verdict"] == "fail", f"{got['share']:.1f} times the limit")
+    got = kt3_b(vels(m.kt3_run_continuous("jump", carry[1], 180, limit="axis")), 1)
+    check("part B rejects a limit applied to each axis on its own", got["verdict"] == "fail", f"{got['share']:.3f} times the limit")
+    tug = m.kt3_run_continuous("tug", carry[2], 240, limit="high", release=(1, 180))
+    while_both = kt3_b(vels(tug), 2, 61, 180)
+    after = kt3_b(vels(tug), 1, 180, 240)
+    check("part B, opposing case, rejects a limit 10% too high after the release", after["verdict"] == "fail",
+          f"{after['share']:.3f} of 400 N after the release; {while_both['share']:.3f} of 800 N while both pull")
+    for n_grab in (1, 2, 3, 4):
+        for label, samples in (("continuous", m.kt3_run_continuous("jump", carry[n_grab], 180)),
+                               ("60 Hz x 4", m.kt3_run_discrete("jump", carry[n_grab], 180, "spring"))):
+            got = kt3_b(vels(samples), n_grab)
+            check(f"part B accepts the model with the carry anchors, n = {n_grab}, {label}", got["verdict"] == "pass", f"{got['share']:.4f} of n * 400 N")
+    for label, samples in (("continuous", m.kt3_run_continuous("tug", carry[2], 240, release=(1, 180))),
+                           ("60 Hz x 4", m.kt3_run_discrete("tug", carry[2], 240, "spring", release=(1, 180)))):
+        got = kt3_b(vels(samples), 1, 180, 240)
+        check(f"part B, opposing case, accepts the model with a correct limit, {label}", got["verdict"] == "pass", f"{got['share']:.4f} of 400 N")
+
+    for n_grab in (1, 2):
+        samples = m.kt3_run_continuous("coop", top[:n_grab], 900)
+        got = kt3_c(kes(samples), speeds(samples), 180)
+        check(f"part C rejects the first text's anchors, n = {n_grab}", not got["ok"], f"{got['window_ke']:.2f} J in the window")
+    samples = m.kt3_run_discrete("opp", top[:2], 840, "matrix")
+    got = kt3_c(kes(samples), speeds(samples), 120)
+    check("part C rejects a limited force that does not point at the target", not got["ok"], f"{got['window_ke']:.0f} J in the window")
+    for kind, stop, counts in (("coop", 180, (1, 2, 3, 4)), ("opp", 120, (2, 4))):
+        for n_grab in counts:
+            for label, samples in (("continuous", m.kt3_run_continuous(kind, carry[n_grab], stop + 720)),
+                                   ("60 Hz x 4", m.kt3_run_discrete(kind, carry[n_grab], stop + 720, "spring"))):
+                got = kt3_c(kes(samples), speeds(samples), stop)
+                check(f"part C accepts the model with the carry anchors, {'cooperating' if kind == 'coop' else 'opposing'} n = {n_grab}, {label}",
+                      got["ok"], f"{got['window_ke']:.2e} J in the window, top speed {got['max_speed']:.2f} m/s")
+
+    ident = (0.0, 0.0, 0.0, 1.0)
+    def resting(depth): return [cube_overlap((0.75 + depth, 0.0, 0.0), ident) for _ in range(601)]
+    got = kt3_d(resting(0.006), [0.756] * 601)
+    check("part D rejects a trace that rests 6 mm inside the wall", not got["ok"], f"overlap {1000 * got['late']:.1f} mm")
+    got = kt3_d(resting(0.004), [0.754] * 601)
+    check("part D accepts a trace that rests 4 mm inside the wall", got["ok"], f"overlap {1000 * got['late']:.1f} mm")
+    xs = [0.75] * 601
+    xs[300] = 1.001
+    got = kt3_d(resting(0.0), xs)
+    check("part D rejects a trace whose centre crosses the plane x = 1.0", not got["ok"], f"centre at x = {got['centre_x']:.3f}")
+    turned = (0.0, math.sin(math.pi / 8), 0.0, math.cos(math.pi / 8))       # 45 degrees about y: a corner leads
+    reach = cube_overlap((0.75, 0.0, 0.0), turned)
+    check("part D's checker measures a turned cube by its corners", abs(reach - (0.25 * math.sqrt(2.0) - 0.25)) < 1e-12, f"{1000 * reach:.2f} mm")
+
+    out(f" {sum(results)} of {len(results)} negative checks hold")
+    return all(results)
+
+
+def hex_to_floats(words):
+    """The harness prints each f32 as 8 hex digits. Returns the values as Python floats (exact)."""
+    return struct.unpack(f">{len(words)}f", bytes.fromhex("".join(words)))
+
+
+if __name__ == "__main__":
+    sys.exit(0 if negative_checks() else 1)
diff --git a/tools/comparison/kt/run.py b/tools/comparison/kt/run.py
new file mode 100644
index 0000000..078d952
--- /dev/null
+++ b/tools/comparison/kt/run.py
@@ -0,0 +1,219 @@
+"""Runs the kill tests KT-2 and KT-3 on one outside engine and prints every measured value.
+
+    python -I tools/comparison/kt/run.py <rapier|jolt|box3d> [kt2] [kt3]
+
+The pass rules' negative checks (judge.negative_checks) run first. If one fails, nothing is run
+and nothing is recorded. The report goes to stdout; the numbers also go to
+tools/comparison/results/<engine>.json. Scenes and rules: docs/spec/ACCEPTANCE.md section 2.
+"""
+import json
+import os
+import platform
+import sys
+import time
+
+sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))      # `python -I` leaves the script's folder out
+
+import driver  # noqa: E402
+import judge   # noqa: E402
+
+MULTS = ((1, "G0, solver counts at their defaults"), (2, "G1, every solver count at twice its default"),
+         (4, "G2, every solver count at four times its default"))
+
+
+def mm(x):
+    return f"{1000.0 * x:.4f} mm"
+
+
+def machine():
+    return (f"machine: {platform.system()} {platform.release()} ({platform.version()}), {platform.machine()}, "
+            f"processor '{platform.processor()}', {os.cpu_count()} logical processors; Python {platform.python_version()}")
+
+
+def settle_text(s):
+    return (f"largest linear speed {s['speed']:.6f} m/s (limit < 0.01), largest angular speed {s['spin']:.6f} rad/s (limit < 0.01), "
+            f"largest distance from the settled pose {mm(s['dist'])} (limit 50 mm)" + (", a value is NaN or infinite" if s["nonfinite"] else ""))
+
+
+def run_kt2(engine, out):
+    results = {"points": []}
+    out("")
+    out("KT-2. An awake stack under rounded network states")
+    out("  Stable-stacking option: none is documented by this engine as an option (see G2.7-RESULTS.md); every point runs without one.")
+    for mult, label in MULTS:
+        point = {"mult": mult, "label": label, "cases": []}
+        out(f"  Grid point {label}")
+        for n in (10, 20):
+            h = None
+            try:
+                h = driver.Harness(engine, f"kt2-x{mult}-n{n}")
+                case = driver.kt2_case(h, mult, n)
+            except driver.HarnessError as error:
+                case = {"n": n, "error": str(error), "pass": False}
+            finally:
+                if h:
+                    h.close()
+            point["cases"].append(case)
+            if "error" in case:
+                out(f"    n = {n}: THE HARNESS STOPPED: {case['error']}")
+                continue
+            if n == 10:
+                out(f"    settings: {case['world']}")
+            out(f"    n = {n} cubes")
+            out(f"      settle, 300 ticks: {settle_text(case['settle_300'])}: {'settled' if case['settle_300']['ok'] else 'NOT settled'}")
+            if "settle_600" in case:
+                out(f"      settle repeated with 600 ticks: {settle_text(case['settle_600'])}: {'settled' if case['settle_600']['ok'] else 'DID NOT SETTLE'}")
+            moved = case["moved_0_60"]
+            out(f"      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest {mm(max(moved))} (cube {moved.index(max(moved))}); "
+                f"per cube, bottom first, in mm: {' '.join(f'{1000 * x:.2f}' for x in moved)}")
+            out(f"      the two reference runs differ by at most {mm(case['repeat']['worst'])} (limit 0.1 mm): "
+                f"{'repeatable in one process' if case['repeat']['ok'] else 'NOT REPEATABLE IN ONE PROCESS; the first run is the reference'}")
+            for every in (1, 6):
+                r = case["runs"][every]
+                head = f"      corrected run, K = {every}: "
+                if 4 in r["broken"]:
+                    out(head + "rule 4 BROKEN: a value is NaN or infinite. FAIL")
+                    continue
+                out(head + f"rule 1 largest distance from the reference {mm(r['max_dist'])} (limit 2.0 mm); "
+                    f"rule 2 E_first {mm(r['e_first'])}, E_last {mm(r['e_last'])} (limit E_first + 0.1 mm); "
+                    f"rule 3 largest speed {r['max_speed']:.6f} m/s (limit 0.05; the reference run's own largest {r['ref_max_speed']:.6f}); "
+                    f"rule 4 no NaN or infinite value; largest angle to the reference {r['max_angle']:.6f} rad (reported); "
+                    f"settle the same bits as the reference run's: {'yes' if r['same_settle_as_reference'] else 'no'}")
+                verdict = "PASS" if r["pass"] else "FAIL"
+                why = []
+                if r["broken"]:
+                    why.append("rules broken: " + ", ".join(map(str, r["broken"])))
+                if not case["settled"]:
+                    why.append("the stack did not settle, so this run is information only")
+                out(f"        -> {verdict}" + (f" ({'; '.join(why)})" if why else ""))
+            out(f"      n = {n}: {'PASS' if case['pass'] else 'FAIL'}")
+        point["pass"] = all(c["pass"] for c in point["cases"])
+        out(f"    grid point {label.split(',')[0]}: {'PASS (all four runs)' if point['pass'] else 'FAIL'}")
+        results["points"].append(point)
+    results["pass"] = any(p["pass"] for p in results["points"])
+    passed = [p["label"].split(",")[0] for p in results["points"] if p["pass"]]
+    out(f"  KT-2 RESULT for this engine: {'PASS at ' + ', '.join(passed) if passed else 'FAIL (no grid point passes all four runs)'}")
+    return results
+
+
+def part_lines(point, out):
+    a, b, c, d = (point["parts"][k] for k in "ABCD")
+    if "error" in a:
+        out(f"      A: THE HARNESS STOPPED: {a['error']}")
+    else:
+        cube = a["cube"]
+        where = "bit-identical at every tick 0 to 600" if a["tick"] is None else f"DIFFERENT: run '{a['loops'][a['run']]['loop']}' first differs at tick {a['tick']}"
+        loops = "; ".join(f"{lp['loop']}: {lp['frames']} frames, at most {lp['most_ticks_in_a_frame']} ticks in a frame, {lp['ticks_dropped']} ticks dropped"
+                          for lp in a["loops"][1:])
+        out(f"      A: five runs {where}{' ; a value is NaN or infinite' if cube['nonfinite'] else ''}: {'pass' if a['ok'] else 'FAIL'}")
+        out(f"         host loops: {loops}")
+        out(f"         (the cube's centre: height {cube['height_at_tick_300']:.4f} m at tick 300, largest height {cube['largest_height']:.4f} m, "
+            f"at tick 600 ({cube['end'][0]:.4f}, {cube['end'][1]:.4f}, {cube['end'][2]:.4f}))")
+    if isinstance(b, dict):
+        out(f"      B: THE HARNESS STOPPED: {b['error']}")
+    else:
+        for r in b[:4]:
+            out(f"      B: n = {r['n']}: largest F = {r['max_force']:.2f} N = {r['share']:.4f} of n * 400 N at tick {r['tick']} "
+                f"(pass 0.90 to 1.01): {r['verdict'].upper() if r['verdict'] != 'pass' else 'pass'}; the cube moved {r['moved']:.3f} m by tick 180")
+        r = b[4]
+        out(f"      B: opposing case: largest F in ticks 180 to 239 = {r['max_force']:.2f} N = {r['share']:.4f} of 400 N at tick {r['tick']} "
+            f"(pass 0.90 to 1.01): {r['verdict'].upper() if r['verdict'] != 'pass' else 'pass'}; largest net F while both pull (ticks 61 to 179) "
+            f"{r['while_both_pull']:.2f} N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 {r['joint_reported'][0]:.2f}, grabber 2 {r['joint_reported'][1]:.2f}")
+    if isinstance(c, dict):
+        out(f"      C: THE HARNESS STOPPED: {c['error']}")
+    else:
+        for r in c:
+            out(f"      C: {'cooperating' if r['kind'] == 'coop' else 'opposing'} n = {r['n']}: largest KE from tick {r['stop'] + 120} to {r['stop'] + 720} = "
+                f"{r['window_ke']:.3e} J (limit < 0.1); largest speed {r['max_speed']:.3f} m/s (limit 25); largest KE at any tick {r['peak_ke']:.3f} J; "
+                f"KE stays under 0.1 J from tick {r['under_from'] if r['under_from'] is not None else '(never in this run)'} (reported): "
+                f"{'pass' if r['ok'] else 'FAIL'}")
+    if isinstance(d, dict):
+        out(f"      D: THE HARNESS STOPPED: {d['error']}")
+    else:
+        for r in d:
+            out(f"      D: {r['case']}: largest overlap from tick 120 on {mm(r['late'])} (limit 5 mm); largest centre x {r['centre_x']:.5f} m (limit 1.0); "
+                f"largest overlap in ticks 0 to 119 {mm(r['early'])} (reported): {'pass' if r['ok'] else 'FAIL'}")
+
+
+def run_kt3(engine, out):
+    spec = driver.ENGINES[engine]
+    slops = (("default", "slop at its default"), (0.001, "slop 1 mm")) if spec["slop"] else (("default", "slop: no setting in this engine"),)
+    ccds = (("off", "continuous collision off"), ("on", "continuous collision on"))
+    results = {"candidates": []}
+    out("")
+    out("KT-3. Several players carrying one object")
+    if not spec["slop"]:
+        out("  This engine has no setting for the allowed penetration or contact slop: the grid has 6 points, not 12 (recorded as missing).")
+    for cand, cand_text in spec["candidates"]:
+        for mode, mode_text in driver.MODES:
+            entry = {"candidate": cand, "mode": mode, "points": []}
+            out(f"  Candidate '{cand}': {cand_text}")
+            out(f"  World end of the grabber, '{mode}': {mode_text}")
+            for mult, mult_text in driver_mults():
+                for slop, slop_text in slops:
+                    for ccd, ccd_text in ccds:
+                        world = driver.World(mult, slop, ccd, cand, mode)
+                        tag = f"kt3-{cand}-{mode}-x{mult}-{'s1mm' if slop != 'default' else 'sdef'}-ccd{ccd}"
+                        point = driver.kt3_point(engine, world, tag)
+                        point.update({"mult": mult, "slop": slop, "ccd": ccd})
+                        entry["points"].append(point)
+                        out(f"    Grid point: solver counts x{mult}; {slop_text}; {ccd_text}")
+                        out(f"      settings: {point.get('world', '(no world)')}")
+                        part_lines(point, out)
+                        out(f"      -> grid point {'PASSES A, B, C and D' if point['pass'] else 'FAILS: part ' + ', '.join(point['failed'])}")
+            entry["pass"] = any(p["pass"] for p in entry["points"])
+            passed = sum(1 for p in entry["points"] if p["pass"])
+            out(f"  Candidate '{cand}', world end '{mode}': {passed} of {len(entry['points'])} grid points pass A, B, C and D together")
+            results["candidates"].append(entry)
+    results["pass"] = any(e["pass"] for e in results["candidates"])
+    out(f"  KT-3 RESULT for this engine: {'PASS' if results['pass'] else 'FAIL (no candidate passes A, B, C and D together at any grid point)'}")
+    return results
+
+
+def driver_mults():
+    return ((1, "x1"), (2, "x2"), (4, "x4"))
+
+
+def main():
+    args = sys.argv[1:]
+    if not args or args[0] not in driver.ENGINES:
+        print(__doc__)
+        return 2
+    engine, tests = args[0], (args[1:] or ["kt2", "kt3"])
+    lines = []
+
+    def out(text=""):
+        print(text, flush=True)
+        lines.append(text)
+
+    started = time.time()
+    out(f"Kill tests on {driver.ENGINES[engine]['title']}")
+    out(machine())
+    if not judge.negative_checks(out):
+        out("THE PASS RULES FAILED THEIR NEGATIVE CHECKS. Nothing was run and no result is recorded.")
+        return 1
+    h = driver.Harness(engine, "info")
+    info = h.ask("info")
+    h.close()
+    out("")
+    out(f"harness: {info}")
+    results = {"engine": engine, "title": driver.ENGINES[engine]["title"], "info": info, "machine": machine()}
+    if "kt2" in tests:
+        results["kt2"] = run_kt2(engine, out)
+    if "kt3" in tests:
+        results["kt3"] = run_kt3(engine, out)
+    out("")
+    out(f"finished in {time.time() - started:.0f} s")
+    folder = os.path.join(driver.ROOT, "results")
+    os.makedirs(folder, exist_ok=True)
+    name = engine if len(tests) == 2 else f"{engine}-{'-'.join(tests)}"
+    with open(os.path.join(folder, f"{name}.json"), "w", encoding="utf-8", newline="\n") as f:
+        json.dump(results, f, indent=1, default=str)
+        f.write("\n")
+    with open(os.path.join(folder, f"{name}.txt"), "w", encoding="utf-8", newline="\n") as f:
+        f.write("\n".join(lines) + "\n")
+    return 0
+
+
+if __name__ == "__main__":
+    sys.exit(main())
diff --git a/tools/comparison/kt/summary.py b/tools/comparison/kt/summary.py
new file mode 100644
index 0000000..ec4079f
--- /dev/null
+++ b/tools/comparison/kt/summary.py
@@ -0,0 +1,167 @@
+"""Makes the tables of docs/phases/phase-02/G2.7-RESULTS.md from tools/comparison/results/*.json.
+
+    python -I tools/comparison/kt/summary.py
+
+It only reads the numbers that run.py recorded and lays them out. It runs no engine, holds no
+pass rule and changes no number. Markdown goes to stdout.
+"""
+import json
+import os
+import sys
+
+ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
+ENGINES = ("rapier", "jolt", "box3d")
+GRID = {1: "G0 (x1)", 2: "G1 (x2)", 4: "G2 (x4)"}
+
+
+def load():
+    out = []
+    for name in ENGINES:
+        path = os.path.join(ROOT, "results", f"{name}.json")
+        if os.path.exists(path):
+            with open(path, encoding="utf-8") as f:
+                out.append(json.load(f))
+    return out
+
+
+def mm(x, digits=2):
+    return f"{1000.0 * x:.{digits}f}"
+
+
+def settle(case):
+    """The settle check that decided the case: the retry's values if there was a retry."""
+    last = case.get("settle_600", case["settle_300"])
+    how = f"{case['settle_ticks']} ticks" if case["settled"] else "DID NOT SETTLE (300 and 600 ticks)"
+    return how, last
+
+
+def kt2_tables(results):
+    print("### KT-2, every run\n")
+    print("Rule 1: every centre within 2.0 mm of the reference run at every tick. Rule 2: `E_last <= E_first + 0.1 mm`. "
+          "Rule 3: no cube faster than 0.05 m/s. Rule 4: no NaN or infinite value. The column of rule 1 is also the largest "
+          "value seen. \"did not settle\" is a fail for that grid point; the numbers of its corrected runs are information only.\n")
+    print("| Engine | Grid point | Cubes | Settle | Settle: largest speed (m/s), distance from the settled pose (mm) | K "
+          "| Rule 1: largest distance (mm) | Rule 2: E_first, E_last (mm) | Rule 3: largest speed (m/s) | Rule 4 | Rules broken | Run |")
+    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
+    for r in results:
+        for point in r["kt2"]["points"]:
+            for case in point["cases"]:
+                if "error" in case:
+                    print(f"| {r['title']} | {GRID[point['mult']]} | {case['n']} | harness stopped: {case['error']} | | | | | | | | FAIL |")
+                    continue
+                how, last = settle(case)
+                for every in ("1", "6"):
+                    run = case["runs"][every]
+                    broken = ", ".join(map(str, run["broken"])) or "none"
+                    nan = "NaN or infinite" if 4 in run["broken"] else "ok"
+                    print(f"| {r['title']} | {GRID[point['mult']]} | {case['n']} | {how} | {last['speed']:.4f}, {mm(last['dist'])} | {every} "
+                          f"| {mm(run['max_dist'])} | {mm(run['e_first'])}, {mm(run['e_last'])} | {run['max_speed']:.4f} | {nan} | {broken} "
+                          f"| {'PASS' if run['pass'] else 'FAIL'} |")
+    print()
+    print("### KT-2, per grid point\n")
+    print("| Engine | Grid point | 10 cubes | 20 cubes | Grid point |")
+    print("| --- | --- | --- | --- | --- |")
+    for r in results:
+        for point in r["kt2"]["points"]:
+            cells = []
+            for case in point["cases"]:
+                if "error" in case:
+                    cells.append("harness stopped")
+                    continue
+                worst = max(case["runs"][k]["max_dist"] for k in ("1", "6"))
+                if not case["settled"]:
+                    last = case["settle_600"]
+                    cells.append(f"FAIL: did not settle ({last['speed']:.4f} m/s, {mm(last['dist'], 1)} mm at tick 600)")
+                elif case["pass"]:
+                    cells.append(f"PASS: rule 1 at most {mm(worst)} mm")
+                else:
+                    cells.append(f"FAIL: rule 1 up to {mm(worst, 1)} mm (limit 2.0)")
+            print(f"| {r['title']} | {GRID[point['mult']]} | {cells[0]} | {cells[1]} | {'PASS' if point['pass'] else 'FAIL'} |")
+        print(f"| **{r['title']}** | | | | **KT-2: {'PASS' if r['kt2']['pass'] else 'FAIL'}** |")
+    print()
+    print("### KT-2, movement between tick 0 and tick 60 (reported, not judged; D-025, K4)\n")
+    print("| Engine | Grid point | 10 cubes: largest (mm) | 20 cubes: largest (mm) |")
+    print("| --- | --- | --- | --- |")
+    for r in results:
+        for point in r["kt2"]["points"]:
+            cells = [mm(max(c["moved_0_60"]), 1) if "moved_0_60" in c else "-" for c in point["cases"]]
+            print(f"| {r['title']} | {GRID[point['mult']]} | {cells[0]} | {cells[1]} |")
+    print()
+    print("### KT-2, largest angle to the reference run (reported, not judged)\n")
+    print("| Engine | Grid point | 10 cubes, K = 1 / K = 6 (rad) | 20 cubes, K = 1 / K = 6 (rad) |")
+    print("| --- | --- | --- | --- |")
+    for r in results:
+        for point in r["kt2"]["points"]:
+            cells = [" / ".join(f"{c['runs'][k]['max_angle']:.5f}" for k in ("1", "6")) if "runs" in c else "-" for c in point["cases"]]
+            print(f"| {r['title']} | {GRID[point['mult']]} | {cells[0]} | {cells[1]} |")
+    print()
+
+
+def stopped(part):
+    return isinstance(part, dict) and "error" in part
+
+
+def kt3_tables(results):
+    print("### KT-3, per candidate\n")
+    print("\"n of m\": at how many of the grid points this part passes. The numbers are the largest over the whole grid, "
+          "with the smallest next to it for part B (a run under 0.90 is invalid).\n")
+    print("| Engine | Grabber candidate | World end | A: bit-identical | B: force, share of n x 400 N (0.90 to 1.01) "
+          "| C: largest KE in the window (< 0.1 J); largest speed (25 m/s) | D: largest overlap from tick 120 (5 mm); largest centre x (1.0 m) "
+          "| D: largest overlap in ticks 0 to 119 (reported) | A to D together |")
+    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
+    for r in results:
+        for entry in r["kt3"]["candidates"]:
+            pts = entry["points"]
+            m = len(pts)
+            ok = {k: sum(1 for p in pts if k not in p["failed"]) for k in "ABCD"}
+            b = [x for p in pts if not stopped(p["parts"]["B"]) for x in p["parts"]["B"]]
+            c = [x for p in pts if not stopped(p["parts"]["C"]) for x in p["parts"]["C"]]
+            d = [x for p in pts if not stopped(p["parts"]["D"]) for x in p["parts"]["D"]]
+            both = sum(1 for p in pts if p["pass"])
+            print(f"| {r['title']} | `{entry['candidate']}` | {entry['mode']} | {ok['A']} of {m} "
+                  f"| {ok['B']} of {m}; {min(x['share'] for x in b):.4f} to {max(x['share'] for x in b):.4f} "
+                  f"| {ok['C']} of {m}; {max(x['window_ke'] for x in c):.3g} J; {max(x['max_speed'] for x in c):.2f} m/s "
+                  f"| {ok['D']} of {m}; {mm(max(x['late'] for x in d))} mm; {max(x['centre_x'] for x in d):.3f} m "
+                  f"| {mm(max(x['early'] for x in d), 1)} mm | {both} of {m}: {'PASS' if entry['pass'] else 'FAIL'} |")
+        print(f"| **{r['title']}** | | | | | | | | **KT-3: {'PASS' if r['kt3']['pass'] else 'FAIL'}** |")
+    print()
+    print("### KT-3, every grid point\n")
+    print("B: the five cases in the order n = 1, 2, 3, 4 and the opposing case, as the share of n x 400 N (of 400 N for the "
+          "opposing case). C: the largest kinetic energy in the window in J, in the order cooperating n = 1, 2, 3, 4, opposing "
+          "n = 2, opposing n = 4. D: largest overlap from tick 120 on in mm, in the order centre, one off-centre grabber, four "
+          "grabbers. **Bold** marks a value that breaks its rule.\n")
+    for r in results:
+        print(f"#### {r['title']}\n")
+        print("| Candidate | World end | Solver counts | Slop | CCD | A | B | C | D | Fails |")
+        print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
+        for entry in r["kt3"]["candidates"]:
+            for p in entry["points"]:
+                a, b, c, d = (p["parts"][k] for k in "ABCD")
+
+                def cells(part, text, bad):
+                    if stopped(part):
+                        return "harness stopped"
+                    return " ".join(f"**{text(x)}**" if bad(x) else text(x) for x in part)
+
+                a_text = "harness stopped" if "error" in a else ("identical" if a["ok"] else f"**differs at tick {a['tick']}**")
+                slop = "no setting" if (p["slop"] == "default" and "no_setting" in r["info"]) else str(p["slop"])
+                print(f"| `{entry['candidate']}` | {entry['mode']} | x{p['mult']} | {slop} | {p['ccd']} | {a_text} "
+                      f"| {cells(b, lambda x: format(x['share'], '.3f'), lambda x: x['verdict'] != 'pass')} "
+                      f"| {cells(c, lambda x: format(x['window_ke'], '.1e'), lambda x: not x['ok'])} "
+                      f"| {cells(d, lambda x: mm(x['late']), lambda x: not x['ok'])} "
+                      f"| {', '.join(p['failed']) or 'none: PASS'} |")
+        print()
+
+
+def main():
+    results = load()
+    if not results:
+        print("no results found; run kt/run.py first")
+        return 1
+    kt2_tables([r for r in results if "kt2" in r])
+    kt3_tables([r for r in results if "kt3" in r])
+    return 0
+
+
+if __name__ == "__main__":
+    sys.exit(main())
diff --git a/tools/comparison/rapier/Cargo.lock b/tools/comparison/rapier/Cargo.lock
new file mode 100644
index 0000000..0a07a00
--- /dev/null
+++ b/tools/comparison/rapier/Cargo.lock
@@ -0,0 +1,551 @@
+# This file is automatically @generated by Cargo.
+# It is not intended for manual editing.
+version = 4
+
+[[package]]
+name = "allocator-api2"
+version = "0.2.22"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "57b212daf2e827b1ccdd778b7eb48ba433e58cb0e4f27b43cd6b7a608425a014"
+
+[[package]]
+name = "approx"
+version = "0.5.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "cab112f0a86d568ea0e627cc1d6be74a1e9cd55214684db5561995f6dad897c6"
+dependencies = [
+ "num-traits",
+]
+
+[[package]]
+name = "arrayvec"
+version = "0.7.9"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "47a64a0fd06e123e9e3cf3ad01432af17dcab8185e8023edcf184fe696f9675d"
+
+[[package]]
+name = "autocfg"
+version = "1.5.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "f2032f911046de80f0a198e0901378627c33f59ea0ac00e363d481118bd70a53"
+
+[[package]]
+name = "bitflags"
+version = "2.13.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06"
+
+[[package]]
+name = "bytemuck"
+version = "1.25.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "95832e849adfb21180ccb6826a99da14e5d266ae5c2e668e1602cf234f153797"
+
+[[package]]
+name = "byteorder"
+version = "1.5.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "34fb07aac3b9f547c7af8dc897dfe73c10847b6c71130c364bdd7891d979c816"
+
+[[package]]
+name = "downcast-rs"
+version = "2.0.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "117240f60069e65410b3ae1bb213295bd828f707b5bec6596a1afc8793ce0cbc"
+
+[[package]]
+name = "either"
+version = "1.19.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "0e9c71c2167ca323c882b99918929403426e2373ea17242ff5653e0d5e1058be"
+
+[[package]]
+name = "ena"
+version = "0.14.4"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "eabffdaee24bd1bf95c5ef7cec31260444317e72ea56c4c91750e8b7ee58d5f1"
+dependencies = [
+ "log",
+]
+
+[[package]]
+name = "equivalent"
+version = "1.0.3"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "00d174d5400e5e8fd687ad1049e2f578285fa914201b1af7e8b112a4546bd826"
+
+[[package]]
+name = "foldhash"
+version = "0.2.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "77ce24cb58228fbb8aa041425bb1050850ac19177686ea6e0f41a70416f56fdb"
+
+[[package]]
+name = "glam"
+version = "0.30.10"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "19fc433e8437a212d1b6f1e68c7824af3aed907da60afa994e7f542d18d12aa9"
+
+[[package]]
+name = "glam"
+version = "0.31.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "556f6b2ea90b8d15a74e0e7bb41671c9bdf38cd9f78c284d750b9ce58a2b5be7"
+
+[[package]]
+name = "glam"
+version = "0.32.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "f70749695b063ecbf6b62949ccccde2e733ec3ecbbd71d467dca4e5c6c97cca0"
+
+[[package]]
+name = "glam"
+version = "0.33.12"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "37bfe73dc8ec21f54d181e5a60554327ec3f1c600c455a75ccbfc65d2106a6c4"
+dependencies = [
+ "approx",
+ "libm",
+]
+
+[[package]]
+name = "glamx"
+version = "0.3.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "28d74079318e3a077bd3d15faa90fde24fa37bb9f157f92f853e6019a15fd413"
+dependencies = [
+ "approx",
+ "glam 0.33.12",
+ "nalgebra",
+ "num-traits",
+ "simba",
+]
+
+[[package]]
+name = "hash32"
+version = "0.3.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "47d60b12902ba28e2730cd37e95b8c9223af2808df9e902d4df49588d1470606"
+dependencies = [
+ "byteorder",
+]
+
+[[package]]
+name = "hashbrown"
+version = "0.16.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "841d1cc9bed7f9236f321df977030373f4a4163ae1a7dbfe1a51a2c1a51d9100"
+dependencies = [
+ "allocator-api2",
+ "equivalent",
+ "foldhash",
+]
+
+[[package]]
+name = "hashbrown"
+version = "0.17.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "735eaa21a6a5ffb2e84362faaeb90c05ba8e19797ca30428478cb6ea3a4921bc"
+dependencies = [
+ "foldhash",
+]
+
+[[package]]
+name = "heapless"
+version = "0.8.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "0bfb9eb618601c89945a70e254898da93b13be0388091d42117462b265bb3fad"
+dependencies = [
+ "hash32",
+ "stable_deref_trait",
+]
+
+[[package]]
+name = "kt_rapier"
+version = "0.0.0"
+dependencies = [
+ "rapier3d",
+]
+
+[[package]]
+name = "libm"
+version = "0.2.16"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "b6d2cec3eae94f9f509c767b45932f1ada8350c4bdb85af2fcab4a3c14807981"
+
+[[package]]
+name = "log"
+version = "0.4.35"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c"
+
+[[package]]
+name = "matrixmultiply"
+version = "0.3.11"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "3f607c237553f086e7043417a51df26b2eb899d3caff94e6a67592ff992fedc7"
+dependencies = [
+ "autocfg",
+ "rawpointer",
+]
+
+[[package]]
+name = "nalgebra"
+version = "0.35.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "adc43a60c217b0c6ff46e47f26911015ad8d2e5a8be1af668c67e370d99a4346"
+dependencies = [
+ "approx",
+ "glam 0.30.10",
+ "glam 0.31.1",
+ "glam 0.32.1",
+ "glam 0.33.12",
+ "matrixmultiply",
+ "nalgebra-macros",
+ "num-complex",
+ "num-rational",
+ "num-traits",
+ "simba",
+ "typenum",
+]
+
+[[package]]
+name = "nalgebra-macros"
+version = "0.3.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "973e7178a678cfd059ccec50887658d482ce16b0aa9da3888ddeab5cd5eb4889"
+dependencies = [
+ "proc-macro2",
+ "quote",
+ "syn 2.0.119",
+]
+
+[[package]]
+name = "num-bigint"
+version = "0.4.8"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "c89e69e7e0f03bea5ef08013795c25018e101932225a656383bd384495ecc367"
+dependencies = [
+ "num-integer",
+ "num-traits",
+]
+
+[[package]]
+name = "num-complex"
+version = "0.4.6"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "73f88a1307638156682bada9d7604135552957b7818057dcef22705b4d509495"
+dependencies = [
+ "num-traits",
+]
+
+[[package]]
+name = "num-derive"
+version = "0.5.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "e4e98dc3b890f6c23a0f9d3d491a2823d0dea0fa656302a13dd225fa924112a8"
+dependencies = [
+ "proc-macro2",
+ "quote",
+ "syn 3.0.10",
+]
+
+[[package]]
+name = "num-integer"
+version = "0.1.47"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "7ce2d95d4b3734dc35aa2f45e1aa22cd416814592a4f9d9205e11affd5b8e10b"
+dependencies = [
+ "num-traits",
+]
+
+[[package]]
+name = "num-rational"
+version = "0.4.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "f83d14da390562dca69fc84082e73e548e1ad308d24accdedd2720017cb37824"
+dependencies = [
+ "num-bigint",
+ "num-integer",
+ "num-traits",
+]
+
+[[package]]
+name = "num-traits"
+version = "0.2.19"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841"
+dependencies = [
+ "autocfg",
+ "libm",
+]
+
+[[package]]
+name = "ordered-float"
+version = "5.5.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "7f59006ce1e204c30956638535b74d317bca99477b9356dfaec54c37f6f600ab"
+dependencies = [
+ "num-traits",
+]
+
+[[package]]
+name = "parry3d"
+version = "0.31.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "7b626edc0b497dba4bdf6e1e0797895294ed9f61dac2bd28cb5d34d37ad2ca7e"
+dependencies = [
+ "approx",
+ "arrayvec",
+ "bitflags",
+ "downcast-rs",
+ "either",
+ "ena",
+ "foldhash",
+ "glamx",
+ "hashbrown 0.17.2",
+ "log",
+ "num-derive",
+ "num-traits",
+ "ordered-float",
+ "rstar",
+ "simba",
+ "slab",
+ "smallvec",
+ "spade",
+ "static_assertions",
+ "thiserror",
+]
+
+[[package]]
+name = "proc-macro2"
+version = "1.0.107"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9"
+dependencies = [
+ "unicode-ident",
+]
+
+[[package]]
+name = "profiling"
+version = "1.0.18"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "3d595e54a326bc53c1c197b32d295e14b169e3cfeaa8dc82b529f947fba6bcf5"
+dependencies = [
+ "profiling-procmacros",
+]
+
+[[package]]
+name = "profiling-procmacros"
+version = "1.0.18"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "4488a4a36b9a4ba6b9334a32a39971f77c1436ec82c38707bce707699cc3bbcb"
+dependencies = [
+ "quote",
+ "syn 2.0.119",
+]
+
+[[package]]
+name = "quote"
+version = "1.0.47"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001"
+dependencies = [
+ "proc-macro2",
+]
+
+[[package]]
+name = "rapier3d"
+version = "0.36.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "033e2edc815d61ab97bd74ed5d1cbea5ebe575218774a7cfedbd3551f0033317"
+dependencies = [
+ "approx",
+ "arrayvec",
+ "bitflags",
+ "glamx",
+ "log",
+ "nalgebra",
+ "num-traits",
+ "parry3d",
+ "profiling",
+ "serde",
+ "simba",
+ "static_assertions",
+ "thiserror",
+ "wide",
+]
+
+[[package]]
+name = "rawpointer"
+version = "0.2.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "60a357793950651c4ed0f3f52338f53b2f809f32d83a07f72909fa13e4c6c1e3"
+
+[[package]]
+name = "robust"
+version = "1.2.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "4e27ee8bb91ca0adcf0ecb116293afa12d393f9c2b9b9cd54d33e8078fe19839"
+
+[[package]]
+name = "rstar"
+version = "0.13.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "90e7279515baf3838062fa9c495a408bc2f3abbf9cd2ac8c2d4108b90fa29b89"
+dependencies = [
+ "heapless",
+ "num-traits",
+ "smallvec",
+]
+
+[[package]]
+name = "safe_arch"
+version = "1.2.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "42c6efa15875e6ecb39ca61fb0b0c1a40b84fac5a5ffe71eef7d1000c8eb3f5f"
+dependencies = [
+ "bytemuck",
+]
+
+[[package]]
+name = "serde"
+version = "1.0.229"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba"
+dependencies = [
+ "serde_core",
+ "serde_derive",
+]
+
+[[package]]
+name = "serde_core"
+version = "1.0.229"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48"
+dependencies = [
+ "serde_derive",
+]
+
+[[package]]
+name = "serde_derive"
+version = "1.0.229"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348"
+dependencies = [
+ "proc-macro2",
+ "quote",
+ "syn 3.0.10",
+]
+
+[[package]]
+name = "simba"
+version = "0.10.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "f1a7200d82ff1c7b4235efd12f11e2537a402c91cf83a5cb97ce80eef787fde7"
+dependencies = [
+ "approx",
+ "num-complex",
+ "num-traits",
+ "wide",
+]
+
+[[package]]
+name = "slab"
+version = "0.4.12"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5"
+
+[[package]]
+name = "smallvec"
+version = "1.16.6"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "3244542535d5de959d90ec55d1b5ff0fd2bb7b1310223907d5f11932847f7b59"
+
+[[package]]
+name = "spade"
+version = "2.15.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "9699399fd9349b00b184f5635b074f9ec93afffef30c853f8c875b32c0f8c7fa"
+dependencies = [
+ "hashbrown 0.16.1",
+ "num-traits",
+ "robust",
+ "smallvec",
+]
+
+[[package]]
+name = "stable_deref_trait"
+version = "1.2.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "6ce2be8dc25455e1f91df71bfa12ad37d7af1092ae736f3a6cd0e37bc7810596"
+
+[[package]]
+name = "static_assertions"
+version = "1.1.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "a2eb9349b6444b326872e140eb1cf5e7c522154d69e7a0ffb0fb81c06b37543f"
+
+[[package]]
+name = "syn"
+version = "2.0.119"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297"
+dependencies = [
+ "proc-macro2",
+ "quote",
+ "unicode-ident",
+]
+
+[[package]]
+name = "syn"
+version = "3.0.10"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79"
+dependencies = [
+ "proc-macro2",
+ "quote",
+ "unicode-ident",
+]
+
+[[package]]
+name = "thiserror"
+version = "2.0.21"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e"
+dependencies = [
+ "thiserror-impl",
+]
+
+[[package]]
+name = "thiserror-impl"
+version = "2.0.21"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524"
+dependencies = [
+ "proc-macro2",
+ "quote",
+ "syn 3.0.10",
+]
+
+[[package]]
+name = "typenum"
+version = "1.20.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20"
+
+[[package]]
+name = "unicode-ident"
+version = "1.0.27"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563"
+
+[[package]]
+name = "wide"
+version = "1.7.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "d920ac99c3c8edce110cb8d07dbb324d6d026011dce85b1e9355b70f0adacc4f"
+dependencies = [
+ "bytemuck",
+ "safe_arch",
+]
diff --git a/tools/comparison/rapier/Cargo.toml b/tools/comparison/rapier/Cargo.toml
new file mode 100644
index 0000000..05391e0
--- /dev/null
+++ b/tools/comparison/rapier/Cargo.toml
@@ -0,0 +1,21 @@
+# Kill-test harness for Rapier (docs/ROADMAP.md G2.7; docs/DECISIONS.md D-028).
+# NOT part of the engine workspace: the root Cargo.toml excludes tools/comparison, so this
+# physics library never reaches the engine's Cargo.lock (CLAUDE.md, "Never" 16).
+[package]
+name = "kt_rapier"
+version = "0.0.0"
+edition = "2021"
+publish = false
+license = "MIT OR Apache-2.0"
+
+# Its own workspace, so Cargo does not look for the engine's.
+[workspace]
+
+[dependencies]
+# The latest release on crates.io on 2026-12-08. Pinned exactly: the result names this version.
+rapier3d = "=0.36.1"
+
+[profile.release]
+# Rapier's documented cross-platform determinism needs its "enhanced-determinism" feature; it
+# is NOT on here, because the kill tests ask for the documented defaults.
+debug = false
diff --git a/tools/comparison/rapier/src/main.rs b/tools/comparison/rapier/src/main.rs
new file mode 100644
index 0000000..804df80
--- /dev/null
+++ b/tools/comparison/rapier/src/main.rs
@@ -0,0 +1,417 @@
+//! Kill-test harness for Rapier (docs/ROADMAP.md G2.7, docs/spec/ACCEPTANCE.md KT-2 and KT-3).
+//!
+//! NOT engine code and not part of the engine workspace. It is a thin shell around Rapier's
+//! public API: it builds what the driver (`tools/comparison/kt/driver.py`) asks for, steps, and
+//! prints body states as raw `f32` bit patterns. The scenes, the rounding, the host loops and
+//! every pass rule live in the Python driver and judge, once, for all engines. Nothing here
+//! applies a force or an impulse: a grabber is one of Rapier's own joints (KT-3, "What counts as
+//! a grabber on an outside engine").
+//!
+//! Protocol: one command per line on stdin (see `tools/comparison/README.md`). Only `info`,
+//! `world`, `get` and `force` answer with one line on stdout.
+
+use rapier3d::prelude::*;
+use std::collections::BTreeMap;
+use std::io::{self, BufRead, Write};
+
+/// The tick of every kill test: 60 Hz. Rapier's own default `dt` is the same value.
+const TICK: f32 = 1.0 / 60.0;
+/// KT-3: "its force limited to 400 N".
+const GRAB_MAX_FORCE: f32 = 400.0;
+/// KT-3, "Spring settings as a stiffness": k = m (2 pi f)^2 and c = 2 z m (2 pi f) with m = 20 kg,
+/// f = 5 Hz, z = 1. Rapier's motors take a stiffness and a damping, not a frequency.
+const GRAB_MASS: f64 = 20.0;
+const GRAB_HERTZ: f64 = 5.0;
+const GRAB_RATIO: f64 = 1.0;
+
+#[derive(Clone, Copy, PartialEq)]
+enum Candidate {
+    /// No grabber is used in this world (KT-2).
+    None,
+    /// `SpringJoint` with rest length 0: the three linear axes coupled into one, a force-based
+    /// position motor on it, the motor's `max_force` set to 400 N.
+    Spring,
+    /// `GenericJoint` with no locked axis and one force-based position motor on each linear axis,
+    /// each motor's `max_force` set to 400 N.
+    Motors,
+}
+
+#[derive(Clone, Copy, PartialEq)]
+enum TargetMode {
+    /// The world end of the joint is an anchor on one fixed body at the origin; the driver moves
+    /// the anchor.
+    Anchor,
+    /// The world end is a position-based kinematic body; the driver moves it with
+    /// `set_next_kinematic_translation`.
+    Kinematic,
+}
+
+struct Grab {
+    joint: ImpulseJointHandle,
+    mover: Option<RigidBodyHandle>,
+}
+
+struct Sim {
+    world: PhysicsWorld,
+    cubes: BTreeMap<u32, RigidBodyHandle>,
+    grabs: BTreeMap<u32, Grab>,
+    fixed: Option<RigidBodyHandle>,
+    candidate: Candidate,
+    mode: TargetMode,
+    /// `Some(flag)`: set the body's CCD flag to it. `None`: leave the builder's default.
+    body_ccd: Option<bool>,
+}
+
+fn fail(msg: &str) -> ! {
+    eprintln!("kt_rapier: {msg}");
+    std::process::exit(2);
+}
+
+fn num(words: &[&str], i: usize) -> f64 {
+    words
+        .get(i)
+        .and_then(|w| w.parse::<f64>().ok())
+        .unwrap_or_else(|| fail(&format!("bad number at word {i} of: {}", words.join(" "))))
+}
+
+fn vec3(words: &[&str], i: usize) -> Vector {
+    Vector::new(num(words, i) as f32, num(words, i + 1) as f32, num(words, i + 2) as f32)
+}
+
+fn hex3(out: &mut String, v: Vector) {
+    for c in [v.x, v.y, v.z] {
+        out.push_str(&format!(" {:08x}", c.to_bits()));
+    }
+}
+
+fn new_world(words: &[&str]) -> (Sim, String) {
+    // world gx gy gz mult slop ccd candidate mode [iters=N]
+    let mut world = PhysicsWorld::new();
+    world.gravity = vec3(words, 1);
+    let mult = num(words, 4) as usize;
+    let d = IntegrationParameters::default();
+    {
+        let p = &mut world.integration_parameters;
+        p.dt = TICK;
+        // "Every solver count the engine has ... at twice its default; at four times."
+        p.num_solver_iterations = d.num_solver_iterations * mult;
+        p.num_internal_pgs_iterations = d.num_internal_pgs_iterations * mult;
+        p.num_internal_stabilization_iterations = d.num_internal_stabilization_iterations * mult;
+        if words[5] != "default" {
+            p.normalized_allowed_linear_error = num(words, 5) as f32;
+        }
+        // Only for the extra run that is outside the kill test's grid (kt/extra.py): Rapier's
+        // documentation advises 8 to 12 solver iterations for stacks, the other counts as they are.
+        if let Some(n) = words.get(9).and_then(|w| w.strip_prefix("iters=")) {
+            p.num_solver_iterations =
+                n.parse().unwrap_or_else(|_| fail("bad iters= value"));
+        }
+    }
+    let body_ccd = match words[6] {
+        "default" => None,
+        // `max_ccd_substeps = 0` is Rapier's documented switch for all CCD in the world.
+        "off" => {
+            world.integration_parameters.max_ccd_substeps = 0;
+            Some(false)
+        }
+        "on" => Some(true),
+        other => fail(&format!("unknown ccd setting {other}")),
+    };
+    let candidate = match words[7] {
+        "none" => Candidate::None,
+        "spring" => Candidate::Spring,
+        "motors" => Candidate::Motors,
+        other => fail(&format!("unknown candidate {other}")),
+    };
+    let mode = match words[8] {
+        "anchor" => TargetMode::Anchor,
+        "kinematic" => TargetMode::Kinematic,
+        other => fail(&format!("unknown target mode {other}")),
+    };
+    let p = &world.integration_parameters;
+    let reply = format!(
+        "ok dt={} num_solver_iterations={} num_internal_pgs_iterations={} \
+         num_internal_stabilization_iterations={} normalized_allowed_linear_error={} \
+         length_unit={} max_ccd_substeps={} body_ccd_enabled={} \
+         normalized_prediction_distance={} normalized_max_corrective_velocity={} \
+         contact_softness_hz={} contact_softness_ratio={} static_contact_softness_hz={} \
+         static_contact_softness_ratio={} warmstart_coefficient={} warmstart_joints={} \
+         contact_clustering={} contact_recycling={} friction_in_bias_pass={} friction_model={:?}",
+        p.dt,
+        p.num_solver_iterations,
+        p.num_internal_pgs_iterations,
+        p.num_internal_stabilization_iterations,
+        p.normalized_allowed_linear_error,
+        p.length_unit,
+        p.max_ccd_substeps,
+        match body_ccd {
+            None => "default(false)".to_string(),
+            Some(f) => f.to_string(),
+        },
+        p.normalized_prediction_distance,
+        p.normalized_max_corrective_velocity,
+        p.contact_softness.natural_frequency,
+        p.contact_softness.damping_ratio,
+        p.static_contact_softness.natural_frequency,
+        p.static_contact_softness.damping_ratio,
+        p.warmstart_coefficient,
+        p.warmstart_joints,
+        p.contact_clustering,
+        p.contact_recycling,
+        p.friction_in_bias_pass,
+        p.friction_model,
+    );
+    let sim = Sim {
+        world,
+        cubes: BTreeMap::new(),
+        grabs: BTreeMap::new(),
+        fixed: None,
+        candidate,
+        mode,
+        body_ccd,
+    };
+    (sim, reply)
+}
+
+impl Sim {
+    fn add_static(&mut self, words: &[&str]) {
+        // static hx hy hz px py pz friction restitution
+        let h = vec3(words, 1);
+        let collider = ColliderBuilder::cuboid(h.x, h.y, h.z)
+            .translation(vec3(words, 4))
+            .friction(num(words, 7) as f32)
+            .restitution(num(words, 8) as f32);
+        // A collider with no parent body is Rapier's static geometry.
+        self.world.colliders.insert(collider);
+    }
+
+    fn add_cube(&mut self, words: &[&str]) {
+        // cube id side mass px py pz friction restitution
+        let id = num(words, 1) as u32;
+        let half = (num(words, 2) / 2.0) as f32;
+        let mut body = RigidBodyBuilder::dynamic()
+            .translation(vec3(words, 4))
+            // "sleeping disabled": KT-2's text, and KT-3's since D-032. It matters in KT-3 too:
+            // with sleeping allowed the cube falls asleep in several of its cases (gate review
+            // of Phase 2, section 6.3).
+            .can_sleep(false);
+        if let Some(flag) = self.body_ccd {
+            body = body.ccd_enabled(flag);
+        }
+        let handle = self.world.bodies.insert(body);
+        // `mass` makes Rapier scale the cuboid's own inertia: m s^2 / 6 for a cube.
+        let collider = ColliderBuilder::cuboid(half, half, half)
+            .mass(num(words, 3) as f32)
+            .friction(num(words, 7) as f32)
+            .restitution(num(words, 8) as f32);
+        self.world.colliders.insert_with_parent(collider, handle, &mut self.world.bodies);
+        self.cubes.insert(id, handle);
+    }
+
+    fn get(&self) -> String {
+        let mut out = String::from("s");
+        for handle in self.cubes.values() {
+            let b = &self.world.bodies[*handle];
+            hex3(&mut out, b.translation());
+            let q = b.rotation();
+            for c in [q.x, q.y, q.z, q.w] {
+                out.push_str(&format!(" {:08x}", c.to_bits()));
+            }
+            hex3(&mut out, b.linvel());
+            hex3(&mut out, b.angvel());
+        }
+        out
+    }
+
+    fn set(&mut self, words: &[&str]) {
+        // set id px py pz qx qy qz qw vx vy vz wx wy wz   (written back with wake_up = false)
+        let id = num(words, 1) as u32;
+        let handle = *self.cubes.get(&id).unwrap_or_else(|| fail("set: unknown cube"));
+        let rot = Rotation::from_xyzw(
+            num(words, 5) as f32,
+            num(words, 6) as f32,
+            num(words, 7) as f32,
+            num(words, 8) as f32,
+        );
+        let b = &mut self.world.bodies[handle];
+        b.set_position(Pose::from_parts(vec3(words, 2), rot), false);
+        b.set_linvel(vec3(words, 9), false);
+        b.set_angvel(vec3(words, 12), false);
+    }
+
+    fn grab(&mut self, words: &[&str]) {
+        // grab gid cube ax ay az tx ty tz
+        let gid = num(words, 1) as u32;
+        let cube = *self
+            .cubes
+            .get(&(num(words, 2) as u32))
+            .unwrap_or_else(|| fail("grab: unknown cube"));
+        let anchor = vec3(words, 3);
+        let target = vec3(words, 6);
+        let (body1, anchor1, mover) = match self.mode {
+            TargetMode::Anchor => {
+                let fixed = match self.fixed {
+                    Some(h) => h,
+                    None => {
+                        let h = self.world.bodies.insert(RigidBodyBuilder::fixed());
+                        self.fixed = Some(h);
+                        h
+                    }
+                };
+                // The fixed body sits at the origin, so its local frame is the world frame.
+                (fixed, target, None)
+            }
+            TargetMode::Kinematic => {
+                let h = self
+                    .world
+                    .bodies
+                    .insert(RigidBodyBuilder::kinematic_position_based().translation(target));
+                (h, Vector::ZERO, Some(h))
+            }
+        };
+        let w = 2.0 * std::f64::consts::PI * GRAB_HERTZ;
+        let stiffness = (GRAB_MASS * w * w) as f32;
+        let damping = (2.0 * GRAB_RATIO * GRAB_MASS * w) as f32;
+        let data: GenericJoint = match self.candidate {
+            Candidate::Spring => {
+                let mut j = SpringJointBuilder::new(0.0, stiffness, damping)
+                    .local_anchor1(anchor1)
+                    .local_anchor2(anchor)
+                    .build();
+                j.data.set_motor_max_force(JointAxis::LinX, GRAB_MAX_FORCE);
+                j.into()
+            }
+            Candidate::Motors => {
+                let mut b = GenericJointBuilder::new(JointAxesMask::empty())
+                    .local_anchor1(anchor1)
+                    .local_anchor2(anchor);
+                for axis in [JointAxis::LinX, JointAxis::LinY, JointAxis::LinZ] {
+                    b = b
+                        .motor_position(axis, 0.0, stiffness, damping)
+                        .motor_model(axis, MotorModel::ForceBased)
+                        .motor_max_force(axis, GRAB_MAX_FORCE);
+                }
+                b.build()
+            }
+            Candidate::None => fail("grab: this world has no grabber candidate"),
+        };
+        let joint = self.world.impulse_joints.insert(body1, cube, data, true);
+        self.grabs.insert(gid, Grab { joint, mover });
+    }
+
+    fn target(&mut self, words: &[&str]) {
+        // target gid tx ty tz
+        let gid = num(words, 1) as u32;
+        let t = vec3(words, 2);
+        let g = self.grabs.get(&gid).unwrap_or_else(|| fail("target: unknown grabber"));
+        match g.mover {
+            None => {
+                self.world
+                    .impulse_joints
+                    .get_mut(g.joint, true)
+                    .unwrap_or_else(|| fail("target: joint is gone"))
+                    .data
+                    .set_local_anchor1(t);
+            }
+            Some(mover) => self.world.bodies[mover].set_next_kinematic_translation(t),
+        }
+    }
+
+    fn release(&mut self, words: &[&str]) {
+        let gid = num(words, 1) as u32;
+        let g = self.grabs.remove(&gid).unwrap_or_else(|| fail("release: unknown grabber"));
+        self.world.impulse_joints.remove(g.joint, true);
+        if let Some(mover) = g.mover {
+            self.world.remove_body(mover);
+        }
+    }
+
+    fn force(&self, words: &[&str]) -> String {
+        // Rapier stores the joint's impulses (`ImpulseJoint::impulses`), not a force. The first
+        // three components are printed as stored.
+        let gid = num(words, 1) as u32;
+        let g = self.grabs.get(&gid).unwrap_or_else(|| fail("force: unknown grabber"));
+        let j = self
+            .world
+            .impulse_joints
+            .get(g.joint)
+            .unwrap_or_else(|| fail("force: joint is gone"));
+        format!(
+            "f {:08x} {:08x} {:08x}",
+            j.impulses[0].to_bits(),
+            j.impulses[1].to_bits(),
+            j.impulses[2].to_bits()
+        )
+    }
+}
+
+fn info() -> String {
+    let d = IntegrationParameters::default();
+    let b = RigidBodyBuilder::dynamic().build();
+    let w = 2.0 * std::f64::consts::PI * GRAB_HERTZ;
+    format!(
+        "info engine=rapier3d version=0.36.1 features=default(dim3,f32,std) real=f32 \
+         default_num_solver_iterations={} default_num_internal_pgs_iterations={} \
+         default_num_internal_stabilization_iterations={} \
+         default_normalized_allowed_linear_error={} default_max_ccd_substeps={} \
+         body_linear_damping={} body_angular_damping={} body_gyroscopic_forces_enabled={} \
+         body_ccd_enabled_default={} body_additional_solver_iterations={} \
+         friction_combine_rule=Average restitution_combine_rule=Average \
+         grab_spring_form=stiffness_and_damping grab_stiffness={} grab_damping={} \
+         grab_max_force={} grab_motor_model=ForceBased joint_force_unit=impulse_as_stored \
+         threads=1",
+        d.num_solver_iterations,
+        d.num_internal_pgs_iterations,
+        d.num_internal_stabilization_iterations,
+        d.normalized_allowed_linear_error,
+        d.max_ccd_substeps,
+        b.linear_damping(),
+        b.angular_damping(),
+        b.gyroscopic_forces_enabled(),
+        b.is_ccd_enabled(),
+        b.additional_solver_iterations(),
+        (GRAB_MASS * w * w) as f32,
+        (2.0 * GRAB_RATIO * GRAB_MASS * w) as f32,
+        GRAB_MAX_FORCE,
+    )
+}
+
+fn main() {
+    let stdin = io::stdin();
+    let stdout = io::stdout();
+    let mut out = io::BufWriter::new(stdout.lock());
+    let mut sim: Option<Sim> = None;
+    for line in stdin.lock().lines() {
+        let line = line.unwrap_or_else(|e| fail(&format!("read error: {e}")));
+        let words: Vec<&str> = line.split_whitespace().collect();
+        let Some(&cmd) = words.first() else { continue };
+        let mut reply: Option<String> = None;
+        match cmd {
+            "info" => reply = Some(info()),
+            "world" => {
+                let (s, r) = new_world(&words);
+                sim = Some(s);
+                reply = Some(r);
+            }
+            "quit" => break,
+            _ => {
+                let s = sim.as_mut().unwrap_or_else(|| fail("no world yet"));
+                match cmd {
+                    "static" => s.add_static(&words),
+                    "cube" => s.add_cube(&words),
+                    "step" => s.world.step(),
+                    "get" => reply = Some(s.get()),
+                    "set" => s.set(&words),
+                    "grab" => s.grab(&words),
+                    "target" => s.target(&words),
+                    "release" => s.release(&words),
+                    "force" => reply = Some(s.force(&words)),
+                    other => fail(&format!("unknown command {other}")),
+                }
+            }
+        }
+        if let Some(r) = reply {
+            writeln!(out, "{r}").and_then(|()| out.flush()).unwrap_or_else(|e| fail(&format!("write error: {e}")));
+        }
+    }
+}
diff --git a/tools/comparison/results/box3d.json b/tools/comparison/results/box3d.json
new file mode 100644
index 0000000..9c8805b
--- /dev/null
+++ b/tools/comparison/results/box3d.json
@@ -0,0 +1,5053 @@
+{
+ "engine": "box3d",
+ "title": "Box3D v0.1.0",
+ "info": "info engine=Box3D version=0.1.0 real=f32 default_subStepCount=4 linear_slop=0.00499999989(constant,no_setting) default_enableContinuous=1 body_linearDamping=0 body_angularDamping=0 body_isBullet_default=0 body_allowFastRotation=0 body_enableContactRecycling=1 friction_combine=sqrt(f1*f2) restitution_combine=max grab_spring_form=frequency_and_damping_ratio grab_hertz=5 grab_ratio=1 grab_max_force=400 joint_force_unit=N(b3Joint_GetConstraintForce) threads=1 workerCount_default=0",
+ "machine": "machine: Windows 11 (10.0.26300), AMD64, processor 'AMD64 Family 25 Model 33 Stepping 0, AuthenticAMD', 12 logical processors; Python 3.15.2",
+ "kt2": {
+  "points": [
+   {
+    "mult": 1,
+    "label": "G0, solver counts at their defaults",
+    "cases": [
+     {
+      "n": 10,
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "settle_300": {
+       "ok": true,
+       "speed": 0.001045009514261188,
+       "spin": 0.0003226964012015198,
+       "dist": 0.003172394432793358,
+       "nonfinite": false
+      },
+      "settle_ticks": 300,
+      "settled": true,
+      "moved_0_60": [
+       0.0007928334386939485,
+       0.00560876091034629,
+       0.010018696355154722,
+       0.013826165575143498,
+       0.017149822198920178,
+       0.01988003554305283,
+       0.022118082084382342,
+       0.02378010250505489,
+       0.02493633905538408,
+       0.025534195453655352
+      ],
+      "repeat": {
+       "ok": true,
+       "worst": 0.0
+      },
+      "runs": {
+       "1": {
+        "broken": [],
+        "max_dist": 0.0007464704657732882,
+        "e_first": 0.0007464704657732882,
+        "e_last": 0.0006443701184844495,
+        "max_speed": 0.005092735855046436,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 8.543917817662575e-05,
+        "ref_max_speed": 0.0010299041389716023,
+        "pass": true
+       },
+       "6": {
+        "broken": [],
+        "max_dist": 0.0007454427193221124,
+        "e_first": 0.0007454427193221124,
+        "e_last": 0.0006443582170414875,
+        "max_speed": 0.003950212598025115,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.00010028943343447631,
+        "ref_max_speed": 0.0010299041389716023,
+        "pass": true
+       }
+      },
+      "pass": true
+     },
+     {
+      "n": 20,
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "settle_300": {
+       "ok": true,
+       "speed": 0.008220498212590787,
+       "spin": 0.0011886630868718888,
+       "dist": 0.006283363779771007,
+       "nonfinite": false
+      },
+      "settle_ticks": 300,
+      "settled": true,
+      "moved_0_60": [
+       0.0016228459539045438,
+       0.011797427623165381,
+       0.02173588561076341,
+       0.03100813510696761,
+       0.03985542148619943,
+       0.048039260838180636,
+       0.055787659930553464,
+       0.06289021385490526,
+       0.06953865031534594,
+       0.07555862824037655,
+       0.08110626173658751,
+       0.0860400400238159,
+       0.0904856971347378,
+       0.09433162631304032,
+       0.09767630227899644,
+       0.10043425688418096,
+       0.10267722688950309,
+       0.1043472768938261,
+       0.10549235197980242,
+       0.10607532315362063
+      ],
+      "repeat": {
+       "ok": true,
+       "worst": 0.0
+      },
+      "runs": {
+       "1": {
+        "broken": [
+         1
+        ],
+        "max_dist": 0.014871022748609072,
+        "e_first": 0.012217866739226584,
+        "e_last": 0.007846118168757993,
+        "max_speed": 0.009016966179689985,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.0017928043212653273,
+        "ref_max_speed": 0.00822917249384412,
+        "pass": false
+       },
+       "6": {
+        "broken": [
+         1,
+         2,
+         3
+        ],
+        "max_dist": 0.40913711496501803,
+        "e_first": 0.008817542238463821,
+        "e_last": 0.40913711496501803,
+        "max_speed": 0.11059441992605129,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.055411856202577166,
+        "ref_max_speed": 0.00822917249384412,
+        "pass": false
+       }
+      },
+      "pass": false
+     }
+    ],
+    "pass": false
+   },
+   {
+    "mult": 2,
+    "label": "G1, every solver count at twice its default",
+    "cases": [
+     {
+      "n": 10,
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "settle_300": {
+       "ok": true,
+       "speed": 0.00018133163240798317,
+       "spin": 5.678616462231254e-05,
+       "dist": 0.0015658843533219305,
+       "nonfinite": false
+      },
+      "settle_ticks": 300,
+      "settled": true,
+      "moved_0_60": [
+       0.0008111574902812761,
+       0.005595938600159555,
+       0.00999821730224244,
+       0.01378399293202245,
+       0.017093035384399925,
+       0.01979769537626859,
+       0.022010823874219782,
+       0.02364032355748886,
+       0.024757936623038056,
+       0.025312457733111225
+      ],
+      "repeat": {
+       "ok": true,
+       "worst": 0.0
+      },
+      "runs": {
+       "1": {
+        "broken": [],
+        "max_dist": 0.0007044970150328615,
+        "e_first": 0.0007044970150328615,
+        "e_last": 0.000674882606861561,
+        "max_speed": 0.004366465567427207,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 2.398933308002201e-05,
+        "ref_max_speed": 0.00020087101564666876,
+        "pass": true
+       },
+       "6": {
+        "broken": [],
+        "max_dist": 0.0007044939111166574,
+        "e_first": 0.0007044939111166574,
+        "e_last": 0.000674882606861561,
+        "max_speed": 0.003575871072787745,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 6.396118581029363e-05,
+        "ref_max_speed": 0.00020087101564666876,
+        "pass": true
+       }
+      },
+      "pass": true
+     },
+     {
+      "n": 20,
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "settle_300": {
+       "ok": true,
+       "speed": 0.003269996187071799,
+       "spin": 0.00047652972112582665,
+       "dist": 0.0030261261201386083,
+       "nonfinite": false
+      },
+      "settle_ticks": 300,
+      "settled": true,
+      "moved_0_60": [
+       0.0016428369005167204,
+       0.011779659541550884,
+       0.021710056738144135,
+       0.03095560372513731,
+       0.039792423927160245,
+       0.04794823815103882,
+       0.055683731679765334,
+       0.06275664019370945,
+       0.06938959033248263,
+       0.07537822890741235,
+       0.08090774090040995,
+       0.08581062577883874,
+       0.09023766801605648,
+       0.0940541354645144,
+       0.09737617050731,
+       0.10010507752329029,
+       0.10232336257595202,
+       0.10396544320525397,
+       0.10508071735812016,
+       0.10563287554820792
+      ],
+      "repeat": {
+       "ok": true,
+       "worst": 0.0
+      },
+      "runs": {
+       "1": {
+        "broken": [
+         1
+        ],
+        "max_dist": 0.006946047924311209,
+        "e_first": 0.005288223564253247,
+        "e_last": 0.002578076646869991,
+        "max_speed": 0.005296410415025491,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.0007130321669799671,
+        "ref_max_speed": 0.003325822602403523,
+        "pass": false
+       },
+       "6": {
+        "broken": [
+         1
+        ],
+        "max_dist": 0.006278156174714685,
+        "e_first": 0.004379974838155409,
+        "e_last": 0.0033810733409343086,
+        "max_speed": 0.004337696760301881,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.0007244248643517898,
+        "ref_max_speed": 0.003325822602403523,
+        "pass": false
+       }
+      },
+      "pass": false
+     }
+    ],
+    "pass": false
+   },
+   {
+    "mult": 4,
+    "label": "G2, every solver count at four times its default",
+    "cases": [
+     {
+      "n": 10,
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "settle_300": {
+       "ok": true,
+       "speed": 0.00015216992946229097,
+       "spin": 4.813309159033577e-05,
+       "dist": 0.0023152512523293475,
+       "nonfinite": false
+      },
+      "settle_ticks": 300,
+      "settled": true,
+      "moved_0_60": [
+       0.0008119996555797421,
+       0.005568740597658271,
+       0.009957285944938886,
+       0.013716011807954169,
+       0.017016869828967888,
+       0.01970596190620732,
+       0.021919695008919715,
+       0.02354641406522697,
+       0.024675035700201128,
+       0.02524142654240509
+      ],
+      "repeat": {
+       "ok": true,
+       "worst": 0.0
+      },
+      "runs": {
+       "1": {
+        "broken": [],
+        "max_dist": 0.0007078567159565328,
+        "e_first": 0.0007078567159565328,
+        "e_last": 0.0006788913838603293,
+        "max_speed": 0.003721088103478989,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 3.0389748314294353e-05,
+        "ref_max_speed": 0.00020956273042672718,
+        "pass": true
+       },
+       "6": {
+        "broken": [],
+        "max_dist": 0.0007076636076910825,
+        "e_first": 0.0007076636076910825,
+        "e_last": 0.0006788908089125523,
+        "max_speed": 0.003633777183770715,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 5.8006865470475986e-05,
+        "ref_max_speed": 0.00020956273042672718,
+        "pass": true
+       }
+      },
+      "pass": true
+     },
+     {
+      "n": 20,
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "settle_300": {
+       "ok": true,
+       "speed": 0.004418432823600642,
+       "spin": 0.0006444317978842555,
+       "dist": 0.002696796177691329,
+       "nonfinite": false
+      },
+      "settle_ticks": 300,
+      "settled": true,
+      "moved_0_60": [
+       0.0016412610706134448,
+       0.01172500068701525,
+       0.02162949826189807,
+       0.030808400268597595,
+       0.03962008504789725,
+       0.0477158134697739,
+       0.055429819596206346,
+       0.06245087389463913,
+       0.0690654488328994,
+       0.07501137403318917,
+       0.08052686557847762,
+       0.08539458373742623,
+       0.08981019924419577,
+       0.09360037360171923,
+       0.09691636172436753,
+       0.09962773533098719,
+       0.10184474827277502,
+       0.10347831596469045,
+       0.10459495701897716,
+       0.10515063446463604
+      ],
+      "repeat": {
+       "ok": true,
+       "worst": 0.0
+      },
+      "runs": {
+       "1": {
+        "broken": [
+         1
+        ],
+        "max_dist": 0.009547324913973245,
+        "e_first": 0.006987631006217203,
+        "e_last": 0.002774130639071141,
+        "max_speed": 0.00580008845244574,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.0009666150401598443,
+        "ref_max_speed": 0.004552889722112211,
+        "pass": false
+       },
+       "6": {
+        "broken": [
+         1
+        ],
+        "max_dist": 0.008760703049552747,
+        "e_first": 0.006020730254615514,
+        "e_last": 0.0035665765724013053,
+        "max_speed": 0.005163067034751522,
+        "same_settle_as_reference": true,
+        "settle_ok": true,
+        "max_angle": 0.0009666150401598443,
+        "ref_max_speed": 0.004552889722112211,
+        "pass": false
+       }
+      },
+      "pass": false
+     }
+    ],
+    "pass": false
+   }
+  ],
+  "pass": false
+ },
+ "kt3": {
+  "candidates": [
+   {
+    "candidate": "motor",
+    "mode": "anchor",
+    "points": [
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.283087968826294,
+         "largest_height": 1.5848695039749146,
+         "end": [
+          -1.5494118928909302,
+          0.2499302178621292,
+          -1.1085695028305054
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00029369987664,
+         "share": 1.0000007342496915,
+         "tick": 159,
+         "n": 1,
+         "moved": 2.77380724364855
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9991218434855,
+         "share": 0.9999989023043568,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.1560478349454946
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1176.3442165423676,
+         "share": 0.9802868471186397,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.1638971935536575
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1486.1168996074218,
+         "share": 0.9288230622546386,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.1605531942090175
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9271428471774,
+         "share": 0.9998178571179435,
+         "tick": 209,
+         "while_both_pull": 403.02692528924183,
+         "joint_reported": [
+          400.0000401384658,
+          400.000036129599
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 4.0323545343207477e-10,
+         "max_speed": 0.9680720567895561,
+         "peak_ke": 9.371635071367614,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 3.595700766593828e-11,
+         "max_speed": 0.9655376603889131,
+         "peak_ke": 9.322638179884182,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 6.05723512620526e-10,
+         "max_speed": 0.9702507666219141,
+         "peak_ke": 9.431906293427623,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.116916402477422e-09,
+         "max_speed": 0.948885240043682,
+         "peak_ke": 9.007951239415528,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 190
+        },
+        {
+         "ok": false,
+         "window_ke": 2.7255321573952584,
+         "max_speed": 1.1236202802008948,
+         "peak_ke": 12.664756888772901,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 495
+        },
+        {
+         "ok": true,
+         "window_ke": 6.553093028995548e-05,
+         "max_speed": 0.7097883225204669,
+         "peak_ke": 5.048189247940561,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 152
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014145830903622425,
+         "early": 0.0001979387726258608,
+         "centre_x": 0.7501408457756042,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.00047387891760708456,
+         "early": 0.0457018089648642,
+         "centre_x": 0.7484594583511353,
+         "end_x": 0.6921276450157166,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0004337649443113545,
+         "early": 0.06770545349766799,
+         "centre_x": 0.8177054524421692,
+         "end_x": 0.7504277229309082,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.283087968826294,
+         "largest_height": 1.5848695039749146,
+         "end": [
+          -1.548185110092163,
+          0.24993090331554413,
+          -1.1044247150421143
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00029369987664,
+         "share": 1.0000007342496915,
+         "tick": 159,
+         "n": 1,
+         "moved": 2.77380724364855
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9991218434855,
+         "share": 0.9999989023043568,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.1560478349454946
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1176.3442165423676,
+         "share": 0.9802868471186397,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.1638971935536575
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1486.1168996074218,
+         "share": 0.9288230622546386,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.1605531942090175
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9271428471774,
+         "share": 0.9998178571179435,
+         "tick": 209,
+         "while_both_pull": 403.02692528924183,
+         "joint_reported": [
+          400.0000401384658,
+          400.000036129599
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 4.0323545343207477e-10,
+         "max_speed": 0.9680720567895561,
+         "peak_ke": 9.371635071367614,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 3.595700766593828e-11,
+         "max_speed": 0.9655376603889131,
+         "peak_ke": 9.322638179884182,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 6.05723512620526e-10,
+         "max_speed": 0.9702507666219141,
+         "peak_ke": 9.431906293427623,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.116916402477422e-09,
+         "max_speed": 0.948885240043682,
+         "peak_ke": 9.007951239415528,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 190
+        },
+        {
+         "ok": false,
+         "window_ke": 2.7255321573952584,
+         "max_speed": 1.1236202802008948,
+         "peak_ke": 12.664756888772901,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 495
+        },
+        {
+         "ok": true,
+         "window_ke": 6.553093028995548e-05,
+         "max_speed": 0.7097883225204669,
+         "peak_ke": 5.048189247940561,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 152
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014145830903622425,
+         "early": 0.0001979387726258608,
+         "centre_x": 0.7501408457756042,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005559457272070745,
+         "early": 0.00047968631413031204,
+         "centre_x": 0.7463041543960571,
+         "end_x": 0.7182921767234802,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0004337649443113545,
+         "early": 0.06770545349766799,
+         "centre_x": 0.8177054524421692,
+         "end_x": 0.7504277229309082,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2827529907226562,
+         "largest_height": 1.5824837684631348,
+         "end": [
+          -1.5631130933761597,
+          0.24991145730018616,
+          -1.1646736860275269
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0000889878189,
+         "share": 1.0000002224695472,
+         "tick": 161,
+         "n": 1,
+         "moved": 2.579707510943122
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9990655602096,
+         "share": 0.999998831950262,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.156047686862244
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1173.0898541543609,
+         "share": 0.9775748784619673,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.163894302570502
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1490.6198223223828,
+         "share": 0.9316373889514893,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.160552967901866
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9409137571548,
+         "share": 0.9998522843928871,
+         "tick": 218,
+         "while_both_pull": 366.6969406128936,
+         "joint_reported": [
+          400.000043622719,
+          400.00004048132047
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 7.10681927793358e-10,
+         "max_speed": 0.9754562974323565,
+         "peak_ke": 9.515149882004419,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 8.837424493971459e-10,
+         "max_speed": 0.9766325814531801,
+         "peak_ke": 9.538112260065446,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.3919510777318146e-10,
+         "max_speed": 0.9831820958845972,
+         "peak_ke": 9.686731087568916,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.1763390079131513e-09,
+         "max_speed": 0.9600433721289249,
+         "peak_ke": 9.219517115384082,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": false,
+         "window_ke": 2.941767785165633,
+         "max_speed": 1.129164457777311,
+         "peak_ke": 12.789293614449592,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 544
+        },
+        {
+         "ok": true,
+         "window_ke": 9.17778222494272e-05,
+         "max_speed": 0.7105863690857797,
+         "peak_ke": 5.05943650495368,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 152
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014126716224138747,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005177628611594542,
+         "early": 0.04141243023628105,
+         "centre_x": 0.7477560639381409,
+         "end_x": 0.7339759469032288,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043385405795559606,
+         "early": 0.06135129971662545,
+         "centre_x": 0.8113512992858887,
+         "end_x": 0.7504287958145142,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2827529907226562,
+         "largest_height": 1.5824837684631348,
+         "end": [
+          -1.5708122253417969,
+          0.2499309927225113,
+          -1.1504302024841309
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0000889878189,
+         "share": 1.0000002224695472,
+         "tick": 161,
+         "n": 1,
+         "moved": 2.579707510943122
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9990655602096,
+         "share": 0.999998831950262,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.156047686862244
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1173.0898541543609,
+         "share": 0.9775748784619673,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.163894302570502
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1490.6198223223828,
+         "share": 0.9316373889514893,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.160552967901866
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9409137571548,
+         "share": 0.9998522843928871,
+         "tick": 218,
+         "while_both_pull": 366.6969406128936,
+         "joint_reported": [
+          400.000043622719,
+          400.00004048132047
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 7.10681927793358e-10,
+         "max_speed": 0.9754562974323565,
+         "peak_ke": 9.515149882004419,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 8.837424493971459e-10,
+         "max_speed": 0.9766325814531801,
+         "peak_ke": 9.538112260065446,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.3919510777318146e-10,
+         "max_speed": 0.9831820958845972,
+         "peak_ke": 9.686731087568916,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.1763390079131513e-09,
+         "max_speed": 0.9600433721289249,
+         "peak_ke": 9.219517115384082,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": false,
+         "window_ke": 2.941767785165633,
+         "max_speed": 1.129164457777311,
+         "peak_ke": 12.789293614449592,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 544
+        },
+        {
+         "ok": true,
+         "window_ke": 9.17778222494272e-05,
+         "max_speed": 0.7105863690857797,
+         "peak_ke": 5.05943650495368,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 152
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014126716224138747,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005342905545573373,
+         "early": 0.0005238422028313039,
+         "centre_x": 0.7486689686775208,
+         "end_x": 0.7266167402267456,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043385405795559606,
+         "early": 0.06135129971662545,
+         "centre_x": 0.8113512992858887,
+         "end_x": 0.7504287958145142,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2835522890090942,
+         "largest_height": 1.5738857984542847,
+         "end": [
+          -1.5673699378967285,
+          0.24992308020591736,
+          -1.1752870082855225
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00041372193385,
+         "share": 1.0000010343048347,
+         "tick": 118,
+         "n": 1,
+         "moved": 2.482680266416404
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9993509010701,
+         "share": 0.9999991886263376,
+         "tick": 114,
+         "n": 2,
+         "moved": 3.1560480615757385
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1170.5816157393228,
+         "share": 0.975484679782769,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.163891872458284
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1499.5807364943994,
+         "share": 0.9372379603089996,
+         "tick": 89,
+         "n": 4,
+         "moved": 3.160552741594716
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.96792742118595,
+         "share": 0.9999198185529649,
+         "tick": 220,
+         "while_both_pull": 356.43459434509646,
+         "joint_reported": [
+          400.00003712755483,
+          400.0000452703113
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 7.315198958056848e-10,
+         "max_speed": 0.9772763252615199,
+         "peak_ke": 9.5506901591666,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 9.075427143095922e-10,
+         "max_speed": 0.9805103870451982,
+         "peak_ke": 9.614006198316218,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 9.793640706318934e-10,
+         "max_speed": 0.9880550835772131,
+         "peak_ke": 9.78318817056306,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.2124843636853933e-09,
+         "max_speed": 0.9625020624482786,
+         "peak_ke": 9.266578542409949,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": false,
+         "window_ke": 3.0545829856760465,
+         "max_speed": 1.1319323778401291,
+         "peak_ke": 12.851399826936252,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 549
+        },
+        {
+         "ok": true,
+         "window_ke": 0.00010570156567703516,
+         "max_speed": 0.7108145952276275,
+         "peak_ke": 5.062658974888193,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 168
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014124030402662413,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.000500067260343684,
+         "early": 0.039236069518949535,
+         "centre_x": 0.7458874583244324,
+         "end_x": 0.7215721607208252,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043339380483731205,
+         "early": 0.05817490816698401,
+         "centre_x": 0.8081749081611633,
+         "end_x": 0.750429093837738,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2835522890090942,
+         "largest_height": 1.5738857984542847,
+         "end": [
+          -1.5661007165908813,
+          0.24992898106575012,
+          -1.1613205671310425
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00041372193385,
+         "share": 1.0000010343048347,
+         "tick": 118,
+         "n": 1,
+         "moved": 2.482680266416404
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9993509010701,
+         "share": 0.9999991886263376,
+         "tick": 114,
+         "n": 2,
+         "moved": 3.1560480615757385
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1170.5816157393228,
+         "share": 0.975484679782769,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.163891872458284
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1499.5807364943994,
+         "share": 0.9372379603089996,
+         "tick": 89,
+         "n": 4,
+         "moved": 3.160552741594716
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.96792742118595,
+         "share": 0.9999198185529649,
+         "tick": 220,
+         "while_both_pull": 356.43459434509646,
+         "joint_reported": [
+          400.00003712755483,
+          400.0000452703113
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 7.315198958056848e-10,
+         "max_speed": 0.9772763252615199,
+         "peak_ke": 9.5506901591666,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 9.075427143095922e-10,
+         "max_speed": 0.9805103870451982,
+         "peak_ke": 9.614006198316218,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 9.793640706318934e-10,
+         "max_speed": 0.9880550835772131,
+         "peak_ke": 9.78318817056306,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": true,
+         "window_ke": 1.2124843636853933e-09,
+         "max_speed": 0.9625020624482786,
+         "peak_ke": 9.266578542409949,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 189
+        },
+        {
+         "ok": false,
+         "window_ke": 3.0545829856760465,
+         "max_speed": 1.1319323778401291,
+         "peak_ke": 12.851399826936252,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 549
+        },
+        {
+         "ok": true,
+         "window_ke": 0.00010570156567703516,
+         "max_speed": 0.7108145952276275,
+         "peak_ke": 5.062658974888193,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 168
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014124030402662413,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0004926526420885313,
+         "early": 0.0005153623705753674,
+         "centre_x": 0.7488018274307251,
+         "end_x": 0.7341289520263672,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043339380483731205,
+         "early": 0.05817490816698401,
+         "centre_x": 0.8081749081611633,
+         "end_x": 0.750429093837738,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "on"
+     }
+    ],
+    "pass": false
+   },
+   {
+    "candidate": "motor",
+    "mode": "kinematic",
+    "points": [
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2558894157409668,
+         "largest_height": 1.6080825328826904,
+         "end": [
+          -1.4377022981643677,
+          0.24992959201335907,
+          -1.240082025527954
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00009246757566,
+         "share": 1.000000231168939,
+         "tick": 159,
+         "n": 1,
+         "moved": 2.7737638506817035
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9998776193662,
+         "share": 0.9999998470242077,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.1560478349454946
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1176.660522470071,
+         "share": 0.9805504353917259,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.1638971935122395
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1485.7434507838093,
+         "share": 0.9285896567398808,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.1605531942090175
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.92773640605117,
+         "share": 0.9998193410151279,
+         "tick": 209,
+         "while_both_pull": 403.0566799275345,
+         "joint_reported": [
+          400.00005614353444,
+          400.0000306091825
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 5.47243485960559e-10,
+         "max_speed": 1.2473092514701523,
+         "peak_ke": 15.557803688030313,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 6.121594017862268e-10,
+         "max_speed": 1.12663553244415,
+         "peak_ke": 12.693076806771764,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 2.44064428962327e-10,
+         "max_speed": 1.0948499477301337,
+         "peak_ke": 12.023307019904971,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": true,
+         "window_ke": 7.049975417354115e-10,
+         "max_speed": 1.0905653487140514,
+         "peak_ke": 11.907608034752318,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 183
+        },
+        {
+         "ok": false,
+         "window_ke": 2.682297597493673,
+         "max_speed": 1.14209985976859,
+         "peak_ke": 13.105396836015988,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 491
+        },
+        {
+         "ok": true,
+         "window_ke": 2.7029104985879197e-05,
+         "max_speed": 0.7129688264220381,
+         "peak_ke": 6.076295683637458,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 165
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014145805501786235,
+         "early": 0.0001979388160278095,
+         "centre_x": 0.7501408457756042,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0004738256974214927,
+         "early": 0.045701817881469875,
+         "centre_x": 0.7484596967697144,
+         "end_x": 0.6921411156654358,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043376373583536854,
+         "early": 0.06770545349766799,
+         "centre_x": 0.8177054524421692,
+         "end_x": 0.7504277229309082,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2558894157409668,
+         "largest_height": 1.6080825328826904,
+         "end": [
+          -1.4377022981643677,
+          0.24992959201335907,
+          -1.240082025527954
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00009246757566,
+         "share": 1.000000231168939,
+         "tick": 159,
+         "n": 1,
+         "moved": 2.7737638506817035
+        },
+        {
+         "verdict": "pass",
+         "max_force": 799.9998776193662,
+         "share": 0.9999998470242077,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.1560478349454946
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1176.660522470071,
+         "share": 0.9805504353917259,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.1638971935122395
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1485.7434507838093,
+         "share": 0.9285896567398808,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.1605531942090175
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.92773640605117,
+         "share": 0.9998193410151279,
+         "tick": 209,
+         "while_both_pull": 403.0566799275345,
+         "joint_reported": [
+          400.00005614353444,
+          400.0000306091825
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 5.47243485960559e-10,
+         "max_speed": 1.2473092514701523,
+         "peak_ke": 15.557803688030313,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 6.121594017862268e-10,
+         "max_speed": 1.12663553244415,
+         "peak_ke": 12.693076806771764,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 2.44064428962327e-10,
+         "max_speed": 1.0948499477301337,
+         "peak_ke": 12.023307019904971,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": true,
+         "window_ke": 7.049975417354115e-10,
+         "max_speed": 1.0905653487140514,
+         "peak_ke": 11.907608034752318,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 183
+        },
+        {
+         "ok": false,
+         "window_ke": 2.682297597493673,
+         "max_speed": 1.14209985976859,
+         "peak_ke": 13.105396836015988,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 491
+        },
+        {
+         "ok": true,
+         "window_ke": 2.7029104985879197e-05,
+         "max_speed": 0.7129688264220381,
+         "peak_ke": 6.076295683637458,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 165
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014145805501786235,
+         "early": 0.0001979388160278095,
+         "centre_x": 0.7501408457756042,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.000556169359019254,
+         "early": 0.00047967952517313783,
+         "centre_x": 0.7462997436523438,
+         "end_x": 0.7182908058166504,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043376373583536854,
+         "early": 0.06770545349766799,
+         "centre_x": 0.8177054524421692,
+         "end_x": 0.7504277229309082,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2103180885314941,
+         "largest_height": 1.6290757656097412,
+         "end": [
+          -0.958430826663971,
+          0.2499258667230606,
+          -1.6348307132720947
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00008997217293,
+         "share": 1.0000002249304323,
+         "tick": 120,
+         "n": 1,
+         "moved": 2.579682424321923
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0001763232749,
+         "share": 1.0000002204040936,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.1560476868622453
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1173.3737621301852,
+         "share": 0.977811468441821,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.163894302502299
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1490.5681319543944,
+         "share": 0.9316050824714965,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.1605534205161714
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9404865799847,
+         "share": 0.9998512164499617,
+         "tick": 218,
+         "while_both_pull": 366.71610946665874,
+         "joint_reported": [
+          400.00005824265565,
+          400.0000537668843
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 5.928758001460665e-10,
+         "max_speed": 1.269254961977163,
+         "peak_ke": 16.110081585036497,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 6.583409059671145e-10,
+         "max_speed": 1.1380777462366676,
+         "peak_ke": 12.952209622169331,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 9.236934796343272e-10,
+         "max_speed": 1.1010388806086613,
+         "peak_ke": 12.160386362082248,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": true,
+         "window_ke": 7.686536394691835e-10,
+         "max_speed": 1.1002279352283166,
+         "peak_ke": 12.12359038381969,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 186
+        },
+        {
+         "ok": false,
+         "window_ke": 2.88095879729633,
+         "max_speed": 1.1466664077639217,
+         "peak_ke": 13.206845527097158,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 542
+        },
+        {
+         "ok": true,
+         "window_ke": 5.522343332357331e-05,
+         "max_speed": 0.712916731847239,
+         "peak_ke": 6.174605464700628,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 166
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014126735320685313,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005127318071904696,
+         "early": 0.04141243023628105,
+         "centre_x": 0.7481850385665894,
+         "end_x": 0.735558807849884,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043384092614440206,
+         "early": 0.06135129971662545,
+         "centre_x": 0.8113512992858887,
+         "end_x": 0.7504287958145142,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.2103180885314941,
+         "largest_height": 1.6290757656097412,
+         "end": [
+          -0.958430826663971,
+          0.2499258667230606,
+          -1.6348307132720947
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00008997217293,
+         "share": 1.0000002249304323,
+         "tick": 120,
+         "n": 1,
+         "moved": 2.579682424321923
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0001763232749,
+         "share": 1.0000002204040936,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.1560476868622453
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1173.3737621301852,
+         "share": 0.977811468441821,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.163894302502299
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1490.5681319543944,
+         "share": 0.9316050824714965,
+         "tick": 68,
+         "n": 4,
+         "moved": 3.1605534205161714
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9404865799847,
+         "share": 0.9998512164499617,
+         "tick": 218,
+         "while_both_pull": 366.71610946665874,
+         "joint_reported": [
+          400.00005824265565,
+          400.0000537668843
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 5.928758001460665e-10,
+         "max_speed": 1.269254961977163,
+         "peak_ke": 16.110081585036497,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 6.583409059671145e-10,
+         "max_speed": 1.1380777462366676,
+         "peak_ke": 12.952209622169331,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 9.236934796343272e-10,
+         "max_speed": 1.1010388806086613,
+         "peak_ke": 12.160386362082248,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": true,
+         "window_ke": 7.686536394691835e-10,
+         "max_speed": 1.1002279352283166,
+         "peak_ke": 12.12359038381969,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 186
+        },
+        {
+         "ok": false,
+         "window_ke": 2.88095879729633,
+         "max_speed": 1.1466664077639217,
+         "peak_ke": 13.206845527097158,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 542
+        },
+        {
+         "ok": true,
+         "window_ke": 5.522343332357331e-05,
+         "max_speed": 0.712916731847239,
+         "peak_ke": 6.174605464700628,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 166
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014126735320685313,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005416589285858198,
+         "early": 0.000522447506897894,
+         "centre_x": 0.7482271790504456,
+         "end_x": 0.7254934906959534,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.00043384092614440206,
+         "early": 0.06135129971662545,
+         "centre_x": 0.8113512992858887,
+         "end_x": 0.7504287958145142,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.194820761680603,
+         "largest_height": 1.6314078569412231,
+         "end": [
+          -0.9600595235824585,
+          0.2499263435602188,
+          -1.6510380506515503
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0006416442719,
+         "share": 1.0000016041106798,
+         "tick": 118,
+         "n": 1,
+         "moved": 2.482666746884342
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0001956353417,
+         "share": 1.0000002445441771,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.156048061575739
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1170.8541570747898,
+         "share": 0.9757117975623248,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.1638916459779325
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1499.711715534497,
+         "share": 0.9373198222090606,
+         "tick": 89,
+         "n": 4,
+         "moved": 3.160552741594716
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.96736946509566,
+         "share": 0.9999184236627392,
+         "tick": 220,
+         "while_both_pull": 356.4458953857473,
+         "joint_reported": [
+          400.00004739927226,
+          400.00004691396396
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 6.162209362473899e-10,
+         "max_speed": 1.280936323208391,
+         "peak_ke": 16.407978641146315,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 192
+        },
+        {
+         "ok": true,
+         "window_ke": 6.879945705791018e-10,
+         "max_speed": 1.1443726717985445,
+         "peak_ke": 13.095888124810449,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 1.637171956153712e-10,
+         "max_speed": 1.1045755821257697,
+         "peak_ke": 12.231548266693746,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 194
+        },
+        {
+         "ok": true,
+         "window_ke": 7.865814849521048e-10,
+         "max_speed": 1.1056173665685243,
+         "peak_ke": 12.245039948569671,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 186
+        },
+        {
+         "ok": false,
+         "window_ke": 2.9849916473829228,
+         "max_speed": 1.1490349769720645,
+         "peak_ke": 13.262212961045643,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 546
+        },
+        {
+         "ok": true,
+         "window_ke": 7.97993088616723e-05,
+         "max_speed": 0.7128986120233048,
+         "peak_ke": 6.226179811610514,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 167
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.0001412403270055762,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.00048677652220896483,
+         "early": 0.03923607266394602,
+         "centre_x": 0.7460331320762634,
+         "end_x": 0.7211660742759705,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0004334495290425622,
+         "early": 0.05817490835130834,
+         "centre_x": 0.8081749081611633,
+         "end_x": 0.7504291534423828,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.194820761680603,
+         "largest_height": 1.6314078569412231,
+         "end": [
+          -0.9600595235824585,
+          0.2499263435602188,
+          -1.6510380506515503
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0006416442719,
+         "share": 1.0000016041106798,
+         "tick": 118,
+         "n": 1,
+         "moved": 2.482666746884342
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0001956353417,
+         "share": 1.0000002445441771,
+         "tick": 60,
+         "n": 2,
+         "moved": 3.156048061575739
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1170.8541570747898,
+         "share": 0.9757117975623248,
+         "tick": 91,
+         "n": 3,
+         "moved": 3.1638916459779325
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1499.711715534497,
+         "share": 0.9373198222090606,
+         "tick": 89,
+         "n": 4,
+         "moved": 3.160552741594716
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.96736946509566,
+         "share": 0.9999184236627392,
+         "tick": 220,
+         "while_both_pull": 356.4458953857473,
+         "joint_reported": [
+          400.00004739927226,
+          400.00004691396396
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": true,
+         "window_ke": 6.162209362473899e-10,
+         "max_speed": 1.280936323208391,
+         "peak_ke": 16.407978641146315,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 192
+        },
+        {
+         "ok": true,
+         "window_ke": 6.879945705791018e-10,
+         "max_speed": 1.1443726717985445,
+         "peak_ke": 13.095888124810449,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 191
+        },
+        {
+         "ok": true,
+         "window_ke": 1.637171956153712e-10,
+         "max_speed": 1.1045755821257697,
+         "peak_ke": 12.231548266693746,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 194
+        },
+        {
+         "ok": true,
+         "window_ke": 7.865814849521048e-10,
+         "max_speed": 1.1056173665685243,
+         "peak_ke": 12.245039948569671,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 186
+        },
+        {
+         "ok": false,
+         "window_ke": 2.9849916473829228,
+         "max_speed": 1.1490349769720645,
+         "peak_ke": 13.262212961045643,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": 546
+        },
+        {
+         "ok": true,
+         "window_ke": 7.97993088616723e-05,
+         "max_speed": 0.7128986120233048,
+         "peak_ke": 6.226179811610514,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": 167
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.0001412403270055762,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0004852886956205893,
+         "early": 0.0004399925842868413,
+         "centre_x": 0.7488315105438232,
+         "end_x": 0.7064913511276245,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0004334495290425622,
+         "early": 0.05817490835130834,
+         "centre_x": 0.8081749081611633,
+         "end_x": 0.7504291534423828,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "on"
+     }
+    ],
+    "pass": false
+   },
+   {
+    "candidate": "distance",
+    "mode": "anchor",
+    "points": [
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.3222733736038208,
+         "largest_height": 1.6064369678497314,
+         "end": [
+          1.46381676197052,
+          0.24993076920509338,
+          -1.3147095441818237
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.000062450689,
+         "share": 1.0000001561267224,
+         "tick": 130,
+         "n": 1,
+         "moved": 0.667344581424089
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0001315124,
+         "share": 1.0000001643905,
+         "tick": 111,
+         "n": 2,
+         "moved": 4.271378803429949
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9960718288085,
+         "share": 0.9999967265240071,
+         "tick": 60,
+         "n": 3,
+         "moved": 2.9425875613992187
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9966898500682,
+         "share": 0.9999979311562925,
+         "tick": 60,
+         "n": 4,
+         "moved": 3.1541597815757645
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9979347652823,
+         "share": 0.9999948369132058,
+         "tick": 184,
+         "while_both_pull": 368.3424579620362,
+         "joint_reported": [
+          400.00006192454447,
+          400.00004495199283
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.31791540334418444,
+         "max_speed": 1.9998234191587005,
+         "peak_ke": 39.99293707815596,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 453
+        },
+        {
+         "ok": false,
+         "window_ke": 0.2910716334860714,
+         "max_speed": 2.7717496550151215,
+         "peak_ke": 76.8260370748213,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 563
+        },
+        {
+         "ok": false,
+         "window_ke": 0.32809896685391776,
+         "max_speed": 1.7494926606578771,
+         "peak_ke": 31.503971873571736,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.015144707242620205,
+         "max_speed": 1.9460718735734612,
+         "peak_ke": 38.07254316921381,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 245
+        },
+        {
+         "ok": false,
+         "window_ke": 3.072040966453594,
+         "max_speed": 0.5173875601325942,
+         "peak_ke": 5.913402415964536,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 1.2894439016193182,
+         "max_speed": 0.44269079742815365,
+         "peak_ke": 5.935317051173052,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014141027594050115,
+         "early": 0.00019572450596161417,
+         "centre_x": 0.7501407265663147,
+         "end_x": 0.7501407265663147,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005686813755410025,
+         "early": 0.0006188982842776358,
+         "centre_x": 0.7497715950012207,
+         "end_x": 0.7347624897956848,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005684344911762729,
+         "early": 0.04166674613952637,
+         "centre_x": 0.7916667461395264,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.3222733736038208,
+         "largest_height": 1.6064369678497314,
+         "end": [
+          1.2250384092330933,
+          0.2499299943447113,
+          -1.0503484010696411
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.000062450689,
+         "share": 1.0000001561267224,
+         "tick": 130,
+         "n": 1,
+         "moved": 0.667344581424089
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0001315124,
+         "share": 1.0000001643905,
+         "tick": 111,
+         "n": 2,
+         "moved": 4.271378803429949
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9960718288085,
+         "share": 0.9999967265240071,
+         "tick": 60,
+         "n": 3,
+         "moved": 2.9425875613992187
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9966898500682,
+         "share": 0.9999979311562925,
+         "tick": 60,
+         "n": 4,
+         "moved": 3.1541597815757645
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9979347652823,
+         "share": 0.9999948369132058,
+         "tick": 184,
+         "while_both_pull": 368.3424579620362,
+         "joint_reported": [
+          400.00006192454447,
+          400.00004495199283
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.31791540334418444,
+         "max_speed": 1.9998234191587005,
+         "peak_ke": 39.99293707815596,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 453
+        },
+        {
+         "ok": false,
+         "window_ke": 0.2910716334860714,
+         "max_speed": 2.7717496550151215,
+         "peak_ke": 76.8260370748213,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 563
+        },
+        {
+         "ok": false,
+         "window_ke": 0.32809896685391776,
+         "max_speed": 1.7494926606578771,
+         "peak_ke": 31.503971873571736,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.015144707242620205,
+         "max_speed": 1.9460718735734612,
+         "peak_ke": 38.07254316921381,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 245
+        },
+        {
+         "ok": false,
+         "window_ke": 3.072040966453594,
+         "max_speed": 0.5173875601325942,
+         "peak_ke": 5.913402415964536,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 1.2894439016193182,
+         "max_speed": 0.44269079742815365,
+         "peak_ke": 5.935317051173052,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014141027594050115,
+         "early": 0.00019572450596161417,
+         "centre_x": 0.7501407265663147,
+         "end_x": 0.7501407265663147,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005898596986211313,
+         "early": 0.0005779519471580397,
+         "centre_x": 0.749095618724823,
+         "end_x": 0.741096556186676,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005684344911762729,
+         "early": 0.04166674613952637,
+         "centre_x": 0.7916667461395264,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.3282439708709717,
+         "largest_height": 1.642173409461975,
+         "end": [
+          1.1993684768676758,
+          0.24993100762367249,
+          -2.617948055267334
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00005824546,
+         "share": 1.00000014561365,
+         "tick": 134,
+         "n": 1,
+         "moved": 0.6723845691627904
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0007413676435,
+         "share": 1.0000009267095544,
+         "tick": 110,
+         "n": 2,
+         "moved": 4.213837292045984
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9960679992005,
+         "share": 0.9999967233326671,
+         "tick": 60,
+         "n": 3,
+         "moved": 2.9109740249058795
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9961616169676,
+         "share": 0.9999976010106048,
+         "tick": 60,
+         "n": 4,
+         "moved": 3.1623576541384213
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.99801879227306,
+         "share": 0.9999950469806826,
+         "tick": 184,
+         "while_both_pull": 368.3270799636841,
+         "joint_reported": [
+          400.00006643343806,
+          400.00006643343806
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.3035344425093392,
+         "max_speed": 1.9791155855840434,
+         "peak_ke": 39.16898501101671,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 446
+        },
+        {
+         "ok": false,
+         "window_ke": 0.5628006845246127,
+         "max_speed": 2.7646336733152346,
+         "peak_ke": 76.43199536903431,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 566
+        },
+        {
+         "ok": false,
+         "window_ke": 0.3386489400231751,
+         "max_speed": 1.76729668012895,
+         "peak_ke": 32.21062577853833,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 898
+        },
+        {
+         "ok": true,
+         "window_ke": 0.023012965860309757,
+         "max_speed": 1.9404566184750756,
+         "peak_ke": 37.80200321007426,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 246
+        },
+        {
+         "ok": false,
+         "window_ke": 3.001942841769662,
+         "max_speed": 0.5116013096413234,
+         "peak_ke": 5.813754872951845,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 1.1984900286746554,
+         "max_speed": 0.4254553642506815,
+         "peak_ke": 5.4181144333867435,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014128116252298817,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0004985919909779035,
+         "early": 0.03362045630275601,
+         "centre_x": 0.7469428181648254,
+         "end_x": 0.7005591988563538,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005672817086752602,
+         "early": 0.03472214937210083,
+         "centre_x": 0.7847221493721008,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.3282439708709717,
+         "largest_height": 1.642173409461975,
+         "end": [
+          1.1042547225952148,
+          0.2499309927225113,
+          -2.7836875915527344
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00005824546,
+         "share": 1.00000014561365,
+         "tick": 134,
+         "n": 1,
+         "moved": 0.6723845691627904
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0007413676435,
+         "share": 1.0000009267095544,
+         "tick": 110,
+         "n": 2,
+         "moved": 4.213837292045984
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9960679992005,
+         "share": 0.9999967233326671,
+         "tick": 60,
+         "n": 3,
+         "moved": 2.9109740249058795
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9961616169676,
+         "share": 0.9999976010106048,
+         "tick": 60,
+         "n": 4,
+         "moved": 3.1623576541384213
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.99801879227306,
+         "share": 0.9999950469806826,
+         "tick": 184,
+         "while_both_pull": 368.3270799636841,
+         "joint_reported": [
+          400.00006643343806,
+          400.00006643343806
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.3035344425093392,
+         "max_speed": 1.9791155855840434,
+         "peak_ke": 39.16898501101671,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 446
+        },
+        {
+         "ok": false,
+         "window_ke": 0.5628006845246127,
+         "max_speed": 2.7646336733152346,
+         "peak_ke": 76.43199536903431,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 566
+        },
+        {
+         "ok": false,
+         "window_ke": 0.3386489400231751,
+         "max_speed": 1.76729668012895,
+         "peak_ke": 32.21062577853833,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": 898
+        },
+        {
+         "ok": true,
+         "window_ke": 0.023012965860309757,
+         "max_speed": 1.9404566184750756,
+         "peak_ke": 37.80200321007426,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 246
+        },
+        {
+         "ok": false,
+         "window_ke": 3.001942841769662,
+         "max_speed": 0.5116013096413234,
+         "peak_ke": 5.813754872951845,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 1.1984900286746554,
+         "max_speed": 0.4254553642506815,
+         "peak_ke": 5.4181144333867435,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014128116252298817,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005574841500968208,
+         "early": 0.0005830883092348138,
+         "centre_x": 0.7486174702644348,
+         "end_x": 0.7423364520072937,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005672817086752602,
+         "early": 0.03472214937210083,
+         "centre_x": 0.7847221493721008,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.3350328207015991,
+         "largest_height": 1.64932119846344,
+         "end": [
+          0.8627974987030029,
+          0.24993100762367249,
+          -2.6078624725341797
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0001119296703,
+         "share": 1.0000002798241758,
+         "tick": 131,
+         "n": 1,
+         "moved": 0.6749061269756546
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0012688973009,
+         "share": 1.000001586121626,
+         "tick": 111,
+         "n": 2,
+         "moved": 4.183047108684124
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9960216548438,
+         "share": 0.9999966847123699,
+         "tick": 60,
+         "n": 3,
+         "moved": 2.915650175879065
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.996330291891,
+         "share": 0.9999977064324318,
+         "tick": 60,
+         "n": 4,
+         "moved": 3.1612145945069647
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9978758833461,
+         "share": 0.9999946897083654,
+         "tick": 184,
+         "while_both_pull": 368.3259534358979,
+         "joint_reported": [
+          400.00004815547277,
+          400.00004815547277
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.29701991231905867,
+         "max_speed": 1.968348961947213,
+         "peak_ke": 38.74397635998671,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 439
+        },
+        {
+         "ok": false,
+         "window_ke": 0.5906046883155398,
+         "max_speed": 2.7619835900006784,
+         "peak_ke": 76.28553380629246,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 557
+        },
+        {
+         "ok": false,
+         "window_ke": 0.34861045479213454,
+         "max_speed": 1.767596022959123,
+         "peak_ke": 32.173839572488774,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.024067114568919218,
+         "max_speed": 1.9297752650041917,
+         "peak_ke": 37.37603888755553,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 246
+        },
+        {
+         "ok": false,
+         "window_ke": 2.9647849736953757,
+         "max_speed": 0.5090095038179403,
+         "peak_ke": 5.7483480187784775,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 1.1368693114409434,
+         "max_speed": 0.41811713990940513,
+         "peak_ke": 5.178710876652316,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014124099143342228,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005210095995000774,
+         "early": 0.03715355656067221,
+         "centre_x": 0.748140811920166,
+         "end_x": 0.6509808897972107,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005668882443488066,
+         "early": 0.031250059604644775,
+         "centre_x": 0.7812500596046448,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.3350328207015991,
+         "largest_height": 1.64932119846344,
+         "end": [
+          0.707534909248352,
+          0.24993093311786652,
+          -2.4303653240203857
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0001119296703,
+         "share": 1.0000002798241758,
+         "tick": 131,
+         "n": 1,
+         "moved": 0.6749061269756546
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0012688973009,
+         "share": 1.000001586121626,
+         "tick": 111,
+         "n": 2,
+         "moved": 4.183047108684124
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9960216548438,
+         "share": 0.9999966847123699,
+         "tick": 60,
+         "n": 3,
+         "moved": 2.915650175879065
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.996330291891,
+         "share": 0.9999977064324318,
+         "tick": 60,
+         "n": 4,
+         "moved": 3.1612145945069647
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9978758833461,
+         "share": 0.9999946897083654,
+         "tick": 184,
+         "while_both_pull": 368.3259534358979,
+         "joint_reported": [
+          400.00004815547277,
+          400.00004815547277
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.29701991231905867,
+         "max_speed": 1.968348961947213,
+         "peak_ke": 38.74397635998671,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 439
+        },
+        {
+         "ok": false,
+         "window_ke": 0.5906046883155398,
+         "max_speed": 2.7619835900006784,
+         "peak_ke": 76.28553380629246,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 557
+        },
+        {
+         "ok": false,
+         "window_ke": 0.34861045479213454,
+         "max_speed": 1.767596022959123,
+         "peak_ke": 32.173839572488774,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.024067114568919218,
+         "max_speed": 1.9297752650041917,
+         "peak_ke": 37.37603888755553,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 246
+        },
+        {
+         "ok": false,
+         "window_ke": 2.9647849736953757,
+         "max_speed": 0.5090095038179403,
+         "peak_ke": 5.7483480187784775,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 1.1368693114409434,
+         "max_speed": 0.41811713990940513,
+         "peak_ke": 5.178710876652316,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014124099143342228,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.000546530301260173,
+         "early": 0.0005416356628200614,
+         "centre_x": 0.7480013370513916,
+         "end_x": 0.7165684700012207,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005668882443488066,
+         "early": 0.031250059604644775,
+         "centre_x": 0.7812500596046448,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "on"
+     }
+    ],
+    "pass": false
+   },
+   {
+    "candidate": "distance",
+    "mode": "kinematic",
+    "points": [
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.0947376489639282,
+         "largest_height": 1.959985375404358,
+         "end": [
+          -3.8080942630767822,
+          0.24992385506629944,
+          -1.0827134847640991
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0000482534833,
+         "share": 1.0000001206337084,
+         "tick": 62,
+         "n": 1,
+         "moved": 0.6804546192681403
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.000288861743,
+         "share": 1.0000003610771788,
+         "tick": 109,
+         "n": 2,
+         "moved": 4.084917200426568
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9823247179577,
+         "share": 0.9999852705982981,
+         "tick": 61,
+         "n": 3,
+         "moved": 3.186526092741872
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9451409322135,
+         "share": 0.9999657130826334,
+         "tick": 61,
+         "n": 4,
+         "moved": 3.1647210417210534
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9981313005072,
+         "share": 0.999995328251268,
+         "tick": 184,
+         "while_both_pull": 368.60872979175264,
+         "joint_reported": [
+          400.0000407066076,
+          400.0000557488086
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.22830945872284905,
+         "max_speed": 1.7042778797401763,
+         "peak_ke": 29.045630913716707,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 427
+        },
+        {
+         "ok": false,
+         "window_ke": 0.2631462653009181,
+         "max_speed": 1.5352484827671908,
+         "peak_ke": 23.570132862621975,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 515
+        },
+        {
+         "ok": false,
+         "window_ke": 0.32397484389707726,
+         "max_speed": 1.4937039502788458,
+         "peak_ke": 22.957800843704035,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.007573518840282589,
+         "max_speed": 1.2958734742147329,
+         "peak_ke": 17.057642643942664,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": false,
+         "window_ke": 3.9813084098002585,
+         "max_speed": 0.7004211967282455,
+         "peak_ke": 8.114223171798427,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 2.9115502097820944,
+         "max_speed": 0.6652710043115969,
+         "peak_ke": 12.260505395385596,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014141065728923152,
+         "early": 0.00019572450596161417,
+         "centre_x": 0.7501407265663147,
+         "end_x": 0.7501407265663147,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005661071011513474,
+         "early": 0.0006200782630312318,
+         "centre_x": 0.7497766017913818,
+         "end_x": 0.7347424030303955,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005684352021646522,
+         "early": 0.04166674613952637,
+         "centre_x": 0.7916667461395264,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.0947376489639282,
+         "largest_height": 1.959985375404358,
+         "end": [
+          -3.8123316764831543,
+          0.24992474913597107,
+          -1.0862971544265747
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0000482534833,
+         "share": 1.0000001206337084,
+         "tick": 62,
+         "n": 1,
+         "moved": 0.6804546192681403
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.000288861743,
+         "share": 1.0000003610771788,
+         "tick": 109,
+         "n": 2,
+         "moved": 4.084917200426568
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9823247179577,
+         "share": 0.9999852705982981,
+         "tick": 61,
+         "n": 3,
+         "moved": 3.186526092741872
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9451409322135,
+         "share": 0.9999657130826334,
+         "tick": 61,
+         "n": 4,
+         "moved": 3.1647210417210534
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9981313005072,
+         "share": 0.999995328251268,
+         "tick": 184,
+         "while_both_pull": 368.60872979175264,
+         "joint_reported": [
+          400.0000407066076,
+          400.0000557488086
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.22830945872284905,
+         "max_speed": 1.7042778797401763,
+         "peak_ke": 29.045630913716707,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 427
+        },
+        {
+         "ok": false,
+         "window_ke": 0.2631462653009181,
+         "max_speed": 1.5352484827671908,
+         "peak_ke": 23.570132862621975,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 515
+        },
+        {
+         "ok": false,
+         "window_ke": 0.32397484389707726,
+         "max_speed": 1.4937039502788458,
+         "peak_ke": 22.957800843704035,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.007573518840282589,
+         "max_speed": 1.2958734742147329,
+         "peak_ke": 17.057642643942664,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": false,
+         "window_ke": 3.9813084098002585,
+         "max_speed": 0.7004211967282455,
+         "peak_ke": 8.114223171798427,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 2.9115502097820944,
+         "max_speed": 0.6652710043115969,
+         "peak_ke": 12.260505395385596,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014141065728923152,
+         "early": 0.00019572450596161417,
+         "centre_x": 0.7501407265663147,
+         "end_x": 0.7501407265663147,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005885663366456129,
+         "early": 0.0005793603468273734,
+         "centre_x": 0.7490959763526917,
+         "end_x": 0.7411086559295654,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005684352021646522,
+         "early": 0.04166674613952637,
+         "centre_x": 0.7916667461395264,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 1,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.5850141048431396,
+         "largest_height": 1.7750273942947388,
+         "end": [
+          -0.6630346775054932,
+          0.24991443753242493,
+          -0.6053831577301025
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0001478105015,
+         "share": 1.0000003695262538,
+         "tick": 131,
+         "n": 1,
+         "moved": 0.6787391396045996
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0018039003796,
+         "share": 1.0000022548754746,
+         "tick": 113,
+         "n": 2,
+         "moved": 4.111465287149093
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9765242390736,
+         "share": 0.9999804368658947,
+         "tick": 61,
+         "n": 3,
+         "moved": 2.9453310938832824
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9238130835863,
+         "share": 0.9999523831772414,
+         "tick": 71,
+         "n": 4,
+         "moved": 3.163463602937985
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9978827608609,
+         "share": 0.9999947069021522,
+         "tick": 185,
+         "while_both_pull": 368.5112225532532,
+         "joint_reported": [
+          400.0000469870759,
+          400.0000469870759
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.20504099690374158,
+         "max_speed": 1.7009143607005583,
+         "peak_ke": 28.93109662437389,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 412
+        },
+        {
+         "ok": false,
+         "window_ke": 0.25663496129352825,
+         "max_speed": 1.5307748067269251,
+         "peak_ke": 23.432739220207846,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 496
+        },
+        {
+         "ok": false,
+         "window_ke": 0.3422487585665625,
+         "max_speed": 1.5140067255727434,
+         "peak_ke": 23.549999454742277,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.002100153800602426,
+         "max_speed": 1.285344766236602,
+         "peak_ke": 16.691399881872208,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": false,
+         "window_ke": 3.9448328261592236,
+         "max_speed": 0.6886616184257941,
+         "peak_ke": 7.90375568459169,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 2.7807490157495054,
+         "max_speed": 0.6401434889119808,
+         "peak_ke": 11.581081753955626,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014128117464484724,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.00046143919868679717,
+         "early": 0.0336222528179142,
+         "centre_x": 0.7483668327331543,
+         "end_x": 0.6923338174819946,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005672820802009593,
+         "early": 0.03472214937210083,
+         "centre_x": 0.7847221493721008,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.5850141048431396,
+         "largest_height": 1.7750273942947388,
+         "end": [
+          -0.6630346775054932,
+          0.24991443753242493,
+          -0.6053831577301025
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.0001478105015,
+         "share": 1.0000003695262538,
+         "tick": 131,
+         "n": 1,
+         "moved": 0.6787391396045996
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0018039003796,
+         "share": 1.0000022548754746,
+         "tick": 113,
+         "n": 2,
+         "moved": 4.111465287149093
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9765242390736,
+         "share": 0.9999804368658947,
+         "tick": 61,
+         "n": 3,
+         "moved": 2.9453310938832824
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9238130835863,
+         "share": 0.9999523831772414,
+         "tick": 71,
+         "n": 4,
+         "moved": 3.163463602937985
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9978827608609,
+         "share": 0.9999947069021522,
+         "tick": 185,
+         "while_both_pull": 368.5112225532532,
+         "joint_reported": [
+          400.0000469870759,
+          400.0000469870759
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.20504099690374158,
+         "max_speed": 1.7009143607005583,
+         "peak_ke": 28.93109662437389,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 412
+        },
+        {
+         "ok": false,
+         "window_ke": 0.25663496129352825,
+         "max_speed": 1.5307748067269251,
+         "peak_ke": 23.432739220207846,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 496
+        },
+        {
+         "ok": false,
+         "window_ke": 0.3422487585665625,
+         "max_speed": 1.5140067255727434,
+         "peak_ke": 23.549999454742277,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.002100153800602426,
+         "max_speed": 1.285344766236602,
+         "peak_ke": 16.691399881872208,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 193
+        },
+        {
+         "ok": false,
+         "window_ke": 3.9448328261592236,
+         "max_speed": 0.6886616184257941,
+         "peak_ke": 7.90375568459169,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 2.7807490157495054,
+         "max_speed": 0.6401434889119808,
+         "peak_ke": 11.581081753955626,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014128117464484724,
+         "early": 0.03125,
+         "centre_x": 0.78125,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005559078335652945,
+         "early": 0.0005829183024101958,
+         "centre_x": 0.7486012578010559,
+         "end_x": 0.7423897385597229,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005672820802009593,
+         "early": 0.03472214937210083,
+         "centre_x": 0.7847221493721008,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 2,
+      "slop": "default",
+      "ccd": "on"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.5619287490844727,
+         "largest_height": 1.5970348119735718,
+         "end": [
+          -2.149819850921631,
+          0.24993036687374115,
+          -1.209662675857544
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00001193114065,
+         "share": 1.0000000298278515,
+         "tick": 128,
+         "n": 1,
+         "moved": 0.6779202605655194
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0006848355611,
+         "share": 1.0000008560444513,
+         "tick": 146,
+         "n": 2,
+         "moved": 4.122620794169224
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9723744782555,
+         "share": 0.9999769787318795,
+         "tick": 61,
+         "n": 3,
+         "moved": 2.907961909815348
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9232931441838,
+         "share": 0.9999520582151149,
+         "tick": 71,
+         "n": 4,
+         "moved": 3.163897543205657
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9979291249574,
+         "share": 0.9999948228123935,
+         "tick": 239,
+         "while_both_pull": 368.48119969367986,
+         "joint_reported": [
+          400.00004727061787,
+          400.00004727061787
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.1877132297440154,
+         "max_speed": 1.6978137572169223,
+         "peak_ke": 28.825715541950423,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 397
+        },
+        {
+         "ok": false,
+         "window_ke": 0.251526602731125,
+         "max_speed": 1.5270718249873891,
+         "peak_ke": 23.31948548448789,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 486
+        },
+        {
+         "ok": false,
+         "window_ke": 0.34794136474812193,
+         "max_speed": 1.516536702148964,
+         "peak_ke": 23.644621228618412,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.0013195392406118965,
+         "max_speed": 1.2781040500179743,
+         "peak_ke": 16.472563847283705,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 194
+        },
+        {
+         "ok": false,
+         "window_ke": 3.9329782150611052,
+         "max_speed": 0.6824383472424911,
+         "peak_ke": 7.792570109143731,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 2.7153576983115615,
+         "max_speed": 0.6261610528394241,
+         "peak_ke": 11.20048682580217,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014124088233669063,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0005882270539538936,
+         "early": 0.03714144057476276,
+         "centre_x": 0.7479748725891113,
+         "end_x": 0.7035050392150879,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005668885177638749,
+         "early": 0.031250059604644775,
+         "centre_x": 0.7812500596046448,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "off"
+     },
+     {
+      "parts": {
+       "A": {
+        "ok": true,
+        "run": null,
+        "tick": null,
+        "loops": [
+         {
+          "loop": "600 steps, no host loop",
+          "frames": 0,
+          "most_ticks_in_a_frame": 0,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/30 s",
+          "frames": 301,
+          "most_ticks_in_a_frame": 2,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/60 s",
+          "frames": 600,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "frames of 1/144 s",
+          "frames": 1441,
+          "most_ticks_in_a_frame": 1,
+          "ticks_dropped": 0
+         },
+         {
+          "loop": "irregular frames",
+          "frames": 386,
+          "most_ticks_in_a_frame": 4,
+          "ticks_dropped": 11
+         }
+        ],
+        "cube": {
+         "height_at_tick_300": 1.5619287490844727,
+         "largest_height": 1.5970348119735718,
+         "end": [
+          -2.0252225399017334,
+          0.24993100762367249,
+          -1.4882407188415527
+         ],
+         "nonfinite": false
+        }
+       },
+       "B": [
+        {
+         "verdict": "pass",
+         "max_force": 400.00001193114065,
+         "share": 1.0000000298278515,
+         "tick": 128,
+         "n": 1,
+         "moved": 0.6779202605655194
+        },
+        {
+         "verdict": "pass",
+         "max_force": 800.0006848355611,
+         "share": 1.0000008560444513,
+         "tick": 146,
+         "n": 2,
+         "moved": 4.122620794169224
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1199.9723744782555,
+         "share": 0.9999769787318795,
+         "tick": 61,
+         "n": 3,
+         "moved": 2.907961909815348
+        },
+        {
+         "verdict": "pass",
+         "max_force": 1599.9232931441838,
+         "share": 0.9999520582151149,
+         "tick": 71,
+         "n": 4,
+         "moved": 3.163897543205657
+        },
+        {
+         "verdict": "pass",
+         "max_force": 399.9979291249574,
+         "share": 0.9999948228123935,
+         "tick": 239,
+         "while_both_pull": 368.48119969367986,
+         "joint_reported": [
+          400.00004727061787,
+          400.00004727061787
+         ]
+        }
+       ],
+       "C": [
+        {
+         "ok": false,
+         "window_ke": 0.1877132297440154,
+         "max_speed": 1.6978137572169223,
+         "peak_ke": 28.825715541950423,
+         "kind": "coop",
+         "n": 1,
+         "stop": 180,
+         "under_from": 397
+        },
+        {
+         "ok": false,
+         "window_ke": 0.251526602731125,
+         "max_speed": 1.5270718249873891,
+         "peak_ke": 23.31948548448789,
+         "kind": "coop",
+         "n": 2,
+         "stop": 180,
+         "under_from": 486
+        },
+        {
+         "ok": false,
+         "window_ke": 0.34794136474812193,
+         "max_speed": 1.516536702148964,
+         "peak_ke": 23.644621228618412,
+         "kind": "coop",
+         "n": 3,
+         "stop": 180,
+         "under_from": null
+        },
+        {
+         "ok": true,
+         "window_ke": 0.0013195392406118965,
+         "max_speed": 1.2781040500179743,
+         "peak_ke": 16.472563847283705,
+         "kind": "coop",
+         "n": 4,
+         "stop": 180,
+         "under_from": 194
+        },
+        {
+         "ok": false,
+         "window_ke": 3.9329782150611052,
+         "max_speed": 0.6824383472424911,
+         "peak_ke": 7.792570109143731,
+         "kind": "opp",
+         "n": 2,
+         "stop": 120,
+         "under_from": null
+        },
+        {
+         "ok": false,
+         "window_ke": 2.7153576983115615,
+         "max_speed": 0.6261610528394241,
+         "peak_ke": 11.20048682580217,
+         "kind": "opp",
+         "n": 4,
+         "stop": 120,
+         "under_from": null
+        }
+       ],
+       "D": [
+        {
+         "ok": true,
+         "late": 0.00014124088233669063,
+         "early": 0.029513835906982422,
+         "centre_x": 0.7795138359069824,
+         "end_x": 0.7501407861709595,
+         "case": "one grabber at the centre"
+        },
+        {
+         "ok": true,
+         "late": 0.0003776191972071352,
+         "early": 0.0003653520045614478,
+         "centre_x": 0.7476812601089478,
+         "end_x": 0.5909169912338257,
+         "case": "one grabber at (-0.25, 0.25, 0.25)"
+        },
+        {
+         "ok": true,
+         "late": 0.0005668885177638749,
+         "early": 0.031250059604644775,
+         "centre_x": 0.7812500596046448,
+         "end_x": 0.7505629658699036,
+         "case": "four grabbers at (-0.25, +-0.25, +-0.25)"
+        }
+       ]
+      },
+      "failed": [
+       "C"
+      ],
+      "world": "ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0",
+      "pass": false,
+      "mult": 4,
+      "slop": "default",
+      "ccd": "on"
+     }
+    ],
+    "pass": false
+   }
+  ],
+  "pass": false
+ }
+}
diff --git a/tools/comparison/results/box3d.txt b/tools/comparison/results/box3d.txt
new file mode 100644
index 0000000..c7c96d1
--- /dev/null
+++ b/tools/comparison/results/box3d.txt
@@ -0,0 +1,613 @@
+Kill tests on Box3D v0.1.0
+machine: Windows 11 (10.0.26300), AMD64, processor 'AMD64 Family 25 Model 33 Stepping 0, AuthenticAMD', 12 logical processors; Python 3.15.2
+Negative checks of the pass rules (ACCEPTANCE 2, 'Negative check'), before any engine is run
+ KT-2: a made-up reference, 10 cubes at rest, each centre off its place by up to 0.5 mm per axis
+  ok   KT-2 every centre rounded to 1 mm, nothing else: accepted: must be accepted
+  ok   KT-2 one cube 3 mm to the side for ten ticks: rejected by rule 1: must be rejected by rule 1 alone
+  ok   KT-2 one cube drifting 0.002 mm per tick: rejected by rule 2: must be rejected by rule 2 alone
+  ok   KT-2 one cube at 0.06 m/s for one tick: rejected by rule 3: must be rejected by rule 3 alone
+  ok   KT-2 one NaN: rejected by rule 4: must be rejected by rule 4 alone
+  ok   KT-2 one NaN in the reference run: rejected by rule 4: must be rejected by rule 4 alone
+ KT-3: made-up traces from the scene models of docs/spec/check_spec_math.py (sections O and P)
+  ok   part A accepts five identical runs
+  ok   part A rejects a run that differs in one bit at one tick: found at tick 417
+  ok   part B rejects a grab with no force limit: 90.3 times the limit
+  ok   part B rejects a limit applied to each axis on its own: 1.414 times the limit
+  ok   part B, opposing case, rejects a limit 10% too high after the release: 1.100 of 400 N after the release; 0.405 of 800 N while both pull
+  ok   part B accepts the model with the carry anchors, n = 1, continuous: 1.0000 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 1, 60 Hz x 4: 1.0000 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 2, continuous: 1.0000 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 2, 60 Hz x 4: 1.0000 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 3, continuous: 0.9999 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 3, 60 Hz x 4: 0.9999 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 4, continuous: 0.9997 of n * 400 N
+  ok   part B accepts the model with the carry anchors, n = 4, 60 Hz x 4: 0.9997 of n * 400 N
+  ok   part B, opposing case, accepts the model with a correct limit, continuous: 1.0000 of 400 N
+  ok   part B, opposing case, accepts the model with a correct limit, 60 Hz x 4: 1.0000 of 400 N
+  ok   part C rejects the first text's anchors, n = 1: 42.94 J in the window
+  ok   part C rejects the first text's anchors, n = 2: 10.24 J in the window
+  ok   part C rejects a limited force that does not point at the target: 459 J in the window
+  ok   part C accepts the model with the carry anchors, cooperating n = 1, continuous: 6.27e-26 J in the window, top speed 1.00 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 1, 60 Hz x 4: 2.17e-26 J in the window, top speed 0.98 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 2, continuous: 2.40e-25 J in the window, top speed 1.00 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 2, 60 Hz x 4: 7.85e-26 J in the window, top speed 0.97 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 3, continuous: 5.24e-25 J in the window, top speed 1.00 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 3, 60 Hz x 4: 6.81e-26 J in the window, top speed 0.97 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 4, continuous: 3.61e-25 J in the window, top speed 1.00 m/s
+  ok   part C accepts the model with the carry anchors, cooperating n = 4, 60 Hz x 4: 1.08e-25 J in the window, top speed 0.96 m/s
+  ok   part C accepts the model with the carry anchors, opposing n = 2, continuous: 3.62e-03 J in the window, top speed 0.25 m/s
+  ok   part C accepts the model with the carry anchors, opposing n = 2, 60 Hz x 4: 2.49e-03 J in the window, top speed 0.25 m/s
+  ok   part C accepts the model with the carry anchors, opposing n = 4, continuous: 1.39e-06 J in the window, top speed 0.12 m/s
+  ok   part C accepts the model with the carry anchors, opposing n = 4, 60 Hz x 4: 1.58e-06 J in the window, top speed 0.12 m/s
+  ok   part D rejects a trace that rests 6 mm inside the wall: overlap 6.0 mm
+  ok   part D accepts a trace that rests 4 mm inside the wall: overlap 4.0 mm
+  ok   part D rejects a trace whose centre crosses the plane x = 1.0: centre at x = 1.001
+  ok   part D's checker measures a turned cube by its corners: 103.55 mm
+ 40 of 40 negative checks hold
+
+harness: info engine=Box3D version=0.1.0 real=f32 default_subStepCount=4 linear_slop=0.00499999989(constant,no_setting) default_enableContinuous=1 body_linearDamping=0 body_angularDamping=0 body_isBullet_default=0 body_allowFastRotation=0 body_enableContactRecycling=1 friction_combine=sqrt(f1*f2) restitution_combine=max grab_spring_form=frequency_and_damping_ratio grab_hertz=5 grab_ratio=1 grab_max_force=400 joint_force_unit=N(b3Joint_GetConstraintForce) threads=1 workerCount_default=0
+
+KT-2. An awake stack under rounded network states
+  Stable-stacking option: none is documented by this engine as an option (see G2.7-RESULTS.md); every point runs without one.
+  Grid point G0, solver counts at their defaults
+    settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+    n = 10 cubes
+      settle, 300 ticks: largest linear speed 0.001045 m/s (limit < 0.01), largest angular speed 0.000323 rad/s (limit < 0.01), largest distance from the settled pose 3.1724 mm (limit 50 mm): settled
+      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest 25.5342 mm (cube 9); per cube, bottom first, in mm: 0.79 5.61 10.02 13.83 17.15 19.88 22.12 23.78 24.94 25.53
+      the two reference runs differ by at most 0.0000 mm (limit 0.1 mm): repeatable in one process
+      corrected run, K = 1: rule 1 largest distance from the reference 0.7465 mm (limit 2.0 mm); rule 2 E_first 0.7465 mm, E_last 0.6444 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.005093 m/s (limit 0.05; the reference run's own largest 0.001030); rule 4 no NaN or infinite value; largest angle to the reference 0.000085 rad (reported); settle the same bits as the reference run's: yes
+        -> PASS
+      corrected run, K = 6: rule 1 largest distance from the reference 0.7454 mm (limit 2.0 mm); rule 2 E_first 0.7454 mm, E_last 0.6444 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.003950 m/s (limit 0.05; the reference run's own largest 0.001030); rule 4 no NaN or infinite value; largest angle to the reference 0.000100 rad (reported); settle the same bits as the reference run's: yes
+        -> PASS
+      n = 10: PASS
+    n = 20 cubes
+      settle, 300 ticks: largest linear speed 0.008220 m/s (limit < 0.01), largest angular speed 0.001189 rad/s (limit < 0.01), largest distance from the settled pose 6.2834 mm (limit 50 mm): settled
+      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest 106.0753 mm (cube 19); per cube, bottom first, in mm: 1.62 11.80 21.74 31.01 39.86 48.04 55.79 62.89 69.54 75.56 81.11 86.04 90.49 94.33 97.68 100.43 102.68 104.35 105.49 106.08
+      the two reference runs differ by at most 0.0000 mm (limit 0.1 mm): repeatable in one process
+      corrected run, K = 1: rule 1 largest distance from the reference 14.8710 mm (limit 2.0 mm); rule 2 E_first 12.2179 mm, E_last 7.8461 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.009017 m/s (limit 0.05; the reference run's own largest 0.008229); rule 4 no NaN or infinite value; largest angle to the reference 0.001793 rad (reported); settle the same bits as the reference run's: yes
+        -> FAIL (rules broken: 1)
+      corrected run, K = 6: rule 1 largest distance from the reference 409.1371 mm (limit 2.0 mm); rule 2 E_first 8.8175 mm, E_last 409.1371 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.110594 m/s (limit 0.05; the reference run's own largest 0.008229); rule 4 no NaN or infinite value; largest angle to the reference 0.055412 rad (reported); settle the same bits as the reference run's: yes
+        -> FAIL (rules broken: 1, 2, 3)
+      n = 20: FAIL
+    grid point G0: FAIL
+  Grid point G1, every solver count at twice its default
+    settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+    n = 10 cubes
+      settle, 300 ticks: largest linear speed 0.000181 m/s (limit < 0.01), largest angular speed 0.000057 rad/s (limit < 0.01), largest distance from the settled pose 1.5659 mm (limit 50 mm): settled
+      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest 25.3125 mm (cube 9); per cube, bottom first, in mm: 0.81 5.60 10.00 13.78 17.09 19.80 22.01 23.64 24.76 25.31
+      the two reference runs differ by at most 0.0000 mm (limit 0.1 mm): repeatable in one process
+      corrected run, K = 1: rule 1 largest distance from the reference 0.7045 mm (limit 2.0 mm); rule 2 E_first 0.7045 mm, E_last 0.6749 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.004366 m/s (limit 0.05; the reference run's own largest 0.000201); rule 4 no NaN or infinite value; largest angle to the reference 0.000024 rad (reported); settle the same bits as the reference run's: yes
+        -> PASS
+      corrected run, K = 6: rule 1 largest distance from the reference 0.7045 mm (limit 2.0 mm); rule 2 E_first 0.7045 mm, E_last 0.6749 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.003576 m/s (limit 0.05; the reference run's own largest 0.000201); rule 4 no NaN or infinite value; largest angle to the reference 0.000064 rad (reported); settle the same bits as the reference run's: yes
+        -> PASS
+      n = 10: PASS
+    n = 20 cubes
+      settle, 300 ticks: largest linear speed 0.003270 m/s (limit < 0.01), largest angular speed 0.000477 rad/s (limit < 0.01), largest distance from the settled pose 3.0261 mm (limit 50 mm): settled
+      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest 105.6329 mm (cube 19); per cube, bottom first, in mm: 1.64 11.78 21.71 30.96 39.79 47.95 55.68 62.76 69.39 75.38 80.91 85.81 90.24 94.05 97.38 100.11 102.32 103.97 105.08 105.63
+      the two reference runs differ by at most 0.0000 mm (limit 0.1 mm): repeatable in one process
+      corrected run, K = 1: rule 1 largest distance from the reference 6.9460 mm (limit 2.0 mm); rule 2 E_first 5.2882 mm, E_last 2.5781 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.005296 m/s (limit 0.05; the reference run's own largest 0.003326); rule 4 no NaN or infinite value; largest angle to the reference 0.000713 rad (reported); settle the same bits as the reference run's: yes
+        -> FAIL (rules broken: 1)
+      corrected run, K = 6: rule 1 largest distance from the reference 6.2782 mm (limit 2.0 mm); rule 2 E_first 4.3800 mm, E_last 3.3811 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.004338 m/s (limit 0.05; the reference run's own largest 0.003326); rule 4 no NaN or infinite value; largest angle to the reference 0.000724 rad (reported); settle the same bits as the reference run's: yes
+        -> FAIL (rules broken: 1)
+      n = 20: FAIL
+    grid point G1: FAIL
+  Grid point G2, every solver count at four times its default
+    settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=default(true) linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+    n = 10 cubes
+      settle, 300 ticks: largest linear speed 0.000152 m/s (limit < 0.01), largest angular speed 0.000048 rad/s (limit < 0.01), largest distance from the settled pose 2.3153 mm (limit 50 mm): settled
+      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest 25.2414 mm (cube 9); per cube, bottom first, in mm: 0.81 5.57 9.96 13.72 17.02 19.71 21.92 23.55 24.68 25.24
+      the two reference runs differ by at most 0.0000 mm (limit 0.1 mm): repeatable in one process
+      corrected run, K = 1: rule 1 largest distance from the reference 0.7079 mm (limit 2.0 mm); rule 2 E_first 0.7079 mm, E_last 0.6789 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.003721 m/s (limit 0.05; the reference run's own largest 0.000210); rule 4 no NaN or infinite value; largest angle to the reference 0.000030 rad (reported); settle the same bits as the reference run's: yes
+        -> PASS
+      corrected run, K = 6: rule 1 largest distance from the reference 0.7077 mm (limit 2.0 mm); rule 2 E_first 0.7077 mm, E_last 0.6789 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.003634 m/s (limit 0.05; the reference run's own largest 0.000210); rule 4 no NaN or infinite value; largest angle to the reference 0.000058 rad (reported); settle the same bits as the reference run's: yes
+        -> PASS
+      n = 10: PASS
+    n = 20 cubes
+      settle, 300 ticks: largest linear speed 0.004418 m/s (limit < 0.01), largest angular speed 0.000644 rad/s (limit < 0.01), largest distance from the settled pose 2.6968 mm (limit 50 mm): settled
+      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest 105.1506 mm (cube 19); per cube, bottom first, in mm: 1.64 11.73 21.63 30.81 39.62 47.72 55.43 62.45 69.07 75.01 80.53 85.39 89.81 93.60 96.92 99.63 101.84 103.48 104.59 105.15
+      the two reference runs differ by at most 0.0000 mm (limit 0.1 mm): repeatable in one process
+      corrected run, K = 1: rule 1 largest distance from the reference 9.5473 mm (limit 2.0 mm); rule 2 E_first 6.9876 mm, E_last 2.7741 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.005800 m/s (limit 0.05; the reference run's own largest 0.004553); rule 4 no NaN or infinite value; largest angle to the reference 0.000967 rad (reported); settle the same bits as the reference run's: yes
+        -> FAIL (rules broken: 1)
+      corrected run, K = 6: rule 1 largest distance from the reference 8.7607 mm (limit 2.0 mm); rule 2 E_first 6.0207 mm, E_last 3.5666 mm (limit E_first + 0.1 mm); rule 3 largest speed 0.005163 m/s (limit 0.05; the reference run's own largest 0.004553); rule 4 no NaN or infinite value; largest angle to the reference 0.000967 rad (reported); settle the same bits as the reference run's: yes
+        -> FAIL (rules broken: 1)
+      n = 20: FAIL
+    grid point G2: FAIL
+  KT-2 RESULT for this engine: FAIL (no grid point passes all four runs)
+
+KT-3. Several players carrying one object
+  This engine has no setting for the allowed penetration or contact slop: the grid has 6 points, not 12 (recorded as missing).
+  Candidate 'motor': motor joint with a linear spring (5 Hz, ratio 1), maxSpringForce 400 N, no angular part
+  World end of the grabber, 'anchor': a point fixed in the world: the joint's anchor on a fixed body, moved to the target each tick
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2831 m at tick 300, largest height 1.5849 m, at tick 600 (-1.5494, 0.2499, -1.1086))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 159 (pass 0.90 to 1.01): pass; the cube moved 2.774 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1176.34 N = 0.9803 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1486.12 N = 0.9288 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.93 N = 0.9998 of 400 N at tick 209 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 403.03 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 4.032e-10 J (limit < 0.1); largest speed 0.968 m/s (limit 25); largest KE at any tick 9.372 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 3.596e-11 J (limit < 0.1); largest speed 0.966 m/s (limit 25); largest KE at any tick 9.323 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 6.057e-10 J (limit < 0.1); largest speed 0.970 m/s (limit 25); largest KE at any tick 9.432 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.117e-09 J (limit < 0.1); largest speed 0.949 m/s (limit 25); largest KE at any tick 9.008 J; KE stays under 0.1 J from tick 190 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.726e+00 J (limit < 0.1); largest speed 1.124 m/s (limit 25); largest KE at any tick 12.665 J; KE stays under 0.1 J from tick 495 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 6.553e-05 J (limit < 0.1); largest speed 0.710 m/s (limit 25); largest KE at any tick 5.048 J; KE stays under 0.1 J from tick 152 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1415 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1979 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4739 mm (limit 5 mm); largest centre x 0.74846 m (limit 1.0); largest overlap in ticks 0 to 119 45.7018 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4338 mm (limit 5 mm); largest centre x 0.81771 m (limit 1.0); largest overlap in ticks 0 to 119 67.7055 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2831 m at tick 300, largest height 1.5849 m, at tick 600 (-1.5482, 0.2499, -1.1044))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 159 (pass 0.90 to 1.01): pass; the cube moved 2.774 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1176.34 N = 0.9803 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1486.12 N = 0.9288 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.93 N = 0.9998 of 400 N at tick 209 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 403.03 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 4.032e-10 J (limit < 0.1); largest speed 0.968 m/s (limit 25); largest KE at any tick 9.372 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 3.596e-11 J (limit < 0.1); largest speed 0.966 m/s (limit 25); largest KE at any tick 9.323 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 6.057e-10 J (limit < 0.1); largest speed 0.970 m/s (limit 25); largest KE at any tick 9.432 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.117e-09 J (limit < 0.1); largest speed 0.949 m/s (limit 25); largest KE at any tick 9.008 J; KE stays under 0.1 J from tick 190 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.726e+00 J (limit < 0.1); largest speed 1.124 m/s (limit 25); largest KE at any tick 12.665 J; KE stays under 0.1 J from tick 495 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 6.553e-05 J (limit < 0.1); largest speed 0.710 m/s (limit 25); largest KE at any tick 5.048 J; KE stays under 0.1 J from tick 152 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1415 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1979 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5559 mm (limit 5 mm); largest centre x 0.74630 m (limit 1.0); largest overlap in ticks 0 to 119 0.4797 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4338 mm (limit 5 mm); largest centre x 0.81771 m (limit 1.0); largest overlap in ticks 0 to 119 67.7055 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2828 m at tick 300, largest height 1.5825 m, at tick 600 (-1.5631, 0.2499, -1.1647))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 161 (pass 0.90 to 1.01): pass; the cube moved 2.580 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1173.09 N = 0.9776 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1490.62 N = 0.9316 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.94 N = 0.9999 of 400 N at tick 218 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 366.70 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 7.107e-10 J (limit < 0.1); largest speed 0.975 m/s (limit 25); largest KE at any tick 9.515 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 8.837e-10 J (limit < 0.1); largest speed 0.977 m/s (limit 25); largest KE at any tick 9.538 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 1.392e-10 J (limit < 0.1); largest speed 0.983 m/s (limit 25); largest KE at any tick 9.687 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.176e-09 J (limit < 0.1); largest speed 0.960 m/s (limit 25); largest KE at any tick 9.220 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.942e+00 J (limit < 0.1); largest speed 1.129 m/s (limit 25); largest KE at any tick 12.789 J; KE stays under 0.1 J from tick 544 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 9.178e-05 J (limit < 0.1); largest speed 0.711 m/s (limit 25); largest KE at any tick 5.059 J; KE stays under 0.1 J from tick 152 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5178 mm (limit 5 mm); largest centre x 0.74776 m (limit 1.0); largest overlap in ticks 0 to 119 41.4124 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4339 mm (limit 5 mm); largest centre x 0.81135 m (limit 1.0); largest overlap in ticks 0 to 119 61.3513 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2828 m at tick 300, largest height 1.5825 m, at tick 600 (-1.5708, 0.2499, -1.1504))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 161 (pass 0.90 to 1.01): pass; the cube moved 2.580 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1173.09 N = 0.9776 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1490.62 N = 0.9316 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.94 N = 0.9999 of 400 N at tick 218 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 366.70 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 7.107e-10 J (limit < 0.1); largest speed 0.975 m/s (limit 25); largest KE at any tick 9.515 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 8.837e-10 J (limit < 0.1); largest speed 0.977 m/s (limit 25); largest KE at any tick 9.538 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 1.392e-10 J (limit < 0.1); largest speed 0.983 m/s (limit 25); largest KE at any tick 9.687 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.176e-09 J (limit < 0.1); largest speed 0.960 m/s (limit 25); largest KE at any tick 9.220 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.942e+00 J (limit < 0.1); largest speed 1.129 m/s (limit 25); largest KE at any tick 12.789 J; KE stays under 0.1 J from tick 544 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 9.178e-05 J (limit < 0.1); largest speed 0.711 m/s (limit 25); largest KE at any tick 5.059 J; KE stays under 0.1 J from tick 152 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5343 mm (limit 5 mm); largest centre x 0.74867 m (limit 1.0); largest overlap in ticks 0 to 119 0.5238 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4339 mm (limit 5 mm); largest centre x 0.81135 m (limit 1.0); largest overlap in ticks 0 to 119 61.3513 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2836 m at tick 300, largest height 1.5739 m, at tick 600 (-1.5674, 0.2499, -1.1753))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 118 (pass 0.90 to 1.01): pass; the cube moved 2.483 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 114 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1170.58 N = 0.9755 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1499.58 N = 0.9372 of n * 400 N at tick 89 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.97 N = 0.9999 of 400 N at tick 220 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 356.43 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 7.315e-10 J (limit < 0.1); largest speed 0.977 m/s (limit 25); largest KE at any tick 9.551 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 9.075e-10 J (limit < 0.1); largest speed 0.981 m/s (limit 25); largest KE at any tick 9.614 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 9.794e-10 J (limit < 0.1); largest speed 0.988 m/s (limit 25); largest KE at any tick 9.783 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.212e-09 J (limit < 0.1); largest speed 0.963 m/s (limit 25); largest KE at any tick 9.267 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.055e+00 J (limit < 0.1); largest speed 1.132 m/s (limit 25); largest KE at any tick 12.851 J; KE stays under 0.1 J from tick 549 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.057e-04 J (limit < 0.1); largest speed 0.711 m/s (limit 25); largest KE at any tick 5.063 J; KE stays under 0.1 J from tick 168 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1412 mm (limit 5 mm); largest centre x 0.77951 m (limit 1.0); largest overlap in ticks 0 to 119 29.5138 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5001 mm (limit 5 mm); largest centre x 0.74589 m (limit 1.0); largest overlap in ticks 0 to 119 39.2361 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4334 mm (limit 5 mm); largest centre x 0.80817 m (limit 1.0); largest overlap in ticks 0 to 119 58.1749 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2836 m at tick 300, largest height 1.5739 m, at tick 600 (-1.5661, 0.2499, -1.1613))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 118 (pass 0.90 to 1.01): pass; the cube moved 2.483 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 114 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1170.58 N = 0.9755 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1499.58 N = 0.9372 of n * 400 N at tick 89 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.97 N = 0.9999 of 400 N at tick 220 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 356.43 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 7.315e-10 J (limit < 0.1); largest speed 0.977 m/s (limit 25); largest KE at any tick 9.551 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 9.075e-10 J (limit < 0.1); largest speed 0.981 m/s (limit 25); largest KE at any tick 9.614 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 9.794e-10 J (limit < 0.1); largest speed 0.988 m/s (limit 25); largest KE at any tick 9.783 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.212e-09 J (limit < 0.1); largest speed 0.963 m/s (limit 25); largest KE at any tick 9.267 J; KE stays under 0.1 J from tick 189 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.055e+00 J (limit < 0.1); largest speed 1.132 m/s (limit 25); largest KE at any tick 12.851 J; KE stays under 0.1 J from tick 549 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.057e-04 J (limit < 0.1); largest speed 0.711 m/s (limit 25); largest KE at any tick 5.063 J; KE stays under 0.1 J from tick 168 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1412 mm (limit 5 mm); largest centre x 0.77951 m (limit 1.0); largest overlap in ticks 0 to 119 29.5138 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4927 mm (limit 5 mm); largest centre x 0.74880 m (limit 1.0); largest overlap in ticks 0 to 119 0.5154 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4334 mm (limit 5 mm); largest centre x 0.80817 m (limit 1.0); largest overlap in ticks 0 to 119 58.1749 mm (reported): pass
+      -> grid point FAILS: part C
+  Candidate 'motor', world end 'anchor': 0 of 6 grid points pass A, B, C and D together
+  Candidate 'motor': motor joint with a linear spring (5 Hz, ratio 1), maxSpringForce 400 N, no angular part
+  World end of the grabber, 'kinematic': a kinematic body that the test moves to the target each tick
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2559 m at tick 300, largest height 1.6081 m, at tick 600 (-1.4377, 0.2499, -1.2401))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 159 (pass 0.90 to 1.01): pass; the cube moved 2.774 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1176.66 N = 0.9806 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1485.74 N = 0.9286 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.93 N = 0.9998 of 400 N at tick 209 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 403.06 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 5.472e-10 J (limit < 0.1); largest speed 1.247 m/s (limit 25); largest KE at any tick 15.558 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 6.122e-10 J (limit < 0.1); largest speed 1.127 m/s (limit 25); largest KE at any tick 12.693 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 2.441e-10 J (limit < 0.1); largest speed 1.095 m/s (limit 25); largest KE at any tick 12.023 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.050e-10 J (limit < 0.1); largest speed 1.091 m/s (limit 25); largest KE at any tick 11.908 J; KE stays under 0.1 J from tick 183 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.682e+00 J (limit < 0.1); largest speed 1.142 m/s (limit 25); largest KE at any tick 13.105 J; KE stays under 0.1 J from tick 491 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 2.703e-05 J (limit < 0.1); largest speed 0.713 m/s (limit 25); largest KE at any tick 6.076 J; KE stays under 0.1 J from tick 165 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1415 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1979 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4738 mm (limit 5 mm); largest centre x 0.74846 m (limit 1.0); largest overlap in ticks 0 to 119 45.7018 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4338 mm (limit 5 mm); largest centre x 0.81771 m (limit 1.0); largest overlap in ticks 0 to 119 67.7055 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2559 m at tick 300, largest height 1.6081 m, at tick 600 (-1.4377, 0.2499, -1.2401))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 159 (pass 0.90 to 1.01): pass; the cube moved 2.774 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1176.66 N = 0.9806 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1485.74 N = 0.9286 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.93 N = 0.9998 of 400 N at tick 209 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 403.06 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 5.472e-10 J (limit < 0.1); largest speed 1.247 m/s (limit 25); largest KE at any tick 15.558 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 6.122e-10 J (limit < 0.1); largest speed 1.127 m/s (limit 25); largest KE at any tick 12.693 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 2.441e-10 J (limit < 0.1); largest speed 1.095 m/s (limit 25); largest KE at any tick 12.023 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.050e-10 J (limit < 0.1); largest speed 1.091 m/s (limit 25); largest KE at any tick 11.908 J; KE stays under 0.1 J from tick 183 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.682e+00 J (limit < 0.1); largest speed 1.142 m/s (limit 25); largest KE at any tick 13.105 J; KE stays under 0.1 J from tick 491 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 2.703e-05 J (limit < 0.1); largest speed 0.713 m/s (limit 25); largest KE at any tick 6.076 J; KE stays under 0.1 J from tick 165 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1415 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1979 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5562 mm (limit 5 mm); largest centre x 0.74630 m (limit 1.0); largest overlap in ticks 0 to 119 0.4797 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4338 mm (limit 5 mm); largest centre x 0.81771 m (limit 1.0); largest overlap in ticks 0 to 119 67.7055 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2103 m at tick 300, largest height 1.6291 m, at tick 600 (-0.9584, 0.2499, -1.6348))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 120 (pass 0.90 to 1.01): pass; the cube moved 2.580 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1173.37 N = 0.9778 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1490.57 N = 0.9316 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.94 N = 0.9999 of 400 N at tick 218 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 366.72 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 5.929e-10 J (limit < 0.1); largest speed 1.269 m/s (limit 25); largest KE at any tick 16.110 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 6.583e-10 J (limit < 0.1); largest speed 1.138 m/s (limit 25); largest KE at any tick 12.952 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 9.237e-10 J (limit < 0.1); largest speed 1.101 m/s (limit 25); largest KE at any tick 12.160 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.687e-10 J (limit < 0.1); largest speed 1.100 m/s (limit 25); largest KE at any tick 12.124 J; KE stays under 0.1 J from tick 186 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.881e+00 J (limit < 0.1); largest speed 1.147 m/s (limit 25); largest KE at any tick 13.207 J; KE stays under 0.1 J from tick 542 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 5.522e-05 J (limit < 0.1); largest speed 0.713 m/s (limit 25); largest KE at any tick 6.175 J; KE stays under 0.1 J from tick 166 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5127 mm (limit 5 mm); largest centre x 0.74819 m (limit 1.0); largest overlap in ticks 0 to 119 41.4124 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4338 mm (limit 5 mm); largest centre x 0.81135 m (limit 1.0); largest overlap in ticks 0 to 119 61.3513 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.2103 m at tick 300, largest height 1.6291 m, at tick 600 (-0.9584, 0.2499, -1.6348))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 120 (pass 0.90 to 1.01): pass; the cube moved 2.580 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1173.37 N = 0.9778 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1490.57 N = 0.9316 of n * 400 N at tick 68 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.94 N = 0.9999 of 400 N at tick 218 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 366.72 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 5.929e-10 J (limit < 0.1); largest speed 1.269 m/s (limit 25); largest KE at any tick 16.110 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 6.583e-10 J (limit < 0.1); largest speed 1.138 m/s (limit 25); largest KE at any tick 12.952 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 9.237e-10 J (limit < 0.1); largest speed 1.101 m/s (limit 25); largest KE at any tick 12.160 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.687e-10 J (limit < 0.1); largest speed 1.100 m/s (limit 25); largest KE at any tick 12.124 J; KE stays under 0.1 J from tick 186 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.881e+00 J (limit < 0.1); largest speed 1.147 m/s (limit 25); largest KE at any tick 13.207 J; KE stays under 0.1 J from tick 542 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 5.522e-05 J (limit < 0.1); largest speed 0.713 m/s (limit 25); largest KE at any tick 6.175 J; KE stays under 0.1 J from tick 166 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5417 mm (limit 5 mm); largest centre x 0.74823 m (limit 1.0); largest overlap in ticks 0 to 119 0.5224 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4338 mm (limit 5 mm); largest centre x 0.81135 m (limit 1.0); largest overlap in ticks 0 to 119 61.3513 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.1948 m at tick 300, largest height 1.6314 m, at tick 600 (-0.9601, 0.2499, -1.6510))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 118 (pass 0.90 to 1.01): pass; the cube moved 2.483 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1170.85 N = 0.9757 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1499.71 N = 0.9373 of n * 400 N at tick 89 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.97 N = 0.9999 of 400 N at tick 220 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 356.45 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 6.162e-10 J (limit < 0.1); largest speed 1.281 m/s (limit 25); largest KE at any tick 16.408 J; KE stays under 0.1 J from tick 192 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 6.880e-10 J (limit < 0.1); largest speed 1.144 m/s (limit 25); largest KE at any tick 13.096 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 1.637e-10 J (limit < 0.1); largest speed 1.105 m/s (limit 25); largest KE at any tick 12.232 J; KE stays under 0.1 J from tick 194 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.866e-10 J (limit < 0.1); largest speed 1.106 m/s (limit 25); largest KE at any tick 12.245 J; KE stays under 0.1 J from tick 186 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.985e+00 J (limit < 0.1); largest speed 1.149 m/s (limit 25); largest KE at any tick 13.262 J; KE stays under 0.1 J from tick 546 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 7.980e-05 J (limit < 0.1); largest speed 0.713 m/s (limit 25); largest KE at any tick 6.226 J; KE stays under 0.1 J from tick 167 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1412 mm (limit 5 mm); largest centre x 0.77951 m (limit 1.0); largest overlap in ticks 0 to 119 29.5138 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4868 mm (limit 5 mm); largest centre x 0.74603 m (limit 1.0); largest overlap in ticks 0 to 119 39.2361 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4334 mm (limit 5 mm); largest centre x 0.80817 m (limit 1.0); largest overlap in ticks 0 to 119 58.1749 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.1948 m at tick 300, largest height 1.6314 m, at tick 600 (-0.9601, 0.2499, -1.6510))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 118 (pass 0.90 to 1.01): pass; the cube moved 2.483 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.156 m by tick 180
+      B: n = 3: largest F = 1170.85 N = 0.9757 of n * 400 N at tick 91 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: n = 4: largest F = 1499.71 N = 0.9373 of n * 400 N at tick 89 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 399.97 N = 0.9999 of 400 N at tick 220 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 356.45 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 6.162e-10 J (limit < 0.1); largest speed 1.281 m/s (limit 25); largest KE at any tick 16.408 J; KE stays under 0.1 J from tick 192 (reported): pass
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 6.880e-10 J (limit < 0.1); largest speed 1.144 m/s (limit 25); largest KE at any tick 13.096 J; KE stays under 0.1 J from tick 191 (reported): pass
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 1.637e-10 J (limit < 0.1); largest speed 1.105 m/s (limit 25); largest KE at any tick 12.232 J; KE stays under 0.1 J from tick 194 (reported): pass
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.866e-10 J (limit < 0.1); largest speed 1.106 m/s (limit 25); largest KE at any tick 12.245 J; KE stays under 0.1 J from tick 186 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.985e+00 J (limit < 0.1); largest speed 1.149 m/s (limit 25); largest KE at any tick 13.262 J; KE stays under 0.1 J from tick 546 (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 7.980e-05 J (limit < 0.1); largest speed 0.713 m/s (limit 25); largest KE at any tick 6.226 J; KE stays under 0.1 J from tick 167 (reported): pass
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1412 mm (limit 5 mm); largest centre x 0.77951 m (limit 1.0); largest overlap in ticks 0 to 119 29.5138 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4853 mm (limit 5 mm); largest centre x 0.74883 m (limit 1.0); largest overlap in ticks 0 to 119 0.4400 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.4334 mm (limit 5 mm); largest centre x 0.80817 m (limit 1.0); largest overlap in ticks 0 to 119 58.1749 mm (reported): pass
+      -> grid point FAILS: part C
+  Candidate 'motor', world end 'kinematic': 0 of 6 grid points pass A, B, C and D together
+  Candidate 'distance': distance joint as a spring (5 Hz, ratio 1), length 0 asked (the engine's smallest length is 5 mm), spring force range -400 N to 400 N
+  World end of the grabber, 'anchor': a point fixed in the world: the joint's anchor on a fixed body, moved to the target each tick
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.3223 m at tick 300, largest height 1.6064 m, at tick 600 (1.4638, 0.2499, -1.3147))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 130 (pass 0.90 to 1.01): pass; the cube moved 0.667 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 111 (pass 0.90 to 1.01): pass; the cube moved 4.271 m by tick 180
+      B: n = 3: largest F = 1200.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 2.943 m by tick 180
+      B: n = 4: largest F = 1600.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.154 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.34 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 3.179e-01 J (limit < 0.1); largest speed 2.000 m/s (limit 25); largest KE at any tick 39.993 J; KE stays under 0.1 J from tick 453 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.911e-01 J (limit < 0.1); largest speed 2.772 m/s (limit 25); largest KE at any tick 76.826 J; KE stays under 0.1 J from tick 563 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.281e-01 J (limit < 0.1); largest speed 1.749 m/s (limit 25); largest KE at any tick 31.504 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.514e-02 J (limit < 0.1); largest speed 1.946 m/s (limit 25); largest KE at any tick 38.073 J; KE stays under 0.1 J from tick 245 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.072e+00 J (limit < 0.1); largest speed 0.517 m/s (limit 25); largest KE at any tick 5.913 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.289e+00 J (limit < 0.1); largest speed 0.443 m/s (limit 25); largest KE at any tick 5.935 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1414 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1957 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5687 mm (limit 5 mm); largest centre x 0.74977 m (limit 1.0); largest overlap in ticks 0 to 119 0.6189 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5684 mm (limit 5 mm); largest centre x 0.79167 m (limit 1.0); largest overlap in ticks 0 to 119 41.6667 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.3223 m at tick 300, largest height 1.6064 m, at tick 600 (1.2250, 0.2499, -1.0503))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 130 (pass 0.90 to 1.01): pass; the cube moved 0.667 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 111 (pass 0.90 to 1.01): pass; the cube moved 4.271 m by tick 180
+      B: n = 3: largest F = 1200.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 2.943 m by tick 180
+      B: n = 4: largest F = 1600.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.154 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.34 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 3.179e-01 J (limit < 0.1); largest speed 2.000 m/s (limit 25); largest KE at any tick 39.993 J; KE stays under 0.1 J from tick 453 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.911e-01 J (limit < 0.1); largest speed 2.772 m/s (limit 25); largest KE at any tick 76.826 J; KE stays under 0.1 J from tick 563 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.281e-01 J (limit < 0.1); largest speed 1.749 m/s (limit 25); largest KE at any tick 31.504 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.514e-02 J (limit < 0.1); largest speed 1.946 m/s (limit 25); largest KE at any tick 38.073 J; KE stays under 0.1 J from tick 245 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.072e+00 J (limit < 0.1); largest speed 0.517 m/s (limit 25); largest KE at any tick 5.913 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.289e+00 J (limit < 0.1); largest speed 0.443 m/s (limit 25); largest KE at any tick 5.935 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1414 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1957 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5899 mm (limit 5 mm); largest centre x 0.74910 m (limit 1.0); largest overlap in ticks 0 to 119 0.5780 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5684 mm (limit 5 mm); largest centre x 0.79167 m (limit 1.0); largest overlap in ticks 0 to 119 41.6667 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.3282 m at tick 300, largest height 1.6422 m, at tick 600 (1.1994, 0.2499, -2.6179))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 134 (pass 0.90 to 1.01): pass; the cube moved 0.672 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 110 (pass 0.90 to 1.01): pass; the cube moved 4.214 m by tick 180
+      B: n = 3: largest F = 1200.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 2.911 m by tick 180
+      B: n = 4: largest F = 1600.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.162 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.33 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 3.035e-01 J (limit < 0.1); largest speed 1.979 m/s (limit 25); largest KE at any tick 39.169 J; KE stays under 0.1 J from tick 446 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 5.628e-01 J (limit < 0.1); largest speed 2.765 m/s (limit 25); largest KE at any tick 76.432 J; KE stays under 0.1 J from tick 566 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.386e-01 J (limit < 0.1); largest speed 1.767 m/s (limit 25); largest KE at any tick 32.211 J; KE stays under 0.1 J from tick 898 (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 2.301e-02 J (limit < 0.1); largest speed 1.940 m/s (limit 25); largest KE at any tick 37.802 J; KE stays under 0.1 J from tick 246 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.002e+00 J (limit < 0.1); largest speed 0.512 m/s (limit 25); largest KE at any tick 5.814 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.198e+00 J (limit < 0.1); largest speed 0.425 m/s (limit 25); largest KE at any tick 5.418 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4986 mm (limit 5 mm); largest centre x 0.74694 m (limit 1.0); largest overlap in ticks 0 to 119 33.6205 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5673 mm (limit 5 mm); largest centre x 0.78472 m (limit 1.0); largest overlap in ticks 0 to 119 34.7221 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.3282 m at tick 300, largest height 1.6422 m, at tick 600 (1.1043, 0.2499, -2.7837))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 134 (pass 0.90 to 1.01): pass; the cube moved 0.672 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 110 (pass 0.90 to 1.01): pass; the cube moved 4.214 m by tick 180
+      B: n = 3: largest F = 1200.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 2.911 m by tick 180
+      B: n = 4: largest F = 1600.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.162 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.33 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 3.035e-01 J (limit < 0.1); largest speed 1.979 m/s (limit 25); largest KE at any tick 39.169 J; KE stays under 0.1 J from tick 446 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 5.628e-01 J (limit < 0.1); largest speed 2.765 m/s (limit 25); largest KE at any tick 76.432 J; KE stays under 0.1 J from tick 566 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.386e-01 J (limit < 0.1); largest speed 1.767 m/s (limit 25); largest KE at any tick 32.211 J; KE stays under 0.1 J from tick 898 (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 2.301e-02 J (limit < 0.1); largest speed 1.940 m/s (limit 25); largest KE at any tick 37.802 J; KE stays under 0.1 J from tick 246 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.002e+00 J (limit < 0.1); largest speed 0.512 m/s (limit 25); largest KE at any tick 5.814 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.198e+00 J (limit < 0.1); largest speed 0.425 m/s (limit 25); largest KE at any tick 5.418 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5575 mm (limit 5 mm); largest centre x 0.74862 m (limit 1.0); largest overlap in ticks 0 to 119 0.5831 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5673 mm (limit 5 mm); largest centre x 0.78472 m (limit 1.0); largest overlap in ticks 0 to 119 34.7221 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.3350 m at tick 300, largest height 1.6493 m, at tick 600 (0.8628, 0.2499, -2.6079))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 131 (pass 0.90 to 1.01): pass; the cube moved 0.675 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 111 (pass 0.90 to 1.01): pass; the cube moved 4.183 m by tick 180
+      B: n = 3: largest F = 1200.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 2.916 m by tick 180
+      B: n = 4: largest F = 1600.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.33 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 2.970e-01 J (limit < 0.1); largest speed 1.968 m/s (limit 25); largest KE at any tick 38.744 J; KE stays under 0.1 J from tick 439 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 5.906e-01 J (limit < 0.1); largest speed 2.762 m/s (limit 25); largest KE at any tick 76.286 J; KE stays under 0.1 J from tick 557 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.486e-01 J (limit < 0.1); largest speed 1.768 m/s (limit 25); largest KE at any tick 32.174 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 2.407e-02 J (limit < 0.1); largest speed 1.930 m/s (limit 25); largest KE at any tick 37.376 J; KE stays under 0.1 J from tick 246 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.965e+00 J (limit < 0.1); largest speed 0.509 m/s (limit 25); largest KE at any tick 5.748 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.137e+00 J (limit < 0.1); largest speed 0.418 m/s (limit 25); largest KE at any tick 5.179 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1412 mm (limit 5 mm); largest centre x 0.77951 m (limit 1.0); largest overlap in ticks 0 to 119 29.5138 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5210 mm (limit 5 mm); largest centre x 0.74814 m (limit 1.0); largest overlap in ticks 0 to 119 37.1536 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5669 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2501 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.3350 m at tick 300, largest height 1.6493 m, at tick 600 (0.7075, 0.2499, -2.4304))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 131 (pass 0.90 to 1.01): pass; the cube moved 0.675 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 111 (pass 0.90 to 1.01): pass; the cube moved 4.183 m by tick 180
+      B: n = 3: largest F = 1200.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 2.916 m by tick 180
+      B: n = 4: largest F = 1600.00 N = 1.0000 of n * 400 N at tick 60 (pass 0.90 to 1.01): pass; the cube moved 3.161 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.33 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 2.970e-01 J (limit < 0.1); largest speed 1.968 m/s (limit 25); largest KE at any tick 38.744 J; KE stays under 0.1 J from tick 439 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 5.906e-01 J (limit < 0.1); largest speed 2.762 m/s (limit 25); largest KE at any tick 76.286 J; KE stays under 0.1 J from tick 557 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.486e-01 J (limit < 0.1); largest speed 1.768 m/s (limit 25); largest KE at any tick 32.174 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 2.407e-02 J (limit < 0.1); largest speed 1.930 m/s (limit 25); largest KE at any tick 37.376 J; KE stays under 0.1 J from tick 246 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 2.965e+00 J (limit < 0.1); largest speed 0.509 m/s (limit 25); largest KE at any tick 5.748 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 1.137e+00 J (limit < 0.1); largest speed 0.418 m/s (limit 25); largest KE at any tick 5.179 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1412 mm (limit 5 mm); largest centre x 0.77951 m (limit 1.0); largest overlap in ticks 0 to 119 29.5138 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5465 mm (limit 5 mm); largest centre x 0.74800 m (limit 1.0); largest overlap in ticks 0 to 119 0.5416 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5669 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2501 mm (reported): pass
+      -> grid point FAILS: part C
+  Candidate 'distance', world end 'anchor': 0 of 6 grid points pass A, B, C and D together
+  Candidate 'distance': distance joint as a spring (5 Hz, ratio 1), length 0 asked (the engine's smallest length is 5 mm), spring force range -400 N to 400 N
+  World end of the grabber, 'kinematic': a kinematic body that the test moves to the target each tick
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.0947 m at tick 300, largest height 1.9600 m, at tick 600 (-3.8081, 0.2499, -1.0827))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 62 (pass 0.90 to 1.01): pass; the cube moved 0.680 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 109 (pass 0.90 to 1.01): pass; the cube moved 4.085 m by tick 180
+      B: n = 3: largest F = 1199.98 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 3.187 m by tick 180
+      B: n = 4: largest F = 1599.95 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 3.165 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.61 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 2.283e-01 J (limit < 0.1); largest speed 1.704 m/s (limit 25); largest KE at any tick 29.046 J; KE stays under 0.1 J from tick 427 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.631e-01 J (limit < 0.1); largest speed 1.535 m/s (limit 25); largest KE at any tick 23.570 J; KE stays under 0.1 J from tick 515 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.240e-01 J (limit < 0.1); largest speed 1.494 m/s (limit 25); largest KE at any tick 22.958 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.574e-03 J (limit < 0.1); largest speed 1.296 m/s (limit 25); largest KE at any tick 17.058 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.981e+00 J (limit < 0.1); largest speed 0.700 m/s (limit 25); largest KE at any tick 8.114 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 2.912e+00 J (limit < 0.1); largest speed 0.665 m/s (limit 25); largest KE at any tick 12.261 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1414 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1957 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5661 mm (limit 5 mm); largest centre x 0.74978 m (limit 1.0); largest overlap in ticks 0 to 119 0.6201 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5684 mm (limit 5 mm); largest centre x 0.79167 m (limit 1.0); largest overlap in ticks 0 to 119 41.6667 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x1; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=4 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.0947 m at tick 300, largest height 1.9600 m, at tick 600 (-3.8123, 0.2499, -1.0863))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 62 (pass 0.90 to 1.01): pass; the cube moved 0.680 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 109 (pass 0.90 to 1.01): pass; the cube moved 4.085 m by tick 180
+      B: n = 3: largest F = 1199.98 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 3.187 m by tick 180
+      B: n = 4: largest F = 1599.95 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 3.165 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 184 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.61 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 2.283e-01 J (limit < 0.1); largest speed 1.704 m/s (limit 25); largest KE at any tick 29.046 J; KE stays under 0.1 J from tick 427 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.631e-01 J (limit < 0.1); largest speed 1.535 m/s (limit 25); largest KE at any tick 23.570 J; KE stays under 0.1 J from tick 515 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.240e-01 J (limit < 0.1); largest speed 1.494 m/s (limit 25); largest KE at any tick 22.958 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 7.574e-03 J (limit < 0.1); largest speed 1.296 m/s (limit 25); largest KE at any tick 17.058 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.981e+00 J (limit < 0.1); largest speed 0.700 m/s (limit 25); largest KE at any tick 8.114 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 2.912e+00 J (limit < 0.1); largest speed 0.665 m/s (limit 25); largest KE at any tick 12.261 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1414 mm (limit 5 mm); largest centre x 0.75014 m (limit 1.0); largest overlap in ticks 0 to 119 0.1957 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5886 mm (limit 5 mm); largest centre x 0.74910 m (limit 1.0); largest overlap in ticks 0 to 119 0.5794 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5684 mm (limit 5 mm); largest centre x 0.79167 m (limit 1.0); largest overlap in ticks 0 to 119 41.6667 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.5850 m at tick 300, largest height 1.7750 m, at tick 600 (-0.6630, 0.2499, -0.6054))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 131 (pass 0.90 to 1.01): pass; the cube moved 0.679 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 113 (pass 0.90 to 1.01): pass; the cube moved 4.111 m by tick 180
+      B: n = 3: largest F = 1199.98 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 2.945 m by tick 180
+      B: n = 4: largest F = 1599.92 N = 1.0000 of n * 400 N at tick 71 (pass 0.90 to 1.01): pass; the cube moved 3.163 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 185 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.51 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 2.050e-01 J (limit < 0.1); largest speed 1.701 m/s (limit 25); largest KE at any tick 28.931 J; KE stays under 0.1 J from tick 412 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.566e-01 J (limit < 0.1); largest speed 1.531 m/s (limit 25); largest KE at any tick 23.433 J; KE stays under 0.1 J from tick 496 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.422e-01 J (limit < 0.1); largest speed 1.514 m/s (limit 25); largest KE at any tick 23.550 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 2.100e-03 J (limit < 0.1); largest speed 1.285 m/s (limit 25); largest KE at any tick 16.691 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.945e+00 J (limit < 0.1); largest speed 0.689 m/s (limit 25); largest KE at any tick 7.904 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 2.781e+00 J (limit < 0.1); largest speed 0.640 m/s (limit 25); largest KE at any tick 11.581 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.4614 mm (limit 5 mm); largest centre x 0.74837 m (limit 1.0); largest overlap in ticks 0 to 119 33.6223 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5673 mm (limit 5 mm); largest centre x 0.78472 m (limit 1.0); largest overlap in ticks 0 to 119 34.7221 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x2; slop: no setting in this engine; continuous collision on
+      settings: ok dt=0.0166666675 subStepCount=8 enableContinuous=true linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.5850 m at tick 300, largest height 1.7750 m, at tick 600 (-0.6630, 0.2499, -0.6054))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 131 (pass 0.90 to 1.01): pass; the cube moved 0.679 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 113 (pass 0.90 to 1.01): pass; the cube moved 4.111 m by tick 180
+      B: n = 3: largest F = 1199.98 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 2.945 m by tick 180
+      B: n = 4: largest F = 1599.92 N = 1.0000 of n * 400 N at tick 71 (pass 0.90 to 1.01): pass; the cube moved 3.163 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 185 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.51 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 2.050e-01 J (limit < 0.1); largest speed 1.701 m/s (limit 25); largest KE at any tick 28.931 J; KE stays under 0.1 J from tick 412 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.566e-01 J (limit < 0.1); largest speed 1.531 m/s (limit 25); largest KE at any tick 23.433 J; KE stays under 0.1 J from tick 496 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.422e-01 J (limit < 0.1); largest speed 1.514 m/s (limit 25); largest KE at any tick 23.550 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 2.100e-03 J (limit < 0.1); largest speed 1.285 m/s (limit 25); largest KE at any tick 16.691 J; KE stays under 0.1 J from tick 193 (reported): pass
+      C: opposing n = 2: largest KE from tick 240 to 840 = 3.945e+00 J (limit < 0.1); largest speed 0.689 m/s (limit 25); largest KE at any tick 7.904 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: opposing n = 4: largest KE from tick 240 to 840 = 2.781e+00 J (limit < 0.1); largest speed 0.640 m/s (limit 25); largest KE at any tick 11.581 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      D: one grabber at the centre: largest overlap from tick 120 on 0.1413 mm (limit 5 mm); largest centre x 0.78125 m (limit 1.0); largest overlap in ticks 0 to 119 31.2500 mm (reported): pass
+      D: one grabber at (-0.25, 0.25, 0.25): largest overlap from tick 120 on 0.5559 mm (limit 5 mm); largest centre x 0.74860 m (limit 1.0); largest overlap in ticks 0 to 119 0.5829 mm (reported): pass
+      D: four grabbers at (-0.25, +-0.25, +-0.25): largest overlap from tick 120 on 0.5673 mm (limit 5 mm); largest centre x 0.78472 m (limit 1.0); largest overlap in ticks 0 to 119 34.7221 mm (reported): pass
+      -> grid point FAILS: part C
+    Grid point: solver counts x4; slop: no setting in this engine; continuous collision off
+      settings: ok dt=0.0166666675 subStepCount=16 enableContinuous=false linear_slop=0.00499999989(constant) contactHertz=30 contactDampingRatio=10 contactSpeed=3 maximumLinearSpeed=400 restitutionThreshold=1 world_enableSleep=1 workerCount=0
+      A: five runs bit-identical at every tick 0 to 600: pass
+         host loops: frames of 1/30 s: 301 frames, at most 2 ticks in a frame, 0 ticks dropped; frames of 1/60 s: 600 frames, at most 1 ticks in a frame, 0 ticks dropped; frames of 1/144 s: 1441 frames, at most 1 ticks in a frame, 0 ticks dropped; irregular frames: 386 frames, at most 4 ticks in a frame, 11 ticks dropped
+         (the cube's centre: height 1.5619 m at tick 300, largest height 1.5970 m, at tick 600 (-2.1498, 0.2499, -1.2097))
+      B: n = 1: largest F = 400.00 N = 1.0000 of n * 400 N at tick 128 (pass 0.90 to 1.01): pass; the cube moved 0.678 m by tick 180
+      B: n = 2: largest F = 800.00 N = 1.0000 of n * 400 N at tick 146 (pass 0.90 to 1.01): pass; the cube moved 4.123 m by tick 180
+      B: n = 3: largest F = 1199.97 N = 1.0000 of n * 400 N at tick 61 (pass 0.90 to 1.01): pass; the cube moved 2.908 m by tick 180
+      B: n = 4: largest F = 1599.92 N = 1.0000 of n * 400 N at tick 71 (pass 0.90 to 1.01): pass; the cube moved 3.164 m by tick 180
+      B: opposing case: largest F in ticks 180 to 239 = 400.00 N = 1.0000 of 400 N at tick 239 (pass 0.90 to 1.01): pass; largest net F while both pull (ticks 61 to 179) 368.48 N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 400.00, grabber 2 400.00
+      C: cooperating n = 1: largest KE from tick 300 to 900 = 1.877e-01 J (limit < 0.1); largest speed 1.698 m/s (limit 25); largest KE at any tick 28.826 J; KE stays under 0.1 J from tick 397 (reported): FAIL
+      C: cooperating n = 2: largest KE from tick 300 to 900 = 2.515e-01 J (limit < 0.1); largest speed 1.527 m/s (limit 25); largest KE at any tick 23.319 J; KE stays under 0.1 J from tick 486 (reported): FAIL
+      C: cooperating n = 3: largest KE from tick 300 to 900 = 3.479e-01 J (limit < 0.1); largest speed 1.517 m/s (limit 25); largest KE at any tick 23.645 J; KE stays under 0.1 J from tick (never in this run) (reported): FAIL
+      C: cooperating n = 4: largest KE from tick 300 to 900 = 1.320e-03 J (limit < 0.1); largest speed 1.278 m/s (limit 25); largest K
[CUT: the diff is longer than this file allows.]
````
