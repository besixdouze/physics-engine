#!/usr/bin/env python3
"""Document checks for the Phase 1 fix runs (review files P01-fresh-context-REVIEW.md, groups R1 to R22, and
P01-fresh-context-REVIEW-2.md, groups N1 to N11 and NOTES, added in fix run 2; groups O1 to O3 and NOTES3, added in
fix run 3 for the open points O-1 to O-3 of fix run 2's NOTES.md; groups D21, O4, O1P, NEAR, PROV, PLAIN, MARKS4 and
NOTES4, added in fix run 4 for the user's decisions of 2026-12-04, D-021).

NOT engine code. Plain Python, standard library only. It reads the spec documents and tests
statements about their TEXT (is a field there, is a number the same in two files). It cannot
tell whether a sentence is true.
Run:  python -I docs/phases/phase-01/check_spec_docs.py            (every check)
      python -I docs/phases/phase-01/check_spec_docs.py R8 R11     (only those findings)
Exit code 1 if any check fails.
"""
import io
import math
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
FAILS = []


def read(rel):
    return io.open(os.path.join(ROOT, rel), encoding="utf-8").read()


def check(name, ok, detail=""):
    if not ok:
        FAILS.append(name)
    print(f"    {'ok  ' if ok else 'FAIL'} {name}{(': ' + detail) if detail else ''}")


def at_rev(rel, rev="fe78bcd"):
    """A file as it was at a git revision. fe78bcd is the commit that review 2 read (the end of the first fix run)."""
    import subprocess
    return subprocess.run(["git", "-C", ROOT, "show", rev + ":" + rel], capture_output=True, check=True).stdout.decode("utf-8")


def field(block, name):
    """One labeled line of a test ("- Tolerance: ...") with its continuation lines, as one flat string."""
    m = re.search(r"^- " + re.escape(name) + r":.*?(?=^- |\Z)", block, re.M | re.S)
    return flat(m.group(0)) if m else ""


def between(text, start, end):
    i = text.index(start)
    return text[i:text.index(end, i + len(start))]


def at_blocks(acc):
    sec3 = between(acc, "## 3. Tests by phase", "## 4. Gate items that are not automated tests")
    blocks = re.split(r"\n(?=\*\*AT-\d\d-\d\d)", sec3)[1:]
    # a block ends at the next phase heading, so a heading's number is not counted as the test's
    return [(re.match(r"\*\*(AT-\d\d-\d\d)", b).group(1), b.split("\n### ")[0]) for b in blocks]


REV2 = "136140d"     # the end of fix run 2: the text that fix run 3 started from
REV3 = "8453f1b"     # the end of fix run 3: the text that fix run 4 started from

FIELDS = ("Setup", "Step and platforms", "Ranges", "Expected", "Tolerance", "Catches", "Negative check")


def r1():
    acc = read("docs/spec/ACCEPTANCE.md")
    kt3 = between(acc, "### KT-3.", "## 3. Tests by phase")
    check("KT-3 defines carry anchors for parts B and C", "Carry anchors" in kt3 and "n = 1: the centre (0, 0, 0)" in kt3)
    check("part B and part C use them", "at the carry anchors" in kt3)
    check("KT-3 says where the model evidence is", "check script, section O" in kt3 or "check\n  script, section O" in kt3)


def r8():
    acc = read("docs/spec/ACCEPTANCE.md")
    blocks = at_blocks(acc)
    print(f"    tests in section 3: {len(blocks)}")
    for field in FIELDS:
        missing = [tid for tid, b in blocks if not re.search(r"^- " + re.escape(field) + r":", b, re.M)]
        check(f"every test has a '{field}:' line", not missing,
              f"{len(missing)} of {len(blocks)} without it" + (": " + " ".join(missing[:12]) + (" ..." if len(missing) > 12 else "") if missing else ""))
    for kt in ("KT-2", "KT-3"):
        body = between(acc, f"### {kt}.", "\n### KT-3." if kt == "KT-2" else "## 3. Tests by phase")
        check(f"{kt} says what it catches and has a negative check", "**Catches" in body and "**Negative check" in body)


def flat(text):
    """Text with every run of white space as one blank, so a phrase is found across a line break."""
    return re.sub(r"\s+", " ", text)


def r2():
    math_ = read("docs/spec/MATH.md")
    grab = flat(between(math_, "**11.5 Limits, motors, breaking, grab.**", "**11.6 Pendulum oracle**"))
    check("MATH 11.5 no longer clamps an accumulated impulse 'as a vector' with no direction given",
          "accumulated impulse is clamped as a vector" not in grab)
    check("MATH 11.5 gives the direction of the limited grab force (along rhs, the spring-damper force)",
          "rhs / |rhs|" in grab and "along `rhs`" in grab)
    check("MATH 11.5 says the grab row takes no part in the relax pass", "no part in the relax pass" in grab)
    check("MATH 11.1 names the grab joint as the exception to 'soft, then relaxed'", "except the grab joint" in flat(between(math_, "**11.1 General.**", "**11.2 Ball-socket.**")))
    kt3 = flat(between(read("docs/spec/ACCEPTANCE.md"), "### KT-3.", "## 3. Tests by phase"))
    check("KT-3 says what counts as a grabber on an outside engine", "What counts as a grabber on an outside engine" in kt3)
    check("KT-3 says force code written by the tester is not a grabber", "is not a grabber" in kt3)


def r6():
    acc = read("docs/spec/ACCEPTANCE.md")
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    check("section 1 defines h_tick next to h", "`h_tick` is the tick itself" in flat(between(acc, "## 1. Rules for every test", "## 2. The two kill tests")))
    check("AT-08-06's tolerance is written with the tick, not the substep", "1.5 g h_tick sqrt(2 g H)" in tests["AT-08-06"])
    check("AT-08-06 no longer adds 'g * 0.025 m'", "g * 0.025 m" not in tests["AT-08-06"] and "g * LINEAR_SLOP" in tests["AT-08-06"])
    check("AT-08-06 has 'no bounce at all' as a negative check", "does not bounce" in tests["AT-08-06"])
    check("AT-08-07 keeps the closing speed above the restitution threshold", "closing speed at least 2 m/s" in tests["AT-08-07"])
    check("AT-08-07 keeps each sphere's travel per tick under 0.4 r", "0.4 r" in tests["AT-08-07"])
    check("AT-13-07's impulse bound is derived", "2% + `2 m g h_tick`" in tests["AT-13-07"])
    check("MATH 9.6 says the tolerance is in ticks", "h_tick" in between(read("docs/spec/MATH.md"), "**9.6 Restitution.**", "**9.7 Two bodies head-on**"))


def r9():
    math_ = read("docs/spec/MATH.md")
    rot = flat(between(math_, "**3.3 Free rotation", "**3.4 The flip interval"))
    tests = {k: flat(v) for k, v in at_blocks(read("docs/spec/ACCEPTANCE.md"))}
    check("MATH 3.3 turns the body about its principal axis: q * q_p * (t e_i, 1) * q_p^-1", "q * q_p * (t e_i, 1) * q_p^-1" in rot)
    check("AT-03-04 uses bodies whose principal axes are tilted against the body frame", "`q_p` is not the identity" in tests["AT-03-04"])
    check("AT-03-05's negative check includes the first text's update", "tilted principal axes" in tests["AT-03-05"])


def r14():
    math_ = read("docs/spec/MATH.md")
    rot = flat(between(math_, "**3.3 Free rotation", "**3.4 The flip interval"))
    tests = {k: flat(v) for k, v in at_blocks(read("docs/spec/ACCEPTANCE.md"))}
    check("MATH 3.3 no longer says equal moments 'take a shorter path with the same result'", "shorter path with the same result" not in rot)
    check("MATH 3.3 gives the rule for three equal moments (one rational turn about w)", "Three equal moments" in rot and "one rational turn about `w`" in rot)
    check("MATH 4.6 no longer says the physics does not depend on the axes chosen", "and the physics does not depend on which" not in flat(between(math_, "**4.6 Limits.**", "## 5. Broad-phase")))
    check("AT-03-06 no longer claims to catch a first-order update", "a first-order update presented as exact" not in tests["AT-03-06"] and "does **not** catch a first-order update" in tests["AT-03-06"])
    check("AT-03-06 checks the quaternion's length", "length within 1e-6" in tests["AT-03-06"])


def r11():
    acc = read("docs/spec/ACCEPTANCE.md")
    sec2 = flat(between(acc, "## 2. The two kill tests", "## 3. Tests by phase"))
    kt2 = flat(between(acc, "### KT-2.", "### KT-3."))
    kt3 = flat(between(acc, "### KT-3.", "## 3. Tests by phase"))
    check("section 2 names D-015", "D-015" in sec2)
    diffs = re.findall(r"\bDiff-(\d+)\b", between(acc, "**Where this section differs from D-002", "### KT-2."))  if "**Where this section differs from D-002" in acc else []
    check("section 2 lists every difference from D-002 (at least the seven of D-015)", len(set(diffs)) >= 7, f"{len(set(diffs))} listed")
    check("the kill tests are the fixed scenes only: section 7 no longer adds 'n 12 to 18' runs to KT-2 and KT-3", "n 12 to 18" not in acc)
    check("section 2 says the kill tests have no varied runs", "no varied runs" in sec2)
    at0901 = dict(at_blocks(acc))["AT-09-01"]
    check("AT-09-01's varied runs are defined in the test and do not go above 15 boxes", "n 8 to 15" in flat(at0901))
    check("KT-2 grid says which solver setting is multiplied", "every solver count" in kt2)
    check("KT-2 says when a centre is read", "after that tick's correction" in kt2)
    check("KT-3 part A defines both target paths by formulas", "p1(k)" in kt3 and "p2(k)" in kt3)
    check("KT-3 part B has an opposing case that an outside measurement can see", "Opposing case" in kt3 and "is removed" in kt3)
    check("the grids say what happens when an engine lacks a setting", "has no such setting" in kt3)


def r3():
    math_ = read("docs/spec/MATH.md")
    arch = read("docs/spec/ARCHITECTURE.md")
    acc = read("docs/spec/ACCEPTANCE.md")
    script = read("docs/spec/check_spec_math.py")
    cc = flat(between(math_, "## 10. Continuous collision", "## 11. Joints"))
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    check("(a) MATH 10 has a rule for a pair already in contact at the start of the tick", "already in contact at the start of the tick" in cc)
    check("(a) MATH section 1 names the overlap the sweep allows such a pair (TOI_ALLOWED_OVERLAP)", "| `TOI_ALLOWED_OVERLAP` |" in math_)
    check("(a) the check script models bodies that start in contact", "start in contact" in script)
    check("(a) a test fails if a swept body in contact stops moving (AT-10-09)", "AT-10-09" in tests and "in contact" in tests.get("AT-10-09", ""))
    check("(b) MATH 10 says which boxes the sweep queries", "boxes the sweep queries" in cc)
    stage6 = [l for l in arch.splitlines() if l.startswith("| 6 |")]
    check("(b) ARCHITECTURE stage 6 refits boxes before the sweep", bool(stage6) and "refit" in stage6[0].lower(), stage6[0][:60] if stage6 else "no stage 6 row")
    check("(c) MATH 10 gives a mechanism for a moving kinematic body (its travel is added to the pair margin)", "reach_K" in cc)
    check("(c) MATH 5.3 puts those pairs in the pair set", "motion box" in flat(between(math_, "## 5. Broad-phase", "## 6. Narrow-phase")))
    check("(c) a test covers a kinematic body at up to 20 m/s (AT-10-08)", "AT-10-08" in tests and "kinematic" in tests.get("AT-10-08", "") and "20 m/s" in tests.get("AT-10-08", ""))
    check("(c) the check script models the kinematic case", "kinematic plate" in script)


def r4():
    math_ = read("docs/spec/MATH.md")
    acc = read("docs/spec/ACCEPTANCE.md")
    script = read("docs/spec/check_spec_math.py")
    cc = flat(between(math_, "## 10. Continuous collision", "## 11. Joints"))
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    check("the sweep threshold alone is no longer `> 0.5 r_min`", "`|x1 - x0| + angle(q0, q1) r_max > 0.5 r_min`" not in cc)
    check("the sweep threshold is min(SPECULATIVE_MARGIN, 0.5 r_min)", "min(SPECULATIVE_MARGIN, 0.5 r_min)" in cc)
    check("MATH 10 says how the 20 mm of the envelope is delivered, case by case", "How the claim is delivered" in cc)
    check("the check script reproduces the review's three cubes (227, 102 and 27 mm)", "review finding R4" in script)
    check("AT-10-01 has a negative check for the band between the margin and 0.5 r_min", "227 mm" in tests["AT-10-01"])


def r5():
    math_ = read("docs/spec/MATH.md")
    arch = read("docs/spec/ARCHITECTURE.md")
    net = read("docs/spec/NETCODE.md")
    tests = {k: flat(v) for k, v in at_blocks(read("docs/spec/ACCEPTANCE.md"))}
    sleep = flat(between(math_, "## 12. Islands and sleeping", "## 13. Events and impact strength"))
    broad = flat(between(math_, "## 5. Broad-phase", "## 6. Narrow-phase"))
    check("MATH 12 says the manifolds of sleeping pairs are carried over", "carried over" in sleep)
    check("MATH 5.3 says what happens to a pair that leaves the pair set because it sleeps", "carried over" in broad)
    stage2 = [l for l in arch.splitlines() if l.startswith("| 2 |")]
    check("ARCHITECTURE stage 2 carries them into the next buffer", bool(stage2) and "carr" in stage2[0])
    check("MATH 12 says what a wake inside a tick solves with", "adds no pairs" in sleep)
    row9 = [l for l in net.splitlines() if l.startswith("| 9 |")]
    check("NETCODE section 3 says sleeping pairs' manifolds are in the snapshot and the hash", bool(row9) and "sleep" in row9[0])
    check("AT-09-03 fails if a woken stack has no contacts in its first tick", "0.02 m/s" in tests["AT-09-03"] and "end event" in tests["AT-09-03"])


def r7():
    net = read("docs/spec/NETCODE.md")
    det = read("docs/spec/DETERMINISM.md")
    tests = {k: flat(v) for k, v in at_blocks(read("docs/spec/ACCEPTANCE.md"))}
    table = between(net, "## 3. Exactly what a snapshot contains", "What BRIEF section 6 lists")
    check("the changed-body set is no longer a section of the hashed state", "| Changed-body set |" not in table)
    check("the hash is said to run over sections 2 to 10", "sections 2 to 10" in flat(table) and "2 to 11" not in net)
    check("NETCODE says the changed-body set is not state, and what it is after a restore", "is not state" in flat(net) and "after a restore" in flat(net).lower())
    check("DETERMINISM names the read that clears a list", "copy_changed_bodies" in det)
    check("a test compares the hashes of a run that reads the list with one that never does (AT-14-04)", "never reads it" in tests["AT-14-04"])


def r10():
    math_ = read("docs/spec/MATH.md")
    plan = flat(between(math_, "**8.7 The solver comparison plan", "## 9. Friction, restitution, materials"))
    dec = read("docs/DECISIONS.md")
    d014 = flat(between(dec, "### D-014:", "### D-015:"))
    check("8.7 fixes each candidate's own settings: a table with one tuned setting and its values", "The tuned setting" in plan)
    check("8.7 says nothing else may change after a prototype has produced a number", "Nothing else may be changed" in plan)
    check("the cost budget is an absolute time, not Soft Step's own time", "Soft Step at 4 substeps sets the budget" not in plan and "4 ms" in plan)
    check("8.7 states the direction of every ranked measure", "lower is better" in plan)
    check("scene 6 is ranked on a lower-is-better measure", "share of cases outside the tolerance" in plan)
    check("scene 8 has one ranked measure", "reported, not ranked" in plan)
    check("the tie rule no longer gives Soft Step a 10% margin", "within 10% of the best, Soft Step is chosen" not in plan)
    check("8.7 says what happens when Soft Step itself fails a hurdle", "Soft Step included" in plan)
    check("D-014 is updated, marked unreviewed (fix run), and still not approved", "unreviewed (fix run)" in d014 and "Approved by user: not yet" in d014 and "4 ms" in d014)


