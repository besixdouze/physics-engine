# Determinism

Phase 1, written 2026-12-02. **Status: proposed.** No engine code exists, so nothing here
has been tested. Cross-platform bit-equality is a test result, never a property of a
language (RESEARCH.md section 10). Until AT-03-09 passes in CI it is a goal.

Labels as in `MATH.md`: VERIFIED, DERIVED, INFERENCE, UNVERIFIED, [PROPOSED].

## 1. What is promised

> The same engine source version and configuration, built with the pinned toolchain for
> each platform, given the same ordered stream of inputs, produces bit-identical state on
> Windows x86_64, Linux x86_64, macOS arm64 and wasm32.

- "Same build" cannot be meant literally: one binary does not run on four platforms
  (BC-18).
- **The input stream** is the sequence of API calls that change the world, in order, with
  their arguments as bits, and the `step()` calls between them. Reads do not count.
  One read clears something: `copy_changed_bodies` empties the changed-body list. That
  list is not state and is not hashed (`NETCODE.md` 3; review finding R7), so the rule
  holds: when a host reads cannot change any hash.
- **State** is everything in `NETCODE.md` section 3. Equality is checked with the state
  hash (section 5) and, in tests, with a full comparison of the portable image.
- **Determinism version.** A number compiled into the engine. It changes whenever a change
  could alter results (a solver default, a reordered sum, a new compiler). Snapshots and
  replays carry it. Peers with different numbers must not be mixed.
- **Not promised:** that a whole game is deterministic (BRIEF section 6); equality across
  different determinism versions; equality on platforms that are not in the list
  (big-endian machines, 32-bit x86).

## 2. Every source of divergence, its rule, and the test that detects it

