# Phase 1: fresh-context review (run 01)

Written by an independent reviewer subagent on 2026-12-02. It edited nothing. Claude Code
saved its report here unchanged. Status of the findings: `NOTES.md`, "Fresh-context review".
**None of the 22 findings is fixed yet.** The reviewer's scripts are copied to
`docs/phases/phase-01/logs/review-scripts/` (a folder git ignores).

```
REVIEW OF THE PHASE 1 SPECIFICATIONS (independent reviewer; nothing in the project was edited)

Scope note: the author kept editing during the review (DECISIONS.md D-009..D-016, phase-01 NOTES.md, STATUS.md, ARCHITECTURE.md and FFI.md changed up to 12:57). Findings refer to the files as they stood after that. My scratch scripts are in C:\Users\Andrew\AppData\Local\Temp\claude\3edb8c9ab54fc970\7a979c93-266f-4fab-9cff-cfd9f4417cc5\scratchpad\review\ (rot_check.py, kt3c_check.py, kt3c_opp.py, kt3c_opp2.py, misc_check.py, coverage_check.py). All were run with `python -I <file>`; outputs quoted below are real.

================ FINDINGS (most serious first) ================

R1 BLOCKER. D:\dev\physics-engine\docs\spec\ACCEPTANCE.md section 2, KT-3 part C (lines 161-172); AT-13-02; DECISIONS.md D-015 item 5.
Wrong: the cooperating cases n = 1 and n = 2 cannot pass on a physically correct engine. No ground, gravity on, point grabbers at corners with no angular part: n = 1 is a pendulum (the cube is never "held at rest"), n = 2 leaves the swing about the T1-T2 line undamped. Pass rule is KE < 0.1 J from T+120 to T+720. Since "One point must pass A, B, C and D together", no outside engine can pass KT-3 unless it damps artificially, so G2.7 can never remove differentiator 3 (biased toward Path A), and AT-13-02 pushes this engine toward hidden damping (CLAUDE.md rule 2). ACCEPTANCE section 7's protection ("AT-03-01, 05 and AT-08-09 fail with any hidden damping") does not cover damping applied only to held bodies.
Evidence: `python -I kt3c_check.py` (continuous spring-damper model, RK4 2400 Hz; and a 60 Hz x 4 substep soft-row model as MATH 8.2/11.5):
  cooperating n=1: KE at tick 0..60 max 36.300 J | window T+120..T+720: max 48.6841 J, min 9.0254 J -> FAIL
  cooperating n=2: window max 10.6954 J -> FAIL ; n=3 and n=4: max 0.0000 J -> PASS
  discrete model: n=1 max 47.0137 J, n=2 max 10.5456 J -> FAIL
  60 s after the targets stop (KE maxima per 5 s block): n=1 ... 17.875, 16.954 ; n=2 ... 5.438, 5.158
Same failure with a straight-line force law (kt3c_opp2.py: n=1 15.06 J / 42.94 J, n=2 8.28 J / 10.19 J).
Fix before locking: either give the scene a real way to lose energy (ground with friction, or a defined angular hold per grabber), or drop n = 1, 2 from the cooperating case, or change the rule to "no growth" (e.g. max KE in the last 120 ticks <= max KE in the first 120 after T, and total energy never above an f64 reference model by a stated margin).

R2 MAJOR. D:\dev\physics-engine\docs\spec\MATH.md 11.5 (lines 588-591), 11.1; ACCEPTANCE.md KT-3 "Outside engines build the grabber from their standard joints".
Wrong: the direction of a saturated grab force is not specified. If the three rows are solved with the 3x3 effective mass of 11.2 and the result is clamped as a vector, the force does not point at the target, the force field is not conservative, and my model of the opposing n = 2 case goes unstable. Also unspecified: whether the "rigid relax pass" of 11.1 applies to a deliberately soft 5 Hz grab row (it would defeat the spring).
Evidence: `python -I kt3c_opp.py`, `python -I kt3c_opp2.py` (one target shifted 1 mm to break exact symmetry):
  K^-1-weighted clamp, opposing n=2: window max KE 472.3457 J ; max |v| 6.05 m/s ; max |w| 17.49 rad/s
  discrete model, nsub = 4/8/16/32: max KE per second reaches 456.92 / 469.81 / 438.18 / 464.77 J
  force along the error (scalar effective mass): opposing n=2 window max 0.0034 J
The 25 m/s guard does not catch it (6 m/s). This is model evidence, not an engine.
Fix: specify the clamped force along the position/velocity error (or prove stability of the chosen form), state the relax rule for grab rows, and define for outside engines exactly which joint and which clamp count as "the grabber".

R3 MAJOR. MATH.md 10.2-10.4 (lines 526-554); ARCHITECTURE.md section 5 stages 6 and 8.
Wrong: (a) no rule for a swept body already touching at t = 0. With `until d(t) <= TOI_TARGET_GAP` (5 mm) a resting contact ends the loop at t = 0, and 10.4 puts the body back at its start pose every tick. Bodies in the spec's own ranges are swept while resting: `|x1-x0| > 0.5 r_min` means a 5 cm sphere above 1.5 m/s (AT-08-01), a 0.5 m box above 7.5 m/s (AT-07-02 goes to 20 m/s). (b) The sweep at stage 6 queries trees whose boxes are refit only at stage 8, so kinematic and dynamic targets that moved more than AABB_MARGIN (0.1 m; 20 m/s is 0.33 m per tick) are missed. (c) The sweep criterion uses the body's own motion, so a slow body hit by a fast kinematic body is never swept; the envelope's "kinematic bodies up to 20 m/s" has no mechanism and no test.
Evidence: derivation from the quoted lines; check script section J only tests boxes that start apart.
Fix: state the start-in-contact rule (ignore hits at t = 0 / use core shapes / require approach), sweep by relative motion, and say which boxes the sweep queries.

R4 MAJOR. MATH.md 10.2 against 10.4 "no overlap exceeds 20 mm"; ACCEPTANCE.md lines 620-627 (pass-through = overlap above 20 mm; start distance within one tick of travel).
Wrong: a body moving just under 0.5 r_min per tick is not swept, and the speculative margin is a fixed 20 mm, so the design fails its own test for bodies larger than about 8 cm.
Evidence: `python -I misc_check.py` [F]: cube half-extent 0.5 m at 14.9 m/s moves 248 mm < 250 mm, not swept; starting 21 mm from a wall it ends 227 mm inside; half-extent 0.25 m at 7.4 m/s ends 102 mm inside; 0.1 m at 2.9 m/s ends 27 mm inside.
Fix: make the speculative margin cover the tick's motion (velocity-scaled), or lower the sweep threshold to the margin, or restate the claim.

R5 MAJOR. MATH.md 5.3 (line 247) and ARCHITECTURE.md section 5 stages 1-4, against MATH.md 12 (line 606 "manifolds and their impulses are kept"), 13.1, NETCODE.md line 71, AT-09-03, AT-09-05.
Wrong: the pair set needs "at least one body dynamic and awake"; stage 2 writes the next manifold buffer from that pair list and stage 3 swaps. Manifolds of sleeping pairs are therefore dropped at the first tick asleep. Consequences as written: end events on sleep; islands cannot be "rebuilt from sections 4, 8 and 9"; waking happens at stage 4, after narrow-phase, so a woken island is solved for one tick without its internal and ground contacts and without warm-start impulses.
Evidence: the quoted lines; no document says sleeping manifolds are carried over.
Fix: specify carry-over of sleeping manifolds (and their place in the snapshot and hash), and when a wake adds pairs within the same tick.

R6 MAJOR. ACCEPTANCE.md AT-08-06 (lines 503-511), AT-08-07 (513-519), AT-13-07 (731-734) against MATH.md 9.6 and ACCEPTANCE section 1 ("h is the tick divided by the number of substeps").
Wrong: restitution samples the approach speed at the start of the TICK, but the tolerance uses the SUBSTEP. The spec'd engine fails the spec'd test. The check script's model has no substeps. The additive `g * 0.025 m` exceeds the expected value in a corner. AT-08-07's range (closing speed 0 to 20 m/s) includes impacts below RESTITUTION_SPEED (1 m/s), where e is ignored, and non-bullet pairs closing at up to 40 m/s (0.67 m per tick). AT-13-07's "impulse within 2% of m(1+e)v" cannot hold for low drops (g h_tick / v = 11.7% at 0.1 m).
Evidence: `python -I misc_check.py` [A]:
  substeps 1, no additive term: worst |error|/tolerance = 0.994; outside tolerance: 0 of 4000   (reproduces the script's 0.994)
  substeps 4, no additive term: worst 2.992; outside tolerance: 2969 of 4000
  substeps 4, with g*0.025 m: worst 2.254; outside tolerance: 534 of 4000
  corner e=0.2, H=0.5: expected 0.1962 J/kg; tolerance 0.2530 J/kg -> a ball that does not bounce at all passes: True
Fix: write the tolerance with the sampling interval that 9.6 really uses (or sample at the substep of first contact), make the additive term relative, restrict AT-08-07 to closing speeds above the threshold and to non-tunnelling sizes, derive AT-13-07's bound.

R7 MAJOR. NETCODE.md lines 45 and 59; ARCHITECTURE.md line 196; FFI.md line 118; DETERMINISM.md line 18.
Wrong: the changed-body set ("since the game last asked") is section 11 and the state hash runs over sections 2 to 11, while a read (`copy_changed_bodies`) clears it and "Reads do not count". Two peers with identical physics that poll at different times get different hashes.
Fix: take the set out of the hash, or make the clear an explicit command in the input stream, or define it per tick.

R8 MAJOR. ACCEPTANCE.md section 3 against ROADMAP G1.6 and ACCEPTANCE section 1 "Format"; NOTES.md row G1.6 "MET in form".
Wrong: most tests are not in the required format.
Evidence: `python -I coverage_check.py D:/dev/physics-engine`:
  AT blocks: 88
  without any negative check: 69 of 88 ; without 'Catches': 61 of 88 ; without the word 'Tolerance': 69 of 88 ; without the word 'ranges': 71 of 88
  KT-2 has negative check: False ; KT-3 has negative check: False
AT-08-10 supplies mutations for five phase-8 tests only.
Fix: add the missing fields, or report G1.6 as NOT MET with the count.

R9 MAJOR. MATH.md 3.3, lines 112-115.
Wrong: `P` is in principal axes and `w = R(q) R(q_p) (...)`, but the update is written `q <- q * (t e_i, 1)`, which turns the body about its BODY axis i. For any shape with q_p not identity (hulls, compounds) world angular momentum is not conserved. The check script's model has q_p = identity, and AT-03-04/05 do not require a rotated principal frame; energy is unaffected, so only the direction test with such a body would notice.
Evidence: `python -I rot_check.py` [1]:
  q_p = random rotation, as written: max |L_world - L0|/|L0| = 1.985e+00, direction drift 166.0451 deg
  q_p = random rotation, with q_p conjugation: 1.272e-14, 0.0000 deg
Fix: `q <- q * q_p * (t e_i, 1) * q_p^-1`; add bodies with q_p not identity to the script and to AT-03-04/05.

R10 MAJOR. MATH.md 8.7 (lines 420-457); DECISIONS.md D-014; ROADMAP G1.2 "criteria fixed in advance".
Wrong: not fixed. Each candidate's own parameters (contact hertz and damping, Baumgarte or split-impulse factor, XPBD compliance) are free and can be tuned after seeing results. The comparison is anchored on Soft Step (it sets the budget, passes the scene-9 hurdle by definition, wins ties). Soft Step's own default sits at 7.73 + 2 = 9.73 mm against the 10 mm hurdle, and "No hurdle is moved" then means BLOCKED. Scene 8 lists two variants under one "first measure"; scene 6 ranks a share where higher is better while others rank lower-is-better.
Fix: fix each candidate's parameters or the tuning procedure and budget now; state direction per measure; say what happens when the reference candidate fails a hurdle.

R11 MAJOR. ACCEPTANCE.md section 2 (KT-2, KT-3) and section 7 line 857; DECISIONS.md D-015.
Wrong: the text to be locked is not complete or self-contained.
- Only one of D-015's seven differences from D-002 is flagged in the file; the file never names D-015 (script: "ACCEPTANCE.md mentions D-015 anywhere: False").
- Section 7 says KT-2/KT-3 "also run with n, size and mass varied (n 12 to 18; size 0.3 to 0.8 m) under the same limits". Section 2 defines no such runs, so what an outside engine must pass is ambiguous. For AT-09-01 at the proposed defaults n = 18 gives 2*17*g/w^2 + 2 mm = 11.4 mm, over the 10 mm limit.
- "(G1) twice the default solver iterations or substeps": which one is not stated.
- KT-2 pass 1 does not say whether positions are read before or after the correction (0.866 mm of the 2.0 mm is rounding only if read after).
- KT-3 part A: circle centre, plane, direction and start phase of both targets are not given.
- Part B measures only the total force with parallel pulls; D-002 says the grab force never exceeds its maximum "cooperating and opposing". A per-grabber overshoot that cancels is invisible for outside engines.
- Grid item "allowed penetration 1 mm": no rule if an engine has no such setting.
Fix: complete the scene definitions, list all seven differences in section 2, and move the varied runs into section 2 or delete the sentence.

R12 MINOR. MATH.md 8.3, 11.1; ACCEPTANCE.md AT-12-02, AT-09-04; STATUS.md.
Wrong: the rest-depth formula is applied to contacts only. Joints at 60 Hz sag by the same formula: the top joint of a 10-chain with a 100x end body carries 109 m g; with k = 2/m that is 218 g / (2 pi 60)^2 = 15.0 mm (more with lever arms) against AT-12-02's 20 mm. KT-3 part D at defaults is 2.25 + 2 = 4.25 mm of 5 mm before any dynamics.
Fix: add joint rows to the 8.3 table and to "least sure".

R13 MINOR (design risk, derivation only). MATH.md 8.4 "anchors stored in each body's frame".
For a rolling sphere the body-fixed anchor rotates away: separation error r (1 - cos(w h k)) after k substeps. r = 0.1 m at 3 m/s: 0.78, 3.1, 7.0, 12.4 mm over four substeps; the row reads a gap and carries no load, so the ball free-falls up to about 1.7 mm and 0.16 m/s per tick. AT-08-01/02 ranges reach 143 to 214 rad/s (0.6 to 0.9 rad per substep). Box2D has the same construction; the risk should be stated and a rule for round shapes considered.

R14 MINOR. MATH.md 3.3 lines 151-156, 4.6; ACCEPTANCE.md AT-03-06.
Wrong: "three equal moments take a shorter path with the same result" and "(w h)^2/12" hold only for spin about axis 3. The five-turn rule is anisotropic for a sphere, so "the physics does not depend on which [axes]" (4.6) is false at second order. AT-03-06's "catches a first-order update presented as exact" is false: that update turns the same angle.
Evidence: `python -I rot_check.py` [2],[3], |w| = 20, h = 1/60: five-turn short by 0.2305% (axis 1), 0.9108% (axis 3), 0.1521% along (1,1,1); five-turn vs single turn differ by 2.268e-03 rad per step; first-order+normalize error 5.2501% at 50 rad/s vs tolerance 6.9444% -> passes: True.

R15 MINOR. D:\dev\physics-engine\docs\spec\check_spec_math.py; phase-01 NOTES.md "42 checks".
- Line 183: `check("first-order + normalize gives 2 atan(theta/2) per step", True)` is a hard-coded pass counted among the 42.
- Line 134 under "[independent]" compares two closed forms (algebra), no integration.
- MATH 9.8 tipping is labelled "DERIVED, check script E"; section E only prints the rule.
- MATH 8.3's cube cases cite section G, which is a 1-D row with relabelled arithmetic (the 4/m and 8/m per-corner k is not computed anywhere).
- Section J prints min(0, gap) as "smallest gap reached" and never starts in contact (R3).
- Loose quotes: MATH 3.1 "to 4e-12" (output 5.0e-13 and 3.3e-12); 3.3 "up to 2%" (2.18% and 2.58%).

R16 MINOR. ACCEPTANCE.md AT-10-02, AT-10-06, envelope lines 615-618; BRIEF section 9.
AT-10-02 "the oracle's amount" is undefined. AT-10-06's heavy body at up to 50 m/s is not a bullet and can pass through the light body, making "0 pass-throughs" trivially true. MATH 10.4's "bullet against a dynamic body moving up to 5 m/s" is missing from the ACCEPTANCE envelope. No test for the kinematic 20 m/s claim. BRIEF's "yanked by a grab" next to a thin wall has no test (AT-13-03's wall is 0.2 m thick; AT-12-05 is a joint).

R17 MINOR. ACCEPTANCE.md section 1 "Overlap checker", AT-06-01, AT-06-05, section 7 line 862.
The checker "returns the overlap depth (0 when apart)" but AT-06-01/05 need separation and closest points. Brute-force SAT is not a distance oracle when the closest features are vertex-vertex or vertex-edge. Sphere or capsule against a hull has no closed form. Section 7 says the checker "shares no algorithm with the engine's narrow-phase"; both are SAT. AT-07-02's expected value for sphere and capsule is the same engine on a flat box.

R18 MINOR. ACCEPTANCE.md AT-03-01.
At fine steps the rounding tolerance exceeds the effect it must resolve, so "catches explicit Euler" fails there. `misc_check.py` [D]: h = 1/960, t = 4 s: tolerance 0.1465 m; g h t / 2 = 0.0417 m (explicit Euler differs by 0.083 m).

R19 MINOR. MATH.md 9.1-9.2 "the physics does not depend on which basis is picked".
Two scalar tangent rows with different k_t solved one after the other are basis-dependent before the clamp, and stored tangent impulses change meaning when the basis switches at |n.x| = 0.577. Use a 2x2 solve or store the tangent impulse as a world vector, or soften the claim.

R20 MINOR. ACCEPTANCE.md AT-04-04, AT-08-11 against BRIEF section 9 "push each limit" and ARCHITECTURE.md section 8.
Only bodies, pairs and manifolds are tested. Shapes, joints, assets and the creation limits (64 hull vertices, 2^24) have no test.

R21 MINOR. Cross-document inconsistencies.
- All spec files cite "D-005" for Path A/B being open; it is recorded in D-001 (DECISIONS.md lines 187-195) and D-006.
- BENCHMARKS.md line 67 "cannot roll back even one tick" against BRIEF_CHANGES BC-02 "at most one tick" (2 x 8 = 16 ms < 16.7).
- ARCHITECTURE.md line 274 "a helper that does exactly this" against FFI.md line 116 "plus 50%".
- Manifold fields differ: NETCODE section 9 stores "approach speed at tick start"; ARCHITECTURE 4.1 does not list it.
- NETCODE line 29 "same layout signature" is undefined (does `reserve` change it?).
- Licenses for criterion, cargo-fuzz and cbindgen are not listed (BRIEF section 11).
- P01-brief.patch labels the position both "[PROPOSED]" and "accepted".

R22 MINOR. D:\dev\physics-engine\docs\phases\phase-01\NOTES.md and D:\dev\physics-engine\docs\STATUS.md.
Unfilled placeholders at review time: REVIEW_LINE, REVIEW_SECTION, REVIEW_STATUS, FINAL_GATE_OUTPUT, SCRIPT_RERUN_NOTE, REVIEW_STATUS_LINE. Rows G1.2 and G1.6 say MET (see R10, R8). The final gate check output is not yet shown.

================ CHECKED AND FOUND CORRECT ================
- Re-ran the project script: `python -I docs/spec/check_spec_math.py` exit 0, output identical to docs/phases/phase-01/check_spec_math.out.txt; every number quoted from it in the seven documents matches (two loose quotes in R15).
- Free-fall recurrence and gap g h t/2 (my simulation: worst 6.8e-10 m; 0.08175 and 0.02044).
- Capsule inertia (my slice integration: worst 3.85e-10); signed-tetrahedron covariance (hand: Dirichlet integrals 1/60, 1/120).
- Soft coefficients equal the implicit spring-damper; rest depth F k/w^2 also with the relax pass (my 1-D run: 2.2761 mm = slop + g/w^2 at 30 Hz); cube cases N g/w^2 and 2 N g/w^2 by hand; table values 0.28 / 4.14 / 7.73 / 2.25 mm.
- Sliding sphere, rolling incline, rolling resistance, head-on formulas and energy loss, friction cone 1.414 and 29% (hand).
- Flip period: closed form against my own RK4: 6.8591 s and 10.0519 s, plus three random bodies to five digits.
- Catto one-Newton-step energy loss: my implementation gives -30.2982% (60 Hz) and -9.1467% (240 Hz), as claimed.
- Splitting rule with q_p = identity: world L conserved to 8e-15, energy bounded; signs and the "exact flow of a Hamiltonian in P_i" argument hold. Its sources are honestly marked UNVERIFIED.
- Quaternion convention (2.3); Unity mirror-Z rule and axial-vector rule (my matrix check: 0.0e+00 over 1,000 cases); Unreal swap rule by hand (it is marked UNVERIFIED in FFI.md).
- Bounce tolerance derivation is valid when h is the tick (R6 is about substeps).
- Coverage: 116 gate items in ROADMAP.md, none missing from ACCEPTANCE.md; P01..P24 all in section 8.
- Five VERIFIED claims opened on the web, all confirmed: Box2D `b2MakeSoft` (src/solver.h); Box2D types.c defaults (contactSpeed 3, contactHertz 30, contactDampingRatio 10, restitutionThreshold 1, sleepThreshold 0.05); Jolt PhysicsSettings.h (speculative distance 0.02, 10 velocity and 2 position steps); Unity combine priority Maximum > Multiply > Minimum > Average; Rapier 0.36.1 default 4 solver iterations.
- P01-brief.patch: `git apply --check` exit 0; 52 insertions, 16 deletions; header matches the diff block by block. Applied to scratch copies outside the project: hashes 758ad815...6a57 (all blocks) and 793041e5...db49 (without block 1) match the header; project BRIEF.md still f1adf336...
- Housekeeping diffs (CHAT_HANDOFF, RESEARCH, phase-00 NOTES, P00 patch header, DECISIONS D-008..D-016): consistent with each other; scope/solver/architecture changes are now recorded as D-010 to D-013, all "not yet approved".
- User instructions: each of the seven documents has an "Under Path B" section; nothing claims Clippy or Rust ran; BENCHMARKS.md has no result (all NOT RUN); no .rs or Cargo.toml exists in the repository.
- DETERMINISM.md covers integer overflow, usize width, byte order, debug_assert and sort ties. Refuse-the-step and "no EPA" are defensible as specified (residual risks: a host that ignores the error freezes; SAT cost for 64-vertex hull pairs).

================ COULD NOT CHECK ================
- Anything needing Rust, Clippy or an engine: none exists on this PC.
- `gate.py check`: NOT RUN. Its code writes log files into docs/phases/phase-01/logs/, and I was told to create no project files.
- KT-2 and KT-3 parts A, B and D were not simulated. R1 and R2 come from my own models, not from Rapier, Box3D or Jolt; real engines may differ (for example built-in joint damping).
- The splitting-rule papers and Landau-Lifshitz were not opened; the formulas were checked numerically instead.
- Unity and Unreal behaviour in the editors.
- The links and Phase 0 facts quoted in P01-brief.patch were only compared with COMPARISON.md, not reopened.
- VERIFIED labels other than the five above.
- How the splitting rule, soft contacts at 30 Hz and the TOI scheme behave inside a real solver.

Least sure: R2 (instability of the K^-1-weighted clamp) rests on my reading of MATH 11.5 as three rows solved with the 3x3 matrix; R13's consequence size is an estimate.
```