def r12():
    math_ = read("docs/spec/MATH.md")
    script = read("docs/spec/check_spec_math.py")
    rest = flat(between(math_, "**8.3 How deep a soft contact rests.**", "**8.4 The contact row.**"))
    check("MATH 8.3's table has joint rows", "joint of a 10-body chain" in rest)
    check("MATH 8.3 says what that leaves of AT-12-02's 20 mm and of KT-3 part D's 5 mm", "AT-12-02" in rest and "4.25 mm" in rest)
    check("MATH 18 lists the sag of joints among the least sure points", "joints sag" in flat(math_[math_.index("## 18. What I am least sure about"):]))
    check("the check script computes it and runs a chain model", "review finding R12" in script)


def r13():
    math_ = read("docs/spec/MATH.md")
    script = read("docs/spec/check_spec_math.py")
    row = flat(between(math_, "**8.4 The contact row.**", "**8.5 Order of one tick's solve**"))
    check("MATH 8.4 has an anchor rule for round shapes", "Round shapes" in row and "radius" in row)
    check("MATH 8.4 states the risk the rule removes, with the numbers", "12.2 mm" in row)
    check("the check script reproduces those numbers", "review finding R13" in script)


def r15():
    math_ = read("docs/spec/MATH.md")
    script = read("docs/spec/check_spec_math.py")
    tests = {k: flat(v) for k, v in at_blocks(read("docs/spec/ACCEPTANCE.md"))}
    hard = re.findall(r"check\([^\n]*,\s*True\s*\)", script)
    check("the check script has no hard-coded pass", not hard, f"{len(hard)} found")
    check("section A's gap check uses the stepped result, not two closed forms", "(exact - y)" in script and "(exact - closed)" not in script)
    check("section E tests the tipping rule instead of printing it", "tip_time" in script)
    check("section G computes the per-corner k of MATH 8.3 from the formula of 8.1", "k_corner" in script)
    check("MATH 3.1 no longer quotes 'to 4e-12'", "to 4e-12" not in math_)
    check("MATH 3.3 no longer quotes 'up to 2% at 60 rad/s'", "up to 2% at 60 rad/s" not in math_)
    check("AT-08-03 draws its tipping cases where a correct box can pass", "pivot equation" in tests["AT-08-03"])


def r16():
    acc = read("docs/spec/ACCEPTANCE.md")
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    p10 = flat(between(acc, "### Phase 10. Continuous collision", "**AT-10-01."))
    check("AT-10-02 no longer says 'the oracle's amount'", "the oracle's amount" not in tests["AT-10-02"])
    check("AT-10-02 gives the momentum formula", "m1 m2 (1 + e)" in tests["AT-10-02"])
    check("AT-10-02 lets the box move (-5 to 5 m/s along the line)", "from -5 to 5 m/s" in tests["AT-10-02"])
    check("AT-10-06's heavy body is a bullet", "bullet" in tests["AT-10-06"])
    check("AT-10-06 requires that the hit happens (a twin run without the wall)", "twin run without the wall" in tests["AT-10-06"])
    check("AT-10-06 also keeps the heavy body from passing the resting one", "never passes the resting body's centre" in tests["AT-10-06"])
    check("the Phase 10 envelope has the bullet line of MATH 10.4", "a bullet against a dynamic body moving up to 5 m/s" in p10)
    check("AT-10-04 also reads the limits of AT-10-02 and AT-10-08", "AT-10-02" in tests["AT-10-04"] and "AT-10-08" in tests["AT-10-04"])
    check("a kinematic test at up to 20 m/s exists (AT-10-08)", "AT-10-08" in tests and "20 m/s" in tests["AT-10-08"])
    grab = [k for k, v in tests.items() if "thin" in v and "wall" in v and "grab" in v.split("- Setup:")[1].split("- Step and platforms:")[0]]
    check("a test yanks a body with a grab next to a thin wall", bool(grab), " ".join(grab))
    script = read("docs/spec/check_spec_math.py")
    check("the check script counts how often AT-10-06's first text never makes the hit", "at1006_first_text" in script)


def r17():
    acc = read("docs/spec/ACCEPTANCE.md")
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    sec1 = flat(between(acc, "## 1. Rules for every test", "## 2. The two kill tests"))
    sec7 = flat(between(acc, "## 7. Tests that special casing could pass", "## 8. Every item in PROBLEMS.md"))
    check("section 1 defines a distance oracle", "- **Distance oracle**" in between(acc, "## 1. Rules for every test", "## 2. The two kill tests"))
    check("it covers vertex against face and edge against edge", "vertex" in sec1 and "edge of one to every edge of the other" in sec1)
    check("it covers a sphere or capsule against a hull", "segment to every face" in sec1)
    check("AT-06-01 takes separation from the distance oracle", "distance oracle" in tests["AT-06-01"])
    check("AT-06-05 takes closest points and first touch from the distance oracle",
          "distance oracle" in tests["AT-06-05"] and "bisection on the overlap checker" not in tests["AT-06-05"])
    check("section 7 no longer says the checker shares no algorithm with the engine", "shares no algorithm" not in sec7)
    exp = tests["AT-07-02"].split("- Expected:")[1].split("- Tolerance:")[0]
    check("AT-07-02's expected value for the sphere and the capsule is a formula", "v0" in exp and "sphere" in exp and "capsule" in exp and "constant" in exp)
    script = read("docs/spec/check_spec_math.py")
    check("the check script builds the distance oracle and tests it another way", "def section_q" in script and "alternating" in script)


def r18():
    acc = read("docs/spec/ACCEPTANCE.md")
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    t = tests["AT-03-01"]
    check("AT-03-01 says in which cases explicit Euler can be told apart", "resolving" in t)
    check("AT-03-01 compares after every tick, not only at the end", "after every tick" in t)
    check("AT-03-01 requires resolving cases at every tick rate", "at least 100 resolving cases at every tick rate" in t)
    script = read("docs/spec/check_spec_math.py")
    check("the check script models AT-03-01's rounding bound", "def at0301_tol" in script)


def r20():
    acc = read("docs/spec/ACCEPTANCE.md")
    tests = {k: flat(v) for k, v in at_blocks(acc)}
    def has(words):
        return [k for k, v in tests.items() if "CapacityExceeded" in v + "" and all(w in v for w in words)]
    for label, words in (("shapes", ["shape capacity"]), ("joints", ["joint capacity"]), ("assets", ["asset capacity"])):
        found = has(words)
        check(f"a capacity test covers {label}", bool(found), " ".join(found))
    hull = [k for k, v in tests.items() if "65 vertices" in v]
    check("a test builds a hull one vertex past the limit of 64", bool(hull), " ".join(hull))
    big = [k for k, v in tests.items() if "2^24" in v and "InvalidArgument" in v]
    check("a test asks for more than 2^24 bodies, shapes and mesh triangles", bool(big), " ".join(big))
    sec7 = flat(between(acc, "## 7. Tests that special casing could pass", "## 8. Every item in PROBLEMS.md"))
    check("section 7's capacity row names the new tests", "AT-07-05" in sec7 and "AT-12-06" in sec7)


def r19():
    math_ = read("docs/spec/MATH.md")
    s91 = flat(between(math_, "**9.1 Coulomb friction", "**9.2 Tangent basis"))
    s92 = flat(between(math_, "**9.2 Tangent basis", "**9.3 Static and kinetic"))
    check("MATH 9.1 solves the two tangents together (one 2x2 solve)", "2x2" in s91 and "K_t" in s91)
    check("MATH 9.1 no longer updates 'per tangent, then' clamps", "per tangent, then" not in s91)
    check("MATH 9.2 stores the tangent impulse as a world vector", "world vector" in s92)
    check("MATH 9.2 says what happened at the basis switch in the first text", "0.57735" in s92 and "first text" in s92)
    arch = flat(between(read("docs/spec/ARCHITECTURE.md"), "### 4.1 Arrays", "### 4.2"))
    net = flat(between(read("docs/spec/NETCODE.md"), "## 3. Exactly what a snapshot contains", "## 4."))
    check("ARCHITECTURE 4.1 and NETCODE 3 store the tangent impulse as a world vector", "tangent impulse as a world vector" in arch and "tangent impulse as a world vector" in net)
    script = read("docs/spec/check_spec_math.py")
    check("the check script compares the two solves in turned bases", "def friction_block" in script and "def friction_rows" in script)
    dec = read("docs/DECISIONS.md")
    d18 = dec[dec.index("### D-018"):] if "### D-018" in dec else ""
    check("the change is recorded as a decision that is not approved (D-018)", "unreviewed (fix run)" in d18.split("\n")[0] and "Approved by user: not yet." in d18)


def r21():
    for name in ("ACCEPTANCE", "ARCHITECTURE", "FFI", "MATH", "NETCODE"):
        lines = [l for l in read(f"docs/spec/{name}.md").split("\n") if re.search(r"Path A.*(not decided|still open|not settled)", l)]
        check(f"{name}.md cites D-001 for Path A or B being open, not D-005 alone",
              bool(lines) and all("D-001" in l for l in lines), f"{len(lines)} line(s)")
    bench = flat(read("docs/benchmarks/BENCHMARKS.md"))
    check("BENCHMARKS.md agrees with BC-02: at most one tick of rollback at 8 ms", "cannot roll back even one tick" not in bench and "at most one tick" in bench)
    arch_all = read("docs/spec/ARCHITECTURE.md")
    arch8 = flat(between(arch_all, "## 8. Capacity limits", "## 9. Rendering is separate"))
    check("ARCHITECTURE 8 describes the helper as FFI 6 does (plus 50%)", "does exactly this" not in arch8 and "plus 50%" in arch8)
    arch41 = flat(between(arch_all, "### 4.1 Arrays", "### 4.2"))
    net = read("docs/spec/NETCODE.md")
    check("ARCHITECTURE 4.1 lists the approach speed that NETCODE 3 stores per point", "approach speed at tick start" in arch41 and "approach speed at tick start" in net)
    check("NETCODE defines 'layout signature' and says what reserve does to it", "**Layout signature**" in net and "reserve" in flat(net.split("**Layout signature**")[1][:900]) if "**Layout signature**" in net else False)
    arch1 = flat(arch_all[:arch_all.index("### 1.1")])
    for tool in ("criterion", "cargo-fuzz", "cbindgen", "proptest"):
        check(f"ARCHITECTURE 1 gives the license of {tool}", bool(re.search(r"`" + re.escape(tool) + r"` \|[^|]*\| (MIT OR Apache-2.0|Apache-2.0 OR MIT|MPL-2.0) \|", arch1)))
    patch_ = read("docs/phases/phase-01/P01-brief.patch")
    added = [l for l in patch_.split("\n") if l.startswith("+") and "Position (DECISIONS.md D-001, accepted" in l]
    check("P01-brief.patch does not label the accepted position [PROPOSED]", len(added) == 1 and "[PROPOSED]" not in added[0])


def r22():
    names = ("REVIEW_LINE", "REVIEW_SECTION", "REVIEW_STATUS", "FINAL_GATE_OUTPUT", "SCRIPT_RERUN_NOTE", "REVIEW_STATUS_LINE")
    for rel in ("docs/phases/phase-01/NOTES.md", "docs/STATUS.md"):
        text = read(rel)
        left = [n for n in names if re.search(r"(?<![`A-Z_])" + n + r"(?![`A-Z_])", text)]
        check(f"{rel} has no unfilled placeholder", not left, " ".join(left))
    # Fix run 2 rewrote NOTES.md from the template, as CLAUDE.md asks at the end of every run. The checks below are about
    # the first fix run's report, so from fix run 2 on they read that report where it is kept: git revision fe78bcd,
    # the commit that review 2 read. The current NOTES.md has its own group, NOTES.
    notes = at_rev("docs/phases/phase-01/NOTES.md")
    rows = {m.group(1): m.group(0) for m in re.finditer(r"^\| (G1\.\d)[^\n]*", notes, re.M)}
    check("NOTES (first fix run, at fe78bcd) has a row for each gate item G1.1 to G1.7", all(f"G1.{i}" in rows for i in range(1, 8)), " ".join(sorted(rows)))
    check("NOTES shows the output of the final gate check of this run", "gate.py check --phase 1 --type fix" in notes and "FINAL GATE CHECK OF THE FIX RUN" in notes)
    # The notes template writes the run type as a list line ("- Run type:"), not as a heading. The first form of this
    # check looked for a heading, so it could never pass on a file that follows the template. Corrected in the last
    # step of the fix run. It fails while the file says it is half rewritten or has a finding that is not started.
    check("NOTES is the fix run's report, and complete", bool(re.search(r"^- Run type: \*\*fix\*\*", notes, re.M))
          and "is being rewritten as the fix run goes" not in notes and "| not started |" not in notes)
    check("NOTES has a filled row for each finding R1 to R22",
          all(re.search(r"^\| R%d(?: \(blocker\))? \| [^|\n]{40,}\| [^|\n]{20,}\|$" % i, notes, re.M) for i in range(1, 23)))