| # | Source | Rule | Detected by |
|---|---|---|---|
| 1 | Library math (`sin`, `cos`, `atan2`, `exp`, ...). Rust documents their precision as unspecified: it varies by platform and version (VERIFIED, [Rust f32]) | One module, `phys_math::det`, written in plain Rust arithmetic (section 4). The std methods are banned in core crates by the gate's lint list: 33 names for `f32` and the same for `f64` (applied and locked, D-004) | AT-03-03, AT-03-09; lint (G2.4) |
| 2 | Fused multiply-add: `a*b+c` in one rounding instead of two | Never used. `mul_add` is in the lint list. Rust does not fuse on its own: its float semantics require results that "exactly match IEEE 754-2008", which rules out fusing (VERIFIED, Rust RFC 3514, opened 2026-12-02). Check script L shows the two forms differ for `a = 1 + 2^-12`, `c = -1` | AT-03-09 (arm64 has FMA hardware; x86_64 baseline does not) |
| 3 | SIMD width | Scalar code only until Phase 15. After that: the same operations per lane at one fixed width, or a separate determinism version. No runtime CPU dispatch that changes arithmetic | AT-15-01 |
| 4 | Fast-math style flags, `target-cpu=native` | None. Build flags are in the locked configuration. Stable Rust has no fast-math switch (INFERENCE) | AT-03-09; gate check of build files |
| 5 | Optimisation level | Rust's rule in row 2 holds at every level, so debug and release must agree | AT-03-09 compares debug with release |
| 6 | Thread count and timing | One thread until Phase 15. After that: work is split by fixed rules and results are merged in a fixed order (ascending index or key), never in completion order | AT-15-02 |
| 7 | Ties in sorting | Every sort key is unique (pair keys, slot indices), so any correct sort gives one order | AT-04-02, AT-08-15 |
| 8 | Hash-table iteration order | No `HashMap` or `HashSet` in core crates (lint) | lint (G2.4) |
| 9 | `min`, `max`, `clamp` with `+0.0` and `-0.0`: Rust says either may be returned (VERIFIED, [Rust f32]) | The engine's own versions with one rule: `min(a, b)` is `b` if `b < a`, else `a`; `max(a, b)` is `b` if `b > a`, else `a`; `clamp` is built from them. The std methods are in the lint list | AT-03-03 (special points) |
| 10 | NaN: sign and payload are not fixed in Rust or WebAssembly (VERIFIED, RESEARCH.md section 10) | A NaN is an error, never state. Inputs are validated at the API. Every awake body is checked for finite state at the end of a tick; failure returns `NonFinite` and poisons the world. A NaN is never hashed or written to a snapshot (BC-16) | AT-03-12 |
| 11 | Denormal handling (flush-to-zero, denormals-are-zero) | The engine never changes the float environment. wasm cannot | row 12 |
| 12 | The **host's** float environment: a game or editor thread may have set flush-to-zero or a rounding mode before calling in (INFERENCE; whether Unity's threads do is UNVERIFIED) | At each FFI call that steps or mutates, a short arithmetic probe checks that tiny values are not flushed and that rounding is to nearest. If not: `FpEnvironment`, nothing changes. The probe is plain arithmetic on values the compiler cannot fold. **Built in the Phase 5 build run** (`crates/phys_ffi/src/float_env.rs`; section 9, point 1) | AT-05-03 |
| 13 | Padding bytes and uninitialised memory in a hash | The hash and the portable image are written field by field. Core crates forbid `unsafe`, so raw memory cannot be read as bytes | AT-03-08 (coverage test) |
| 14 | Compiler and dependency versions | `rust-toolchain.toml` and `Cargo.lock` are pinned and locked. A new compiler is a new determinism version unless the hash job shows no change | AT-03-09 on the pinned toolchain; AT-15-01 |
| 15 | History inside containers (the broad-phase tree; Box3D issue 186, VERIFIED in Phase 0) | The tree's shape is not state. The pair set is a pure function of the enlarged boxes and of the kinematic bodies' poses and velocities, and comes out sorted; queries sort their results (`MATH.md` 5.3, 5.4) | AT-04-02 (rebuild the tree mid-run) |
| 16 | Handle numbering | Free lists and generations are state. The same create and destroy calls give the same handles | AT-14-01 |
| 17 | Capacity | Capacity never changes a result: a full buffer refuses the step (`ARCHITECTURE.md` 8). Capacities are not hashed | AT-04-04 |
| 18 | Clock and randomness | The core reads no clock (lint) and has no random source. If one is ever added its state goes into the snapshot | lint; AT-03-08 |
| 19 | `usize` is 32 bits on wasm32 and 64 elsewhere | Indices and counts in state are `u32` or `u64`. `usize` is never hashed, never serialised, and never the type of a value whose overflow could differ | AT-03-09, AT-17-01 |
| 20 | Byte order | The image and the hash stream are little-endian by definition. All four targets are little-endian. Big-endian is unsupported and untested | stated limit |
| 21 | Order of events | Sorted by the rule in `MATH.md` 13.1 | AT-08-15 |
| 22 | Island numbering | An island's ID is its lowest body index | AT-09-05 |
| 23 | Order of commands between ticks | Part of the input stream. Every peer must apply them in the same order; that is the netcode's job, and the netlab does it | AT-14-01 |
| 24 | Host frame rate | Fixed tick; the host helper counts time in whole nanoseconds; only the number of ticks matters | AT-03-07, AT-13-01, AT-10-05 |
| 25 | Integer overflow: debug builds panic, release builds wrap | No arithmetic that can overflow. Where wrapping is meant (the hash) it is written `wrapping_mul`. Float-to-integer casts happen only on validated ranges (Rust's casts saturate, the same everywhere: INFERENCE) | AT-03-09 (debug against release) |
| 26 | Iteration counts (GJK, time of impact, Jacobi) | Fixed limits, and the count is a pure function of the inputs. No time-based cut-off | AT-06-03 |
| 27 | Asset building (hull faces, mesh tree, mass sums) | Built by fixed rules from the input data; the content hash covers the input data and the builder's version. Peers register the same data | AT-07-04 |
| 28 | `debug_assert!` with side effects | Assertions never change state | AT-03-09 (debug against release) |
| 29 | Angle unit conversion (`to_radians`, `to_degrees` have unspecified precision) | In the lint list; the core multiplies by a literal constant | lint |
| 30 | Numbers parsed from text | The core takes binary `f32` only. No text parsing in core crates | review |
| 31 | 80-bit x87 arithmetic on 32-bit x86 | Not a target platform | stated limit |
| 32 | Sleeping and waking decisions | Pure functions of state (`MATH.md` 12) | AT-09-05 |

**Still to add to the lint list when the toolchain is pinned (Phase 2):** the 8 deferred
entries `gamma`, `ln_gamma`, `erf`, `erfc` for `f32` and `f64` (D-004). They are unstable
methods today, so stable code cannot call them; the entries guard against a later
toolchain. NOT TESTED: whether Clippy accepts the current list (no Rust on this PC).

## 3. Float facts this relies on

- `+ - * /` and `sqrt` on `f32` and `f64` are correctly rounded in Rust on every target
  (VERIFIED in Phase 0, [Rust f32]; RFC 3514).
- WebAssembly follows the same standard; only NaN bits can differ (VERIFIED in Phase 0,
  [Wasm numerics]).
- The gap between neighbouring `f32` values (check script L): 0.0001 mm at 1 m, 0.0076 mm
  at 100 m, 0.061 mm at 1 km, 0.24 mm at 4 km, 0.49 mm at 8 km.
- `1 / +0.0` and `1 / -0.0` differ in sign, and `atan2(+0.0, -1)` is `+pi` where
  `atan2(-0.0, -1)` is `-pi` (check script L). That is why row 9 exists.

## 4. The deterministic math module

- **What it holds:** `sin, cos, sin_cos, tan, asin, acos, atan, atan2, exp, ln`, the fixed
  `min, max, clamp`, and nothing that is not needed. `sqrt` is the language's (correctly
  rounded).