def n1():
    math_ = read("docs/spec/MATH.md")
    s91 = flat(between(math_, "**9.1 Coulomb friction", "**9.2 Tangent basis"))
    s92 = flat(between(math_, "**9.2 Tangent basis", "**9.3 Static and kinetic"))
    s93 = flat(between(math_, "**9.3 Static and kinetic", "**9.4"))
    check("MATH 9.1: at the limit a sliding point's impulse is against the slip", "j_t <- -L s / |s|" in s91 and "AGAINST THE SLIP" in s91)
    check("MATH 9.1 keeps the 2x2 solve inside the limit", "if |j*| <= L: j_t <- j*" in s91 and "j* = j_t - K_t^-1 s" in s91)
    check("MATH 9.1 no longer scales the solved vector for every point over the limit", "j_t <- j_t (mu j_n / |j_t|)" not in s91)
    check("MATH 9.1 says which direction when the slip is zero or tiny, and that nothing divides by a small number",
          "j_t <- L j* / |j*|" in s91 and "zero or tiny" in s91 and "No branch divides by a small number" in s91)
    # Fix run 3 (open point O-1; the user's decision D-020) changed 9.3: its sorting now keeps one flag per point. "Adds no
    # state" and "is not stored" were true of fix run 2's text, so the two checks that looked for those words read them
    # there (git revision 136140d, the end of fix run 2). What 9.1 and 9.3 say now is checked in group O1.
    math2 = at_rev("docs/spec/MATH.md", REV2)
    s91_2 = flat(between(math2, "**9.1 Coulomb friction", "**9.2 Tangent basis"))
    s93_2 = flat(between(math2, "**9.3 Static and kinetic", "**9.4"))
    slides = "the point slides = 9.3 sorted it as kinetic for this tick, AND |s| > STATIC_FRICTION_SPEED"
    check("MATH 9.1 defines 'the point slides' with a named constant (now and in fix run 2), and fix run 2's text added no state (136140d)",
          slides in s91 and slides in s91_2 and "no new state" in s91_2.lower())
    check("MATH 9.1 states the known limit of the rule and the open point O-1", "Known limit of branch 2" in s91 and "O-1" in s91)
    check("MATH 9.2 gives the warm-start rule with the limit", "applied as stored" in s92 and "The warm start and the limit" in s92)
    check("MATH 9.3 says its sorting is used by 9.1 (now and in fix run 2); fix run 2's text also said it is not stored (136140d)",
          "first half of \"the point slides\"" in s93 and "first half of \"the point slides\"" in s93_2 and "It is computed again each tick and is not stored." in s93_2)
    s87 = flat(between(math_, "**8.7 The solver comparison plan", "## 9. Friction"))
    check("MATH 8.7 no longer names 'the cone clamp' as the shared friction rule, and reports scene 5 checked again",
          "two-tangent friction with the cone clamp" not in s87 and "the friction rule of 9.1 to 9.3" in s87 and "Scene 5 checked again in fix run 2" in s87)
    script = read("docs/spec/check_spec_math.py")
    printed = [l for l in script.split("\n") if "print(" in l and "1.000 / 1.000 / 1.000" in l]
    check("the check script no longer prints '1.000 / 1.000 / 1.000' as a fixed string", not printed, f"{len(printed)} line(s)")
    check("the check script tests the basis WITH the limit, and has the friction models of section R",
          "WITH the limit" in script and "def friction_limit" in script and "def section_r" in script and "def exact_limit" in script)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   N1 reproduced in this script's own model", "ok   the rule of MATH 9.1 passes all 63 with AT-08-04's limits unchanged",
                 "ok   MATH 9.1 now: every one of these stay cases stays and every slide case has the right acceleration",
                 "ok   scene 5, sliding half of the hurdle: failed with the first rule, cleared with MATH 9.1",
                 "ok   with the limit the impulse is still the same world vector in every basis, in every branch",
                 "ok   O-1 reproduced", "ok   O-2 reproduced"):
        check(f"the saved script output has: {line[5:60]}...", line in out)
    acc = read("docs/spec/ACCEPTANCE.md")
    now, then = dict(at_blocks(acc)), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    # Fix run 3 changed 'Expected' and 'Tolerance' of AT-08-03 and 'Tolerance' of AT-08-01, on the user's decision
    # (D-020). "Word for word what review 2 read" is a statement about fix run 2, so for those three fields it is checked
    # on fix run 2's text (136140d). Groups O1 and O2 check the fields as they are now.
    end2 = dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md", REV2)))
    for tid in ("AT-08-04", "AT-08-03", "AT-08-01"):
        for name in ("Ranges", "Expected", "Tolerance"):
            later = (tid, name) in (("AT-08-03", "Expected"), ("AT-08-03", "Tolerance"), ("AT-08-01", "Tolerance"))
            check(f"{tid}: '{name}' is word for word what review 2 read" + (" (fix run 2's text, 136140d; changed in fix run 3)" if later else ""),
                  field((end2 if later else now)[tid], name) == field(then[tid], name) != "")
    check("AT-08-04 has a negative check for the rule that scales the solved vector", "scales the solved vector to the limit" in field(now["AT-08-04"], "Negative check"))
    check("AT-08-10 has the mutation 'branch 3 in place of branch 2'", "branch 3 of `MATH.md` 9.1 used in place of branch 2" in flat(now["AT-08-10"]))
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    acc2 = at_rev("docs/spec/ACCEPTANCE.md", REV2)
    sec10_2 = flat(acc2[acc2.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10 listed O-1 and O-2 as open in fix run 2 (136140d), and items 13 to 15 are still theirs and the rule's known limit's",
          "13. **O-1, open" in sec10_2 and "14. **O-2, open" in sec10_2 and "13. **O-1" in sec10 and "14. **O-2" in sec10 and "15. **Friction at the limit" in sec10)
    dec = read("docs/DECISIONS.md")
    d18 = between(dec, "### D-018", "### D-019")
    check("D-018 is rewritten, marked, and still not approved",
          "unreviewed (fix run 2)" in d18.split("\n")[0] and "Against the slip" in flat(d18) and "Approved by user: not yet." in d18)
    check("D-018 records the options at the limit, the review's (b) with its model result, and O-1", "The user chose (a)" in flat(d18) and "(b), modelled in this run" in flat(d18) and "O-1" in d18)
    d19 = between(dec, "### D-019", "### D-020")
    check("D-019 records the user's decision on N1 with its date and in the user's words",
          "2026-12-03" in d19.split("\n")[0] and "AGAINST the slip velocity" in flat(d19) and "Approved by user: yes, 2026-12-03" in flat(d19))


def n2():
    acc = read("docs/spec/ACCEPTANCE.md")
    now, then = dict(at_blocks(acc)), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    tol = field(now["AT-13-07"], "Tolerance")
    check("AT-13-07: the upper bound of the approach speed is the derived one, with its value for 4 substeps",
          "between `v - 1.5 g h_tick` and `v + (1 - 1/(2 n_sub)) g h_tick`" in tol and "`v + 0.875 g h_tick`" in tol)
    check("AT-13-07: the lower bound and the impulse tolerance are the ones review 2 read",
          "impulse within 2% + `2 m g h_tick`; approach speed between `v - 1.5 g h_tick`" in tol
          and "impulse within 2% + `2 m g h_tick`; approach speed between `v - 1.5 g h_tick`" in field(then["AT-13-07"], "Tolerance"))
    check("AT-13-07 says the bound is derived and gives the counts before and after", "derived from the step scheme" in tol and "2,896 of 4,000" in tol and "0 of 12,000" in tol)
    check("AT-13-07 ties the reported speed to the ball's own velocity, so the wider bound cannot hide a wrong report", "within `1e-5 v`" in tol and "start of the landing tick" in tol)
    for name in ("Ranges", "Expected"):
        check(f"AT-13-07: '{name}' is word for word what review 2 read", field(now["AT-13-07"], name) == field(then["AT-13-07"], name) != "")
    check("AT-13-07 has a negative check for a speed read inside the landing tick", "enters the substep of its first contact impulse" in field(now["AT-13-07"], "Negative check"))
    tol86 = field(now["AT-08-06"], "Tolerance")
    check("AT-08-06: the tolerance formula is unchanged, and the text says the model now has the sweep",
          "`e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2) + g * LINEAR_SLOP`" in tol86 and "largest ratio 0.969 in 11,498 runs" in tol86
          and tol86.split(" (changed in the fix run")[0] == field(then["AT-08-06"], "Tolerance").split(" (changed in the fix run")[0])
    math_ = read("docs/spec/MATH.md")
    s96 = flat(between(math_, "**9.6 Restitution.**", "**9.7 Two bodies head-on**"))
    check("MATH 9.6 derives the upper bound from the step scheme", "(v + g h/2)^2 = 2 g (H - gap) + (g h/2)^2" in s96 and "(1 - 1/(2 n_sub)) g h_tick" in s96 and "SPECULATIVE_MARGIN >= g h^2 / 8" in s96)
    check("MATH 9.6 no longer says the impulse is within 2 m g h_tick alone", "its impulse is within `2 m g h_tick` of" not in s96 and "That sentence is withdrawn" in s96)
    check("MATH 9.6 records the option that was not taken and what it needs", "The option that was not taken" in s96 and "new state in the snapshot and the hash" in s96)
    s10 = flat(between(math_, "**10.4 What happens at a hit.**", "**10.6 Not CCD:**"))
    check("MATH 10.4 and 10.5 say which velocity is kept and what follows", "at the END of the tick" in s10 and "Its velocity is not set back with it" in s10)
    s132 = flat(between(math_, "**13.2 Impact events.**", "## 14. Queries"))
    check("MATH 13.2 says what the approach speed is and its range", "What the approach speed is" in s132 and "sqrt(2 g H) + (1 - 1/(2 n_sub)) g h_tick" in s132)
    script = read("docs/spec/check_spec_math.py")
    check("the check script models the drop with the margin and the sweep", "def bounce_sweep" in script and "never above it\"" not in script)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   N2 reproduced: AT-13-07's upper bound `v` is broken in 2,896 of 4,000 drops at 60 Hz",
                 "ok   AT-13-07, new upper bound v + (1 - 1/(2 n_sub)) g h_tick: 0 drops above it, for 1, 2, 4 and 8 substeps: 0 of 12000",
                 "ok   AT-13-07, lower bound v - 1.5 g h_tick (unchanged): 0 drops below it with the sweep",
                 "ok   AT-13-07's impulse tolerance (2% + 2 m g h_tick, unchanged) holds with the sweep",
                 "ok   AT-08-06's tolerance (unchanged) holds with the sweep",
                 "ok   N2, option (ii): the speed at the moment of the hit would keep the old bound"):
        check(f"the saved script output has: {line[5:75]}...", line in out)
    dec = read("docs/DECISIONS.md")
    d17 = flat(between(dec, "### D-017", "### D-018"))
    check("D-017 has the note of fix run 2 and is still not approved", "Note of fix run 2" in d17 and "end-of-tick" in d17 and "Approved by user: not yet." in d17)
    d19 = flat(between(dec, "### D-019", "### D-020"))
    check("D-019 has the user's words on N2, which option was chosen and why the other was not",
          "I prefer redefining the reported impact speed" in d19 and "Chosen: the wider bound, derived." in d19 and "Not chosen: the user's preference" in d19)
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10 says the upper bound is wider and the preferred option was not taken", "16. **AT-13-07's upper bound is wider than it was" in sec10)


def n3():
    old12 = flat(between(at_rev("docs/spec/MATH.md"), "## 12. Islands and sleeping", "## 13. Events and impact strength"))
    new12 = flat(between(read("docs/spec/MATH.md"), "## 12. Islands and sleeping", "## 13. Events and impact strength"))
    rule = "the filter still allows the pair, no joint between the two bodies disables their collision (the same condition as in 5.3), and neither body is an awake dynamic body"
    check("N3 reproduced on the text review 2 read: the copy rule had no joint condition",
          "the filter still allows the pair, and neither body is an awake dynamic body" in old12 and "disables their collision" not in old12)
    check("MATH 12: the copy rule has the joint condition of 5.3", rule in new12)
    check("MATH 12 says what happens to the dropped manifold (an end event, both islands wake) and what is not changed",
          "wakes both bodies' islands" in new12 and "is \"a contact removed\"" in new12 and "making a joint is not by itself a wake reason" in new12)
    now = dict(at_blocks(read("docs/spec/ACCEPTANCE.md")))
    check("AT-09-03 tests the rule both ways (collision off and on) and has a mutation for it",
          "a joint with collision off (the default) is made between two boxes of the sleeping stack" in flat(now["AT-09-03"])
          and "With collision on, nothing changes" in flat(now["AT-09-03"]) and "without asking whether a joint disables the pair" in field(now["AT-09-03"], "Negative check"))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output shows the fault and the fix in the walk's model",
          "ok   N3 reproduced: without the joint condition" in out and "ok   N3: with the joint condition no such manifold is ever in the buffer" in out)


def n4():
    old103 = flat(between(at_rev("docs/spec/MATH.md"), "**10.3 Conservative advancement**", "**10.4 What happens at a hit.**"))
    new103 = flat(between(read("docs/spec/MATH.md"), "**10.3 Conservative advancement**", "**10.4 What happens at a hit.**"))
    check("N4 reproduced on the text review 2 read: 10.3 had no rule for bound = 0 and none for the end of the tick",
          "bound = 0" not in old103 and "no hit" not in old103 and "t <- t + (d(t) - TOI_TARGET_GAP / 2) / bound until d(t) <= TOI_TARGET_GAP" in old103)
    check("MATH 10.3 writes the loop out: the test before the division, 'no hit', bound = 0",
          "if step >= bound (T - t): no hit in this tick (bound = 0 ends here)" in new103 and "t <- t + step / bound (bound > 0 here; the new t is before T)" in new103)
    check("MATH 10.3 keeps the rule 'stops early, never late' and its numbers", "the body stops **early**, never late" in new103 and "smallest gap 2.51 mm" in new103)
    script = read("docs/spec/check_spec_math.py")
    adv = between(script, "def advance(gap, bound, h, target=TOI_GAP, cap=20):", "def advance_fix_run(")
    check("the check script's loop is the one MATH now writes (no test of bound on its own)", "if step >= bound * (h - t):" in adv and "bound <= 0.0" not in adv)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   N4 reproduced: the loop as MATH 10.3 was written divides by zero for a sliding body",
                 "ok   N4: the loop as it is written now reports 'no hit' for 2,000 sliding bodies, with no division",
                 "ok   N4: for every other case the rewritten loop gives what the loop before gave (3,000 spinning boxes): same outcome and step count in 3000 of 3000"):
        check(f"the saved script output has: {line[5:75]}...", line in out)
    then = at_rev("docs/phases/phase-01/check_spec_math.out.txt")
    sec = lambda t: [l.rstrip() for l in t[t.index("\nJ. "):t.index("\nK. ")].replace("\r", "").strip().split("\n")]
    check("section J of the saved output is line for line what it was before the loop was rewritten", sec(out) == sec(then), f"{len(sec(out))} lines")


def n5():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    rng_now, rng_then = field(now["AT-10-09"], "Ranges"), field(then["AT-10-09"], "Ranges")
    check("N5 reproduced on the text review 2 read: rolling at up to 30 m/s with bodies from 0.05 m and no word on spin", "rad/s" not in rng_then and "speed 3 to 30 m/s" in rng_then)
    check("AT-10-09: rolling cases have a radius of at least v / (50 rad/s) and speeds of 3 to 25 m/s", "speed 3 to 25 m/s, and the ball's radius is at least `v / (50 rad/s)`" in rng_now)
    check("AT-10-09: the sizes are said to be full extents, and the sliding cases keep their ranges", "full extents" in rng_now and rng_now.startswith(rng_then) and "The sliding cases are unchanged" in rng_now)
    for name in ("Expected", "Tolerance"):
        check(f"AT-10-09: '{name}' is word for word what review 2 read", field(now["AT-10-09"], name) == field(then["AT-10-09"], name) != "")
    s102 = flat(between(read("docs/spec/MATH.md"), "**10.2 The sweep.**", "**10.3 Conservative advancement**"))
    check("MATH 10.2 says that angle(q0, q1) is at most pi and where that lies against the envelope", "at most pi" in s102 and "188 rad/s" in s102)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output has the spin arithmetic before and after", "ok   N5 reproduced" in out and "ok   N5: with 'radius at least v / (50 rad/s)'" in out)


def n6():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    exp_now, exp_then = field(now["AT-08-06"], "Expected"), field(then["AT-08-06"], "Expected")
    check("N6 reproduced on the text review 2 read: 'the mean error', with no word on sign or unit", "The mean error over 500 heights" in exp_then and "absolute" not in exp_then)
    check("AT-08-06 says the mean ABSOLUTE error, of |E - e^2 g H| in J/kg", "The mean **absolute** error, the mean of `|E - e^2 g H|` in J/kg over the 500 heights" in exp_now)
    check("AT-08-06 keeps the ratio 0.35 to 0.65 and says which two other readings fail a correct ball",
          "(ratio 0.35 to 0.65)" in exp_now and "0.233 and -0.438" in exp_now and "0.464 and 0.709" in exp_now)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   N6 reproduced: read as a signed mean", "ok   N6: read as the mean ABSOLUTE error, the ratio is inside 0.35 to 0.65 with the sweep: 0.424 to 0.557",
                 "ok   N6: the mean of |E - e^2 g H| (J/kg) at the default 4 substeps is inside 0.35 to 0.65 for all 10 sets: 0.409 to 0.550"):
        check(f"the saved script output has: {line[5:75]}...", line in out)


def n7():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    set_now, set_then = field(now["AT-13-09"], "Setup"), field(then["AT-13-09"], "Setup")
    missing = [w for w in ("ravity", "centre of mass", "rotated", "normal", "half extents") if w not in set_then]
    check("N7 reproduced on the text review 2 read: the setup names no gravity, anchor, orientation, target direction or wall size", len(missing) == 5, f"missing: {missing}")
    for name, phrase in (("gravity and ground", "Gravity is off and there is no ground"), ("the wall", "half extents (0.005, 2, 2) m centred at (0.005, 0, 0)"),
                         ("the body's state and orientation", "at rest (both velocities zero) and not rotated"), ("where the body is", "the smallest distance between the body and the wall's near face is the gap"),
                         ("the anchor", "anchored at the body's centre of mass"), ("the target", "set to (D, 0, 0) and stays there: straight through the wall, on the wall's normal")):
        check(f"AT-13-09's setup states {name}", phrase in set_now)
    rng_now, rng_then = field(now["AT-13-09"], "Ranges"), field(then["AT-13-09"], "Ranges")
    check("AT-13-09's ranges say what the sizes are, the mass, where D is measured from and how many cases",
          all(w in rng_now for w in ("full extents", "Mass 0.1 to 100 kg", "measured from the plane x = 0", "At least 1,000 cases")))
    check("AT-13-09 keeps its force range and its stated end of the envelope", "force limit 20 to 300 N per kg of the body [PROPOSED]" in rng_now
          and "above about 640 N per kg" in rng_now and "force limit 20 to 300 N per kg of the body [PROPOSED]" in rng_then)
    check("AT-13-09 says what it does not cover, with the two envelope reasons", "**Not covered, stated" in rng_now and "150 rad/s" in rng_now and "67 rad/s" in rng_now)
    check("AT-13-09: 'Tolerance' and 'Negative check' are word for word what review 2 read",
          all(field(now["AT-13-09"], n) == field(then["AT-13-09"], n) != "" for n in ("Tolerance", "Negative check")))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output has the scene's arithmetic", "ok   N7: with the target 0.5 m or more away" in out
          and "ok   N7: both cases left out of AT-13-09 are outside the envelope's 50 rad/s" in out and "52.1 mm and 13.0 mm" in out)


def n8():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    set_now, set_then = field(now["AT-10-08"], "Setup"), field(then["AT-10-08"], "Setup")
    check("N8 reproduced on the text review 2 read: the plate has no size and the pushed body no place on it", "square" not in set_then and "axis" not in set_then and not re.search("[0-9] m( |$)", set_then))
    for name, phrase in (("the plate's size", "whose face is a square of side 6 m"), ("where the pushed body starts", "centre of mass on the plate's axis"),
                         ("the second body", "a sphere of radius 0.1 m and 1 kg"), ("what the clearance is measured from", "outside the square column that the face sweeps, by its clearance"),
                         ("friction", "Friction is 0.5 on all three bodies"), ("why the pushed body cannot reach the sphere", "stays at least 2.67 m from the sphere")):
        check(f"AT-10-08's setup states {name}", phrase in set_now)
    check("AT-10-08 checks the scene's own assumption (the distance between the two bodies)", "is at least 2.67 m" in field(now["AT-10-08"], "Expected"))
    # Fix run 3 (open point O-3; the user's decision D-020) rewrote the reason of AT-10-08's speed rule and added the
    # definition of "first contact" to 'Expected'. "Word for word what review 2 read" is a statement about fix run 2, so
    # it is checked on fix run 2's text (136140d). Group O3 checks the fields as they are now; the two numbers of the
    # rule are the same.
    end2 = dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md", REV2)))
    check("AT-10-08: 'Tolerance' was word for word what review 2 read at the end of fix run 2 (136140d), and 'Expected' and 'Ranges' have only gained text, then and since",
          field(end2["AT-10-08"], "Tolerance") == field(then["AT-10-08"], "Tolerance") != ""
          and all(field(end2["AT-10-08"], n).startswith(field(then["AT-10-08"], n)) and field(now["AT-10-08"], n).startswith(field(then["AT-10-08"], n)) for n in ("Expected", "Ranges")))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output has the cone bound", "scan 2.6736 m, formula 2.6736 m" in out and "2.67 m - 1.73 m = 0.94 m" in out and "ok   N8 reproduced" in out)
    check("the open point found on the way (O-3) was in ACCEPTANCE section 10 at the end of fix run 2 (136140d), and item 17 is still about it",
          "**O-3, open: AT-10-08 does not say how the pushed body is turned" in flat(at_rev("docs/spec/ACCEPTANCE.md", REV2)) and "17. **O-3" in flat(read("docs/spec/ACCEPTANCE.md")))


def n9():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    step_now, step_then = field(now["AT-07-05"], "Step and platforms"), field(then["AT-07-05"], "Step and platforms")
    rng_now, rng_then = field(now["AT-07-05"], "Ranges"), field(then["AT-07-05"], "Ranges")
    check("N9 reproduced on the text review 2 read: no spacing or tolerance for the points, and wasm32 left out for the size alone",
          "rad" not in rng_then and "tolerance" not in rng_then and "three native platforms only" in step_then)
    check("AT-07-05: the points have a stated spacing and the distance that follows from it",
          "nearer than 0.15 rad" in rng_now and "`R (1 - cos 0.15)` = 5.6 mm outside the hull of all the others" in rng_now and "radius 0.5 m" in rng_now)
    check("AT-07-05 says what it needs of the hull builder's tolerance", "This test needs it below 5.6 mm at this size" in rng_now)
    check("AT-07-05: the largest mesh is built on all four platforms, and a host limit is reported as NOT RUN and is not a pass",
          "built on all four platforms" in step_now and "NOT RUN: the host gave no memory for the index list" in step_now and "it is not a pass" in step_now
          and "three native platforms only" not in step_now)
    for name in ("Expected", "Tolerance", "Negative check"):
        check(f"AT-07-05: '{name}' is word for word what review 2 read", field(now["AT-07-05"], name) == field(then["AT-07-05"], name) != "")
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output has the point sets before and after", "ok   N9 reproduced" in out and "every point is at least 5.62 mm outside" in out
          and "is at most 0.278 mm outside the hull of the others" in out and "at most 1055 draws" in out)


def n10():
    acc, acc_then = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md")
    dec, dec_then = read("docs/DECISIONS.md"), at_rev("docs/DECISIONS.md")
    sec2, sec2_then = between(acc, "## 2. The two kill tests", "## 3. Tests by phase"), between(acc_then, "## 2. The two kill tests", "## 3. Tests by phase")
    d15, d15_then = between(dec, "### D-015:", "### D-016:"), between(dec_then, "### D-015:", "### D-016:")
    lst_then = flat(between(sec2_then, "**Where this section differs from D-002's text", "### KT-2."))
    check("N10 reproduced on the text review 2 read: the list has 12 items and names neither KT-2's ground, friction and density nor the state hash",
          len(re.findall(r"^- Diff-\d+", sec2_then, re.M)) == 12 and "density" not in lst_then and "state hash" not in lst_then and "0.6" not in lst_then
          and "density" not in flat(between(d15_then, "**Where it differs", "- Options considered")))
    diffs = re.findall(r"^- Diff-(\d+)", sec2, re.M)
    check("ACCEPTANCE section 2 lists Diff-1 to Diff-19, in order", diffs == [str(i) for i in range(1, 20)], f"{len(diffs)} items")
    items = re.findall(r"^  +(\d+)\. ", between(d15, "**Where it differs", "- Options considered"), re.M)
    check("D-015 lists the same 19 differences, in order", items == [str(i) for i in range(1, 20)], f"{len(items)} items")
    lst = flat(between(sec2, "**Where this section differs from D-002's text", "### KT-2."))
    for name, words in (("KT-2's ground, density and friction", ("half extents (10, 0.5, 10) m", "density 1,000 kg/m^3", "friction 0.6")),
                        ("part A judged on the cube's state where D-002 says state hash", ("bit for bit", 'D-002 says "the same state hash"')),
                        ("KT-2's rounding, wake option and NaN rule", ("floor(x / q + 0.5) * q", "do not wake", "no NaN")),
                        ("part D's second pass rule", ("never has x > 1.0",)), ("the third outcome", ("could not be built",))):
        check(f"the list names {name}", all(w in lst for w in words))
    check("this engine is also judged by the state hash (AT-13-01)", "the state hash of the whole world (`DETERMINISM.md` 5) is the same at every tick number"
          in field(dict(at_blocks(acc))["AT-13-01"], "Expected"))
    # nothing of the kill tests themselves changed: with the added conversion paragraph taken out, KT-2 and KT-3 read as before
    kt, kt_then = sec2[sec2.index("### KT-2."):], sec2_then[sec2_then.index("### KT-2."):]
    add = between(kt, "**Spring settings as a stiffness**", "**What counts as a grabber on an outside engine**")
    check("KT-2 and KT-3 are byte for byte what review 2 read, but for the one added paragraph on stiffness", kt.replace(add, "") == kt_then, f"{len(kt_then)} characters")
    check("every count of the differences is nineteen now (DECISIONS, STATUS)", "Read the nineteen differences" in dec and "twelve differences before" not in dec
          and "**nineteen** stated differences" in read("docs/STATUS.md") and "with its twelve differences" not in read("docs/STATUS.md"))


def n11():
    acc, acc_then = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md")
    kt3, kt3_then = flat(between(acc, "### KT-3.", "## 3. Tests by phase")), flat(between(acc_then, "### KT-3.", "## 3. Tests by phase"))
    check("N11 reproduced on the text review 2 read: KT-3 has no stiffness, no N/m and no conversion", "N/m" not in kt3_then and "stiffness" not in kt3_then)
    k, c = 20 * (2 * math.pi * 5) ** 2, 2 * 20 * 1 * (2 * math.pi * 5)
    check("KT-3 gives the conversion with its mass, and the numbers are the formula's", "k = m (2 pi f)^2 = 20 * 31.416^2 = 19,739 N/m" in kt3
          and "c = 2 z m (2 pi f) = 2 * 20 * 31.416 = 1,257 N s/m" in kt3 and "`m` = 20 kg, the cube's whole mass, however many grabbers hold it" in kt3
          and round(k) == 19739 and round(c) == 1257, f"{k:.1f} N/m, {c:.1f} N s/m")
    check("KT-3 says when defaults still apply and that the form used is recorded", "Only a constraint with no spring setting of either kind runs at its defaults" in kt3
          and "Each run records which form the engine took" in kt3)
    check("the conversion is in the list of differences (Diff-19) and in D-015 (item 19, with the option not taken)",
          "Diff-19 (fix run 2, N11)" in acc and "a share of the mass for each grabber (`m / n`)" in flat(between(read("docs/DECISIONS.md"), "### D-015:", "### D-016:")))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output shows that the models used these values", "ok   N11: these are the values the carry models of sections O and P already used" in out)


def notes2():
    """The report of fix run 2. Fix run 3 rewrote NOTES.md from the template, as CLAUDE.md asks at the end of every run,
    so from fix run 3 on this group reads fix run 2's report where it is kept: git revision 136140d. (R22 does the same
    for the first fix run's report.) The current NOTES.md has its own group, NOTES3."""
    notes = at_rev("docs/phases/phase-01/NOTES.md", REV2)
    check("NOTES is fix run 2's report", bool(re.search(r"^- Run type: \*\*fix\*\* \(fix run 2", notes, re.M)))
    for i in range(1, 12):
        check(f"NOTES has a filled row for N{i}", bool(re.search(r"^\| N%d(?: \((?:blocker|major|minor)\))? \| [^|\n]{40,}\| [^|\n]{20,}\|$" % i, notes, re.M)))
    check("NOTES is complete: no finding is 'not started' and the file does not say it is half written",
          "| not started |" not in notes and "is being written as fix run 2 goes" not in notes)
    check("NOTES shows the output of the final gate check of fix run 2", "gate.py check --phase 1 --type fix" in notes and "FINAL GATE CHECK OF FIX RUN 2" in notes)
    rows = {m.group(1) for m in re.finditer(r"^\| (G1\.\d)[^\n]*", notes, re.M)}
    check("NOTES has a row for each gate item G1.1 to G1.7", all(f"G1.{i}" in rows for i in range(1, 8)), " ".join(sorted(rows)))
    check("NOTES lists what this run found and did not fix (O-1, O-2, O-3)", all(re.search(r"^\| O-%d \| " % i, notes, re.M) for i in (1, 2, 3)))
    check("NOTES has the list of changed files and what is still unfixed", "## Files changed in fix run 2" in notes and "## Still unfixed" in notes)