- **How:** argument reduction and polynomial evaluation written with `+ - * /` only, each
  in one fixed order of operations (Horner form, no "the compiler may regroup").
- **Accuracy:** within 2 ulp of the true value (AT-03-03). It does not have to be
  correctly rounded. It has to be the **same** everywhere.
  - **Which value the 2 ulp are measured from** (review finding m1 of
    `docs/phases/phase-03/P03-test-REVIEW.md`; `docs/DECISIONS.md` D-034). This document
    says "the true value"; `ACCEPTANCE.md` AT-03-03 says "the correctly rounded value,
    computed in the support folder with `f64` and rounded to `f32`". **One rule for
    both: a result must be within 2 ulp of the true value and within 2 ulp of the true
    value rounded to `f32`**, an ulp being the gap between neighbouring `f32` at the
    rounded value. The first half is the stricter one, by up to half an ulp, and a
    result that meets it meets the second. The test measures both and the larger error
    counts. `sqrt` is the exception: its result is the true root rounded to `f32`, 0 ulp.
  - **The finite inputs** (review finding m2). The 2 ulp are measured at every finite
    `f32` at which the function has a real value: every finite `f32` for `sin, cos,
    sin_cos, tan, atan, exp`; every pair of finite `f32` for `atan2`, the zeros in every
    combination included; `|x| <= 1` for `asin, acos`; `x > 0` for `ln`; `x >= 0` for
    `sqrt`, `-0.0` included; every finite `f32` for `min, max, clamp`, with `lo <= hi`.
  - **An infinity is not outside the domain** (the user's decision of 2026-12-10,
    `docs/DECISIONS.md` D-037: "Infinity: NOT outside the domain. Where IEEE 754 or the
    mathematical limit gives an exact result, det:: returns it"). It replaces the reading
    of the plan fix run 3, under which an infinity was in no function's domain. The
    result is exact, bit for bit, and AT-03-09 compares the bits:

    | Function | At an infinity, and for `ln` at a zero | The fixed NaN (outside the domain) |
    |---|---|---|
    | `sin, cos, sin_cos, tan` | no result | a NaN; `±inf` |
    | `asin, acos` | no result | a NaN; `\|x\| > 1`, `±inf` included |
    | `atan` | `atan(±inf)` is `±pi/2` rounded to the nearest `f32` (bits `0x3FC90FDB`, with the sign) | a NaN |
    | `atan2(y, x)` | as IEEE 754 gives it, the list below | a NaN in either place |
    | `exp` | `exp(+inf)` is `+inf`; `exp(-inf)` is `+0` | a NaN |
    | `ln` | `ln(+inf)` is `+inf`; `ln(+0)` and `ln(-0)` are `-inf` | a NaN; `x < 0`, `-inf` included |
    | `sqrt` | `sqrt(+inf)` is `+inf` (and `sqrt(-0)` is `-0`, a finite input) | a NaN; `x < 0`, `-inf` included |
    | `min, max` | the rule of row 9, as for finite numbers: `min(1, +inf)` is 1 | a NaN in either place |
    | `clamp(x, lo, hi)` | with `lo <= hi`, the rule of row 9: `clamp(x, 0, +inf)` has no upper bound; `clamp(+inf, lo, hi)` is `hi` | a NaN in any place; `lo > hi` |

    - **`atan2` with an infinity** (D-037: "atan2 per IEEE"). `y` infinite and `x`
      finite: `±pi/2`. Both infinite: `±pi/4` for `x = +inf`, `±3 pi/4` for `x = -inf`.
      `y` finite and `x = +inf`: `±0`. `y` finite and `x = -inf`: `±pi`. Each result has
      the sign of `y`, a zero's sign included, and each constant is rounded to the
      nearest `f32` (bits `0x3F490FDB`, `0x3FC90FDB`, `0x4016CBE4`, `0x40490FDB` for
      `pi/4`, `pi/2`, `3 pi/4`, `pi`). Source: the special cases that ISO C lists for
      implementations of IEC 60559, which is IEEE 754 (VERIFIED on cppreference's pages
      of `atan2`, `atan`, `exp`, `log`, `sqrt`, `sin` and `asin`, opened 2026-12-10; the
      text of IEEE 754 itself was not opened, so that it has the same list is
      INFERENCE).
    - **`min`, `max`, `clamp` with an infinity** (D-037: "per IEEE"). IEEE 754 orders an
      infinity like any other number, so the one rule of row 9 already gives its result.
      The tie rule of row 9 for the two zeros is unchanged. Engine code may use an
      infinity as "no limit".
    - **`atan2` of two infinities is not one of the "inf-inf cases"** (confirmed by the
      user on 2026-12-10, D-037: "'inf-inf cases' meant subtraction of infinities, not
      atan2. atan2(±inf, ±inf) follows IEEE (±pi/4, ±3pi/4)."). No function of the
      module subtracts its arguments, so those words name no input of the fourteen by
      themselves. The inputs with an infinity that give the fixed NaN are in the right
      column of the table, each because it has no defined result: `sin`, `cos`,
      `sin_cos` and `tan` of an infinity, `asin` and `acos` of an infinity, `ln` and
      `sqrt` of minus infinity, and `clamp` with `lo = +inf` and `hi = -inf` (which is
      `lo > hi`).
  - **Outside the domain every function returns one fixed NaN: the `f32` with the bits
    `0x7FC00000`** (the user's decisions of 2026-12-10, D-036: "every det:: function
    outside its domain returns one fixed NaN bit pattern; the test checks the bits", and
    D-037: "Only a NaN input, or an input with no defined result (sqrt of a negative, ln
    of a negative, asin/acos outside [-1,1], inf-inf cases), returns the fixed NaN
    0x7FC00000"). Outside is: a NaN in any argument, and the inputs of the right column
    of the table. A function returns and does not panic. `sin_cos` returns that NaN in
    both places.
    - **Which bits:** `0x7FC00000`, the quiet NaN with a clear sign and an empty payload
      (the run 3's choice, named in the user's order of D-037). The code writes
      `f32::from_bits(0x7FC0_0000)` and never `f32::NAN`, whose bits Rust's
      documentation does not promise (INFERENCE).
    - **How the bits are kept** (row 10 of the table in section 2: arithmetic does not
      fix a NaN's sign or payload). The function tests its input first and returns the
      constant; it never lets a NaN come out of arithmetic, **and it never hands a NaN
      argument back**: a NaN with another sign or payload goes in, the fixed one comes
      out. The test gives NaNs with five bit patterns, reads the result with `to_bits`
      and compares all 32 bits.
    - **The test of the input is written on the bits where the optimizer could remove
      it.** Measured in the Phase 3 plan fix run 4 (VERIFIED by running it: rustc 1.100.1,
      `x86_64-pc-windows-msvc`, `-O`; output in `docs/phases/phase-03/NOTES.md`): in
      `if x.is_nan() || x < 0.0 { return THE_NAN; } x.sqrt()` the optimizer removes the
      test, because it is true exactly when the square root is a NaN, and the function
      returns the processor's NaN: the argument's own bits for a NaN argument, and
      `0xFFC00000` for a negative number. A debug build keeps the test, so debug and
      release differ. The same function with the test written on `x.to_bits()` (integer
      comparisons), or with the result's bits tested after the root, returns `0x7FC00000`
      in both builds. `min` with a float test of its arguments was not folded (measured
      in the same run). Why the optimizer may do it is INFERENCE: the compiler treats the
      sign and payload of a NaN that an operation produces as unspecified, so one NaN is
      as good as another to it. The rule for the build run: a guard in front of an
      operation that itself produces a NaN for the guarded inputs is written on the bits.
      AT-03-09 fails the float form in a release build: the reviewer's throwaway engine
      with that form passed all 31 tests in debug and failed AT-03-09 in release.
- **Where the algorithms come from** (decided in the Phase 3 plan, done in the Phase 3
  build run of 2026-12-11): `sin`, `cos`, `sin_cos`, `tan`, `asin`, `acos`, `atan`,
  `atan2`, `exp` and `ln` are a port of the single-precision routines of FreeBSD's
  `msun` (`github.com/freebsd/freebsd-src`, folder `lib/msun/src`), pinned at the commit
  `c8341e61540641af9bc591794387e679c0a93513`. VERIFIED: each file was downloaded at that
  commit and ported from the downloaded text.
  - Fourteen C files in four Rust files under `crates/phys_math/src/det/`:
    `rem_pio2.rs` (`e_rem_pio2f.c`, `k_rem_pio2.c`); `trig.rs` (`k_sinf.c`, `k_cosf.c`,
    `k_tanf.c`, `s_sinf.c`, `s_cosf.c`, `s_tanf.c`); `inverse.rs` (`e_asinf.c`,
    `e_acosf.c`, `s_atanf.c`, `e_atan2f.c`); `exp_ln.rs` (`e_expf.c`, `e_logf.c`).
  - Each Rust file keeps Sun's notice ("Permission to use, copy, modify, and distribute
    this software is freely granted, provided that this notice is preserved") and lists
    its sources (CLAUDE.md rule 14). The notice is compatible with MIT OR Apache-2.0.
  - What differs from the source: the fixed NaN of this section where the source
    computes `x - x`; the value of an overflow or underflow is returned directly where
    the source computes it to raise a flag; the reduction kernel is ported for the one
    way the `f32` routines call it; no library function is called (`scalbn` is a
    multiplication by an exact power of two, `floor` is a cast and a comparison).
  - `sqrt` is the IEEE operation behind a guard on the bits (above). `min`, `max` and
    `clamp` are the rule of row 9. None of the four is ported.
  - The code is plain Rust in `phys_math`, not a dependency. The `libm` crate is **not**
    used: its default features enable architecture-specific routines (VERIFIED, its
    `Cargo.toml`).
  - Measured by AT-03-03 on Windows (three seeds, 100,000 inputs each): at most 1.000
    ulp for nine of the ten ported functions and 1.388 ulp for `atan2`, against a limit
    of 2 (`docs/phases/phase-03/NOTES.md`).
- **How little it is used:** the free-rotation rule in `MATH.md` 3.3 needs no
  trigonometry. The hot loop uses `sqrt` and division only. The module serves joint
  limits (`atan2`, `acos`), user-facing helpers (axis-angle) and tools.
- Every simulation crate calls maths through this module (CLAUDE.md, "Determinism").

## 5. The state hash

- **Definition [PROPOSED]:** FNV-1a, 64 bits, over the canonical byte stream: the state
  sections of the portable image (`NETCODE.md` 3 and 5) in their fixed order, every field
  little-endian, floats as their raw bits.
  `hash = 0xcbf29ce484222325; for each byte: hash = (hash XOR byte) wrapping_mul 0x100000001b3`.
- **Why this one:** it is fully specified in two lines, so a test can check the engine's
  hash against an independent implementation over the same image. It is not a security
  feature. If it is too slow for a per-tick check (measured in `BENCHMARKS.md`), a faster
  word-based hash is proposed with numbers, as a new determinism version.
- **`-0.0` and `+0.0` hash differently.** They are different states (section 3), and with
  the rules above they arise identically on every platform.
- **Not hashed:** capacities, counters, derived data (tree shape, scratch buffers), debug
  views, the changed-body list.
- **Coverage:** AT-03-08 changes each state field in turn and requires the hash to change.

## 6. How the cross-platform claim is tested

- Each platform runs the same scenes and writes one line per scene and tick interval:
  scene, tick, hash. A CI job compares the files and names any platform that is missing
  (E5). wasm32 runs in a headless runtime.
- **No stored "golden" hash is evidence of correctness.** Hashes are compared run against
  run: platform against platform, debug against release, before a change against after it
  (AT-15-01 runs the parent commit and the new commit). Each hashed scene must also pass
  its physical test in the same run, so "identical and wrong" cannot pass.
- A desync tool (phase 16) finds the first tick and the first field that differ between
  two recordings.
- **The math module is compared directly** (the user's decision of 2026-12-09, D-034;
  review finding M2). No scene of Phase 3 calls `sin` or `atan2`, so the scene hashes
  alone would not show a module that differs between platforms. Each platform therefore
  also writes, for every function of section 4, one line with the FNV-1a of its result
  bits over the seeded inputs of AT-03-03, and one line over the edge inputs: NaNs, the
  infinities and inputs outside its domain (section 4; D-037).
  The inputs are made from integers with `+ - * /` only, so every platform feeds the
  same bits. The CI job compares these lines with the scene lines. On one computer `std`
  math inside the module passes; it is the comparison between platforms that finds it
  (measured in the plan fix run: `std` math on Windows and on wasm32 differ in 36 of
  the 84 lines).
- **wasm32 is not run in CI** (review finding m11; a known limit, `docs/STATUS.md`). The
  sentence above, "wasm32 runs in a headless runtime", is the intent and not yet the
  fact: CI builds for wasm32 and has no test runner for it. The comparison job names
  wasm32 as not run. Until a runner exists, "identical on all four platforms" is shown
  for three.

## 7. Threads and SIMD (Phase 15)

Not designed yet. The constraints any design must meet:
- Any thread count gives the same bits (G15.3).
- If constraints are solved in parallel, the split into groups is a pure function of the
  state, and the order inside and across groups is fixed.
- If SIMD changes any result, it is a new determinism version that you approve (G15.2).

## 8. Under Path B (build on Box3D or Rapier)

- Rows 1 to 5, 9 to 11 and 25 to 29 describe code this project would no longer write. The
  chosen engine's own determinism claim replaces them, and its authors call it fragile
  (RESEARCH.md section 10). This project could test it and could not fix it.
- **Still used:** section 1's definition; rows 12, 16, 17, 23 and 24 at the layer;
  sections 5 and 6 as the test method (over whatever state that engine lets us read);
  AT-03-07.

## 9. What I am least sure about

1. Row 12. I do not know what float settings Unity's threads use. If the probe fires in
   normal use, the package needs a different answer (for example, stepping on its own
   thread). **Since the Phase 5 build run (2026-12-23):** the probe is built
   (`crates/phys_ffi/src/float_env.rs`; Rust test `at_05_03_float_environment`). In the Unity
   editor 6000.3.9f1 on Windows x64 it did not fire in 10,000 steps on the main thread, on a
   managed thread or on a job worker thread
   (`AT_05_03_TenThousandStepsOnEachKindOfUnityThread`). A built player, Burst-compiled code
   and every other system are still not known.
2. Row 4. "Stable Rust has no fast-math" is from memory.
3. Whether a 2 ulp maths module written here is the best use of time against porting one.
4. FNV-1a's speed on megabyte states.