def o1():
    """Open point O-1 (fix run 3; the user's decision D-020, point 1): AT-08-03 states its start and a settling time, and
    MATH 9.3 no longer makes a point kinetic after one tick above the speed. The count at the corner did not reach 0."""
    math_, math2 = read("docs/spec/MATH.md"), at_rev("docs/spec/MATH.md", REV2)
    acc, acc2 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV2)
    now, end2 = dict(at_blocks(acc)), dict(at_blocks(acc2))
    s93, s93_2 = flat(between(math_, "**9.3 Static and kinetic", "**9.4")), flat(between(math2, "**9.3 Static and kinetic", "**9.4"))
    check("O-1 reproduced on fix run 2's text (136140d): 9.3 sorted a point from one tick start and stored nothing; AT-08-03 did not say how deep the box starts",
          "slipped" not in s93_2 and "not stored" in s93_2 and "LINEAR_SLOP" not in field(end2["AT-08-03"], "Setup") and "settling" not in field(end2["AT-08-03"], "Setup"))
    check("MATH 9.3: a point is kinetic only if it was above the speed at the last tick start too",
          "above = slip speed at this tick start > STATIC_FRICTION_SPEED" in s93 and "kinetic = above AND (slipped OR the point is new in this tick)" in s93
          and "slipped <- above" in s93)
    check("MATH 9.3 says in words when a point turns kinetic and when it is static again", "second tick start in a row" in s93 and "static again at the first tick start" in s93)
    check("MATH 9.3 says the flag is state: kept in the manifold, copied with the impulses, in both snapshot kinds and in the hash",
          "The flag is state" in s93 and "same key and feature ID" in s93 and "both snapshot kinds and in the state hash" in s93)
    check("MATH 9.3 gives the rule for a new point and the cost to a slide that starts from rest", "A new point" in s93 and "`kinetic = above`" in s93 and "(mu_s - mu_k) g cos(theta) h_tick" in s93)
    check("MATH 9.3 is marked, and says what the change reached and what it did not",
          "unreviewed (fix run 3)" in s93 and "10 fail the test" in s93 and "33 of 240 at 60 Hz" in s93 and "no sorting rule reaches 0" in s93 and "O-1 stays open" in s93)
    check("MATH 9.3 gives option (b)'s numbers and says it is not adopted", "**not adopted**" in s93 and "1 of 60 fails" in s93 and "8 of 240 fail at 60 Hz" in s93 and "0 of 240 at 120 Hz" in s93)

    def rule(text):
        return between(text, "    K_t = [ t1.K t1", "The solve pass and the relax pass")
    check("rule (a) stays: the rule of MATH 9.1 is character for character what fix run 2 left", rule(math_) == rule(math2) and "j_t <- -L s / |s|" in rule(math_))
    s91 = flat(between(math_, "**9.1 Coulomb friction", "**9.2 Tangent basis"))
    check("MATH 9.1 no longer claims 'no new state', and says that part of O-1's cause is its own third branch",
          "- **No new constant.**" in s91 and "one flag per point, which is state" in s91 and "**Part of the cause is here:**" in s91 and "on branch 3 alone" in s91)
    raw87, raw87_2 = between(math_, "**8.7 The solver comparison plan", "## 9. Friction"), between(math2, "**8.7 The solver comparison plan", "## 9. Friction")
    para = between(raw87, "  Scene 5 checked again in fix run 3", "- **Ranking**")
    check("MATH 8.7: scene 5 checked again; no hurdle value changed; but for that one paragraph 8.7 is character for character what fix run 2 left",
          "**No hurdle value changed**" in para and "same 1 of 23 stay cases still slides away" in flat(para) and raw87.replace(para, "") == raw87_2
          and "scene 5 creep under 1 mm and acceleration error" in flat(raw87))

    def same(a, b):
        return between(math_, a, b) == between(math2, a, b)
    check("the N2 redefinition is not written into the specs: MATH 9.6 and 13.2 and AT-13-07 are character for character what fix run 2 left",
          same("**9.6 Restitution.**", "**9.7 Two bodies head-on**") and same("**13.2 Impact events.**", "## 14. Queries") and now["AT-13-07"] == end2["AT-13-07"])
    arch, net = read("docs/spec/ARCHITECTURE.md"), read("docs/spec/NETCODE.md")
    row_a = [l for l in arch.split("\n") if l.startswith("| manifold (two buffers")][0]
    row_n = [l for l in net.split("\n") if l.startswith("| 9 | Manifolds")][0]
    stage2 = [l for l in arch.split("\n") if l.startswith("| 2 | **Narrow-phase**")][0]
    check("the slip flag is in the manifold record (ARCHITECTURE 4.1), in the snapshot's manifold section (NETCODE 3, row 9), and copied in stage 2",
          "slip flag of `MATH.md` 9.3" in row_a and "slip flag of `MATH.md` 9.3" in row_n and "slip flag" in stage2 and "unreviewed (fix run 3)" in row_a + row_n + stage2)
    check("both documents say why the layout arithmetic is still 264 bytes", "so the 264 did not change" in flat(arch) and "so the 264 is unchanged" in flat(net)
          and "four slip flags of MATH 9.3 as bits of the same word" in read("docs/spec/check_spec_math.py"))
    b = now["AT-08-03"]
    setup, exp, tol = field(b, "Setup"), field(b, "Expected"), field(b, "Tolerance")
    check("AT-08-03 states the start: created at rest, LINEAR_SLOP inside the surface, and the first 0.5 s are settling",
          "created with zero velocity" in setup and "`LINEAR_SLOP` (2 mm) inside the surface" in setup and "the first 0.5 s are **settling**" in setup and "unreviewed (fix run 3)" in setup)
    check("AT-08-03: the stay rule limits the settling and the 5 s after it, each by the 1 mm the test had",
          "during the settling the box's centre of mass moves less than 1 mm from where it was placed" in exp
          and "during the 5 s after the settling less than 1 mm from where it was when the settling ended" in exp and "in any direction" in exp)
    check("AT-08-03: no limit was widened: 1 mm, 5 s, 2% and '0.5 rad/s within 2 s' are the numbers fix run 2's text had, and 'Ranges' is word for word the same",
          field(b, "Ranges") == field(end2["AT-08-03"], "Ranges") != "" and all(w in exp + tol and w in field(end2["AT-08-03"], "Expected") + field(end2["AT-08-03"], "Tolerance")
                                                                               for w in ("1 mm", "5 s", "0.5 rad/s within 2 s")) and "`a` within 2%" in tol
          and "`a` within 2%" in field(end2["AT-08-03"], "Tolerance"))
    check("AT-08-03 says what 'settles first' costs and names the stricter option", "up to 2 mm from its placing after 5.5 s" in tol and "stricter option" in tol and "D-020" in tol)
    check("AT-08-03 has a negative check for the limit on the settling", "slides 5 mm down the incline in its first 0.5 s" in field(b, "Negative check"))
    check("AT-08-03 says O-1 is still open, with the counts, and that no limit was widened",
          "- Open after fix run 3" in b and "10 of 60 modelled boxes still slide away" in flat(b) and "33 of 240 at 60 Hz and 8 of 240 at 120 Hz" in flat(b)
          and "No limit of this test was widened" in flat(b))
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10, item 13: still open, 10 of 60 and not 0, option (b) offered and not adopted",
          "13. **O-1, still open after fix run 3" in sec10 and "**What that reached: 10 of 60, not 0.**" in sec10 and "offered and not adopted" in sec10 and "rule (a) of D-019 stays" in sec10)
    dec = read("docs/DECISIONS.md")
    d20 = between(dec, "### D-020", "## Questions to post")
    check("D-020 records the user's decisions with the date, in the user's words",
          "2026-12-03" in d20.split("\n")[0] and "state in AT-08-03 that the box starts LINEAR_SLOP deep and settles first" in flat(d20)
          and "Rule (a) of D-018/D-019 stays. The N2 redefinition stays an option only" in flat(d20) and "add one derived tick term" in flat(d20)
          and "needs the fewest new numbers" in flat(d20))
    check("D-020 says that 0 of 60 was not reached, gives option (b) as not adopted, and approves only the user's own points",
          "0 of 60 was NOT reached" in d20 and "offered and NOT adopted" in d20 and "Approved by user: yes, 2026-12-03, for the four points as worded above" in flat(d20)
          and 'stay "not yet"' in flat(d20))
    check("D-013, D-014 and D-018 have their notes of fix run 3 and are still not approved",
          all("fix run 3" in between(dec, a, b_) and "Approved by user: not yet." in between(dec, a, b_)
              for a, b_ in (("### D-013", "### D-014"), ("### D-014", "### D-015"), ("### D-018", "### D-019")))
          and "the sentence above about the cause was wrong" in flat(between(dec, "### D-018", "### D-019")))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   O-1 reproduced: at the corner of AT-08-03's stay range the modelled box slides away, the same boxes with either rule: 16 of 60",
                 "ok   O-1 after fix run 3: the change to 9.3 lowers the count and does NOT reach 0 with MATH 9.1: 10 of 60 fail, and 10 of them slide away for good; 16 before",
                 "ok   no sorting rule can reach 0 with MATH 9.1 as it is: with NO point ever sorted kinetic, boxes still slide away on static friction alone: 3 of 60",
                 "ok   O-1 with MATH 9.1 on four sets of corner boxes: not 0 at 60 Hz and not 0 at 120 Hz: 33 of 240 fail at 60 Hz (32 slide away), 8 of 240 at 120 Hz (6)",
                 "ok   option (b), NOT adopted, with the same 9.3 and the same settling: fewer boxes fail, and at 60 Hz it does not reach 0 either: 8 of 240 fail at 60 Hz (5 slide away)",
                 "ok   option (b) reaches 0 of 240 at 120 Hz",
                 "ok   AT-08-04 checked again after fix run 3: the 63 runs pass with MATH 9.3 as changed",
                 "ok   AT-08-03 checked again after fix run 3: these 80 cases passed with 9.3 and the test as review 2 read them, and pass now",
                 "ok   scene 5 checked again after fix run 3: the change to 9.3 and the settling do not clear the resting half (the same case as before them)",
                 "ok   O-1, second part: a box placed LINEAR_SLOP deep stays; placed touching, 1 mm deep or 1 mm above, every stay case moves 1 mm or more",
                 "ok   the results of this section do not depend on that reading",
                 "ok   O-1 does not depend on it either"):
        check(f"the saved script output has: {line[5:95]}...", line in out)
    check("the saved output has the numbers that the documents quote for the waiting rules and for option (b) at the corner",
          "3 in a row: 8 (7); 4 in a row: 8 (4); 10 in a row: 8 (3); no point ever kinetic: 8 (3), of 60" in out
          and "the review's option (b), NOT adopted: 1 of 60. In the settling: 1 (largest 1.009 mm)" in out
          and "option (b), 60 Hz, three tick starts in a row (not in 9.3): 1 + 2 + 1 + 2 = 6 of 240; 0 slide away; 1.594 mm" in out)


def o2():
    """Open point O-2 (fix run 3; the user's decision D-020, point 3): one derived tick term on AT-08-01's distance."""
    acc, acc2 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV2)
    now, end2 = dict(at_blocks(acc))["AT-08-01"], dict(at_blocks(acc2))["AT-08-01"]
    tol, tol2 = field(now, "Tolerance"), field(end2, "Tolerance")
    # Fix run 4 (the user's decision D-021, point 3) gave the near side of `d` a term of its own and rewrote the paragraph
    # that said it has none. "One tick term" and "the near side has no term" are statements about fix run 3's text, so the
    # two checks that looked for those words read them there (git revision 8453f1b, the end of fix run 3). What the field
    # says now is checked in group NEAR. The far-side term, the 2% and the derivation are still checked on the text now.
    tol3 = field(dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md", REV3)))["AT-08-01"], "Tolerance")
    check("O-2 reproduced on fix run 2's text (136140d): the distance had 2% and no term for the tick", "d within 2%" in tol2 and "h_tick" not in tol2 and "5 v0" not in tol2)
    check("AT-08-01: the distance had one tick term, on the far side, at the end of fix run 3 (8453f1b); the far-side term and the mark are still there",
          "`d` between `d - 2%` and `d + 2% + 5 v0 h_tick / 7`" in tol3 and "`d + 2% + 5 v0 h_tick / 7`" in tol and "unreviewed (fix run 3)" in tol)
    check("AT-08-01: the speed and time limits are the ones fix run 2's text had", tol.startswith("- Tolerance: v within 1% + `mu g h`; t within 2 ticks; ")
          and tol2.startswith("- Tolerance: v within 1% + `mu g h`; t within 2 ticks; "))
    check("AT-08-01 gives the derivation: when the slip ends, when the place is read, and what the sphere does meanwhile",
          "DERIVED" in tol and "`t* = 2 v0 / (7 mu g)`" in tol and "`0 <= tau < h_tick`" in tol and "rolls on at `5 v0 / 7`" in tol and "on the far side only" in tol)
    g = 9.81
    share = lambda v0, mu: (5 * v0 / 7 / 60) / (12 * v0 * v0 / (49 * mu * g))
    check("the sizes the test quotes for the term are the formula's", "`0.477 mu / v0` of `d`" in tol and "43% at `v0` 1, `mu` 0.9" in tol and "0.48% at `v0` 10, `mu` 0.1" in tol
          and round(share(1.0, 1.0), 3) == 0.477 and round(100 * share(1.0, 0.9)) == 43 and round(100 * share(10.0, 0.1), 2) == 0.48,
          f"{share(1.0, 1.0):.4f}, {100 * share(1.0, 0.9):.1f}%, {100 * share(10.0, 0.1):.3f}%")
    check("AT-08-01 says what the tick term costs (now and in fix run 3); fix run 3's text also said that the near side has no term, with the place where its margin is small (8453f1b)",
          "What the term costs, stated" in tol and "45% beyond `d`" in tol and "What the term costs, stated" in tol3 and "The near side has no term" in tol3 and "2.08% of `d`" in tol3
          and "1.86% short" in tol3 and "is not added" in tol3)
    v_edge = (7 * 0.9 * g / 2) * 2 / 60
    check("the near-side numbers are the formula's: v0 h / 7 over d at the place where the slip ends at a tick end", abs(v_edge - 1.03) < 0.001
          and round(100 * (v_edge / 240 / 7) / (12 * v_edge ** 2 / (49 * 0.9 * g)), 2) == 2.08 and round(0.9 / v_edge, 3) == 0.874,
          f"v0 {v_edge:.4f} m/s, mu / v0 {0.9 / v_edge:.3f} s/m, {100 * (v_edge / 240 / 7) / (12 * v_edge ** 2 / (49 * 0.9 * g)):.2f}% of d")
    for name in ("Setup", "Step and platforms", "Ranges", "Expected", "Catches", "Negative check"):
        check(f"AT-08-01: '{name}' is word for word what fix run 2 left", field(now, name) == field(end2, name) != "")
    check("AT-08-01 no longer says that O-2 is open and not fixed", "NOT fixed" not in now and "NOT fixed" in end2)
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10, item 14: fixed, and what is left is said", "14. **O-2, fixed in fix run 3 with one thing left" in sec10 and "**Left:** the near side has no term" in sec10)
    d20 = flat(between(read("docs/DECISIONS.md"), "### D-020", "## Questions to post"))
    check("D-020 says how point 3 was carried out, what was chosen inside it, and what was found and not changed",
          "**Point 3 (O-2): how it was carried out**" in d20 and "128 of 308 at 60 Hz" in d20 and "the term is on the far side only" in d20 and "**Found on the way, not changed:** the near side" in d20)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   O-2 reproduced: a correct sphere misses AT-08-01's 2% on d in part of the test's range: 11.0%",
                 "ok   O-2 reproduced on the whole range: with no term for the tick a correct sphere is outside the 2% in a large part of it: 128 of 308 at 60 Hz (worst 36.2%), 65 of 308 at 120 Hz (worst 17.0%)",
                 "ok   the derivation's first step: the slip is seen to end less than one tick after 2 v0 / (7 mu g), and never before it: 0.006 to 0.997 ticks late",
                 "ok   the derivation's second step: at that tick the sphere is behind the analytic path by at most v0 h / 7 (h the substep), not ahead of it",
                 "ok   O-2 fixed: every sphere is between d - 2% and d + 2% + 5 v0 h_tick / 7 (one tick of rolling, on the far side only): far side: at most 0.87 of the tolerance; near side: at most 0.19 of the 2%",
                 "ok   the near side at its worst (the slip ends just before a tick end, at the largest mu / v0 where that can happen in the ranges): still inside the 2%: v0 1.0299, mu 0.9: 1.86% short of d. The bound v0 h / 7 is 2.08% of d there"):
        check(f"the saved script output has: {line[5:95]}...", line in out)


def o3():
    """Open point O-3 (fix run 3; the user's decision D-020, point 4): AT-10-08 says how the pushed body is turned, and
    its speed rule was checked in a model of the scene. The model does not support the rule's upper bound for three of
    the four shapes; the rule was not widened; that is the new open point O-4."""
    acc, acc2 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV2)
    now, end2 = dict(at_blocks(acc))["AT-10-08"], dict(at_blocks(acc2))["AT-10-08"]
    setup, exp, tol = field(now, "Setup"), field(now, "Expected"), field(now, "Tolerance")
    tol2 = field(end2, "Tolerance")
    check("O-3 reproduced on fix run 2's text (136140d): the setup does not say how the body is turned, and the rule's reason is a one-dimensional model",
          "square on" not in field(end2, "Setup") and "This test does not say what that orientation is" in field(end2, "Setup") and "one-dimensional model gives 1.0000" in tol2)
    check("AT-10-08 states how the pushed body is turned, for each of the four shapes",
          "**square on**" in setup and all(w in setup for w in ("Sphere:", "Box:", "Capsule:", "Hull:")) and "unreviewed (fix run 3)" in setup)
    check("AT-10-08 says which of the three ways was taken and why (no new number), and what the test no longer covers",
          "needs no new number" in setup and "A body that is turned is not in this test" in setup)
    check("AT-10-08 defines first contact", "First contact is the first tick at whose end the pushed body's velocity is not zero" in exp)
    rule = "The speed is at least 0.98 of the plate's and at most the plate's plus 0.1 m/s."
    check("AT-10-08: the two numbers of the speed rule are the ones fix run 2's text had: not widened", rule in tol and rule in tol2)
    check("AT-10-08: the rule's reason is the scene's physics and a model of the scene, no longer the one-dimensional model alone",
          "Check script T now has the scene in three dimensions" in flat(tol) and "one-dimensional model gives 1.0000\". Check script T" in flat(tol)
          and "unreviewed (fix run 3)" in tol)
    check("AT-10-08 says for which shapes the model supports the rule and for which it does not, and that the rule was not widened",
          "0 of 300" in tol and "lowest 0.9998" in tol and "107, 109 and 90 of 300" in tol and "**The rule was not widened" in tol and "O-4" in tol)
    for name in ("Step and platforms", "Ranges", "Catches", "Negative check"):
        check(f"AT-10-08: '{name}' is word for word what fix run 2 left", field(now, name) == field(end2, name) != "")
    check("AT-10-08: 'Setup' and 'Expected' kept everything fix run 2 had on the plate, the second body and the distance check",
          all(w in setup for w in ("whose face is a square of side 6 m", "centre of mass on the plate's axis", "a sphere of radius 0.1 m and 1 kg", "stays at least 2.67 m from the sphere"))
          and "is at least 2.67 m" in exp and "0 pass-throughs" in exp)
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10, item 17: O-3 as it stands, and the new open point O-4 with its numbers and ways",
          "17. **O-3 after fix run 3" in sec10 and "**O-4, open" in sec10 and "306 of 900" in sec10 and "none is adopted" in sec10)
    math_, math2 = read("docs/spec/MATH.md"), at_rev("docs/spec/MATH.md", REV2)
    s86 = flat(between(math_, "**8.6 Defaults", "**8.7 The solver comparison plan"))
    s101 = flat(between(math_, "**10.1 Speculative contacts.**", "**10.2 The sweep.**"))
    check("MATH 8.6 and 10.1 carry the model's result as a note, marked", "open point O-4" in s86 and "unreviewed (fix run 3)" in s86 and "script T" in s101 and "unreviewed (fix run 3)" in s101)

    def same(a, b):
        return between(math_, a, b) == between(math2, a, b)
    check("no rule of the solver was changed: MATH 8.4, 8.5 and 9.6 are character for character what fix run 2 left, and 8.6's defaults line too",
          same("**8.4 The contact row.**", "**8.5 Order of one tick's solve**") and same("**8.5 Order of one tick's solve**", "**8.6 Defaults")
          and same("**9.6 Restitution.**", "**9.7 Two bodies head-on**") and same("**8.6 Defaults", "`PhysicsSettings.h`). They are not comparable one to one."))
    dec = read("docs/DECISIONS.md")
    d20 = flat(between(dec, "### D-020", "## Questions to post"))
    check("D-020 says which option was chosen for O-3 and why, what the model showed, and that nothing was widened",
          "**Point 4 (O-3)" in d20 and "needs no new number" in d20 and "306 of 900" in d20 and "did not widen the rule" in d20 and "O-4" in d20)
    check("D-017 has its note of fix run 3 and is still not approved", "Note of fix run 3" in between(dec, "### D-017", "### D-018") and "Approved by user: not yet." in between(dec, "### D-017", "### D-018"))
    script = read("docs/spec/check_spec_math.py")
    check("the check script has the model of the scene in three dimensions", "def push_run" in script and "def section_t" in script and "def push_body" in script)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   O-3 reproduced in a model of the scene: a box that is hit off its centre of mass does not have the plate's speed 30 ticks later: 210 of 389",
                 "ok   square on, the sphere (one contact point): the speed rule holds in the model of the scene, as it did in one dimension: 0 of 300 outside",
                 "ok   square on, every shape: the LOWER bound of the speed rule (0.98 of the plate's speed) holds, and the body is ahead of the plate: lowest share 0.9998 in 1200 cases",
                 "ok   square on, box, capsule and hull: the UPPER bound (the plate's speed + 0.1 m/s) is NOT met with the solver as MATH 8.5, 8.6 and 9.6 write it. OPEN (O-4): outside in 107 + 109 + 90 = 306 of 900, by up to 2.15 m/s",
                 "ok   the speed rule is right for this scene: with the solve run to the end and no restitution pass at e = 0, every body has the plate's speed: 0 of 120 outside",
                 "ok   two causes, both in the solver as it is written: one pass per substep (the larger part), and the pass of 9.6 run for a pair with restitution 0",
                 "ok   a sphere in this model and the one-dimensional model of section J agree on the speed after the push",
                 "ok   in every case that ends a tick more than TOI_ALLOWED_OVERLAP deep, the body moves more than SPECULATIVE_MARGIN in that tick: it is a swept body there (MATH 10.2), "
                 "so the depth is this model's and not the engine's: 11 turned boxes and 1 square-on case: the body's travel along the plate's normal in that tick is 40 mm or more; "
                 "the deepest turned box is 175.7 mm inside the plate with no sweep"):
        check(f"the saved script output has: {line[5:100]}...", line in out)


MARKED_FILES = ("docs/spec/MATH.md", "docs/spec/ACCEPTANCE.md", "docs/spec/ARCHITECTURE.md", "docs/spec/NETCODE.md", "docs/DECISIONS.md")


def changed_blocks(old_text, new_text):
    """The blocks of new_text that differ from old_text, as (first line index, the block's lines, the index of the
    nearest heading at or above it), and the set of changed line indexes.
    A block is: a paragraph (lines up to a blank line), with an indented formula block that follows it; inside a list, one
    top-level item with its continuation lines and sub-items; in a table, one row."""
    import difflib
    old, new_ = old_text.replace("\r\n", "\n").split("\n"), new_text.replace("\r\n", "\n").split("\n")
    changed = set()
    for tag, _, _, j1, j2 in difflib.SequenceMatcher(None, old, new_, autojunk=False).get_opcodes():
        if tag in ("replace", "insert"):
            changed.update(k for k in range(j1, j2) if new_[k].strip())     # an added blank line is no changed text (fix run 4)
    starts, prev_blank = [], True
    for k, line in enumerate(new_):
        # a block starts at a heading, at a list item, numbered item or table row in column 0, and at a paragraph
        # that begins in column 0 after a blank line; indented lines and sub-items stay with the block above them
        if line.strip() and (re.match(r"(- |\| |#|\d+\. )", line) or (prev_blank and not line.startswith(" "))):
            starts.append(k)
        prev_blank = not line.strip()
    starts.append(len(new_))
    blocks = []
    for a, b in zip(starts, starts[1:]):
        if any(a <= k < b for k in changed):
            blocks.append((a, new_[a:b], max((k for k in range(a + 1) if new_[k].startswith("#")), default=None)))
    return blocks, changed, new_


def marks3():
    """The user's rule for fix run 3: changed text is marked "unreviewed (fix run 3)". Fix run 2's report said of its own
    marks "by my reading. No script checks that none was missed". This group is that check for fix run 3.
    Every block of a spec document or of DECISIONS.md that differs from fix run 2's text (136140d) must hold the words
    "fix run 3", or stand under a heading that is itself new in fix run 3 and holds them (D-020).
    From fix run 4 on the group has two lines for each file. The first is the check as fix run 3 ran it, on the text
    that fix run 3 ended with (git revision 8453f1b): fix run 4 changed blocks of its own, and those carry fix run 4's
    mark and not fix run 3's. The second is on the text as it is now: every block that differs from fix run 2's text
    holds one of the two marks, so fix run 4 took no mark away without putting its own there. MARKS4 is fix run 4's own
    check."""
    for rel in MARKED_FILES:
        blocks, changed, new_ = changed_blocks(at_rev(rel, REV2), at_rev(rel, REV3))
        new_heads = {k for k in changed if new_[k].startswith("#") and "fix run 3" in new_[k]}
        bad = [f"line {a + 1}: {lines[0][:60]}" for a, lines, head in blocks if "fix run 3" not in " ".join(lines) and head not in new_heads]
        check(f"{rel}: every block that fix run 3 changed is marked ({len(blocks)} changed blocks; fix run 3's text, 8453f1b)", not bad, "; ".join(bad[:6]))
        blocks, changed, new_ = changed_blocks(at_rev(rel, REV2), read(rel))
        new_heads = {k for k in changed if new_[k].startswith("#") and ("fix run 3" in new_[k] or "fix run 4" in new_[k])}
        bad = [f"line {a + 1}: {lines[0][:60]}" for a, lines, head in blocks
               if "fix run 3" not in flat(" ".join(lines)) and "fix run 4" not in flat(" ".join(lines)) and head not in new_heads]
        check(f"{rel}: as it is now, every block that differs from fix run 2's text holds the mark of fix run 3 or of fix run 4 ({len(blocks)} blocks)",
              not bad, "; ".join(bad[:6]))


def marks4():
    """The user's rule for fix run 4: every changed block carries "unreviewed (fix run 4)". Every block of a spec document
    or of DECISIONS.md that differs from fix run 3's text (8453f1b) must hold those words, or stand under a heading that
    is itself new in fix run 4 and holds those words (D-021, and the part of ACCEPTANCE.md section 1 on PROVISIONAL)."""
    for rel in MARKED_FILES:
        blocks, changed, new_ = changed_blocks(at_rev(rel, REV3), read(rel))
        new_heads = {k for k in changed if new_[k].startswith("#") and "unreviewed (fix run 4)" in new_[k]}
        bad = [f"line {a + 1}: {lines[0][:60]}" for a, lines, head in blocks if "unreviewed (fix run 4)" not in flat(" ".join(lines)) and head not in new_heads]
        under = sum(1 for a, lines, head in blocks if "unreviewed (fix run 4)" not in flat(" ".join(lines)) and head in new_heads)
        check(f"{rel}: every block that fix run 4 changed carries 'unreviewed (fix run 4)' ({len(blocks)} changed blocks; "
              f"{under} of them carry no mark of their own and stand under a new heading that carries it)", not bad, "; ".join(bad[:6]))


def notes3():
    """The report of fix run 3. Fix run 4 rewrote NOTES.md from the template, as CLAUDE.md asks at the end of every run,
    so from fix run 4 on this group reads fix run 3's report where it is kept: git revision 8453f1b. (NOTES does the
    same for fix run 2's report, R22 for the first fix run's.) The current NOTES.md has its own group, NOTES4."""
    notes = at_rev("docs/phases/phase-01/NOTES.md", REV3)
    check("NOTES is fix run 3's report", bool(re.search(r"^- Run type: \*\*fix\*\* \(fix run 3", notes, re.M)))
    for i in (1, 2, 3):
        check(f"NOTES has a filled row for O-{i}", bool(re.search(r"^\| O-%d \| [^|\n]{40,}\| [^|\n]{20,}\|$" % i, notes, re.M)))
    check("NOTES is complete: nothing is 'not started' and the file does not say it is half written",
          "| not started |" not in notes and "is being written as fix run 3 goes" not in notes)
    for head in ("## Result in three lines", "## Gate criteria and evidence", "## Review findings handled (fix runs only)", "## Deviations from the spec or plan", "## BLOCKED",
                 "## Known limits", "## Benchmarks", "## Scenes to open", "## What I am least sure about", "## Questions for the user", "## Plain-language explanation"):
        check(f"NOTES has the template's section '{head[3:]}'", ("\n" + head + "\n") in notes)
    check("NOTES shows the output of the final gate check of fix run 3", "gate.py check --phase 1 --type fix" in notes and "FINAL GATE CHECK OF FIX RUN 3" in notes)
    rows = {m.group(1) for m in re.finditer(r"^\| (G1\.\d)[^\n]*", notes, re.M)}
    check("NOTES has a row for each gate item G1.1 to G1.8", all(f"G1.{i}" in rows for i in range(1, 9)), " ".join(sorted(rows)))
    check("NOTES lists what this run found and did not fix (O-4), and says what is blocked", bool(re.search(r"^\| O-4 \| ", notes, re.M)) and "\n## BLOCKED\n" in notes and "\n## Known limits\n" in notes
          and "O-4" in between(notes, "\n## BLOCKED\n", "\n## Known limits\n"))
    check("NOTES has the list of changed files, and what is still unfixed, each written as a known limit",
          "## Files changed in fix run 3" in notes and "## Still unfixed" in notes and notes[notes.index("## Still unfixed"):].count("**Known limit") >= 4)
    check("NOTES claims nothing about Rust", "No Rust test ran" in notes or "no Rust test ran" in notes)


def d21():
    """Fix run 4, item 1: the user's decisions of 2026-12-04 are recorded in D-021, and nothing else was approved."""
    dec, dec3 = read("docs/DECISIONS.md"), at_rev("docs/DECISIONS.md", REV3)
    d21_raw = between(dec, "### D-021", "\n---\n\n## Questions to post")
    d = flat(d21_raw)
    check("D-021 is there, dated 2026-12-04, and its heading names fix run 4", "2026-12-04" in d21_raw.split("\n")[0] and "fix run 4" in d21_raw.split("\n")[0])
    for name, words in (("O-4", "choice (d) with a safeguard. AT-10-08's upper speed bound stays for the sphere only. For the box, capsule and hull cases mark the upper bound "
                                "PROVISIONAL (set in Phase 8 from prototypes; do not change the solver), keep the lower bound."),
                        ("O-4, where the reminder goes", "Do not edit ROADMAP.md (locked); put the reminder in STATUS.md and DECISIONS.md."),
                        ("O-1", "leave the corner as a known limit; mark the corner cases of AT-08-03's stay range PROVISIONAL (revisit in Phase 8); do not narrow the range, "
                                "do not write option (b), do not change any rule."),
                        ("AT-08-01", "add the second term v0 h / 7 on the near side, with the derivation; re-check that the modelled sphere at the 1.86% place passes."),
                        ("AT-08-03", "keep the two 1 mm limits as written."),
                        ("the table", "Add to ACCEPTANCE.md a short table of every PROVISIONAL item (test, case, reason, phase that settles it), so the gates for those phases "
                                      "cannot treat them as failures by accident.")):
        check(f"D-021 has the user's words on {name}", words in d)
    check("D-021 approves the user's own points and nothing the run chose", "Approved by user: yes, 2026-12-04, for the five points as worded above" in d and 'stay "not yet"' in d)
    check("D-021 has the reminder that Phase 8 must settle the two PROVISIONAL items, and says the roadmap was not edited",
          "**Phase 8 must settle the two PROVISIONAL items**" in d and "`docs/ROADMAP.md` is locked and was not edited" in d and "AT-10-08, the upper speed bound for a box, a capsule and a hull" in d
          and "AT-08-03, the stay cases at the corner of the stay range" in d)
    ids = ["D-%03d" % i for i in range(9, 19)]
    still = [i for i in ids if "Approved by user: not yet" in flat(between(dec, f"### {i}", f"### D-{int(i[2:]) + 1:03d}"))]
    check("all else is still 'not yet approved': D-009 to D-018 each say 'Approved by user: not yet'", still == ids, " ".join(i for i in ids if i not in still))
    head3 = dec3[:dec3.index("\n---\n\n## Questions to post")]
    check("DECISIONS.md is fix run 3's text (8453f1b) with D-021 added: D-001 to D-020 and the questions at the end are character for character the same",
          dec.startswith(head3 + "\n### D-021") and dec.endswith(dec3[dec3.index("\n---\n\n## Questions to post"):]))
    for rel in ("docs/ROADMAP.md", "docs/BRIEF.md", "README.md", "CLAUDE.md"):
        check(f"{rel} is character for character what fix run 3 left", read(rel).replace("\r\n", "\n") == at_rev(rel, REV3).replace("\r\n", "\n"))


def provisional(block):
    """The "- PROVISIONAL (...)" line of a test with its continuation lines, as one flat string; "" if it has none."""
    m = re.search(r"^- PROVISIONAL \(.*?(?=^- |\Z)", block, re.M | re.S)
    return flat(m.group(0)) if m else ""


def provisional_rule(acc):
    """Section 1's part on PROVISIONAL limits and cases: (its text, the rows of its table as lists of cells)."""
    part = between(acc, "### PROVISIONAL limits and cases", "## 2. The two kill tests")
    rows = [[c.strip() for c in l.strip("|").split("|")] for l in part.split("\n") if l.startswith("| AT-")]
    return part, rows


def o4():
    """Fix run 4, item 2 (the user's decision D-021, point 1): O-4, option (d) with a safeguard. AT-10-08's upper speed
    bound stays for the sphere only; for the box, the capsule and the hull it is PROVISIONAL, to be set in Phase 8 from
    the prototypes; the lower bound stays for every shape; the solver is not changed."""
    acc, acc3 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV3)
    now, end3 = dict(at_blocks(acc))["AT-10-08"], dict(at_blocks(acc3))["AT-10-08"]
    tol, tol3, prov = field(now, "Tolerance"), field(end3, "Tolerance"), provisional(now)
    check("O-4 as fix run 3 left it (8453f1b): the upper bound was asked of all four shapes, the test had no PROVISIONAL line, and the point was the user's to settle",
          "PROVISIONAL" not in end3 and "it is the user's to settle" in tol3 and "107, 109 and 90 of 300" in tol3)
    rule = "The speed is at least 0.98 of the plate's and at most the plate's plus 0.1 m/s."
    check("AT-10-08: the two numbers of the speed rule are the ones fix run 3's text had", rule in tol and rule in tol3)
    check("AT-10-08: the lower bound is judged for all four shapes and the upper bound for the sphere only",
          "The lower bound, 0.98 of the plate's speed, is judged for all four shapes" in tol and "The upper bound, the plate's speed plus 0.1 m/s, is judged for the sphere only" in tol
          and "For the box, the capsule and the hull the upper bound is **PROVISIONAL**" in tol and "unreviewed (fix run 4)" in tol)
    note = between(tol, "(From fix run 4 on,", "Reason: with restitution 0")
    para = tol[tol.index(" **Which shapes each bound is judged for"):]
    check("AT-10-08: 'Tolerance' has only gained text: without the note after the rule and the last paragraph it is word for word what fix run 3 left",
          tol.replace(note, "").replace(para, "").strip() == tol3.strip() != "", f"{len(note) + len(para)} characters added")
    check("AT-10-08 has a PROVISIONAL line for the upper bound of the box, the capsule and the hull, and it is marked",
          "**the upper speed bound for the box, the capsule and the hull.**" in prov and "D-021" in prov and "unreviewed (fix run 4)" in prov)
    check("the PROVISIONAL line says what is reported meanwhile, that a value above the bound is no failure and one below it no pass, and what is still judged",
          "the number of cases above the plate's speed plus 0.1 m/s and the largest excess" in prov and "is not a failure of this test" in prov and "is not a pass" in prov
          and "0 pass-throughs, ahead of the plate, the lower bound, the 2.67 m, the second body" in prov)
    check("the PROVISIONAL line says that Phase 8 must settle it, from the prototypes, and that the user decides",
          "**Phase 8 must settle it:**" in prov and "from the prototypes of gate G8.1" in prov and "the user decides" in prov)
    for name in ("Setup", "Step and platforms", "Ranges", "Expected", "Catches", "Negative check"):
        check(f"AT-10-08: '{name}' is word for word what fix run 3 left", field(now, name) == field(end3, name) != "")
    for rel in ("docs/spec/MATH.md", "docs/spec/ARCHITECTURE.md", "docs/spec/NETCODE.md", "docs/spec/DETERMINISM.md", "docs/spec/FFI.md", "docs/benchmarks/BENCHMARKS.md"):
        check(f"the solver and the rest of the specs are not changed: {rel} is character for character what fix run 3 left",
              read(rel).replace("\r\n", "\n") == at_rev(rel, REV3).replace("\r\n", "\n"))
    part, rows = provisional_rule(acc)
    row = [r for r in rows if r[0].startswith("AT-10-08")]
    check("ACCEPTANCE section 1 defines PROVISIONAL under a heading that is marked, and its table has a row for AT-10-08 that names Phase 8",
          "unreviewed (fix run 4)" in part.split("\n")[0] and len(row) == 1 and "box, a capsule or a hull" in row[0][1] and "upper speed bound" in row[0][2]
          and "D-021" in row[0][3] and "Phase 8" in row[0][4])
    check("the rule says: still run, reported, not a failure and not a pass, the rest judged as written, the named phase must settle it, only the user marks",
          all(w in flat(part) for w in ("drawn and run like every other case", "What is measured is reported", "**not a failure**", "**not a pass**",
                                        "Everything else in the same test is judged as written", "**must settle**", "Only the user makes an item PROVISIONAL")))
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10, item 17 says what the user chose for O-4", "**O-4 after fix run 4: the user chose (d) with a safeguard" in sec10 and "The solver was not changed" in sec10)
    d21 = flat(between(read("docs/DECISIONS.md"), "### D-021", "## Questions to post"))
    check("D-021 says how point 1 was carried out, what was chosen inside it, and what Phase 8 needs for it",
          "**Point 1 (O-4): how it was carried out**" in d21 and "**Chosen by me inside that:**" in d21 and "**What Phase 8 needs for it" in d21 and "**A caution for Phase 8**" in d21)
    status = flat(read("docs/STATUS.md"))
    check("STATUS.md has the reminder for Phase 8, as the roadmap is locked", "**In Phase 8: settle the PROVISIONAL items**" in status and "AT-10-08, the upper speed bound for a box, a capsule and a hull" in status
          and "The roadmap is locked and has no line for this" in status)


def o1p():
    """Fix run 4, item 3 (the user's decisions D-021, points 2 and 4): O-1 is left as a known limit. The stay cases at the
    corner of AT-08-03's stay range are PROVISIONAL (revisited in Phase 8); the range is not narrowed, option (b) is not
    written out, no rule is changed; and the two 1 mm limits stay as written."""
    acc, acc3 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV3)
    now, end3 = dict(at_blocks(acc))["AT-08-03"], dict(at_blocks(acc3))["AT-08-03"]
    prov, tol, tol3 = provisional(now), field(now, "Tolerance"), field(end3, "Tolerance")
    check("O-1 as fix run 3 left it (8453f1b): the test had no PROVISIONAL line, and the corner cases were judged like every other stay case",
          "PROVISIONAL" not in end3 and "10 of 60 modelled boxes still slide away" in flat(end3))
    check("AT-08-03 has a PROVISIONAL line for the stay cases at the corner of the stay range, and it is marked",
          "**the stay cases at the corner of the stay range.**" in prov and "D-021, point 2" in prov and "unreviewed (fix run 4)" in prov)
    check("the PROVISIONAL line says which cases the corner cases are, with the three limits the documents have used for the corner since fix run 2",
          "`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and `b / c = 1.5 tan(theta)`" in prov and "at any slope and base" in prov
          and "(`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s`, `b / c = 1.5 tan(theta)`)" in flat(end3))
    check("the PROVISIONAL line says what is reported meanwhile, that the corner is a known limit, and that Phase 8 revisits it",
          "how many move 1 mm or more in the settling or in the 5 s after it, and the largest move" in prov and "**known limit** (O-1)" in prov and "**Phase 8 revisits it**" in prov
          and "is not a failure of this test" in prov and "is not a pass" in prov)
    check("the PROVISIONAL line says what was not changed: the range, the rules, option (b)",
          "the stay range is not narrowed" in prov and "no rule of `MATH.md` 9.1 to 9.3 changed" in prov and "option (b) of D-018 is not written out" in prov)
    for name in ("Setup", "Step and platforms", "Ranges", "Expected", "Catches", "Negative check"):
        check(f"AT-08-03: '{name}' is word for word what fix run 3 left" + (" (the range is not narrowed)" if name == "Ranges" else ""), field(now, name) == field(end3, name) != "")
    added = "Decided in fix run 4 (the user, 2026-12-04, D-021, point 4; unreviewed (fix run 4)): the two 1 mm limits stay as written. The stricter option is not taken."
    check("AT-08-03: the two 1 mm limits are kept as written: 'Tolerance' is fix run 3's text word for word, plus the one sentence that says the user decided it",
          tol.strip() == (tol3.strip() + " " + added) and "the 1 mm above, for the settling and again for the 5 s after it" in tol)
    open3 = flat(end3[end3.index("- Open after fix run 3"):])
    open_now = flat(now[now.index("- Open after fix run 3"):now.index("- PROVISIONAL (")])
    check("AT-08-03: the line 'Open after fix run 3' is word for word what fix run 3 left", open_now.strip() == open3.strip())
    math_, math3 = read("docs/spec/MATH.md"), at_rev("docs/spec/MATH.md", REV3)
    check("no rule is changed: MATH 9.1 to 9.3 are character for character what fix run 3 left",
          between(math_, "**9.1 Coulomb friction", "**9.4") == between(math3, "**9.1 Coulomb friction", "**9.4"))
    dec = read("docs/DECISIONS.md")
    check("option (b) is not written out: D-018 is character for character what fix run 3 left and still names (b) as not taken",
          between(dec, "### D-018", "### D-019") == between(at_rev("docs/DECISIONS.md", REV3), "### D-018", "### D-019") and "**Not taken because the user decided (a).**" in flat(between(dec, "### D-018", "### D-019")))
    part, rows = provisional_rule(acc)
    row = [r for r in rows if r[0].startswith("AT-08-03")]
    check("ACCEPTANCE section 1: the table has a row for AT-08-03's corner cases that names Phase 8",
          len(row) == 1 and "`tan(theta) = 0.9 mu_s`, `mu_k = 0.5 mu_s` and `b / c = 1.5 tan(theta)`" in row[0][1] and "Every other stay case is judged" in row[0][2]
          and "D-021, point 2" in row[0][3] and "Phase 8" in row[0][4])
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10, item 13 says what the user decided, that only the corner itself is marked, and that scene 5 is not PROVISIONAL",
          "**O-1 after fix run 4: left as a known limit" in sec10 and "only the corner itself is marked" in sec10 and "scene 5 of `MATH.md` 8.7 is not PROVISIONAL" in sec10)
    d21 = flat(between(dec, "### D-021", "## Questions to post"))
    check("D-021 says how points 2 and 4 were carried out, which cases the run took 'the corner cases' to be, and that scene 5 is not made PROVISIONAL",
          "**Point 2 (O-1): how it was carried out**" in d21 and "**Chosen by me inside that: which cases \"the corner cases\" are.**" in d21
          and "**Not made PROVISIONAL: scene 5 of `MATH.md` 8.7.**" in d21 and "**Point 4 (AT-08-03's two limits): how it was carried out**" in d21)
    status = flat(read("docs/STATUS.md"))
    check("STATUS.md has the second item of the reminder for Phase 8", "**AT-08-03, the stay cases at the corner of the stay range**" in status and "Phase 8 revisits them" in status)


def near():
    """Fix run 4, item 4 (the user's decision D-021, point 3): the near side of AT-08-01's distance gets the second term,
    v0 h / 7, with its derivation; and the modelled sphere at the 1.86% place was checked again."""
    acc, acc3 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV3)
    now, end3 = dict(at_blocks(acc))["AT-08-01"], dict(at_blocks(acc3))["AT-08-01"]
    tol, tol3 = field(now, "Tolerance"), field(end3, "Tolerance")
    check("the near side as fix run 3 left it (8453f1b): `d - 2%` with no term, and the text said the derived lag is 2.08% of d at one place",
          "`d` between `d - 2%` and `d + 2% + 5 v0 h_tick / 7`" in tol3 and "v0 h / 7`" not in tol3.split("Reason:")[0] and "2.08% of `d`" in tol3)
    check("AT-08-01: the near side has the term v0 h / 7, the far side has the tick term it had, and the 2% is on both sides",
          tol.startswith("- Tolerance: v within 1% + `mu g h`; t within 2 ticks; `d` between `d - 2% - v0 h / 7` and `d + 2% + 5 v0 h_tick / 7`. Reason: friction acts in whole steps."))
    check("AT-08-01: the speed and time limits are the ones fix run 3's text had", tol3.startswith("- Tolerance: v within 1% + `mu g h`; t within 2 ticks; `d` between "))
    check("AT-08-01 gives the derivation of the near-side term in four steps, and it is marked",
          "**The step term on the near side (fix run 4; the user's decision of 2026-12-04, D-021, point 3; unreviewed (fix run 4)).**" in tol and "DERIVED: 1. In one step the solver first takes `mu g h` off" in tol
          and "`v0 t - mu g t^2 / 2 - mu g h t / 2`" in tol and "`mu g h t* / 2 = v0 h / 7`" in tol and "`tau >= 0`" in tol and "on the near side only" in tol)
    g = 9.81
    d_of = lambda v0, mu: 12 * v0 * v0 / (49 * mu * g)
    share = lambda v0, mu, sub: (v0 / (sub * 60) / 7) / d_of(v0, mu)
    check("the sizes the test quotes for the near-side term are the formula's", "`0.0238 mu / v0` of `d`" in tol and "2.15% at `v0` 1, `mu` 0.9" in tol and "0.024% at `v0` 10, `mu` 0.1" in tol
          and "up to 8.6% with one substep" in tol and "a twentieth at 4 substeps" in tol
          and round(share(1.0, 1.0, 4), 4) == 0.0238 and round(100 * share(1.0, 0.9, 4), 2) == 2.15 and round(100 * share(10.0, 0.1, 4), 3) == 0.024
          and round(100 * share(1.0, 0.9, 1), 1) == 8.6 and abs((1.0 / 240 / 7) / (5 * 1.0 / 7 / 60) - 1 / 20) < 1e-15,
          f"{share(1.0, 1.0, 4):.5f}, {100 * share(1.0, 0.9, 4):.3f}%, {100 * share(10.0, 0.1, 4):.4f}%, {100 * share(1.0, 0.9, 1):.2f}%")
    v_edge = (7 * 0.9 * g / 2) * 2 / 60
    lag, tick = (v_edge / 240 / 7) / d_of(v_edge, 0.9), (5 * v_edge / 7 / 60) / d_of(v_edge, 0.9)
    check("the numbers at the 1.86% place are the formula's: the lag is 2.08% of d, the limit there 4.08%, and one tick of rolling 41.7%",
          "the limit there is now 4.08% of `d`" in tol and "41.7% short" in tol and "1.86% short at that place" in tol and "uses 0.46 of it" in tol
          and round(100 * lag, 2) == 2.08 and round(100 * (0.02 + lag), 2) == 4.08 and round(100 * tick, 1) == 41.7 and round(0.0186 / (0.02 + lag), 2) == 0.46,
          f"lag {100 * lag:.3f}%, limit {100 * (0.02 + lag):.3f}%, one tick {100 * tick:.2f}%, 1.86 / {100 * (0.02 + lag):.2f} = {0.0186 / (0.02 + lag):.3f}")
    check("AT-08-01 says what the near-side term costs", "**What this term costs, stated:**" in tol and "is still rejected" in tol)
    check("AT-08-01 no longer says that the near side has no term", "The near side has no term" not in tol and "The near side has no term" in tol3)
    first, second = "**The near side has no term", "**The step term on the near side"
    head3, head4 = tol3[:tol3.index(first)], tol[:tol.index(second)]
    check("AT-08-01: up to the near-side paragraph the field is fix run 3's but for the limit itself and three words in the derivation of the tick term",
          head4.replace("`d - 2% - v0 h / 7` and", "`d - 2%` and").replace("Hence this term is on the far side only.", "Hence one term, on the far side only.") == head3)
    tail3, tail4 = tol3[tol3.index('"The slip is gone"'):], tol[tol.index('"The slip is gone"'):]
    check("AT-08-01: the sentence on 'the slip is gone' is word for word what fix run 3 left", tail3.strip() == tail4.strip() != "")
    for name in ("Setup", "Step and platforms", "Ranges", "Expected", "Catches", "Negative check"):
        check(f"AT-08-01: '{name}' is word for word what fix run 3 left", field(now, name) == field(end3, name) != "")
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10, item 14 says the near side now has its term", "**O-2 after fix run 4: the near side has its term" in sec10 and "`d - 2% - v0 h / 7`" in sec10)
    d21 = flat(between(read("docs/DECISIONS.md"), "### D-021", "## Questions to post"))
    check("D-021 says how point 3 was carried out, that its 'before' is a derived trace and not a failing model run, and what the re-check gave",
          "**Point 3 (AT-08-01's near side): how it was carried out**" in d21 and "is a derived trace and not a failing model run" in d21 and "0.46 of the limit" in d21)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   the near side reproduced on fix run 3's rule: at its worst place the derived lag v0 h / 7 is more than the 2%, so a sphere that shows all of it is outside `d - 2%`: "
                 "the lag can be 2.08% of d against a limit of 2%: outside by 0.08% of d. This model: 1.86% short",
                 "ok   the derivation of the near-side term: n steps that each take mu g h off the speed and then move the sphere end mu g h t / 2 behind v0 t - mu g t^2 / 2, "
                 "and at t* = 2 v0 / (7 mu g) that is v0 h / 7",
                 "ok   AT-08-01 with the near-side term: every sphere is between d - 2% - v0 h / 7 and d + 2% + 5 v0 h_tick / 7: near side: at most 0.15 of its limit (0.19 of the 2% alone); "
                 "far side: at most 0.87, as before",
                 "ok   the modelled sphere at the 1.86% place passes with the near-side term: 1.86% short of d against a limit of 4.08% of d there: 0.46 of the limit; "
                 "a sphere that shows the whole lag: 0.51 of it",
                 "ok   the near side is not opened as far as the far side: a sphere that is one tick of rolling short of d is still outside the limit: "
                 "at that place one tick of rolling is 41.7% of d; the near-side limit is 4.08%",
                 "The term at 60 Hz and 4 substeps is 0.0238 mu / v0 of d: 2.15% at v0 1, mu 0.9, and 0.024% at v0 10, mu 0.1. With 1 substep: 8.6% at v0 1, mu 0.9."):
        check(f"the saved script output has: {line[:100].replace('ok   ', '')}...", line in out)
    check("the saved script output is of the whole script and has no failure", out.rstrip().endswith("ALL CHECKS PASSED") and "FAIL" not in out)


def prov():
    """Fix run 4, item 5 (D-021, point 5): ACCEPTANCE.md has a short table of every PROVISIONAL item (test, case, reason,
    phase that settles it), so that the gates of those phases cannot take them for failures by accident."""
    acc = read("docs/spec/ACCEPTANCE.md")
    part, rows = provisional_rule(acc)
    blocks = at_blocks(acc)
    with_line = sorted(tid for tid, b in blocks if provisional(b))
    in_table = sorted(r[0].split(" ")[0] for r in rows)
    head = [c.strip() for c in [l for l in part.split("\n") if l.startswith("| Test")][0].strip("|").split("|")]
    check("the table has the columns the user asked for: test, case, reason, phase that settles it",
          head == ["Test, and the gate that runs it", "Case", "What is not judged until it is settled", "Reason", "Phase that settles it"], " | ".join(head))
    check("the table lists every PROVISIONAL item: the tests with a line '- PROVISIONAL' and the rows of the table are the same tests",
          with_line == in_table and len(in_table) == len(set(in_table)) > 0, f"{len(rows)} rows: {' '.join(in_table)}; tests with the line: {' '.join(with_line)}")
    check("every row is filled and names the phase that settles it", all(len(r) == 5 and all(len(c) >= 10 for c in r) and re.search(r"\*\*Phase \d+\.\*\*", r[4]) for r in rows))
    check("every row names the gate that runs the test, so that gate cannot take the item for a failure", all(re.match(r"AT-\d\d-\d\d \(G\d+\.\d+, Phase \d+\)$", r[0]) for r in rows),
          "; ".join(r[0] for r in rows))
    for tid, b in blocks:
        if provisional(b):
            line, row = provisional(b), [r for r in rows if r[0].startswith(tid)][0]
            phase = re.search(r"Phase \d+", row[4]).group(0)
            check(f"{tid}: the test's own line names the same phase as its row ({phase}) and points to section 1", phase in line and "section 1" in line)
    others = sorted(tid for tid, b in blocks if "PROVISIONAL" in b and not provisional(b))
    check("no other test uses the word PROVISIONAL", not others, " ".join(others))
    sec3 = between(acc, "## 3. Tests by phase", "## 4. Gate items that are not automated tests")
    p8 = flat(between(sec3, "### Phase 8. Solver, friction, bouncing", "**AT-08-01."))
    check("the Phase 8 part of section 3 says that Phase 8 must settle both items, and names the one that is a Phase 10 test",
          "**Phase 8 must settle the PROVISIONAL items" in p8 and "AT-08-03" in p8 and "AT-10-08" in p8 and "which is a Phase 10 test" in p8 and "unreviewed (fix run 4)" in p8)
    top = flat(acc[:acc.index("## 1. Rules for every test")])
    check("the first lines of ACCEPTANCE.md say what fix run 4 changed, that nobody has reviewed it, and that the file is not locked",
          "**Fix run 4 (2026-12-04)**" in top and "**nobody has reviewed it**" in top and "Fix run 4 did not lock this file" in top and "A gate counts them neither as failures nor as passes" in top)
    check("section 1 says PROVISIONAL is not [PROPOSED]", "PROVISIONAL is not [PROPOSED]" in part)
    acc3 = at_rev("docs/spec/ACCEPTANCE.md", REV3)
    then, now = dict(at_blocks(acc3)), dict(blocks)
    changed = sorted(t for t in now if now[t] != then.get(t))
    check("fix run 4 changed three tests and no other: AT-08-01, AT-08-03 and AT-10-08; none was added or removed", changed == ["AT-08-01", "AT-08-03", "AT-10-08"] and len(now) == len(then) == 93,
          f"{len(now)} tests; changed: {' '.join(changed)}")
    check("KT-2 and KT-3 are character for character what fix run 3 left",
          between(acc, "## 2. The two kill tests", "## 3. Tests by phase") == between(acc3, "## 2. The two kill tests", "## 3. Tests by phase"))


def plain():
    """Fix run 4, item 6: docs/phases/phase-01/DECISIONS-FOR-ANDREW.md lists D-009 to D-021 in plain language: for each,
    what it decides, what happens if the user says no, and the run's recommendation. A text check cannot tell whether
    the language is plain or the summary right; it checks that nothing is missing and that the quoted facts are the
    ones DECISIONS.md has."""
    page, dec = read("docs/phases/phase-01/DECISIONS-FOR-ANDREW.md"), read("docs/DECISIONS.md")
    check("the page says that it is unreviewed (fix run 4) and that DECISIONS.md is right where the two differ",
          "unreviewed (fix run 4)" in flat(page[:600]) and "where they differ, that file is right" in flat(page[:600]))
    entries = re.findall(r"^\*\*(D-\d\d\d)(?::\*\*|\*\* \(yours, (\d{4}-\d\d-\d\d)\):) (.*?)(?=^\*\*D-\d\d\d|^A yes becomes)", page, re.M | re.S)
    ids = [e[0] for e in entries]
    check("the page has one entry for each of D-009 to D-021, in order", ids == ["D-%03d" % i for i in range(9, 22)], " ".join(ids))
    for did, date, body in entries:
        body = flat(body)
        head = [l for l in dec.split("\n") if l.startswith(f"### {did}:")][0]
        nxt = "## Questions to post" if did == "D-021" else "### D-%03d" % (int(did[2:]) + 1)
        approved = "Approved by user: yes" in flat(between(dec, f"### {did}:", nxt))
        ok = "**If no" in body and "**I recommend" in body and len(body.split("**If no")[0].split()) >= 8
        if date:      # the page calls it the user's own: DECISIONS.md must say so, with the same date, and the page must say what is open inside it
            ok = ok and approved and date in head and "**Open inside it:**" in body
        else:         # the page says it waits for a yes or no: DECISIONS.md must not have it approved
            ok = ok and not approved
        check(f"{did}: what it decides, what happens on a no, a recommendation; and its status is the one DECISIONS.md gives ({'yours, ' + date if date else 'waiting'})", ok)
    d = flat(dec)
    facts = (("D-011: 30% of the rotation energy in 10 s", "lost 30%" in page and "lost 30% of the rotation energy" in d),
             ("D-015: nineteen differences", "nineteen differences" in page and "Read the nineteen differences before you lock the file" in d and "19. KT-3's spring" in d),
             ("D-016: 4 km and MPL-2.0", "4 km working range" in flat(page) and "working range 4 km" in d and "MPL-2.0" in page and "`cbindgen` MPL-2.0" in d),
             ("D-018: 19% is the model's 18.7%", "(19% in the model)" in flat(page) and "by 18.7% in the median case" in d),
             ("D-019: 0.14 m/s", "0.14 m/s" in page and "0.14 m/s at 60 Hz with 4 substeps" in d),
             ("D-020: 16 of 60, then 10", "16 of 60 modelled boxes slide away, not 10" in flat(page) and "from 16 of 60 to 10 of 60" in d),
             ("D-014: the favourite is predicted to fail one hurdle on one case", "fails one hurdle on one case" in flat(page) and "Soft Step is still predicted to fail scene 5's hurdle on that case" in d))
    for name, ok in facts:
        check(f"the page's numbers are the ones DECISIONS.md has: {name}", ok)
    words = len(page.split())
    explained = [w for w, phrase in (("step", "A *step* is one tick"), ("save", "A *save* is a copy"), ("drift apart", "*drift apart* when"), ("EPA", "EPA, a standard way to measure"),
                                     ("convex", "convex shapes (no dents)"), ("solver", "the solver works out the forces"), ("kill tests", "kill tests (run on other engines"),
                                     ("rollback", "going back a few steps (rollback)"), ("PROVISIONAL", "PROVISIONAL: run and reported, not pass or fail"),
                                     ("friction limit", "limit (the most grip there is)")) if phrase in flat(page)]
    check("each of ten terms of the trade the page uses comes with its explanation", len(explained) == 10, f"{len(explained)} of 10: {', '.join(explained)}")
    check("the page is short: under 900 words (one page in small print; the count is reported, not hidden)", words < 900, f"{words} words, {len(page.splitlines())} lines")


def notes4():
    """The report of fix run 4. It fails until the run's last step, by design."""
    notes = read("docs/phases/phase-01/NOTES.md")
    check("NOTES is fix run 4's report", bool(re.search(r"^- Run type: \*\*fix\*\* \(fix run 4", notes, re.M)))
    for item in ("D-021", "O-4", "O-1", "AT-08-01", "AT-08-03", "PROVISIONAL table", "DECISIONS-FOR-ANDREW.md", "Marks and check scripts"):
        check(f"NOTES has a filled row for the item '{item}'", bool(re.search(r"^\| %s \| [^|\n]{40,}\| [^|\n]{20,}\|$" % re.escape(item), notes, re.M)))
    check("NOTES is complete: nothing is 'not started' and the file does not say it is half written",
          "| not started |" not in notes and "is being written as fix run 4 goes" not in notes)
    for head in ("## Result in three lines", "## Gate criteria and evidence", "## Review findings handled (fix runs only)", "## Deviations from the spec or plan", "## BLOCKED",
                 "## Known limits", "## Benchmarks", "## Scenes to open", "## What I am least sure about", "## Questions for the user", "## Plain-language explanation"):
        check(f"NOTES has the template's section '{head[3:]}'", ("\n" + head + "\n") in notes)
    check("NOTES shows the output of the final gate check of fix run 4", "gate.py check --phase 1 --type fix" in notes and "FINAL GATE CHECK OF FIX RUN 4" in notes)
    rows = {m.group(1) for m in re.finditer(r"^\| (G1\.\d)[^\n]*", notes, re.M)}
    check("NOTES has a row for each gate item G1.1 to G1.8", all(f"G1.{i}" in rows for i in range(1, 9)), " ".join(sorted(rows)))
    check("NOTES has the list of changed files, and what is still unfixed, each written as a known limit",
          "## Files changed in fix run 4" in notes and "## Still unfixed" in notes and notes[notes.index("## Still unfixed"):].count("**Known limit") >= 4)
    check("NOTES lists the PROVISIONAL items with the phase that settles them", "PROVISIONAL" in notes and "Phase 8" in notes[notes.index("## Known limits"):])
    check("NOTES claims nothing about Rust", "No Rust test ran" in notes or "no Rust test ran" in notes)


def numbers(rev="2ebaf62"):
    """A report, not a check: for every test, the numbers it had at git revision `rev` and no longer has,
    and the numbers it has now and did not have then. Used in the fix run to see that no range or limit
    was dropped without a finding, and to list every number that is new.
    Run:  python -I docs/phases/phase-01/check_spec_docs.py NUMBERS"""
    import subprocess
    old = subprocess.run(["git", "-C", ROOT, "show", rev + ":docs/spec/ACCEPTANCE.md"], capture_output=True, check=True).stdout.decode("utf-8")
    new = read("docs/spec/ACCEPTANCE.md")
    token = re.compile(r"(?<![A-Za-z0-9-])\d[\d,]*(?:\.\d+)?(?:e-?\d+)?")

    def nums(text):
        text = re.sub(r"AT-\d\d-\d\d|G\d+\.\d+|BC-\d+|KT-\d|D-\d+|P\d\d|section \d+|`MATH.md` [\d.]+", " ", text)
        return {t.rstrip(".,") for t in token.findall(text)}
    newb = dict(at_blocks(new))
    dropped = added = 0
    for tid, body in at_blocks(old):
        gone = sorted(nums(body) - nums(newb.get(tid, "")))
        came = sorted(nums(newb.get(tid, "")) - nums(body))
        dropped += bool(gone)
        added += bool(came)
        if gone:
            print(f"    {tid}: GONE since {rev}: {' '.join(gone)}")
        if came:
            print(f"    {tid}: new since {rev}: {' '.join(came)}")
    print(f"    tests that lost a number since {rev}: {dropped} of {len(newb)}; tests with a new number: {added}")


CHECKS = {"R1": r1, "R2": r2, "R3": r3, "R4": r4, "R5": r5, "R6": r6, "R7": r7, "R8": r8, "R9": r9, "R10": r10, "R11": r11, "R12": r12, "R13": r13, "R14": r14, "R15": r15, "R16": r16, "R17": r17, "R18": r18, "R19": r19, "R20": r20, "R21": r21, "R22": r22,
          "N1": n1, "N2": n2, "N3": n3, "N4": n4, "N5": n5, "N6": n6, "N7": n7, "N8": n8, "N9": n9, "N10": n10, "N11": n11, "NOTES": notes2, "O1": o1, "O2": o2, "O3": o3, "MARKS3": marks3, "NOTES3": notes3,
          "D21": d21, "O4": o4, "O1P": o1p, "NEAR": near, "PROV": prov, "PLAIN": plain, "MARKS4": marks4, "NOTES4": notes4, "NUMBERS": numbers,
          "NUMBERS2": lambda: numbers("fe78bcd"),       # the same report against the text that review 2 read (fix run 2)
          "NUMBERS3": lambda: numbers(REV2),            # and against the text that fix run 3 started from
          "NUMBERS4": lambda: numbers(REV3)}            # and against the text that fix run 4 started from


def main():
    wanted = [a.upper() for a in sys.argv[1:]] or [k for k in CHECKS if not k.startswith("NUMBERS")]
    print("check_spec_docs.py: text checks for the Phase 1 fix run")
    for key in wanted:
        print(f"\n{key}")
        CHECKS[key]()
    print()
    if FAILS:
        print(f"{len(FAILS)} CHECK(S) FAILED")
        sys.exit(1)
    if not all(k.startswith("NUMBERS") for k in wanted):
        print("ALL TEXT CHECKS PASSED" if not sys.argv[1:] else "TEXT CHECKS OF " + " ".join(wanted) + " PASSED")


if __name__ == "__main__":
    main()
