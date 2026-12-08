#!/usr/bin/env python3
"""Document checks for the Phase 1 fix runs (review files P01-fresh-context-REVIEW.md, groups R1 to R22, and
P01-fresh-context-REVIEW-2.md, groups N1 to N11 and NOTES, added in fix run 2; groups O1 to O3 and NOTES3, added in
fix run 3 for the open points O-1 to O-3 of fix run 2's NOTES.md; groups D21, O4, O1P, NEAR, PROV, PLAIN, MARKS4 and
NOTES4, added in fix run 4 for the user's decisions of 2026-12-04, D-021; groups D22, RULE5, SWEEP5, T5, MINOR5, KEEP5,
MARKS, NOTES5 and SELF, added in fix run 5 for the user's decisions of 2026-12-04 on review 3, D-022; groups D23, KT6,
PROV6, LIMITS6, MINOR6, GATE6, KEEP6 and NOTES6, added in fix run 6 for D-023; groups APPROVAL7, D24, BC36, WORDING7,
STATUS7 and NOTES7, added in the approval run for the user's order dated 2026-12-05).

The approval run recorded the user's yes to D-009 to D-023. The checks of earlier groups that pinned "not yet approved"
now pin the approval, and the checks that compare DECISIONS.md with an earlier run's text take the approval run's
paragraphs back first (decisions_but_approval; group APPROVAL7 checks that nothing else changed). The list of changed
checks is in docs/phases/phase-01/NOTES.md of that run.

Fix run 5 (review 3, finding m3) took out every check that could not fail on today's text: the groups NOTES, NOTES3 and
NOTES4 and the lines of R22 and MARKS3 that read only an earlier run's files in git history, the checks that read only
constants, and the checks that D-022 made untrue. The list is in docs/phases/phase-01/NOTES.md. Group SELF now fails
if such a check comes back. The earlier forms of this script are in git history (34a57de is the end of fix run 4).

NOT engine code. Plain Python, standard library only. It reads the spec documents and tests
statements about their TEXT (is a field there, is a number the same in two files). It cannot
tell whether a sentence is true.
Run:  python -I docs/phases/phase-01/check_spec_docs.py            (every check)
      python -I docs/phases/phase-01/check_spec_docs.py R8 R11     (only those findings)
Exit code 1 if any check fails.
"""
import contextlib
import io
import math
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
FAILS = []


PROBE = False        # True only inside group SELF: there every file as it is today reads as empty text


def read(rel):
    """A file as it is today. (Inside group SELF: empty text; see self_test.)"""
    if PROBE:
        return ""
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
REV4 = "34a57de"     # the end of fix run 4: the text that fix run 5 started from (review 3, 2a58e02, added only its own file)
REV5 = "c9349ca"     # the end of fix run 5: the text that fix run 6 started from (review 4, d6301cc, added only its own file)
REV6 = "9d989b1"     # the end of fix run 6: the text that the approval run started from (review 5, c17642a, added only its own file)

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
    # Approval run: the user approved D-014 on 2026-12-05. This check pinned "not yet"; it now pins the approval (group APPROVAL7 has the whole line).
    check("D-014 is updated, marked unreviewed (fix run), and approved by the user on 2026-12-05", "unreviewed (fix run)" in d014 and YES7 in d014 and "4 ms" in d014
          and "Approved by user: not yet" not in d014)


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
    d18 = between(dec, "### D-018", "### D-019") if "### D-018" in dec else ""
    # Fix run 5: D-018 was rewritten on the user's decision D-022. Its rule at the limit is the user's; the rest is proposed.
    # Approval run: the user approved D-018 in full on 2026-12-05. This check pinned "**Not yet approved:**"; it now pins the approval.
    check("the change is recorded as a decision (D-018): its rule at the limit is the user's since 2026-12-04 (D-022), and the whole entry is approved since 2026-12-05",
          "unreviewed (fix run 5)" in d18.split("\n")[0] and "since 2026-12-04 (D-022, point 1)" in flat(d18) and YES7 + ", **in full**" in flat(d18)
          and "**Not yet approved:**" not in d18)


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
        check(f"{rel} is there and has no unfilled placeholder", len(text) > 2000 and not left and "@@" not in text, " ".join(left))
    # Fix run 5 (review 3, finding m3): four checks stood here that read the first fix run's NOTES.md in git history
    # (fe78bcd). They could not fail on today's text and were taken out. That report is in git history.



def n1():
    math_ = read("docs/spec/MATH.md")
    s91 = flat(between(math_, "**9.1 Coulomb friction", "**9.2 Tangent basis"))
    s92 = flat(between(math_, "**9.2 Tangent basis", "**9.3 Static and kinetic"))
    s93 = flat(between(math_, "**9.3 Static and kinetic", "**9.4"))
    # Fix run 5 (the user's decision D-022): the two branches at the limit were replaced by the exact law for one point.
    check("MATH 9.1 (fix run 5, D-022): over the limit the impulse is the exact law for one point, by five Newton steps from a fixed start with no early exit",
          "else: j_t <- the impulse of size L that opposes the slip it leaves behind: Coulomb's law for this one point" in s91
          and "FRICTION_NEWTON_STEPS = 5. No test ends the steps early." in s91 and "c = (1 - ell) / (u . K_t^-1 u) step 1, from the fixed start c = 0" in s91
          and "j_t <- L w / |w|" in s91 and "j_t <- -L s / |s|" not in s91.split("**Rewritten in fix run 5")[0])
    check("MATH 9.1 keeps the 2x2 solve inside the limit", "if |j*| <= L: j_t <- j*" in s91 and "j* = j_t - K_t^-1 s" in s91)
    check("MATH 9.1 no longer scales the solved vector for every point over the limit", "j_t <- j_t (mu j_n / |j_t|)" not in s91)
    check("MATH 9.1 says that nothing divides by a small number, and what the rule gives when L is zero",
          "**No division by a small number.**" in s91 and "With `L = 0`: `ell = 0`, the steps run on `c I`, and the last line gives the zero vector. Nothing divides by `L`." in s91)
    # Fix run 5: 9.1 no longer has a "slides" test. What fix run 2's text said of it ("no new state") was checked here on
    # git history until fix run 5; that part read no file as it is today and was taken out (review 3, finding m3).
    math2 = at_rev("docs/spec/MATH.md", REV2)
    s93_2 = flat(between(math2, "**9.3 Static and kinetic", "**9.4"))
    check("MATH 9.1 no longer asks whether a point 'slides': it reads neither STATIC_FRICTION_SPEED nor the sorting of 9.3, and adds no state",
          "**No new constant but the step count, and no new state.**" in s91 and "so 9.1 no longer reads `STATIC_FRICTION_SPEED` or the sorting of 9.3" in s91
          and "Nothing is added to the snapshot or the hash" in s91)
    check("MATH 9.1 states the known limits of the rule and the open point O-1",
          "**Known limit: the two ends of the number range**" in s91 and "**Why five is enough, and where it is not exact.**" in s91
          and "**Not solved by this rule: O-1**" in s91 and "O-1 stays open." in s91)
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
    for line in ("ok   N1 reproduced in this script's own model", "ok   the rule of MATH 9.1 of fix run 4 passes all 63 with AT-08-04's limits unchanged",
                 "ok   AT-08-04: the rule passes all 63 runs with the limits unchanged, under either reading of h",
                 "ok   AT-08-03, 80 random cases: every stay case stays and every slide case has the right acceleration",
                 "ok   scene 5, sliding half of the hurdle: failed with the first rule, cleared with MATH 9.1 of fix run 4",
                 "ok   scene 5: both halves of the hurdle are cleared in this model, and case [44] of M1 stays at 60 and at 120 Hz",
                 "ok   with the limit the impulse is still the same world vector in every basis, in both branches",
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
            if later:
                continue     # fix run 5 (review 3, m3): these three were compared between two git revisions only; groups O1 and O2 check the fields as they are
            if (tid, name) == ("AT-08-03", "Ranges"):       # fix run 5, finding m1: '<' became '<=' and a note says so
                check("AT-08-03: 'Ranges' is word for word what review 2 read, but for the '<=' of fix run 5 (finding m1) and the note that explains it",
                      ranges_but_m1(now[tid])[0] == field(then[tid], name).strip() != "" and "unreviewed (fix run 5)" in ranges_but_m1(now[tid])[1])
                continue
            check(f"{tid}: '{name}' is word for word what review 2 read", field(now[tid], name) == field(then[tid], name) != "")
    check("AT-08-04 has a negative check for the rule that scales the solved vector", "scales the solved vector to the limit" in field(now["AT-08-04"], "Negative check"))
    check("AT-08-10 has the mutation 'branch 3 in place of branch 2'", "branch 3 of `MATH.md` 9.1 used in place of branch 2" in flat(now["AT-08-10"]))
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    acc2 = at_rev("docs/spec/ACCEPTANCE.md", REV2)
    sec10_2 = flat(acc2[acc2.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10 listed O-1 and O-2 as open in fix run 2 (136140d), and items 13 to 15 are still theirs and the rule's known limit's",
          "13. **O-1, open" in sec10_2 and "14. **O-2, open" in sec10_2 and "13. **O-1" in sec10 and "14. **O-2" in sec10 and "15. **Friction at the limit" in sec10)
    dec = read("docs/DECISIONS.md")
    d18 = between(dec, "### D-018", "### D-019")
    # Approval run: the approval line of D-018 was rewritten on the user's yes of 2026-12-05 ("D-018 in full"). This check pinned what was not approved.
    check("D-018 is rewritten for fix run 5, marked, and says what the user decided on 2026-12-04 and that the user approved all of it on 2026-12-05",
          "unreviewed (fix run 5)" in d18.split("\n")[0] and "the exact Coulomb law for one point" in flat(d18) and "since 2026-12-04 (D-022, point 1)" in flat(d18)
          and YES7 + ", **in full**: point 1 as it is written out" in flat(d18) and "**Not yet approved:**" not in flat(d18))
    check("D-018 records the options at the limit, that the user chose (a) and then replaced it by (b), and that O-1 is still open",
          "The user chose (a) on 2026-12-03 (D-019)." in flat(d18) and "**On 2026-12-04 the user replaced it by (b) (D-022).**" in flat(d18)
          and "**Still open after fix run 5: O-1.**" in flat(d18))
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
    for line in ("ok   N2 reproduced: AT-13-07's upper bound `v` is broken at every rate, in more than a quarter of the drops and by more than a quarter of g h_tick",
                 "ok   the review's own counts (a pin on its seed and its order of draws; it adds nothing to the line above): 2,896 of 4,000 drops at 60 Hz",
                 "ok   AT-13-07, new upper bound v + (1 - 1/(2 n_sub)) g h_tick: 0 drops above it, for 1, 2, 4 and 8 substeps: 0 of 12000",
                 "ok   AT-13-07, lower bound v - 1.5 g h_tick (unchanged): 0 drops below it with the sweep",
                 "ok   AT-13-07's impulse tolerance (2% + 2 m g h_tick, unchanged) holds with the sweep",
                 "ok   AT-08-06's tolerance (unchanged) holds with the sweep",
                 "ok   N2, option (ii): the speed at the moment of the hit would keep the old bound"):
        check(f"the saved script output has: {line[5:75]}...", line in out)
    dec = read("docs/DECISIONS.md")
    d17 = flat(between(dec, "### D-017", "### D-018"))
    check("D-017 has the note of fix run 2 and is approved by the user on 2026-12-05 (approval run; this check pinned 'not yet')",
          "Note of fix run 2" in d17 and "end-of-tick" in d17 and YES7 in d17 and "Approved by user: not yet." not in d17)
    d19 = flat(between(dec, "### D-019", "### D-020"))
    check("D-019 has the user's words on N2, which option was chosen and why the other was not",
          "I prefer redefining the reported impact speed" in d19 and "Chosen: the wider bound, derived." in d19 and "Not chosen: the user's preference" in d19)
    sec10 = flat(acc[acc.index("## 10. What I am least sure about"):])
    check("ACCEPTANCE section 10 says the upper bound is wider and the preferred option was not taken", "16. **AT-13-07's upper bound is wider than it was" in sec10)


def n3():
    old12 = flat(between(at_rev("docs/spec/MATH.md"), "## 12. Islands and sleeping", "## 13. Events and impact strength"))
    new12 = flat(between(read("docs/spec/MATH.md"), "## 12. Islands and sleeping", "## 13. Events and impact strength"))
    rule = "the filter still allows the pair, no joint between the two bodies disables their collision (the same condition as in 5.3), and neither body is an awake dynamic body"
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
    # Up to fix run 5 this check read: section J of the saved output is line for line what it was before the loop was rewritten.
    # Fix run 6 rewrote lines of section J for review 4's findings m4 (the two checks of the overlap now say "swept"; a new block
    # for the band that is not swept) and m5 (three checks now read their numbers from ACCEPTANCE.md). So the check names the six
    # lines that are gone, requires every other line to be where it was, and requires the four results of the loop that stood in
    # the rewritten lines to stand in the new ones.
    import difflib
    then5 = at_rev("docs/phases/phase-01/check_spec_math.out.txt", REV5)
    old, new = sec(then), sec(out)
    ops = [o for o in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes() if o[0] != "equal"]
    gone, came = [l for o in ops for l in old[o[1]:o[2]]], [l for o in ops for l in new[o[3]:o[4]]]
    gone6 = ("    ok   fixed rule, pairs that start with a row: the sweep alone keeps the overlap at or under TOI_ALLOWED_OVERLAP (15 mm): ",
             "    ok   fixed rule: the overlap at the end of the tick is at most TOI_ALLOWED_OVERLAP (15 mm): ",
             "  [arithmetic] AT-10-02's amount for a hit through both centres: j = ",
             "    ok   it leaves the two bodies parting at e times the approach speed, with the total momentum unchanged: ",
             "    ok   at 300 N/kg the first 60 Hz tick moves the body farther than the 20 mm contact margin, and its rest depth stays under 20 mm: ",
             "    ok   a body 21 to 30 mm from the wall under 300 N/kg ends its first unswept 60 Hz tick more than 20 mm inside (AT-13-09's mutation): ")
    results = (": deepest 14.93 mm; with only a centre sphere it would be 1043 mm", ": deepest 14.95 mm", ": 52.1 mm; 10.4 mm", ": it ends 22.1 to 31.1 mm past the wall's face")
    check("section J of the saved output: as fix run 5 left it, it is line for line what it was before the loop was rewritten. Fix run 6 rewrote six of its "
          "lines and added lines for review 4's findings m4 and m5; every other line is where it was, and the four results of the loop that stood in the "
          "rewritten lines stand in the new ones",
          sec(then5) == old and len(gone) == 6 and all(sum(l.startswith(g) for l in gone) == 1 for g in gone6)
          and all(sum(r in l for l in gone) == 1 and sum(r in l for l in came) == 1 for r in results)
          and len(new) == len(old) - len(gone) + len(came) and sum(l.startswith("    ok   ") for l in came) - sum(l.startswith("    ok   ") for l in gone) == 2,
          f"{len(old)} lines before; {len(old) - len(gone)} of them unchanged; {len(gone)} rewritten or gone; {len(came)} new; {len(new)} lines now")


def n5():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    rng_now, rng_then = field(now["AT-10-09"], "Ranges"), field(then["AT-10-09"], "Ranges")
    check("AT-10-09: rolling cases have a radius of at least v / (50 rad/s) and speeds of 3 to 25 m/s", "speed 3 to 25 m/s, and the ball's radius is at least `v / (50 rad/s)`" in rng_now)
    check("AT-10-09: the sizes are said to be full extents, and the sliding cases keep their ranges", "full extents" in rng_now and rng_now.startswith(rng_then) and "The sliding cases are unchanged" in rng_now)
    for name in ("Expected", "Tolerance"):
        check(f"AT-10-09: '{name}' is word for word what review 2 read", field(now["AT-10-09"], name) == field(then["AT-10-09"], name) != "")
    s102 = flat(between(read("docs/spec/MATH.md"), "**10.2 The sweep.**", "**10.3 Conservative advancement**"))
    check("MATH 10.2 says that angle(q0, q1) is at most pi and where that lies against the envelope", "at most pi" in s102 and "188 rad/s" in s102)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output has the spin arithmetic before and after", "AT-10-09 as review 2 read it: up to 30 m/s with bodies from 0.05 m: 600 rad/s if 0.05 m is the radius" in out
          and "[by construction, not a check] with 'radius at least v / (50 rad/s)' and rolling speeds of 3 to 25 m/s every rolling ball is inside the envelope" in out)


def n6():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    exp_now, exp_then = field(now["AT-08-06"], "Expected"), field(then["AT-08-06"], "Expected")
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
    check("the saved script output has the scene's arithmetic", "[arithmetic, not a check] with the target 0.5 m or more away the first substep already asks for at least 386 N per kg" in out
          and "[arithmetic, not a check] both are outside the envelope's 50 rad/s at the corner of the range" in out and "52.1 mm and 13.0 mm" in out)


def n8():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    set_now, set_then = field(now["AT-10-08"], "Setup"), field(then["AT-10-08"], "Setup")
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
    check("the saved script output has the cone bound", "ok   N8: the pushed body's centre of mass never comes nearer to the sphere" in out and "scan 2.6736 m, formula 2.6736 m" in out
          and "2.67 m - 1.73 m = 0.94 m" in out and "[arithmetic, not a check] N8 as review 2 read the text" in out)
    check("the open point found on the way (O-3) was in ACCEPTANCE section 10 at the end of fix run 2 (136140d), and item 17 is still about it",
          "**O-3, open: AT-10-08 does not say how the pushed body is turned" in flat(at_rev("docs/spec/ACCEPTANCE.md", REV2)) and "17. **O-3" in flat(read("docs/spec/ACCEPTANCE.md")))


def n9():
    now, then = dict(at_blocks(read("docs/spec/ACCEPTANCE.md"))), dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md")))
    step_now, step_then = field(now["AT-07-05"], "Step and platforms"), field(then["AT-07-05"], "Step and platforms")
    rng_now, rng_then = field(now["AT-07-05"], "Ranges"), field(then["AT-07-05"], "Ranges")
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
    diffs = re.findall(r"^- Diff-(\d+)", sec2, re.M)
    check("ACCEPTANCE section 2 lists Diff-1 to Diff-21, in order (Diff-20: fix run 5, review 3 finding m5; Diff-21: fix run 6, the user's decision D-023, point 1)",
          diffs == [str(i) for i in range(1, 22)], f"{len(diffs)} items")
    items = re.findall(r"^  +(\d+)\. ", between(d15, "**Where it differs", "- Options considered"), re.M)
    check("D-015 lists the same 21 differences, in order", items == [str(i) for i in range(1, 22)], f"{len(items)} items")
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
    # Fix run 6: KT-2's bullet "Settle" was rewritten on the user's order (D-023, point 1: the settle check measures from the
    # settled pose). Group KT6 checks the new bullet. Here it is taken out of both texts, and the rest is compared as before.
    settle, settle_then = settle_bullet(kt), settle_bullet(kt_then)
    check("KT-2 and KT-3 are byte for byte what review 2 read, but for the one added paragraph on stiffness and for KT-2's bullet 'Settle', "
          "which fix run 6 rewrote on the user's order (D-023, point 1)",
          settle != "" and settle_then != "" and settle != settle_then and kt.replace(add, "").replace(settle, "") == kt_then.replace(settle_then, ""),
          f"{len(kt_then)} characters, {len(settle_then)} of them the bullet as it was")
    # Approval run: D-015's approval line and STATUS.md were rewritten, so the two phrases this check looked for are other phrases now. The count is the same.
    check("every count of the differences is twenty-one (DECISIONS, STATUS, the plain-language page), and none says twenty",
          "with all twenty-one differences from D-002's text" in flat(dec) and "the twenty differences" not in flat(dec)
          and "D-015 with its twenty-one differences from D-002's text" in flat(read("docs/STATUS.md")) and "twenty differences" not in flat(read("docs/STATUS.md"))
          and "with twenty-one differences from your wording" in flat(read("docs/phases/phase-01/DECISIONS-FOR-ANDREW.md")))


def n11():
    acc, acc_then = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md")
    kt3, kt3_then = flat(between(acc, "### KT-3.", "## 3. Tests by phase")), flat(between(acc_then, "### KT-3.", "## 3. Tests by phase"))
    k, c = 20 * (2 * math.pi * 5) ** 2, 2 * 20 * 1 * (2 * math.pi * 5)
    check("KT-3 gives the conversion with its mass, and the numbers are the formula's", "k = m (2 pi f)^2 = 20 * 31.416^2 = 19,739 N/m" in kt3
          and "c = 2 z m (2 pi f) = 2 * 20 * 31.416 = 1,257 N s/m" in kt3 and "`m` = 20 kg, the cube's whole mass, however many grabbers hold it" in kt3
          and round(k) == 19739 and round(c) == 1257, f"{k:.1f} N/m, {c:.1f} N s/m")
    check("KT-3 says when defaults still apply and that the form used is recorded", "Only a constraint with no spring setting of either kind runs at its defaults" in kt3
          and "Each run records which form the engine took" in kt3)
    check("the conversion is in the list of differences (Diff-19) and in D-015 (item 19, with the option not taken)",
          "Diff-19 (fix run 2, N11)" in acc and "a share of the mass for each grabber (`m / n`)" in flat(between(read("docs/DECISIONS.md"), "### D-015:", "### D-016:")))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    check("the saved script output holds these values against the equation of motion, and says that the carry models use the same formulas",
          "ok   N11: 19,739 N/m and 1,257 N s/m on 20 kg answer as a critically damped 5 Hz spring does" in out
          and "(not a check: the carry models of sections O and P use the same two formulas" in out)


def o1():
    """Open point O-1 (fix run 3; the user's decision D-020, point 1): AT-08-03 states its start and a settling time, and
    MATH 9.3 no longer makes a point kinetic after one tick above the speed. The count at the corner did not reach 0."""
    math_, math2 = read("docs/spec/MATH.md"), at_rev("docs/spec/MATH.md", REV2)
    acc, acc2 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV2)
    now, end2 = dict(at_blocks(acc)), dict(at_blocks(acc2))
    s93, s93_2 = flat(between(math_, "**9.3 Static and kinetic", "**9.4")), flat(between(math2, "**9.3 Static and kinetic", "**9.4"))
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
    # Fix run 5: "rule (a) stays" was D-020's order. On 2026-12-04 the user replaced the rule at the limit (D-022, point 1).
    check("rule (a) of D-019 no longer stands in MATH 9.1: fix run 5 replaced the rule at the limit on the user's decision D-022, and 9.1 says so",
          rule(math_) != rule(math2) and "j_t <- -L s / |s|" not in rule(math_) and "j_t <- L w / |w|" in rule(math_)
          and "**Rewritten in fix run 5 (review 3, findings M1 and M2; the user's decision of 2026-12-04, D-022; unreviewed (fix run 5)).**" in flat(math_))
    s91 = flat(between(math_, "**9.1 Coulomb friction", "**9.2 Tangent basis"))
    check("MATH 9.1 (fix run 5): there is no third branch any more, the old sentence about it is called false, and the direction at the limit is no longer a cause of O-1",
          "That passed AT-08-04. It also said that the third branch \"is where branch 2 ends, not a second law\". Review 3 showed that this sentence is false (M2)" in s91
          and "**Not solved by this rule: O-1**" in s91 and "nothing was added to it and no range was changed" in s91)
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
    check("AT-08-03: no limit was widened: 1 mm, 5 s, 2% and '0.5 rad/s within 2 s' are the numbers fix run 2's text had, and 'Ranges' is word for word the same "
          "but for the '<=' of fix run 5 (finding m1)",
          ranges_but_m1(b)[0] == field(end2["AT-08-03"], "Ranges").strip() != "" and all(w in exp + tol and w in field(end2["AT-08-03"], "Expected") + field(end2["AT-08-03"], "Tolerance")
                                                                                       for w in ("1 mm", "5 s", "0.5 rad/s within 2 s")) and "`a` within 2%" in tol
          and "`a` within 2%" in field(end2["AT-08-03"], "Tolerance"))
    check("AT-08-03 says what 'settles first' costs and names the stricter option", "up to 2 mm from its placing after 5.5 s" in tol and "stricter option" in tol and "D-020" in tol)
    check("AT-08-03 has a negative check for the limit on the settling", "slides 5 mm down the incline in its first 0.5 s" in field(b, "Negative check"))
    check("AT-08-03 says O-1 is still open after fix run 5, with the counts of the old rule and of the new one, and that no limit was widened",
          "- Open after fix run 3, and still open after fix run 5" in b and "10 of 60 boxes slid away at 60 Hz, 33 of 240 on four sets, 8 of 240 at 120 Hz" in flat(b)
          and "**at 120 Hz 0 of 950 fail; at 60 Hz 11 of 950 fail.**" in flat(b) and "**No limit of this test was widened and no case was removed to hide that.**" in flat(b))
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
    check("D-013 and D-014 have their notes of fix run 3 and are approved by the user on 2026-12-05 (approval run; this check pinned 'not yet')",
          all("fix run 3" in between(dec, a, b_) and "- " + YES7 + "." in between(dec, a, b_) and "Approved by user: not yet." not in between(dec, a, b_)
              for a, b_ in (("### D-013", "### D-014"), ("### D-014", "### D-015"))))
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   O-1 reproduced: at the corner of AT-08-03's stay range the modelled box slides away, the same boxes with either rule: 16 of 60",
                 "ok   O-1 after fix run 3: the change to 9.3 lowers the count and does NOT reach 0 with MATH 9.1 of fix run 4: 10 of 60 fail, and 10 of them slide away for good; 16 before",
                 "ok   no sorting rule can reach 0 with MATH 9.1 of fix run 4: with NO point ever sorted kinetic, boxes still slide away on static friction alone: 3 of 60",
                 "ok   O-1 with MATH 9.1 of fix run 4 on four sets of corner boxes: not 0 at 60 Hz and not 0 at 120 Hz: 33 of 240 fail at 60 Hz (32 slide away), 8 of 240 at 120 Hz (6)",
                 "ok   option (b), not adopted then, with the same 9.3 and the same settling: fewer boxes fail, and at 60 Hz it does not reach 0 either: 8 of 240 fail at 60 Hz (5 slide away)",
                 "ok   option (b) reaches 0 of 240 at 120 Hz",
                 "ok   AT-08-04 checked again after fix run 3: the 63 runs pass with MATH 9.3 as changed",
                 "ok   AT-08-03 checked again after fix run 3: these 80 cases passed with 9.3 and the test as review 2 read them, and pass with both as fix run 3 left them",
                 "ok   scene 5 checked again after fix run 3: the change to 9.3 and the settling do not clear the resting half (the same case as before them)",
                 "ok   O-1, second part: a box placed LINEAR_SLOP deep stays; placed touching, 1 mm deep or 1 mm above, every stay case moves 1 mm or more",
                 "ok   the results of this section do not depend on that reading",
                 "ok   O-1 does not depend on it either"):
        check(f"the saved script output has: {line[5:95]}...", line in out)
    check("the saved output has the numbers that the documents quote for the waiting rules and for option (b) at the corner",
          "3 in a row: 8 (7); 4 in a row: 8 (4); 10 in a row: 8 (3); no point ever kinetic: 8 (3), of 60" in out
          and "the review's option (b), not adopted then: 1 of 60. In the settling: 1 (largest 1.009 mm)" in out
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
                 "ok   the derivation's second step: at that tick every sphere is behind the analytic path, by at most v0 h / 7 (h the substep), and none is ahead of it",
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
    s84 = ("**8.4 The contact row.**", "**8.5 Order of one tick's solve**")
    check("no rule of the solver was changed: MATH 8.4, 8.5 and 9.6 are character for character what fix run 2 left, and 8.6's defaults line too (8.4 but for one "
          "digit that fix run 6 corrected, with a marked note: the third of four gaps a wrong anchor would read is 6.9 mm, not 7.0 mm)",
          s84_but_run6(between(math_, *s84)) == between(math2, *s84).replace("\r\n", "\n") != "" and same("**8.5 Order of one tick's solve**", "**8.6 Defaults")
          and same("**9.6 Restitution.**", "**9.7 Two bodies head-on**") and same("**8.6 Defaults", "`PhysicsSettings.h`). They are not comparable one to one."))
    dec = read("docs/DECISIONS.md")
    d20 = flat(between(dec, "### D-020", "## Questions to post"))
    check("D-020 says which option was chosen for O-3 and why, what the model showed, and that nothing was widened",
          "**Point 4 (O-3)" in d20 and "needs no new number" in d20 and "306 of 900" in d20 and "did not widen the rule" in d20 and "O-4" in d20)
    check("D-017 has its note of fix run 3 and is approved by the user on 2026-12-05 (approval run; this check pinned 'not yet')",
          "Note of fix run 3" in between(dec, "### D-017", "### D-018") and YES7 in flat(between(dec, "### D-017", "### D-018"))
          and "Approved by user: not yet." not in between(dec, "### D-017", "### D-018"))
    script = read("docs/spec/check_spec_math.py")
    check("the check script has the model of the scene in three dimensions", "def push_run" in script and "def section_t" in script and "def push_body" in script)
    out = read("docs/phases/phase-01/check_spec_math.out.txt")
    for line in ("ok   O-3 reproduced in a model of the scene: a box that is hit off its centre of mass does not have the plate's speed 30 ticks later: 214 of 388",
                 "ok   square on, the sphere (one contact point): the speed rule holds in the model of the scene, as it did in one dimension: 0 of 300 outside",
                 "ok   square on, every shape: the LOWER bound of the speed rule (0.98 of the plate's speed) holds, and the body is ahead of the plate: lowest share 0.9998 in 1200 cases",
                 "ok   square on, box, capsule and hull: the UPPER bound (the plate's speed + 0.1 m/s) is NOT met with the solver as MATH 8.5, 8.6 and 9.6 write it. OPEN (O-4): outside in 108 + 109 + 89 = 306 of 900, by up to 2.20 m/s",
                 "ok   the speed rule is right for this scene: with the solve run to the end and no restitution pass at e = 0, every body has the plate's speed: 0 of 120 outside",
                 "ok   two causes, both in the solver as it is written: one pass per substep (the larger part), and the pass of 9.6 run for a pair with restitution 0",
                 "ok   a sphere in this model and the one-dimensional model of section J agree on the speed after the push",
                 "ok   in every case that ends a tick more than TOI_ALLOWED_OVERLAP deep, the body moves more than SPECULATIVE_MARGIN in that tick: it is a swept body there (MATH 10.2), "
                 "so the depth is this model's and not the engine's: 12 turned boxes and 1 square-on case: the body's travel along the plate's normal in that tick is 39 mm or more; "
                 "the deepest turned box is 175.0 mm inside the plate with no sweep"):
        check(f"the saved script output has: {line[5:100]}...", line in out)


MARKED_FILES = ("docs/spec/MATH.md", "docs/spec/ACCEPTANCE.md", "docs/spec/ARCHITECTURE.md", "docs/spec/NETCODE.md", "docs/DECISIONS.md",
                "docs/benchmarks/BENCHMARKS.md")      # the benchmark plan: from fix run 6 on, which changed two of its rows
M1_NOTE = (" (Fix run 5, review 3 finding m1; unreviewed (fix run 5).", "are judged like every other stay case.)")     # how the note starts and ends


def ranges_but_m1(block):
    """AT-08-03's 'Ranges' with fix run 5's one change (review 3, finding m1) taken back: (the field without the note that
    explains the change and with '<=' put back to '<', the note). So the earlier checks that no range was narrowed still
    compare everything else in the field word for word."""
    text = field(block, "Ranges")
    note = between(text, M1_NOTE[0], M1_NOTE[1]) + M1_NOTE[1] if M1_NOTE[0] in text and M1_NOTE[1] in text else ""
    return text.replace(note, "").replace("Stay cases: `tan(theta) <= 0.9 mu_s`.", "Stay cases: `tan(theta) < 0.9 mu_s`.").strip(), note


def decision_entries(dec):
    """DECISIONS.md as {"D-001": its entry, ..., "end": the questions at the end}."""
    head, _, tail = dec.partition("\n---\n\n## Questions to post")
    parts = re.split(r"\n(?=### D-\d\d\d)", head)
    out = {p[4:9]: p for p in parts[1:]}
    out["end"] = tail
    return out


YES7 = "Approved by user: yes, 2026-12-05 (recorded in the approval run)"      # the approval run's line for D-009 to D-018


def approval_par(entry):
    """A decision entry as (everything above its line "- Approved by user", that line with its continuation lines). In
    every entry the approval run touched, that line is the entry's last bullet, so the second part runs to the entry's end."""
    i = entry.rfind("\n- Approved by user")
    return (entry[:i + 1], entry[i + 1:]) if i >= 0 else (entry, "")


def decisions_but_approval(dec):
    """DECISIONS.md with what the approval run did taken back: D-024 taken out, and in each entry that fix run 6 had
    (9d989b1) the approval paragraph put back to the one it had then. Group APPROVAL7 checks that this is ALL the approval
    run did to the file: the result must be fix run 6's text, character for character. The earlier groups that compare an
    entry with an earlier run's text use this form, so they still compare everything above the approval paragraph of
    today's text, character for character. An empty text comes back empty."""
    head, sep, tail = dec.replace("\r\n", "\n").partition("\n---\n\n## Questions to post")
    parts = re.split(r"\n(?=### D-\d\d\d)", head)
    if len(parts) < 2:
        return dec
    then = decision_entries(at_rev("docs/DECISIONS.md", REV6).replace("\r\n", "\n"))
    out = [parts[0]]
    for p in parts[1:]:
        if p[4:9] in then:                                              # an entry that is new in the approval run (D-024) is left out
            out.append(approval_par(p)[0] + approval_par(then[p[4:9]])[1])
    return "\n".join(out) + sep + tail


def at0803_but_approval(block):
    """AT-08-03 with the two pieces of wording that the approval run added taken out (review 5, finding n3): the bullet
    "Which side is `b`" and the note on the group's edges in the second PROVISIONAL bullet. Returns (the test without
    them, the bullet, the note). Group WORDING7 checks the two pieces themselves."""
    side = re.search(r"^- Which side is `b` \(approval run, .*?(?=^- )", block, re.M | re.S)
    start, end = "\n  (Approval run, 2026-12-05; review 5, finding n3; wording only; unreviewed (approval\n  run). Two of the five failing cases", "That would be reported as a failure.)"
    i = block.find(start)
    j = block.find(end, i) if i != -1 else -1
    note = block[i:j + len(end)] if j != -1 else ""
    text = block.replace(side.group(0), "") if side else block
    return (text.replace(note, "") if note else text), (side.group(0) if side else ""), note


def only_gained(old_text, new_text):
    """True if new_text is old_text with text added and nothing else: no line taken out, and a line that changed still
    begins with all that it had (a sentence added at its end)."""
    import difflib
    old, new_ = old_text.split("\n"), new_text.split("\n")
    return bool(old_text) and all(tag in ("equal", "insert") or (tag == "replace" and "\n".join(new_[j1:j2]).startswith("\n".join(old[i1:i2])))
                                  for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, old, new_, autojunk=False).get_opcodes())


def changed_blocks(old_text, new_text):
    """The blocks of new_text that differ from old_text, as (first line index, the block's lines, the index of the
    nearest heading at or above it); the set of changed line indexes; the lines of new_text; and the deletions.
    A block is: a paragraph (lines up to a blank line), with an indented formula block that follows it; inside a list, one
    top-level item with its continuation lines and sub-items; in a table, one row.
    Deletions (fix run 5; review 3, finding m3: "its mark checks cannot see deletions"). Where old lines were taken out and
    nothing was put in their place, no line of new_text is "changed", so the earlier form of this function never asked such
    an edit for a mark. Each such place is now returned as (the index in new_text where the lines stood, the first line
    taken out, the blocks that touch that place: the one that ends just above it and the one that starts at it)."""
    import difflib
    old, new_ = old_text.replace("\r\n", "\n").split("\n"), new_text.replace("\r\n", "\n").split("\n")
    changed, cuts = set(), []
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, old, new_, autojunk=False).get_opcodes():
        if tag in ("replace", "insert"):
            changed.update(k for k in range(j1, j2) if new_[k].strip())     # an added blank line is no changed text (fix run 4)
        if tag == "delete" and any(line.strip() for line in old[i1:i2]):    # taking out a blank line is no changed text either
            cuts.append((j1, next(line for line in old[i1:i2] if line.strip())))
    starts, prev_blank = [], True
    for k, line in enumerate(new_):
        # a block starts at a heading, at a list item, numbered item or table row in column 0, and at a paragraph
        # that begins in column 0 after a blank line; indented lines and sub-items stay with the block above them
        if line.strip() and (re.match(r"(- |\| |#|\d+\. )", line) or (prev_blank and not line.startswith(" "))):
            starts.append(k)
        prev_blank = not line.strip()
    starts.append(len(new_))
    spans = list(zip(starts, starts[1:]))

    def head_of(a):
        return max((k for k in range(a + 1) if new_[k].startswith("#")), default=None)
    blocks = [(a, new_[a:b], head_of(a)) for a, b in spans if any(a <= k < b for k in changed)]
    deletions = []
    for j, first in cuts:
        last = max((k for k in range(j) if new_[k].strip()), default=None)          # the last line with text above the place
        near = [(a, new_[a:b], head_of(a)) for a, b in spans if (last is not None and a <= last < b) or a <= j < b]
        deletions.append((j, first, near))
    return blocks, changed, new_, deletions


def marks():
    """The user's rule in fix runs 3, 4, 5 and 6: changed text carries the run's mark. The approval run kept to it: what it
    wrote in a spec document holds "unreviewed (approval run)", and each approval line it wrote in DECISIONS.md says that it
    was recorded in the approval run. One more comparison was added for it, with fix run 6's text (9d989b1), and its mark
    counts in the four older comparisons too. One group from fix run 5 on (it replaces
    MARKS3 and MARKS4, whose lines on an earlier run's text in git history could not fail on today's text: review 3, m3).
    For each spec document, the benchmark plan (from fix run 6 on) and DECISIONS.md, four comparisons of the text AS IT IS NOW:
      with fix run 5's text (c9349ca): every changed block holds "unreviewed (fix run 6)";
      with fix run 4's text (34a57de): every changed block holds "unreviewed (fix run 5)" or "unreviewed (fix run 6)";
      with fix run 3's text (8453f1b): every changed block holds "unreviewed (fix run 4)" or one of those two;
      with fix run 2's text (136140d): every changed block holds "fix run 3" or one of those three.
    A block may instead stand under a heading that is itself new since that text and holds a mark that counts.
    A place where lines were only taken out must touch a block that holds a mark that counts (the block above the place
    or the one that starts at it), or stand under such a heading. So a run that only deletes is asked for a mark too.
    A file that reads as empty fails every line: all of its earlier text was taken out and nothing is marked."""
    for rel in MARKED_FILES:
        now = read(rel)
        run7 = "approval run" if rel == "docs/DECISIONS.md" else "unreviewed (approval run)"       # the approval run's mark: see the docstring
        for rev, since, allowed in ((REV6, "fix run 6's text (9d989b1)", (run7,)),
                                    (REV5, "fix run 5's text (c9349ca)", ("unreviewed (fix run 6)", run7)),
                                    (REV4, "fix run 4's text (34a57de)", ("unreviewed (fix run 5)", "unreviewed (fix run 6)", run7)),
                                    (REV3, "fix run 3's text (8453f1b)", ("unreviewed (fix run 4)", "unreviewed (fix run 5)", "unreviewed (fix run 6)", run7)),
                                    (REV2, "fix run 2's text (136140d)", ("fix run 3", "unreviewed (fix run 4)", "unreviewed (fix run 5)", "unreviewed (fix run 6)", run7))):
            blocks, changed, new_, deletions = changed_blocks(at_rev(rel, rev), now)

            def marked(lines):
                return any(m in flat(" ".join(lines)) for m in allowed)
            new_heads = {k for k in changed if new_[k].startswith("#") and marked([new_[k]])}
            bad = [f"line {a + 1}: {lines[0][:60]}" for a, lines, head in blocks if not marked(lines) and head not in new_heads]
            bad += [f"taken out at line {j + 1}: {first.strip()[:50]}" for j, first, near in deletions
                    if not any(marked(lines) or head in new_heads for _, lines, head in near)]
            under = sum(1 for a, lines, head in blocks if not marked(lines) and head in new_heads)
            check(f"{rel}: every block that differs from {since} is marked, and every place where lines were only taken out touches a marked block "
                  f"({len(blocks)} changed blocks, {under} of them under a new heading that carries the mark; {len(deletions)} places with lines taken out)",
                  not bad and len(now) > 1000, "; ".join(bad[:6]) + (f" ... {len(bad)} in all" if len(bad) > 6 else ""))


def d21():
    """Fix run 4, item 1: the user's decisions of 2026-12-04 are recorded in D-021, and nothing else was approved in that run.
    Approval run: the user approved D-009 to D-018 and the choices inside D-019 to D-023 on 2026-12-05. The checks here that
    pinned "not yet" pin the approval now, and the comparisons with fix run 4's and fix run 5's text are made with the
    approval run's paragraphs taken back (decisions_but_approval; group APPROVAL7)."""
    dec, dec3 = read("docs/DECISIONS.md"), at_rev("docs/DECISIONS.md", REV3)
    d21_raw = between(dec, "### D-021", "### D-022")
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
    check("D-021's approval line of 2026-12-04 is kept: it approved the user's own points and nothing the run chose; the user's yes of 2026-12-05 for those "
          "choices follows it",
          "Approved by user: yes, 2026-12-04, for the five points as worded above" in d and 'stay "not yet"' in d
          and "**Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice the run made inside this entry" in d)
    check("D-021 has the reminder that Phase 8 must settle the two PROVISIONAL items, and says the roadmap was not edited",
          "**Phase 8 must settle the two PROVISIONAL items**" in d and "`docs/ROADMAP.md` is locked and was not edited" in d and "AT-10-08, the upper speed bound for a box, a capsule and a hull" in d
          and "AT-08-03, the stay cases at the corner of the stay range" in d)
    ids = ["D-%03d" % i for i in range(9, 18)]
    still = [i for i in ids if YES7 in flat(between(dec, f"### {i}", f"### D-{int(i[2:]) + 1:03d}"))
             and "Approved by user: not yet" not in flat(between(dec, f"### {i}", f"### D-{int(i[2:]) + 1:03d}"))]
    check("D-009 to D-017 each say 'Approved by user: yes, 2026-12-05 (recorded in the approval run)' and none says 'not yet' (approval run; this check pinned "
          "'not yet' for all nine. D-018: group N1)", still == ids, " ".join(i for i in ids if i not in still))
    # Fix run 5: this check compared the whole file with fix run 3's text. Fix run 5 changed five entries and added D-022, by the
    # user's order. The comparison is now made entry by entry, with fix run 4's text (34a57de).
    now_e, then_e = decision_entries(decisions_but_approval(dec)), decision_entries(at_rev("docs/DECISIONS.md", REV4))
    differ = sorted(k for k in then_e if now_e.get(k) != then_e[k])
    check("DECISIONS.md against fix run 4's text (34a57de), the approval run's paragraphs taken back: fix runs 5 and 6 changed D-014, D-015, D-017, D-018 and D-020 "
          "and added D-022 and D-023; every other entry, and the questions at the end, are character for character the same",
          differ == ["D-014", "D-015", "D-017", "D-018", "D-020"] and sorted(set(now_e) - set(then_e)) == ["D-022", "D-023"] and len(then_e) == 23, f"differ: {' '.join(differ)}; {len(now_e)} parts now")
    # Fix run 6: the same comparison with the text that fix run 6 started from (c9349ca).
    then5 = decision_entries(at_rev("docs/DECISIONS.md", REV5))
    differ5 = sorted(k for k in then5 if now_e.get(k) != then5[k])
    check("DECISIONS.md against fix run 5's text (c9349ca), the approval run's paragraphs taken back: fix run 6 changed D-015, D-018 and D-022 and added D-023; "
          "every other entry, and the questions at the end, are character for character the same",
          differ5 == ["D-015", "D-018", "D-022"] and sorted(set(now_e) - set(then5)) == ["D-023"] and len(then5) == 24, f"differ: {' '.join(differ5)}; {len(now_e)} parts now")
    check("D-018 and D-022 have only gained text in fix run 6: every line fix run 5 left is still there, in order (the notes on m1, m2 and m3)",
          all(only_gained(then5.get(k, ""), now_e.get(k, "")) for k in ("D-018", "D-022")))
    d15_then, d15_now = then5.get("D-015", ""), now_e.get("D-015", "")
    was20, is21 = "more, item 20, since fix run 5, unreviewed (fix run 5).)", "more, item 20, since fix run 5, unreviewed (fix run 5); one more, item 21, since fix"
    check("D-015 in fix run 6: every line fix run 5 left is still there, in order, but for two lines of its approval paragraph: the count (twenty became twenty-one) "
          "and the end of the sentence that now names item 21",
          "Read the twenty differences before you lock the file" in d15_then and was20 in d15_then
          and only_gained(d15_then.replace("Read the twenty differences before you lock the file", "Read the twenty-one differences before you lock the file").replace(was20, is21), d15_now))
    check("D-014, D-017 and D-020 have only gained text in fix run 5: every line fix run 4 left is still there, in order",
          all(only_gained(then_e[k], now_e.get(k, "")) for k in ("D-014", "D-017", "D-020")))
    for rel in ("docs/ROADMAP.md", "docs/BRIEF.md", "README.md", "CLAUDE.md"):
        check(f"{rel} is character for character what fix run 3 left", read(rel).replace("\r\n", "\n") == at_rev(rel, REV3).replace("\r\n", "\n"))


def provisional(block):
    """The "- PROVISIONAL (...)" line of a test with its continuation lines, as one flat string; "" if it has none."""
    m = re.search(r"^- PROVISIONAL \(.*?(?=^- |\Z)", block, re.M | re.S)
    return flat(m.group(0)) if m else ""


def provisionals(block):
    """Every "- PROVISIONAL (...)" line of a test, each with its continuation lines, as flat strings. From fix run 6 on a
    test can have more than one (AT-08-03 has two)."""
    return [flat(m.group(0)) for m in re.finditer(r"^- PROVISIONAL \(.*?(?=^- |\Z)", block, re.M | re.S)]


def cut(text, start, end, put=""):
    """`text` with its first stretch from `start` to the end of `end` taken out and `put` in its place. If there is no
    such stretch the text comes back as it is, so a comparison that needs the cut then fails."""
    i = text.find(start)
    j = text.find(end, i + len(start)) if i != -1 else -1
    return text[:i] + put + text[j + len(end):] if j != -1 else text


def settle_bullet(kt):
    """KT-2's bullet "- **Settle.**" with its continuation lines and sub-bullets, up to the next bullet in column 0."""
    m = re.search(r"^- \*\*Settle\.\*\*.*?(?=^- )", kt, re.M | re.S)
    return m.group(0) if m else ""


def corner_row(rows):
    """The rows of section 1's table for AT-08-03's corner cases (D-021): the case is the corner of the three ranges."""
    return [r for r in rows if r[0].startswith("AT-08-03") and "all three of `tan(theta) = 0.9 mu_s`" in r[1]]


def group_row(rows):
    """The rows of section 1's table for AT-08-03's group at 60 Hz (D-023, point 2; fix run 6)."""
    return [r for r in rows if r[0].startswith("AT-08-03") and r[1].startswith("**At 60 Hz ticks only:**")]


B9_NOTE = (". Added in fix run 6 (gate item G1.8; unreviewed (fix run 6)):", "never timed)")
B15_NOTE = (". Added in fix run 6 (the user's decision of 2026-12-04, D-023, point 1 c; unreviewed (fix run 6)):", "is not a measurement")


S84_NOTE = ("\n(One digit corrected in fix run 6; unreviewed (fix run 6): the third gap read 7.0 mm.\n"
            "The formula gives 6.949 mm. The check script compared nothing with this sentence until\n"
            "review 4's finding m5 had its check made real; the check then failed on that digit. The\n"
            "rule of this section is unchanged.)")
S84_DIGIT = ("would read a gap of 0.78, 3.1, 6.9 and\n", "would read a gap of 0.78, 3.1, 7.0 and\n")


def s84_but_run6(part):
    """MATH 8.4 with fix run 6's one correction undone: the digit of the third gap (6.9 mm now, 7.0 mm before; the formula
    gives 6.949 mm, check script G) and the marked note that says so. Empty text if the digit or the note is not there
    exactly once, so that a comparison with the older text fails."""
    part = part.replace("\r\n", "\n")
    if part.count(S84_NOTE) != 1 or part.count(S84_DIGIT[0]) != 1:
        return ""
    return part.replace(S84_NOTE, "").replace(S84_DIGIT[0], S84_DIGIT[1])


def bench_but_run6(text):
    """The benchmark plan with fix run 6's two additions taken out: one sentence in row B9 (the friction rule's share of the
    step, gate item G1.8) and one in row B15 (the G2.7 report states this engine's expected result, D-023 point 1 c).
    (the text without them, how many of the two were found)."""
    lines, found = [], 0
    for line in text.replace("\r\n", "\n").split("\n"):
        for row, (start, end) in (("| B9 |", B9_NOTE), ("| B15 |", B15_NOTE)):
            if line.startswith(row) and start in line and end in line:
                line, found = cut(line, start, end), found + 1
        lines.append(line)
    return "\n".join(lines), found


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
    rule = "The speed is at least 0.98 of the plate's and at most the plate's plus 0.1 m/s."
    check("AT-10-08: the two numbers of the speed rule are the ones fix run 3's text had", rule in tol and rule in tol3)
    check("AT-10-08: the lower bound is judged for all four shapes and the upper bound for the sphere only",
          "The lower bound, 0.98 of the plate's speed, is judged for all four shapes" in tol and "The upper bound, the plate's speed plus 0.1 m/s, is judged for the sphere only" in tol
          and "For the box, the capsule and the hull the upper bound is **PROVISIONAL**" in tol and "unreviewed (fix run 4)" in tol)
    note = between(tol, "(From fix run 4 on,", "Reason: with restitution 0")
    para = tol[tol.index(" **Which shapes each bound is judged for"):]
    again = tol[tol.index(" **The model run again in fix run 5"):tol.index(" **Which shapes each bound is judged for")] if "**The model run again in fix run 5" in tol else ""
    check("AT-10-08: 'Tolerance' has only gained text: without the note after the rule, fix run 5's paragraph on the model and the last paragraph it is word for word "
          "what fix run 3 left", tol.replace(note, "").replace(para, "").replace(again, "").strip() == tol3.strip() != "" and "unreviewed (fix run 5)" in again,
          f"{len(note) + len(para) + len(again)} characters added")
    check("AT-10-08 has a PROVISIONAL line for the upper bound of the box, the capsule and the hull, and it is marked",
          "**the upper speed bound for the box, the capsule and the hull.**" in prov and "D-021" in prov and "unreviewed (fix run 4)" in prov)
    check("the PROVISIONAL line says what is reported meanwhile, that a value above the bound is no failure and one below it no pass, and what is still judged",
          "the number of cases above the plate's speed plus 0.1 m/s and the largest excess" in prov and "is not a failure of this test" in prov and "is not a pass" in prov
          and "0 pass-throughs, ahead of the plate, the lower bound, the 2.67 m, the second body" in prov)
    check("the PROVISIONAL line says that Phase 8 must settle it, from the prototypes, and that the user decides",
          "**Phase 8 must settle it:**" in prov and "from the prototypes of gate G8.1" in prov and "the user decides" in prov)
    for name in ("Setup", "Step and platforms", "Ranges", "Expected", "Catches", "Negative check"):
        check(f"AT-10-08: '{name}' is word for word what fix run 3 left", field(now, name) == field(end3, name) != "")
    for rel in ("docs/spec/ARCHITECTURE.md", "docs/spec/NETCODE.md", "docs/spec/DETERMINISM.md", "docs/spec/FFI.md"):
        check(f"the rest of the specs are not changed: {rel} is character for character what fix run 3 left",
              read(rel).replace("\r\n", "\n") == at_rev(rel, REV3).replace("\r\n", "\n"))
    # Fix run 6: the benchmark plan was in this list. Two of its rows gained one marked sentence each (gate item G1.8; D-023,
    # point 1 c). With those two sentences taken out it is compared as before.
    bench, found = bench_but_run6(read("docs/benchmarks/BENCHMARKS.md"))
    check("the benchmark plan is character for character what fix run 3 left, but for one marked sentence of fix run 6 in each of the rows B9 and B15",
          found == 2 and bench == at_rev("docs/benchmarks/BENCHMARKS.md", REV3).replace("\r\n", "\n"), f"{found} of the 2 sentences found")
    # Fix run 5: MATH.md was in this list. The user had 9.1 replaced (D-022), so the file as a whole differs. Group KEEP5 says
    # which parts of it changed, and that the rest of the solver did not.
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
    for name in ("Step and platforms", "Expected", "Catches", "Negative check"):
        check(f"AT-08-03: '{name}' is word for word what fix run 3 left", field(now, name) == field(end3, name) != "")
    check("AT-08-03: 'Ranges' is word for word what fix run 3 left but for the '<=' of fix run 5 (finding m1): the range is not narrowed",
          ranges_but_m1(now)[0] == field(end3, "Ranges").strip() != "")
    # Fix run 5 (review 3, finding m4): the Setup's last two sentences, the reason for the stated depth, said that every box
    # "slides while it sinks". They were corrected. The start itself is what fix run 3 left.
    why = "Why the depth has to be stated (check script"
    setup, setup3 = field(now, "Setup"), field(end3, "Setup")
    check("AT-08-03: 'Setup' is word for word what fix run 3 left down to the reason for the stated depth; the reason was corrected in fix run 5 (finding m4) and is marked",
          why in setup and why in setup3 and setup.split(why)[0] == setup3.split(why)[0] != "" and "unreviewed (fix run 5)" in setup.split(why)[1])
    added = "Decided in fix run 4 (the user, 2026-12-04, D-021, point 4; unreviewed (fix run 4)): the two 1 mm limits stay as written. The stricter option is not taken."
    check("AT-08-03: the two 1 mm limits are kept as written: 'Tolerance' is fix run 3's text word for word, plus the one sentence that says the user decided it",
          tol.strip() == (tol3.strip() + " " + added) and "the 1 mm above, for the settling and again for the 5 s after it" in tol)
    # Fix run 5: three checks stood here. "The line 'Open after fix run 3' is word for word what fix run 3 left", "no rule is
    # changed: MATH 9.1 to 9.3 are character for character what fix run 3 left" and "option (b) is not written out: D-018 is
    # character for character what fix run 3 left". All three were D-021's order of 2026-12-04, and the user's later order of
    # the same day, D-022, replaced it: the rule at the limit IS option (b) now, D-018 was rewritten, and the tests that rest
    # on the rule were rewritten with it. The checks were taken out, not weakened; groups D22, RULE5 and SWEEP5 check what
    # stands in their place.
    dec = read("docs/DECISIONS.md")
    part, rows = provisional_rule(acc)
    row = corner_row(rows)       # fix run 6: AT-08-03 has a second row (the group at 60 Hz, D-023 point 2); this is the corner's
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
    check("AT-08-01: the near side has the term v0 h / 7, the far side has the tick term it had, and the 2% is on both sides",
          tol.startswith("- Tolerance: v within 1% + `mu g h`; t within 2 ticks; `d` between `d - 2% - v0 h / 7` and `d + 2% + 5 v0 h_tick / 7`. Reason: friction acts in whole steps."))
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
    for line in ("(not a check; both conditions are in the check above) The near side on fix run 3's rule: at its worst place the derived lag v0 h / 7 is 2.08% of d",
                 "against a limit of 2%, so a sphere that shows all of it is outside `d - 2%` by 0.08% of d. This model: 1.86% short.",
                 "ok   the derivation of the near-side term: n steps that each take mu g h off the speed and then move the sphere end mu g h t / 2 behind v0 t - mu g t^2 / 2, "
                 "and at t* = 2 v0 / (7 mu g) that is v0 h / 7",
                 "ok   AT-08-01 with the near-side term: every sphere is between d - 2% - v0 h / 7 and d + 2% + 5 v0 h_tick / 7: near side: at most 0.15 of its limit (0.19 of the 2% alone); "
                 "far side: at most 0.87, as before",
                 "(not checks) The modelled sphere at the 1.86% place: 1.86% short of d against a limit of 4.08% of d there, 0.46 of the limit;",
                 "a sphere that shows the whole lag: 0.51 of it. At that place one tick of rolling is 41.7% of d, so the near side",
                 "is not opened as far as the far side there.",
                 "The term at 60 Hz and 4 substeps is 0.0238 mu / v0 of d: 2.15% at v0 1, mu 0.9, and 0.024% at v0 10, mu 0.1. With 1 substep: 8.6% at v0 1, mu 0.9."):
        check(f"the saved script output has: {line[:100].replace('ok   ', '')}...", line in out)
    # Fix run 5: the word FAILURES now stands in the output's own text (the dense sweep), so the test is on the lines that
    # a failed check prints, and on the count of the lines that a passed one prints.
    check("the saved script output is of the whole script and has no failed check", out.rstrip().endswith("ALL CHECKS PASSED")
          and not any(l.startswith("    FAIL") for l in out.split("\n")) and sum(l.startswith("    ok   ") for l in out.split("\n")) > 200)


def prov():
    """Fix run 4, item 5 (D-021, point 5): ACCEPTANCE.md has a short table of every PROVISIONAL item (test, case, reason,
    phase that settles it), so that the gates of those phases cannot take them for failures by accident."""
    acc = read("docs/spec/ACCEPTANCE.md")
    part, rows = provisional_rule(acc)
    blocks = at_blocks(acc)
    with_line = sorted(tid for tid, b in blocks for _ in provisionals(b))        # one entry per line: AT-08-03 has two from fix run 6 on
    in_table = sorted(r[0].split(" ")[0] for r in rows)
    head = [c.strip() for c in [l for l in part.split("\n") if l.startswith("| Test")][0].strip("|").split("|")]
    check("the table has the columns the user asked for: test, case, reason, phase that settles it",
          head == ["Test, and the gate that runs it", "Case", "What is not judged until it is settled", "Reason", "Phase that settles it"], " | ".join(head))
    check("the table lists every PROVISIONAL item: every line '- PROVISIONAL' of a test has its row in the table and every row has its line "
          "(three of each: AT-10-08, and AT-08-03 twice, the corner and the group at 60 Hz)",
          with_line == in_table == ["AT-08-03", "AT-08-03", "AT-10-08"] and len(corner_row(rows)) == 1 and len(group_row(rows)) == 1,
          f"{len(rows)} rows: {' '.join(in_table)}; lines: {' '.join(with_line)}")
    check("every row is filled and names the phase that settles it", all(len(r) == 5 and all(len(c) >= 10 for c in r) and re.search(r"\*\*Phase \d+\.\*\*", r[4]) for r in rows))
    check("every row names the gate that runs the test, so that gate cannot take the item for a failure", all(re.match(r"AT-\d\d-\d\d \(G\d+\.\d+, Phase \d+\)$", r[0]) for r in rows),
          "; ".join(r[0] for r in rows))
    for tid, b in blocks:
        own_rows = [r for r in rows if r[0].startswith(tid)]
        for k, line in enumerate(provisionals(b)):                 # the lines of a test and its rows stand in the same order
            row = own_rows[k] if k < len(own_rows) else ["", "", "", "", "Phase 0"]
            phase = re.search(r"Phase \d+", row[4]).group(0)
            check(f"{tid}, PROVISIONAL line {k + 1}: the test's own line names the same phase as its row ({phase}) and points to section 1", phase in line and "section 1" in line)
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
    # Fix run 6 added a note "Known limit for Phase 9" to AT-09-01 and to AT-14-04, outside their seven fields (D-023, points 3 and 1).
    noted = {t: now[t].split("\n- Known limit for Phase 9 (")[0].rstrip() == then.get(t, "").rstrip() and "\n- Known limit for Phase 9 (" in now[t] for t in ("AT-09-01", "AT-14-04")}
    check("fix runs 4, 5 and 6 changed seven tests and no other: AT-08-01, AT-08-03, AT-08-04, AT-08-10 and AT-10-08, and AT-09-01 and AT-14-04, "
          "which are what fix run 3 left down to the note 'Known limit for Phase 9' that fix run 6 put after their fields; none was added or removed",
          changed == ["AT-08-01", "AT-08-03", "AT-08-04", "AT-08-10", "AT-09-01", "AT-10-08", "AT-14-04"] and all(noted.values()) and len(now) == len(then) == 93,
          f"{len(now)} tests; changed: {' '.join(changed)}")
    # Fix run 5 (finding m5) added a paragraph, the item Diff-20 and half a sentence to the list in front of KT-2. The kill
    # tests themselves start at "### KT-2.".
    sec2, sec2_3 = between(acc, "## 2. The two kill tests", "## 3. Tests by phase"), between(acc3, "## 2. The two kill tests", "## 3. Tests by phase")
    # Fix run 6 rewrote KT-2's bullet "Settle" on the user's order (D-023, point 1); group KT6 checks it. The rest is compared.
    kt_now, kt_3 = sec2[sec2.index("### KT-2."):], sec2_3[sec2_3.index("### KT-2."):]
    check("KT-2 and KT-3 are character for character what fix run 3 left (from '### KT-2.' to the end of section 2), but for KT-2's bullet 'Settle', "
          "which fix run 6 rewrote on the user's order (D-023, point 1)",
          settle_bullet(kt_now) != "" and settle_bullet(kt_3) != "" and kt_now.replace(settle_bullet(kt_now), "") == kt_3.replace(settle_bullet(kt_3), "") and len(kt_3) > 5000)
    check("the list in front of them: Diff-1 to Diff-19 are character for character what fix run 3 left; fix run 5 added Diff-20 after them",
          between(sec2, "- Diff-1. ", "- Diff-20 ") == sec2_3[sec2_3.index("- Diff-1. "):sec2_3.index("- Diff-19 ")] + between(sec2_3, "- Diff-19 ", "\n\n") + "\n"
          and "unreviewed (fix run 5)" in between(sec2, "- Diff-20 ", "- Diff-21 "))
    sec2_5 = between(at_rev("docs/spec/ACCEPTANCE.md", REV5), "## 2. The two kill tests", "## 3. Tests by phase")
    check("Diff-20 is character for character what fix run 5 left; fix run 6 added Diff-21 after it, and it is marked",
          between(sec2, "- Diff-20 ", "- Diff-21 ") == between(sec2_5, "- Diff-20 ", "\n\n") + "\n" != "\n" and "unreviewed (fix run 6)" in flat(between(sec2, "- Diff-21 ", "\n\n"))
          and "D-023, point 1" in flat(between(sec2, "- Diff-21 ", "\n\n")))


def plain():
    """Fix run 4, item 6, kept up in fix runs 5 and 6: docs/phases/phase-01/DECISIONS-FOR-ANDREW.md lists D-009 to D-023 in plain language: for each,
    what it decides, what happens if the user says no, and the run's recommendation. A text check cannot tell whether
    the language is plain or the summary right; it checks that nothing is missing and that the quoted facts are the
    ones DECISIONS.md has.
    Approval run: the user answered the page on 2026-12-05 with yes to all. The page is kept as what the user was asked: it
    is fix run 6's text but for two lines that say so. An entry that the page shows as waiting must now be approved in
    DECISIONS.md with that date (this check required the opposite until the approval), and an entry that the page calls
    the user's own must have the user's yes for what was open inside it."""
    page, dec = read("docs/phases/phase-01/DECISIONS-FOR-ANDREW.md"), read("docs/DECISIONS.md")
    check("the page says that it is unreviewed (fix run 6), that DECISIONS.md is right where the two differ, and that it was answered on 2026-12-05 with yes to all",
          "unreviewed (fix run 6)" in flat(page[:600]) and "where they differ, that file is right" in flat(page[:600]) and "D-009 to D-023" in page[:60]
          and "**Answered 2026-12-05: yes to all.**" in page[:600] and "\nYes to all, 2026-12-05; `docs/DECISIONS.md` has each line.\n" in page)
    lines, lines6 = page.replace("\r\n", "\n").split("\n"), at_rev("docs/phases/phase-01/DECISIONS-FOR-ANDREW.md", REV6).replace("\r\n", "\n").split("\n")
    moved = [k for k in range(min(len(lines), len(lines6))) if lines[k] != lines6[k]]
    check("the page is line for line what fix run 6 left (9d989b1), but for the two lines that say it was answered",
          len(lines) == len(lines6) > 50 and len(moved) == 2 and all("2026-12-05" in lines[k] for k in moved), f"{len(moved)} lines differ")
    entries = re.findall(r"^\*\*(D-\d\d\d)(?::\*\*|\*\* \(yours, (\d{4}-\d\d-\d\d)\):) (.*?)(?=^\*\*D-\d\d\d|^Yes to all, 2026-12-05)", page, re.M | re.S)
    ids = [e[0] for e in entries]
    check("the page has one entry for each of D-009 to D-023, in order", ids == ["D-%03d" % i for i in range(9, 24)], " ".join(ids))
    for did, date, body in entries:
        body = flat(body)
        head = [l for l in dec.split("\n") if l.startswith(f"### {did}:")][0]
        entry = flat(between(dec, f"### {did}:", "### D-%03d" % (int(did[2:]) + 1)))
        approved = "Approved by user: yes" in entry
        ok = "**If no" in body and "**I recommend" in body and len(body.split("**If no")[0].split()) >= 8
        if date:      # the page calls it the user's own: DECISIONS.md must say so, with the same date; the page must say what was open inside it, and that has the yes of 2026-12-05
            ok = ok and approved and date in head and "**Open inside it:**" in body
            ok = ok and "**Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice the run made inside this entry" in entry
        else:         # the page shows it as waiting for a yes or no: the user has said yes, and DECISIONS.md has it with the date of the answer
            ok = ok and YES7 in entry and "Approved by user: not yet" not in entry
        check(f"{did}: what it decides, what happens on a no, a recommendation; and DECISIONS.md has "
              + (f"it as the user's own of {date}, with the yes of 2026-12-05 for what was open inside it" if date else "the user's yes of 2026-12-05 for what the page shows as waiting"), ok)
    d = flat(dec)
    d23 = flat(between(dec, "### D-023", "### D-024"))
    facts = (("D-011: 30% of the rotation energy in 10 s", "lost 30%" in page and "lost 30% of the rotation energy" in d),
             ("D-015: twenty-one differences, and the last one changes a rule", "twenty-one differences" in page and "the last one changes a rule" in flat(page)
              and "with all twenty-one differences from D-002's text" in d and "20. (Fix run 5, review 3 finding m5" in d
              and "Unlike items 13 to 20, this one changes a rule:** 21. KT-2's settle check measures each cube's centre from its **settled pose**" in d),
             ("D-016: 4 km and MPL-2.0", "4 km working range" in flat(page) and "working range 4 km" in d and "MPL-2.0" in page and "`cbindgen` MPL-2.0" in d),
             ("D-018: 166 operations against under a dozen; five steps", "166 arithmetic operations per sliding point and pass" in flat(page) and "under a dozen" in flat(page) and "five fixed refinement steps" in flat(page)
              and "166 arithmetic operations per pass" in d and "rule of fix run 4 used under a dozen" in d and "five Newton steps (`FRICTION_NEWTON_STEPS = 5`)" in d),
             ("D-019: 0.14 m/s", "0.14 m/s" in page and "0.14 m/s at 60 Hz with 4 substeps" in d),
             ("D-020: 16 of 60, then 10, with the old rule", "with the old friction rule 16 of 60 modelled boxes slid away, not 10" in flat(page) and "16 of 60 boxes slid away before fix run 3 and 10 of 60 after it" in d),
             ("D-014: the stack of 15 does not rest with the favourite (O-5)", "a stack of 15 boxes does not come to rest with the favourite (O-5)" in flat(page)
              and "**Scene 1 is now the one where a model says Soft Step fails a hurdle** (open point O-5; D-022)" in d),
             ("D-022: 0 of 950 at 120 Hz, 11 of 950 at 60 Hz, and the corner stays PROVISIONAL", "0 of 950 fail at 120 steps a second, 11 of 950 at 60" in flat(page) and "the corner cases stay PROVISIONAL" in flat(page)
              and d.count("**At 120 Hz 0 of 950 fail. At 60 Hz 11 of 950 fail**") == 2),
             ("D-023: 5 of 950 at 60 Hz and none at 120 Hz as MATH 8.4 reads the depth; the group is PROVISIONAL at 60 Hz; the 20-cube run is expected to fail by tipping; tick 60",
              "5 of 950 slope cases fail at 60 steps a second, none at 120" in flat(page) and "their group is PROVISIONAL at 60" in flat(page)
              and "expected to fail its 20-cube run, by tipping" in flat(page) and '"settled" is step 60' in flat(page) and "step 120 is the other choice" in flat(page)
              and "**The count the documents use from now on: 5 of 950 at 60 Hz**" in d and "At 120 Hz 0 of 950 fail." in d23 and "**Chosen by me, not yet approved: the tick, 60.**" in d23
              and "**tick 60 for KT-2's settled pose**" in d23
              and "The other choice I looked at is tick 120" in d23 and "to FAIL the 20-cube run at 30 Hz by tipping" in d23))
    for name, ok in facts:
        check(f"the page's numbers are the ones DECISIONS.md has: {name}", ok)
    words = len(page.split())
    explained = [w for w, phrase in (("step", "A *step* is one tick"), ("save", "A *save* is a copy"), ("drift apart", "*drift apart* when"), ("EPA", "EPA, a standard way to measure"),
                                     ("convex", "convex shapes (no dents)"), ("solver", "the solver works out the forces"), ("kill tests", "kill tests (run on other engines"),
                                     ("rollback", "going back a few steps (rollback)"), ("PROVISIONAL", "PROVISIONAL: run and reported, not pass or fail"),
                                     ("friction limit", "limit (the most grip there is)")) if phrase in flat(page)]
    check("each of ten terms of the trade the page uses comes with its explanation", len(explained) == 10, f"{len(explained)} of 10: {', '.join(explained)}")
    check("the page is short: under 900 words, and it is there: over 600 (one page in small print; the count is reported, not hidden)", 600 < words < 900, f"{words} words, {len(page.splitlines())} lines")


def last_unit(text):
    """A number as a document or the model writes it (0.103, 22, 2.0e-5, 1,000, 6.77e-10): (its value, one unit of
    its last written digit)."""
    t = text.replace(",", "").strip().lower()
    mant, _, expo = t.partition("e")
    scale = 10.0 ** int(expo) if expo else 1.0
    digits = len(mant.split(".")[1]) if "." in mant else 0
    return float(mant) * scale, 10.0 ** -digits * scale


def agrees(written, computed):
    """True if `written` is `computed` rounded to the digits it is written with (within half a unit of the last digit
    of each)."""
    (a, ua), (b, ub) = last_unit(written), last_unit(computed)
    return abs(a - b) <= 0.5 * ua + 0.5 * ub + 1e-9 * abs(b)


def ok_lines(out, start):
    """The check lines of the saved model output that begin with `start`, without the 'ok' in front."""
    return [l[9:] for l in out.split("\n") if l.startswith("    ok   " + start)]


def d22():
    """Fix run 5: the user's decisions of 2026-12-04 on review 3 are recorded in D-022 in the user's words; what the run
    did with them, and what it chose itself, is said there as the run's own; nothing else was approved."""
    dec = read("docs/DECISIONS.md")
    raw = between(dec, "### D-022", "### D-023")
    d, head = flat(raw), raw.split("\n")[0]
    check("D-022 is there, dated 2026-12-04; its heading names fix run 5 and says that what the run wrote is unreviewed",
          "2026-12-04" in head and "fix run 5" in head and "unreviewed (fix run 5)" in head and "review 3's findings M1, M2 and m1 to m5" in head)
    for name, words in (("M1 and M2", "the review overturned the premise of D-021 point 2 (failures are not confined to the exact corner). I choose option (c): replace the friction rule "
                                      "at the limit in MATH 9.1 with option (b) of D-018, the exact one-point law, solved by a root search with a FIXED number of iterations and a fixed "
                                      "starting value, no data-dependent exit, so it is deterministic and independent of the tangent basis. State the iteration count and why it is "
                                      "enough, show the worst remaining error, and state the cost per sliding point. Rewrite D-018, 9.1, 9.3 as needed, and the tests that rest on "
                                      "them (AT-08-03, AT-08-04, solver-comparison scene 5)."),
                        ("the reproduction and the sweep", "Reproduce the review's M1 result first (6 of 40 sliding away in the 0.85 to 0.9 band, and scene 5 case [44]), then show the "
                                                           "new rule on a DENSE sweep of the whole stay range of AT-08-03 (at least 500 cases, including the band 0.85 to 0.9 and the "
                                                           "corner, mu_k from 0.5 to 1.0 of mu_s, both 60 and 120 Hz), plus AT-08-04's 63 runs, plus a resting stack case. No limit "
                                                           "may be widened and no case removed from any range."),
                        ("what follows from the sweep", "If the dense sweep shows 0 failures, remove the PROVISIONAL mark and table row for the corner cases (O-1). If it does not, STOP "
                                                        "and report the numbers; do not make anything PROVISIONAL yourself and do not narrow ranges."),
                        ("the minor findings", 'Minor findings: fix all five. The stay range wording "< 0.9 mu_s" against the corner at "= 0.9" must be made consistent; MATH 9.3\'s '
                                               "cost note must include the branch ticks; every check that cannot fail must become a real check or be removed and listed as a limit; "
                                               "the older kill-test addition that D-015 does not list must be added to the list (the count changes). NOTES.md's G1.6 claim that "
                                               "everything the model fails is PROVISIONAL is false; correct it."),
                        ("the rules of the run", 'commit after each item; update NOTES.md as you go; mark changed text "unreviewed (fix run 5)". Do not lock ACCEPTANCE.md, do not run '
                                                 "gate.py " "report, lock or unlock, do not run G2.7, do not edit locked files, BRIEF.md or README.md. Do not tune KT-2 or KT-3. Claim "
                                                 "nothing about Rust.")):
        check(f"D-022 has the user's words on {name}", words in d)
    check("D-022's approval line of 2026-12-04 is kept: it approved the user's five points and nothing the run chose; the user's yes of 2026-12-05 for those choices "
          "follows it",
          "Approved by user: yes, 2026-12-04, for the five points as worded above" in d and 'are proposals and stay "not yet"' in d and 'D-009 to D-017 are still "not yet"' in d
          and "**Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice the run made inside this entry" in d)
    check("D-022 says which earlier orders of the user point 1 replaces, and that each of those entries keeps its text",
          "Point 1 replaces three earlier orders, and each of those entries keeps its text as the record of its day" in d
          and all(w in d for w in ("D-019 point 1", "D-020 point 2", "D-021 point 2")))
    check("D-022 says how each point was carried out: the rule, the reproduction and the sweep, the five minor findings",
          "**Point 1 (the rule at the limit): how it was carried out**" in d and "**Points 2 and 3 (reproduction, sweep, AT-08-04, stack; the PROVISIONAL mark): how they were carried out**" in d
          and "**Point 4 (the five minor findings and the claim under G1.6): how it was carried out**" in d and all(f"**{m}.**" in d for m in ("m1", "m2", "m3", "m4", "m5")))
    check("D-022 says which branch of point 3 the run took: the sweep does not show 0 failures, so nothing about PROVISIONAL or the ranges was changed",
          "**Point 3: the sweep does not show 0 failures, so the run took the second branch of the order.**" in d
          and "The PROVISIONAL mark of AT-08-03's corner cases and its row in the table stand as the user set them in D-021. Nothing was made PROVISIONAL. No range was narrowed, "
              "no limit was widened and no case was removed." in d)
    check("D-022 gives the run's reading of STOP as the run's own, for the user to overrule",
          '**My reading of "STOP", stated because it decided what this run did** (mine; say so if it is wrong)' in d and "Each is its own commit and can be taken back alone." in d)
    check("D-022 reports O-5 as found on the way, outside the review's findings, with nothing changed for it",
          "**Found while carrying out point 2, and not one of the review's findings: O-5**" in d and "**Nothing was changed for it.**" in d and "(`CLAUDE.md`, rule 13)" in d)
    d18 = flat(between(dec, "### D-018", "### D-019"))
    # Approval run: until 2026-12-05 this check required that D-018's line approve the rule at the limit and nothing else. The user then approved D-018 in full.
    check("D-018's approval line still names the one thing D-022 decided in it, the rule at the limit with its date, and approves the rest since 2026-12-05",
          "Point 1's rule at the limit has had the user's yes since 2026-12-04 (D-022, point 1): option (b), a root search with a fixed number of steps and a fixed "
          "start, no exit that depends on the data." in d18 and "- " + YES7 + ", **in full**" in d18 and "**Not yet approved:**" not in d18)


def rule5():
    """Fix run 5, D-022 point 1: what the user asked to be stated about the rule of MATH 9.1 is stated, and each number
    is the model's: the step count, why it is enough, the worst error that is left, the cost per sliding point."""
    math_, dec, out = read("docs/spec/MATH.md"), read("docs/DECISIONS.md"), read("docs/phases/phase-01/check_spec_math.out.txt")
    script = read("docs/spec/check_spec_math.py")
    s91 = between(math_, "**9.1 Coulomb friction with two tangents.**", "**9.2 Tangent basis")
    f = flat(s91)
    d18, d22_ = flat(between(dec, "### D-018", "### D-019")), flat(between(dec, "### D-022", "### D-023"))
    check("the step count is one number: FRICTION_NEWTON_STEPS = 5 in the rule of 9.1, in MATH's table of constants, in the model script and in D-018 and D-022",
          "FRICTION_NEWTON_STEPS = 5. No test ends the steps early." in f and "| `FRICTION_NEWTON_STEPS` | 5 |" in math_
          and re.search(r"^FRICTION_NEWTON_STEPS = 5\b", script, re.M) is not None and "(`FRICTION_NEWTON_STEPS = 5`)" in d18 and "five Newton steps (`FRICTION_NEWTON_STEPS = 5`)" in d22_)
    check("the fixed start and no exit that depends on the data, as the user ordered: 9.1 says so, and the model's rule has no test inside its steps",
          "step 1, from the fixed start c = 0" in f and "No test ends the steps early." in f
          and "from the fixed start `c = 0`. No test ends them early." in d22_ and " if " not in between(script, "    for _ in range(steps - 1):", "    m11, m22 = a11 + c, a22 + c\n    r = 1.0 / (m11 * m22 - a12 * a12)\n    w0, w1 = (m22 * e0 - a12 * e1) * r, (m11 * e1 - a12 * e0) * r\n    g = lim").replace("if trace is not None", ""))
    # the table of the error that is left: 9.1's against the model's, cell by cell

    def table(text, header):
        """The rows of the table of `text` whose header line starts with `header`, as lists of cells without their '**'."""
        lines = text.split("\n")
        at = [k for k, l in enumerate(lines) if l.strip().startswith(header)]
        rows = []
        for l in (lines[at[0] + 2:] if len(at) == 1 else []):
            if not l.strip().startswith("|"):
                break
            rows.append([c.strip().strip("*") for c in l.strip().strip("|").split("|")])
        return rows

    def model_table(start, end, columns):
        part = between(out, start, end) if start in out else ""
        return [l.split() for l in part.split("\n") if re.match(r"\s+\S+(\s+\d\.\d\de[+-]\d\d){%d}\s*$" % columns, l)]

    def cells_off(rows_doc, rows_out, columns):
        """(the cells that differ, the number of cells compared). 'rounding' stands for under 1e-12 degrees."""
        bad, cells = [], 0
        for rd, ro in zip(rows_doc, rows_out):
            if len(rd) != columns + 1 or float(rd[0].replace(",", "")) != float(ro[0]):
                bad.append(f"row {rd[0]} against {ro[0]}")
                continue
            for k in range(1, columns + 1):
                cells += 1
                if not (float(ro[k]) < 1e-12 if rd[k] == "rounding" else float(ro[k]) >= 1e-12 and agrees(rd[k], ro[k])):
                    bad.append(f"kappa {rd[0]}, column {k}: {rd[k]} against {ro[k]}")
        return bad, cells
    rows_doc, rows_out = table(s91, "| `kappa` | 0 steps"), model_table("[model] U1.", "    ok   Newton from the left", 8)
    bad, cells = cells_off(rows_doc, rows_out, 8)
    check("the worst remaining error: 9.1's table is the model's saved table, cell by cell: 12 rows of 8; 'rounding' where the model has under 1e-12 degrees, "
          "and every other number is the model's to the digits written",
          len(rows_doc) == len(rows_out) == 12 and cells == 96 and not bad, "; ".join(bad[:6]) or f"{cells} cells")
    rows_f32, out_f32 = table(s91, "| `kappa` | 3 steps"), model_table("[model] U2.", "    ok   single precision: every result is finite", 5)
    bad32, cells32 = cells_off(rows_f32, out_f32, 5)
    check("the same in single precision: 9.1's second table is the model's, cell by cell: 7 rows of 5",
          len(rows_f32) == len(out_f32) == 7 and cells32 == 35 and not bad32, "; ".join(bad32[:6]) or f"{cells32} cells")
    col5 = {float(r[0]): r[6] for r in rows_out}
    m = re.search(r"\*\*The worst remaining error\*\* \(.*?\): (.*?), in double precision", d22_)
    pairs = re.findall(r"([\d.e-]+) (?:degrees )?at (?:a condition number of )?([\d,]+)", m.group(1)) if m else []
    check("D-022 states the worst remaining error after five steps, and each of its seven numbers is the model's at that condition number",
          len(pairs) == 7 and all(agrees(v, col5.get(float(k.replace(",", "")), "9e9")) for v, k in pairs), "; ".join(f"kappa {k.strip(',')}: {v}" for v, k in pairs))
    # Fix run 6 (review 4, finding m2): the bound holds for a point on or inside the box, and the line of the model says so
    # and gives two sample maxima (at the corners; inside the box).
    box = ok_lines(out, "a box's K_t has a condition number of at most 7 FOR A CONTACT POINT ON OR INSIDE THE BOX")
    others = ok_lines(out, "the other two shapes sampled stay under 16")
    two = re.search(r": corners (\d\.\d+); inside (\d\.\d+)$", box[0] if box else "")
    check("why five is enough: 9.1 derives kappa <= 7 for a contact point on or inside a box, the model's two samples of such points stay under it, "
          "the other sampled bodies stay under 16, and D-022 says the same",
          "has `kappa <= 7` (DERIVED)" in f and len(box) == 1 and bool(two) and 6.0 < float(two.group(2)) <= float(two.group(1)) <= 7.0 and len(others) == 1
          and "the `K_t` of a box has a condition number of at most 7" in d22_ and "The other single bodies that were sampled stay under 16." in d22_,
          f"largest in the model's samples of boxes: at the corners {two.group(1) if two else '?'}, inside {two.group(2) if two else '?'}")
    # the cost
    m = re.search(r"(\d+) multiplications, (\d+) additions and subtractions, (\d+) divisions and (\d+) square roots, (\d+) operations", f)
    t = re.search(r"a point is solved (\d+) times per tick .*?: ([\d,]+) operations per tick for a point that stays at the limit, (\d+) of them divisions and (\d+) square roots", f)
    n = [int(x) for x in m.groups()] if m else [0] * 5
    k = [int(x.replace(",", "")) for x in t.groups()] if t else [0] * 4
    check("the cost per sliding point: 9.1 states it, and its numbers add up (the four counts to the total per pass; per tick it is the passes times that)",
          bool(m) and bool(t) and sum(n[:4]) == n[4] > 0 and k[1] == k[0] * n[4] and k[2] == k[0] * n[2] and k[3] == k[0] * n[3],
          f"{n[0]} + {n[1]} + {n[2]} + {n[3]} = {n[4]} per pass; {k[0]} passes: {k[1]:,} per tick")
    counted = ok_lines(out, "the cost of the rule, counted by running it on numbers that count their operations")
    check("the cost is the model's count, not a count by hand: the saved output has the same four numbers, the same total per pass and the same total per tick",
          len(counted) == 1 and f"over, in addition: {n[0]} + {n[1]} + {n[2]} + {n[3]} = {n[4]} per pass, {k[1]:,} per tick at {k[0]} passes ({k[2]} divisions, {k[3]} square roots)" in counted[0]
          and "the 2x2 solve and the test, 12 operations" in f and "inside: 7 multiplications and 5 additions and subtractions" in counted[0])
    check("D-018 and D-022 give the same cost, and say that it is counted and not timed",
          n[4] > 0 and f"{n[4]} arithmetic operations per pass" in d18 and f"{n[2]} of them divisions and {n[3]} square roots" in d18 and "nothing is timed" in d18
          and f"{n[4]} arithmetic operations per pass" in d22_ and f"({n[0]} multiplications, {n[1]} additions and subtractions, {n[2]} divisions, {n[3]} square roots)" in d22_
          and f"{k[0]} passes per tick, so {k[1]:,} per tick" in d22_ and "not timed" in d22_)
    check("9.1 says what the rule does not solve, and what it does not add: O-1 stays open; no new state in the snapshot or the hash",
          "**Not solved by this rule: O-1**" in f and "O-1 stays open." in f and "Nothing is added to the snapshot or the hash" in f)
    limit_line = ok_lines(out, "known limit, pinned as it is")
    check("9.1 names the rule's known limit at the two ends of the number range, and the model pins it", "**Known limit: the two ends of the number range**" in f and len(limit_line) == 1)


def sweep5():
    """Fix run 5, D-022 points 2 and 3: the review's result reproduced first, then the dense sweep, AT-08-04's 63 runs
    and a resting stack. The saved model output has each, and every document that quotes the sweep quotes its numbers."""
    out, acc, math_, dec = read("docs/phases/phase-01/check_spec_math.out.txt"), read("docs/spec/ACCEPTANCE.md"), read("docs/spec/MATH.md"), read("docs/DECISIONS.md")
    status, page = flat(read("docs/STATUS.md")), flat(read("docs/phases/phase-01/DECISIONS-FOR-ANDREW.md"))
    d18, d22_ = flat(between(dec, "### D-018", "### D-019")), flat(between(dec, "### D-022", "### D-023"))
    rep1, rep2 = ok_lines(out, "M1 reproduced: scene 5's case [44]"), ok_lines(out, "M1 reproduced: 6 of 40 stay cases with tan / mu_s in [0.85, 0.9) fail at 60 Hz")
    check("reproduced first, on the rule as fix run 4 left it: 6 of 40 in the band 0.85 to 0.9, and scene 5's case [44], with the review's numbers; D-022 quotes them",
          len(rep1) == 1 and len(rep2) == 1 and "15.479 mm and 4864.203 mm at 60 Hz" in rep1[0] and out.index("M1 reproduced: scene 5's case [44]") < out.index("\nU. The friction rule at the limit")
          and "6 of 40 stay cases with `tan / mu_s` in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz" in d22_ and "15.479 mm in the settling and 4864.203 mm after it" in d22_)
    # Fix run 6 (review 4, finding m1; D-023, point 2): the model reads the contact depth as MATH 8.4 writes it, and the sweep's
    # count is 5 of 950 at 60 Hz. Fix run 5's count, 11 of 950, is reproduced in the same output with fix run 5's reading, by row.
    # The documents carry both, so both are read from the saved output and each place is checked for both.
    rows_pat = (r"(\d+) of (\d+) off the corner \((\d+) of (\d+) on the face tan = 0\.9 mu_s, (\d+) of (\d+) on the face base / height at its limit, "
                r"(\d+) of (\d+) in the other rows\) and (\d+) of (\d+) at the corner; (\d+) of the (\d+) slide away for good")
    l60, l120 = ok_lines(out, "dense sweep, 60 Hz, MATH 8.4's reading: NOT 0 FAILURES."), ok_lines(out, "dense sweep, 120 Hz: no case fails")
    m = re.search(r"NOT 0 FAILURES\. (\d+) of (\d+): " + rows_pat, l60[0] if l60 else "")
    n = [int(x) for x in m.groups()[2:]] if m else [0] * 12
    off, off_n, corner, corner_n, away, fails = n[0], n[1], n[8], n[9], n[10], n[11]
    cases = off_n + corner_n
    counted = re.search(r": off the corner (\d+) of (\d+), at the corner (\d+) of (\d+), sliding away (\d+)$", l60[0] if l60 else "")
    check("the saved output has the dense sweep at both rates with MATH 8.4's reading, and its rows add up: the rows off the corner to their sum, that with the "
          "corner to the whole, and the numbers the model counted are the ones its line names",
          bool(m) and bool(counted) and len(l120) == 1 and off == n[2] + n[4] + n[6] and off_n == n[3] + n[5] + n[7] and off + corner == fails
          and [int(x) for x in m.groups()[:2]] == [fails, cases] and [int(x) for x in counted.groups()] == [off, off_n, corner, corner_n, away]
          and l120[0].endswith(f": 0 of {cases}") and f"TOTAL: {fails} of {cases} fail at 60 Hz ({away} of them still move after the settling: they slide away); 0 of {cases} fail at 120 Hz." in out,
          f"60 Hz: {fails} of {cases}; 120 Hz: {l120[0].rsplit(': ', 1)[1] if l120 else '?'}")
    l5 = ok_lines(out, "m1 reproduced: fix run 5's 11 of 950 (6 sliding away) came from reading the separation with the rotation of the tick start")
    m5_ = re.search(r"fix run 5's count by row: " + rows_pat, l5[0] if l5 else "")
    o = [int(x) for x in m5_.groups()] if m5_ else [0] * 12
    off5, corner5, away5, fails5 = o[0], o[8], o[10], o[11]
    check("the saved output also has fix run 5's count, reproduced with fix run 5's reading of the contact: its rows add up, on the same 950 cases, and the "
          "table of the four readings has both counts",
          bool(m5_) and off5 == o[2] + o[4] + o[6] and o[1] == o[3] + o[5] + o[7] == off_n and o[9] == corner_n and off5 + corner5 == fails5 > fails > 0
          and f"separation 'tick', row 'shifted': {fails5} of {cases} fail ({away5} slide away)   <- fix run 5's count" in out
          and f"separation 'current', row 'math84': {fails} of {cases} fail ({away} slide away)   <- MATH 8.4 as written" in out,
          f"fix run 5's reading: {fails5} of {cases} ({away5} slide away); MATH 8.4's reading: {fails} of {cases} ({away} slide away)")
    check("the sweep is what the user ordered: at least 500 cases, the band 0.85 to 0.9, the corner, mu_k from 0.5 to 1.0 of mu_s, both 60 and 120 Hz",
          cases >= 500 and corner_n > 0 and "200 random in the band 0.85 to 0.9" in d22_ and "240 at the corner" in d22_ and "`mu_k` runs from 0.5 to 1.0 of `mu_s` wherever a row does not pin it" in d22_
          and "each at 60 Hz and at 120 Hz" in d22_ and len(ok_lines(out, "every case that fails is in the group of D-023, point 2")) == 1, f"{cases} cases at each rate")
    top = flat(acc[:acc.index("## 1. Rules for every test")])
    block = flat(dict(at_blocks(acc))["AT-08-03"])
    item13 = flat(between(acc, "\n13. ", "\n14. "))
    s91, s93 = flat(between(math_, "**9.1 Coulomb friction with two tangents.**", "**9.2 Tangent basis")), flat(between(math_, "**9.3 ", "**9.4 "))
    d23 = flat(between(dec, "### D-023", "## Questions to post"))
    # (place, its text, the sentence with fix run 5's count, the sentence with the count as MATH 8.4 reads the depth)
    places = (("ACCEPTANCE.md, first lines", top, f"The sweep shows {fails5} of {cases} at 60 Hz and 0 of {cases} at 120 Hz in the model",
               f"has {fails} of {cases} stay cases failing at 60 Hz, all in that group, and 0 of {cases} at 120 Hz"),
              ("AT-08-03", block, f"**at 120 Hz 0 of {cases} fail; at 60 Hz {fails5} of {cases} fail.**", f"**at 120 Hz 0 of {cases} fail; at 60 Hz {fails} of {cases} fail.**"),
              ("ACCEPTANCE.md section 10, item 13", item13, f"0 of {cases} fail at 120 Hz; {fails5} of {cases} fail at 60 Hz.**",
               f"**{fails} of {cases} at 60 Hz ({away} slide away) and 0 of {cases} at 120 Hz**"),
              ("MATH.md 9.1", s91, f"at 120 Hz 0 of {cases} fail. At 60 Hz {fails5} of {cases} fail", f"**at 120 Hz 0 of {cases} fail; at 60 Hz {fails} of {cases} fail**"),
              ("MATH.md 9.3", s93, f"in a dense sweep of {cases} stay cases 0 fail at 120 Hz and {fails5} at 60 Hz", f"{fails} of {cases} fail at 60 Hz and 0 at 120 Hz"),
              ("D-018", d18, f"**At 120 Hz 0 of {cases} fail. At 60 Hz {fails5} of {cases} fail**", f"the same sweep gives {fails} of {cases} at 60 Hz, {away} sliding away, and 0 of {cases} at 120 Hz"),
              ("D-022", d22_, f"**At 120 Hz 0 of {cases} fail. At 60 Hz {fails5} of {cases} fail**", f"reading it is {fails} of {cases} at 60 Hz and 0 at 120 Hz: D-023, point 2"),
              ("D-023", d23, f"give {fails5} fail ({away5} slide away) with the old reading", f"**The count the documents use from now on: {fails} of {cases} at 60 Hz**"),
              ("STATUS.md", status, f"fix run 5 counted {fails5} of {cases}", f"0 of {cases} fail at 120 Hz and {fails} of {cases} at 60 Hz"),
              ("DECISIONS-FOR-ANDREW.md", page, f"0 of {cases} fail at 120 steps a second, {fails5} of {cases} at 60", f"{fails} of {cases} slope cases fail at 60 steps a second, none at 120"))
    for name, text, phrase5, phrase6 in places:
        check(f"the sweep's two results are the saved output's in {name}: fix run 5's count with fix run 5's reading, and the count with MATH 8.4's reading",
              cases > 0 and phrase5 in text and phrase6 in text)
    check("where fix run 5's failures were is said with the saved output's numbers for that reading: off the corner and at it, in AT-08-03, in section 10 and in D-022",
          off_n > 0 and f"in {off5} of {off_n} modelled cases off the corner, which are judged" in block and f"{corner5} of {corner_n} at the corner" in block
          and f"{o[2]} of {o[3]} with `tan(theta) = 0.9 mu_s`" in block and f"{o[2]} of {o[3]} on the face `tan(theta) = 0.9 mu_s`" in item13
          and f"{off5} of {off_n} judged stay cases off the corner fail at 60 Hz, and {corner5} of {corner_n} at the corner" in d22_ and "Six of the 11 slide away for good" in d22_
          and (away5, fails5) == (6, 11))
    check("where the failures are with MATH 8.4's reading is said with the saved output's numbers: in AT-08-03, in section 10, in MATH 9.1 and in D-023",
          off_n > 0 and f"By where they are: {n[2]} of {n[3]} with `tan(theta) = 0.9 mu_s`; {n[4]} of {n[5]} with the box as tall as the range allows" in block
          and f"{corner} of {corner_n} at the corner; {n[6]} of {n[7]} in the other rows. Two of the 5 slide away for good" in block and (away, fails) == (2, 5)
          and f"{off} of {off_n} off the corner and {corner} of {corner_n} at it" in item13
          and f"{n[2]} of {n[3]} on the face `tan = 0.9 mu_s`, {n[4]} of {n[5]} on the face of the tallest boxes, {corner} of {corner_n} at the corner, {n[6]} of {n[7]} in the other rows" in s91
          and f"({n[2]} of {n[3]} on the face `tan = 0.9 mu_s`, {n[4]} of {n[5]} on the face of the tallest boxes, {corner} of {corner_n} at the corner)" in d23)
    r63 = ok_lines(out, "AT-08-04: the rule passes all 63 runs with the limits unchanged")
    # Fix run 6: section U reads the contact as MATH 8.4 writes it, so the two margins of these runs moved (0.44 and 0.095 with fix
    # run 5's reading). AT-08-04, MATH 9.1 and D-018 keep fix run 5's numbers and give the new ones in a marked note.
    m63 = re.search(r"largest error / tolerance ([\d.]+); largest drift / limit ([\d.]+) ", r63[0] if r63 else "")
    a0804 = flat(dict(at_blocks(acc))["AT-08-04"])
    check("AT-08-04's 63 runs: the saved output has them passing with the limits unchanged, and D-022 and AT-08-04 say so; AT-08-04, MATH 9.1 and D-018 give the "
          "two margins the saved output has now, next to fix run 5's",
          len(r63) == 1 and bool(m63) and "**AT-08-04's 63 runs:** 0 fail" in d22_ and "The same 63 runs in check script U: 0 outside these limits" in a0804
          and "largest distance error 0.44 of the tolerance, largest sideways drift 0.095 of its limit" in a0804
          and f"the same 63 runs give 0 outside these limits, largest distance error {m63.group(1)} of the tolerance, largest sideways drift {m63.group(2)} of its limit. "
              "The limits are unchanged." in a0804
          and f"AT-08-04, 0 of 63 fail, largest distance error {m63.group(1)} of the tolerance, largest drift {m63.group(2)} of its limit" in s91
          and f"(AT-08-04 now with {m63.group(1)} of the tolerance and {m63.group(2)} of the drift limit, where the lines above have 0.44 and 0.095)" in flat(between(dec, "### D-018", "### D-019"))
          and float(m63.group(1)) < 1.0 and float(m63.group(2)) < 1.0, f"{m63.group(1)} and {m63.group(2)}" if m63 else "")
    s5 = ok_lines(out, "scene 5: both halves of the hurdle are cleared in this model, and case [44] of M1 stays at 60 and at 120 Hz")
    check("solver-comparison scene 5: cleared in the model with the rule; MATH 8.7 and D-014 say so and say that it is a model",
          len(s5) == 1 and "0 of 23 stay cases and 0 of 27 slide cases are outside" in flat(between(dec, "### D-014", "### D-015"))
          and "0 of 23" in flat(between(math_, "**8.7 ", "## 9. ")))
    # Fix run 6 split the stack checks: n = 10, 12, 13 and 15 with the rule always run; n = 8, the rule of fix run 4 and the contact at
    # 45 and 60 Hz run with --full, which the saved output is.
    rest, fall = ok_lines(out, "a resting stack inside AT-09-01's limits, n = 10: it rests with the rule"), ok_lines(out, "NOT met in this model: AT-09-01's own scene, n = 15, falls over with the rule")
    edge, cause = ok_lines(out, "where the edge is: n = 12 creeps"), ok_lines(out, "the friction rule is not the cause: n = 8 rests as well")
    hz = ok_lines(out, "a higher contact frequency alone does not make the 15 cubes rest in this model")
    mm = re.search(r": ([\d.]+) mm at 45 Hz and ([\d.]+) mm at 60 Hz", hz[0] if hz else "")
    m10 = re.search(r": n = 10: moves ([\d.]+) mm in the 1,000 ticks, ([\d.]+) mm deep$", rest[0] if rest else "")
    m12 = re.search(r": n = 12 moves ([\d.]+) mm; n = 13 moves (\d+) mm$", edge[0] if edge else "")
    item20 = flat(acc[acc.index("\n20. **O-5"):] if "\n20. **O-5" in acc else "")
    check("a resting stack case: the saved output has one that rests (10 cubes; 8 as well) and reports that AT-09-01's own 15 do not (O-5); section 10 item 20, MATH 8.3, "
          "D-022 and STATUS.md report O-5 with the model's numbers and say that nothing was changed for it",
          len(rest) == 1 and len(fall) == 1 and len(cause) == 1 and bool(mm) and agrees("5.8", mm.group(1)) and agrees("20.4", mm.group(2))
          and bool(m10) and agrees("0.11", m10.group(1)) and agrees("7.2", m10.group(2)) and bool(m12) and agrees("15", m12.group(1)) and float(m12.group(2)) > 1000
          and "10 cubes: 0.11 mm of movement in the 1,000 ticks, 7.2 mm deep" in item20 and "**12 cubes creep 15 mm in the 1,000 ticks. 13 and 15 cubes fall over**" in item20
          and "5.8 mm and 20.4 mm" in item20 and "**Nothing was changed for it:**" in item20 and "5.8 and 20.4 mm" in d22_ and "open point O-5" in math_ and "O-5" in status)


def tnumbers5():
    """Fix run 5: check script T, the model of AT-10-08's scene, uses the friction rule of MATH 9.1, so its numbers moved with
    the rule. Where the documents give the numbers for the rule as it is, they are the saved output's."""
    acc, dec, out = read("docs/spec/ACCEPTANCE.md"), read("docs/DECISIONS.md"), read("docs/phases/phase-01/check_spec_math.out.txt")
    line = ok_lines(out, "square on, box, capsule and hull: the UPPER bound")
    m = re.search(r"outside in (\d+) \+ (\d+) \+ (\d+) = (\d+) of 900, by up to ([\d.]+) m/s \(up to ([\d.]+) of the plate's speed\); they spin at up to ([\d.]+) rad/s", line[0] if line else "")
    turned = re.search(r"a box TURNED AT RANDOM \(400 cases\): outside the speed rule in (\d+);.*?\n\s+In (\d+) of them the body is more than TOI_ALLOWED_OVERLAP deep", out, re.S)
    deep = re.search(r"the deepest turned box is ([\d.]+) mm inside the plate", out)
    g = m.groups() if m else ("?",) * 7
    check("the saved output has the model's numbers with the rule as it is, and the three counts add up",
          bool(m) and bool(turned) and bool(deep) and int(g[0]) + int(g[1]) + int(g[2]) == int(g[3]), f"{g[0]} + {g[1]} + {g[2]} = {g[3]} of 900; up to {g[4]} m/s; spin up to {g[6]} rad/s")
    item17 = flat(between(acc, "\n17. ", "\n18. "))
    t1, t2, dp = (turned.group(1), turned.group(2), deep.group(1)) if turned and deep else ("?", "?", "?")
    check("ACCEPTANCE.md section 10, item 17, gives them: the count above the bound, the largest excess, the spin, and the turned boxes",
          f"{g[0]} + {g[1]} + {g[2]} = {g[3]} of 900 above the bound, by up to {g[4]} m/s, with spin up to {g[6]} rad/s" in item17
          and f"outside the rule in {t1} of 400 cases and more than 15 mm inside the plate at a tick end in {t2} of 400 (at most {dp} mm)" in item17 and "The friction rule is not the cause." in item17)
    part, rows = provisional_rule(acc)
    d22_ = flat(between(dec, "### D-022", "### D-023"))
    d17, d20 = flat(between(dec, "### D-017", "### D-018")), flat(between(dec, "### D-020", "### D-021"))
    check("so do the PROVISIONAL row of AT-10-08, the test itself, and the notes in D-017, D-020 and D-022",
          len([r for r in rows if r[0].startswith("AT-10-08")]) == 1 and rows[0][0].startswith("AT-10-08")
          and f"gives {g[3]} of 900 and up to {g[4]} m/s" in rows[0][3] and f"{t1} of 400 cases" in flat(dict(at_blocks(acc))["AT-10-08"])
          and f"up to {g[4]} m/s, and {t2} of 400" in d17 and f"{g[0]} + {g[1]} + {g[2]} = {g[3]} of 900, up to {g[4]} m/s" in d20
          and f"{g[0]} + {g[1]} + {g[2]} = {g[3]} of 900 above the bound" in d22_ and f"by up to {g[4]} m/s, where it was 2.15" in d22_ and f"spin up to {g[6]} rad/s" in d22_)


def minor5():
    """Fix run 5, D-022 point 4: the minor findings m1, m2, m4 and m5 as they stand in the documents (m3 is this script:
    group SELF)."""
    acc, math_, dec, out = read("docs/spec/ACCEPTANCE.md"), read("docs/spec/MATH.md"), read("docs/DECISIONS.md"), read("docs/phases/phase-01/check_spec_math.out.txt")
    block = dict(at_blocks(acc))["AT-08-03"]
    ranges = field(block, "Ranges")
    plain_ranges = ranges.replace(ranges_but_m1(block)[1], "")              # the field without the note that says what it read before
    part, rows = provisional_rule(acc)
    row = corner_row(rows)       # fix run 6: the corner's row; AT-08-03 has a second one
    check("m1: AT-08-03's stay range reads `tan(theta) <= 0.9 mu_s`; the corner the PROVISIONAL row is defined at, `tan(theta) = 0.9 mu_s`, is inside it; "
          "the old wording stands only inside the note that says what it was; the slide range is as it was",
          "Stay cases: `tan(theta) <= 0.9 mu_s`." in plain_ranges and "< 0.9" not in plain_ranges and "Slide cases: `tan(theta) > 1.1 mu_s`." in plain_ranges
          and "The stay range read `tan(theta) < 0.9 mu_s`." in ranges and len(row) == 1 and "`tan(theta) = 0.9 mu_s`" in row[0][1] and "`tan(theta) = 0.9 mu_s`" in provisional(block))
    face = re.search(r"\((\d+) of (\d+) on the face tan = 0\.9 mu_s", out)
    check("m1, what it means: stay cases with tan(theta) = 0.9 mu_s that are not at the corner are judged; the model sweeps them, and D-022 gives its count",
          bool(face) and "Cases with that value which are not at the corner of all three ranges are judged like every other stay case." in ranges
          and f"in the model {face.group(1)} of {face.group(2)} such cases fails at 60 Hz" in flat(between(dec, "### D-022", "### D-023")))
    s93 = flat(between(math_, "**9.3 ", "**9.4 "))
    zero = ok_lines(out, "0 steps is branch 3 of fix runs 2 to 4, and it is what M2 found")
    angles = re.search(r": ([\d.]+) and ([\d.]+) degrees", zero[0] if zero else "")
    check("m2: MATH 9.3's cost note has the ticks a point spent on the old third branch, with the model's two angles for it",
          "**The other half of the cost, which this bullet left out (review 3, finding m2; fix run 5; unreviewed (fix run 5)).**" in s93 and bool(angles)
          and agrees("22", angles.group(1)) and agrees("48.6", angles.group(2)) and "up to 22 degrees off for a cube's corner and up to 48.6 for the most uneven box" in s93
          and "With 9.1 as it is now there is no such branch." in s93)
    setup = field(block, "Setup")
    now_, old_ = ok_lines(out, "the start depth with the rule:"), ok_lines(out, "O-1, second part, corrected in fix run 5:")
    m_now = re.search(r"1 mm or more along the incline in 0 to (\d+) of (\d+); up to (\d+) never stop; largest move in the settling (\d+) mm", now_[0] if now_ else "")
    m_old = re.search(r"1 mm above the surface: (\d+) and \d+ of (\d+)", old_[0] if old_ else "")
    was = ok_lines(out, "O-1, second part: a box placed LINEAR_SLOP deep stays;")
    m_was = re.search(r"the largest move in the settling is (\d+) mm; up to (\d+) of (\d+) never stop", was[0] if was else "")
    check("m4, the claim that was never tested: AT-08-03's Setup no longer says that every box placed at a wrong depth slides; its numbers are the model's, "
          "for the rule as it is and for the rule of fix run 4",
          bool(m_now) and bool(m_old) and bool(m_was) and "the box sinks to its rest depth. That alone moves every one of 43 modelled stay cases by 1 mm or more." in setup
          and f"along the incline 0 to {m_now.group(1)} of the {m_now.group(2)} move 1 mm or more" in setup and f"the largest move in the settling is {m_now.group(4)} mm" in setup
          and f"up to {m_now.group(3)} of the {m_now.group(2)} never stop" in setup
          and f"with the rule of fix run 4 they were 0 to {m_old.group(1)}, {m_was.group(1)} mm and {m_was.group(2)}." in setup and "review 3 finding m4; unreviewed (fix run 5)" in setup)
    lines = [l for l in out.split("\n") if "not a check" in l or "(not checks" in l]
    check("m4: what could not fail and was not made a real check is a line of output that says so: the saved output has such lines, and none of them is counted as a check",
          len(lines) >= 10 and not any(l.startswith("    ok   ") for l in lines), f"{len(lines)} lines")
    sec2 = between(acc, "## 2. The two kill tests", "## 3. Tests by phase")
    sentence = "Body settings not named here (linear and angular damping, speed limits) stay at the engine's defaults and are recorded"
    d15 = flat(between(dec, "### D-015", "### D-016"))
    check("m5: the addition that no item named is on both lists, word for word as the kill tests have it: Diff-20 in section 2 and item 20 in D-015",
          sentence in flat(sec2[sec2.index("### KT-2."):]) and sentence in flat(between(sec2, "- Diff-20 ", "\n\n")) and sentence in d15[d15.index("20. (Fix run 5, review 3 finding m5"):])


def keep5():
    """Fix run 5, the user's "No limit may be widened and no case removed from any range" and "do not make anything
    PROVISIONAL yourself and do not narrow ranges": what fix run 5 left as fix run 4 had it (34a57de)."""
    acc, acc4 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV4)
    now, then = dict(at_blocks(acc)), dict(at_blocks(acc4))
    check("no test was added or removed in fix run 5: the same 93", sorted(now) == sorted(then) and len(now) == 93, f"{len(now)} tests")
    changed = {t: [f for f in FIELDS if field(now[t], f) != field(then[t], f)] for t in now if t in then and now[t] != then[t]}
    check("fix runs 5 and 6 changed six tests and no other. Fix run 5, in each the field that names the rule or carries the finding: AT-08-03 (Setup, Ranges), "
          "AT-08-04 (Catches), AT-08-10 (Expected), AT-10-08 (Tolerance). Fix run 6 added lines outside the seven fields to AT-08-03, AT-09-01 and AT-14-04, "
          "and one marked note of model numbers to AT-08-04's Catches, the field fix run 5 had changed (group KEEP6)",
          changed == {"AT-08-03": ["Setup", "Ranges"], "AT-08-04": ["Catches"], "AT-08-10": ["Expected"], "AT-10-08": ["Tolerance"], "AT-09-01": [], "AT-14-04": []},
          "; ".join(f"{t}: {', '.join(f) or 'lines outside the seven fields'}" for t, f in sorted(changed.items())))
    same_tol = [t for t in now if t in then and field(now[t], "Tolerance") == field(then[t], "Tolerance")]
    check("no limit was widened: the Tolerance field of every test but AT-10-08 is word for word what fix run 4 left (AT-10-08's gained a paragraph "
          "of model numbers and no limit: group O4)", sorted(set(now) - set(same_tol)) == ["AT-10-08"] and len(same_tol) == 92, f"{len(same_tol)} of {len(now)} the same")
    same_rng = [t for t in now if t in then and field(now[t], "Ranges") == field(then[t], "Ranges")]
    check("no case was removed from a range and no range was narrowed: the Ranges field of every test but AT-08-03 is word for word what fix run 4 left, "
          "and AT-08-03's is the same but for finding m1, which takes the value 0.9 mu_s into the stay range",
          sorted(set(now) - set(same_rng)) == ["AT-08-03"] and len(same_rng) == 92
          and ranges_but_m1(now["AT-08-03"])[0] == field(then["AT-08-03"], "Ranges").strip() != "")
    (part, rows), (part4, rows4) = provisional_rule(acc), provisional_rule(acc4)
    with_line = sorted(t for t, b in now.items() if provisional(b))

    def without(cell, start, end, put=""):
        """`cell` with the text from `start` to the end of `end` taken out and `put` in its place."""
        i = cell.find(start)
        j = cell.find(end, i + 1) if i != -1 else -1
        return cell[:i] + put + cell[j + len(end):] if j != -1 else cell
    # Fix run 6 (D-023, point 2) added a third row, for AT-08-03's group at 60 Hz, on the user's order; group PROV6 checks it.
    # The two rows of fix run 4 are compared here as before. The corner's reason gained a second marked note in fix run 6.
    two = [r for r in rows if r[0].startswith("AT-10-08")] + corner_row(rows)
    reasons = [without(two[0][3], "; with the friction rule of fix run 5", "unreviewed (fix run 5))", ")"),
               cut(without(two[1][3], ". Fix run 5 (unreviewed (fix run 5)):", "so the row stands as the user wrote it"),
                   ". Fix run 6 (unreviewed (fix run 6)):", "the row below overlaps it")] if len(two) == 2 else []
    check("nothing was taken off the table: the two rows of fix run 4, AT-10-08 and AT-08-03's corner, stand; test, case, what is not judged and the phase are "
          "character for character what fix run 4 left; each row's reason gained one marked note of fix run 5, the corner's also one of fix run 6, and is otherwise the same",
          len(two) == len(rows4) == 2 and with_line == ["AT-08-03", "AT-10-08"] and all(r[k] == r4[k] for r, r4 in zip(two, rows4) for k in (0, 1, 2, 4))
          and reasons == [rows4[0][3], rows4[1][3]] and all(r[3] != r4[3] and "unreviewed (fix run 5)" in r[3] for r, r4 in zip(two, rows4))
          and "unreviewed (fix run 6)" in two[1][3] and "unreviewed (fix run 6)" not in two[0][3])
    math_, math4 = read("docs/spec/MATH.md"), at_rev("docs/spec/MATH.md", REV4)

    def parts(text):
        marks_ = [(m.group(1), m.start()) for m in re.finditer(r"^\*\*(\d+\.\d+) ", text, re.M)]
        return {name: text[a:(marks_[k + 1][1] if k + 1 < len(marks_) else len(text))] for k, (name, a) in enumerate(marks_)}
    p, p4 = parts(math_), parts(math4)
    differ = [k for k in p if p[k] != p4.get(k)]
    check("MATH.md: fix runs 5 and 6 changed the numbered parts 8.3, 8.4, 8.6, 8.7, 9.1, 9.2, 9.3, 10.1, 10.2, 10.4 and 10.5 and no other (fix run 5 also the table "
          "of constants in section 1; fix run 6: 8.4, 9.1, 9.3, 10.2, 10.4 and 10.5, group KEEP6); the order of 8.5 and restitution (9.6) are character for character "
          "what fix run 4 left, and so is 8.4 but for one digit of an example that fix run 6 corrected, with its marked note",
          list(p) == list(p4) and len(p) > 50 and differ == ["8.3", "8.4", "8.6", "8.7", "9.1", "9.2", "9.3", "10.1", "10.2", "10.4", "10.5"]
          and s84_but_run6(p["8.4"]) == p4["8.4"].replace("\r\n", "\n") != "", " ".join(differ))
    c, c4 = between(math_, "## 1. ", "## 2. "), between(math4, "## 1. ", "## 2. ")
    rows_c = [l for l in c.split("\n") if l.startswith("| `")]
    rows_c4 = [l for l in c4.split("\n") if l.startswith("| `")]
    gone = [l for l in rows_c4 if l not in rows_c]
    new = [l for l in rows_c if l not in rows_c4]
    check("no solver setting was tuned: every row of MATH's table of constants is character for character what fix run 4 left, and there is one new row, FRICTION_NEWTON_STEPS",
          len(rows_c4) >= 15 and not gone and len(new) == 1 and new[0].startswith("| `FRICTION_NEWTON_STEPS` | 5 |") and len(rows_c) == len(rows_c4) + 1,
          f"{len(rows_c)} rows; new or reworded: {', '.join(l.split('|')[1].strip() for l in new)}")
    for rel in ("docs/BRIEF.md", "docs/ROADMAP.md", "README.md", "CLAUDE.md", "tools/gate/gate.py", "docs/spec/DETERMINISM.md", "docs/spec/FFI.md"):
        check(f"{rel} is character for character what fix run 4 left", len(read(rel)) > 500 and read(rel).replace("\r\n", "\n") == at_rev(rel, REV4).replace("\r\n", "\n"))
    bench, found = bench_but_run6(read("docs/benchmarks/BENCHMARKS.md"))     # fix run 6: two rows gained one marked sentence each
    check("docs/benchmarks/BENCHMARKS.md is character for character what fix run 4 left, but for one marked sentence of fix run 6 in each of the rows B9 and B15",
          found == 2 and len(bench) > 500 and bench == at_rev("docs/benchmarks/BENCHMARKS.md", REV4).replace("\r\n", "\n"))


def keep6():
    """Fix run 6, the user's "No limit may be widened except item 1a, and no case removed from any range", "Do not change any
    other KT-2 or KT-3 number or rule", "Nothing else becomes PROVISIONAL" and "Do not change contact softness or any rule":
    what fix run 6 left as fix run 5 had it (c9349ca)."""
    acc, acc5 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV5)
    now, then = dict(at_blocks(acc)), dict(at_blocks(acc5))
    check("no test was added or removed in fix run 6: the same 93", sorted(now) == sorted(then) and len(now) == 93, f"{len(now)} tests")
    changed = {t: [f for f in FIELDS if field(now[t], f) != field(then[t], f)] for t in now if t in then and now[t] != then[t]}
    check("fix run 6 changed four tests and no other. Three differ from fix run 5's text only in lines outside the seven fields (setup, step and platforms, "
          "ranges, expected, tolerance, catches, negative check): AT-08-03, AT-09-01 and AT-14-04. The fourth, AT-08-04, differs in its field Catches alone",
          changed == {"AT-08-03": [], "AT-08-04": ["Catches"], "AT-09-01": [], "AT-14-04": []},
          "; ".join(f"{t}: {', '.join(f) or 'lines outside the seven fields'}" for t, f in sorted(changed.items())))
    # AT-08-04: one note of model numbers at the end of Catches. The section U of fix run 6 reads the contact as MATH 8.4 writes it
    # (review 4, finding m1), so the two margins fix run 5 printed there are no longer what the script prints.
    note0804 = ("  Fix run 6 (review 4, finding m1; unreviewed (fix run 6)): those two numbers were\n"
                "  counted with a box corner's depth read with the rotation of the tick start. Read as\n"
                "  `MATH.md` 8.4 writes it, the same 63 runs give 0 outside these limits, largest\n")
    b4, b4_5 = now.get("AT-08-04", ""), then.get("AT-08-04", "")
    tail0804 = b4[b4.index(note0804):b4.index("\n- Negative check:") + 1] if b4.count(note0804) == 1 and "\n- Negative check:" in b4 else ""
    check("AT-08-04: with the one note of fix run 6 taken out of Catches, the test is character for character what fix run 5 left. The note is marked, gives two "
          "numbers of the model and says that the limits are unchanged; it changes no limit, no range and nothing the test expects",
          tail0804 != "" and b4.replace(tail0804, "") == b4_5 != "" and flat(tail0804).strip().endswith("of its limit. The limits are unchanged.")
          and len(tail0804.strip().split("\n")) == 5, f"{len(tail0804)} characters added")
    same_tol = [t for t in now if t in then and field(now[t], "Tolerance") == field(then[t], "Tolerance") != ""]
    same_rng = [t for t in now if t in then and field(now[t], "Ranges") == field(then[t], "Ranges") != ""]
    check("no limit of a test was widened and no case removed from a range: the Tolerance field and the Ranges field of all 93 tests are word for word what fix run 5 left",
          len(same_tol) == len(same_rng) == len(now) == 93, f"Tolerance: {len(same_tol)} of {len(now)} the same; Ranges: {len(same_rng)} of {len(now)}")
    for tid in ("AT-09-01", "AT-14-04"):
        note = "\n- Known limit for Phase 9 ("
        check(f"{tid}: the test is what fix run 5 left down to the note 'Known limit for Phase 9', which fix run 6 put after its fields; the note is marked and says "
              "that the test is judged as written",
              note in now.get(tid, "") and now[tid].split(note)[0].rstrip() == then.get(tid, "").rstrip() != ""
              and "unreviewed (fix run 6)" in flat(now[tid].split(note)[1]) and "judged as written" in flat(now[tid].split(note)[1]) and "D-023" in flat(now[tid].split(note)[1]))
    # AT-08-03: the lines fix run 6 added are one paragraph in the bullet on the open point and a second PROVISIONAL line
    # Approval run: AT-08-03 gained two marked pieces of wording (review 5, finding n3). They are taken out first; group WORDING7 checks them.
    (b, side7, edges7), b5 = at0803_but_approval(now.get("AT-08-03", "")), then.get("AT-08-03", "")
    lines6 = provisionals(b)
    second = b[b.index("\n- PROVISIONAL (fix run 6;"):] if "\n- PROVISIONAL (fix run 6;" in b and len(lines6) == 2 else ""        # it runs to the end of the test
    counted = between(b, "\n  **Counted again in fix run 6", "\n- PROVISIONAL (fix run 4;") if "\n  **Counted again in fix run 6" in b else ""
    check("AT-08-03: with the paragraph 'Counted again in fix run 6' and the second PROVISIONAL line taken out (and, first, the two pieces of wording of the "
          "approval run), the test is character for character what fix run 5 left",
          second != "" and counted != "" and side7 != "" and edges7 != "" and b.replace(counted, "").replace(second, "").rstrip() == b5.rstrip() != "",
          f"{len(counted)} + {len(second)} characters added in fix run 6; {len(side7)} + {len(edges7)} in the approval run")
    # the kill tests
    sec2, sec2_5 = between(acc, "## 2. The two kill tests", "## 3. Tests by phase"), between(acc5, "## 2. The two kill tests", "## 3. Tests by phase")
    kt2, kt2_5 = between(sec2, "### KT-2.", "### KT-3."), between(sec2_5, "### KT-2.", "### KT-3.")
    check("KT-3 is character for character what fix run 5 left", sec2[sec2.index("### KT-3."):] == sec2_5[sec2_5.index("### KT-3."):] and len(sec2_5[sec2_5.index("### KT-3."):]) > 3000)
    check("KT-2 is character for character what fix run 5 left but for its bullet 'Settle': no other number or rule of KT-2 changed (the user's point 1 b)",
          settle_bullet(kt2) != "" and settle_bullet(kt2_5) != "" and kt2.replace(settle_bullet(kt2), "") == kt2_5.replace(settle_bullet(kt2_5), "") and len(kt2_5) > 3000)
    # the table of PROVISIONAL items
    (part, rows), (part5, rows5) = provisional_rule(acc), provisional_rule(acc5)
    r10, rc, rg = [r for r in rows if r[0].startswith("AT-10-08")], corner_row(rows), group_row(rows)
    check("the table of PROVISIONAL items: the two rows fix run 5 left are still there (AT-10-08's character for character; the corner's but for one marked note of "
          "fix run 6 at the end of its reason), and the one new row is the group the user ordered (D-023, point 2). Nothing else became PROVISIONAL",
          len(rows5) == 2 and len(rows) == 3 and len(r10) == len(rc) == len(rg) == 1 and r10[0] == rows5[0]
          and [c for k, c in enumerate(rc[0]) if k != 3] == [c for k, c in enumerate(rows5[1]) if k != 3]
          and cut(rc[0][3], ". Fix run 6 (unreviewed (fix run 6)):", "the row below overlaps it") == rows5[1][3] != rc[0][3]
          and sorted(t for t, blk in now.items() for _ in provisionals(blk)) == ["AT-08-03", "AT-08-03", "AT-10-08"])
    # MATH.md
    math_, math5 = read("docs/spec/MATH.md"), at_rev("docs/spec/MATH.md", REV5)

    def parts(text):
        marks_ = [(m.group(1), m.start()) for m in re.finditer(r"^\*\*(\d+\.\d+) ", text, re.M)]
        return {name: text[a:(marks_[k + 1][1] if k + 1 < len(marks_) else len(text))] for k, (name, a) in enumerate(marks_)}
    p, p5 = parts(math_), parts(math5)
    differ = [k for k in p if p[k] != p5.get(k)]
    check("MATH.md: fix run 6 changed the numbered parts 8.4 (one digit of an example, found by the work on finding m5), 9.1, 9.3 (O-1 counted again; findings "
          "m2 and m3), 10.2, 10.4 and 10.5 (finding m4) and no other. The soft contact (8.2 and 8.3), the order of 8.5, the comparison plan (8.7) and restitution "
          "(9.6) are character for character what fix run 5 left",
          list(p) == list(p5) and len(p) > 50 and differ == ["8.4", "9.1", "9.3", "10.2", "10.4", "10.5"], " ".join(differ))
    out84 = ok_lines(read("docs/phases/phase-01/check_spec_math.out.txt"), "the four gaps are the numbers MATH 8.4 prints")
    gaps = re.search(r": formula ([\d.]+), ([\d.]+), ([\d.]+), ([\d.]+) mm; MATH\.md prints ([\d.]+), ([\d.]+), ([\d.]+), ([\d.]+) mm", out84[0] if out84 else "")
    check("MATH 8.4: the rule of the contact row is character for character what fix run 5 left. One digit of the example of a wrong anchor was corrected, with a "
          "marked note: the third gap reads 6.9 mm (it read 7.0 mm), and the saved model output has the formula's four gaps agreeing with the four the text prints",
          s84_but_run6(p["8.4"]) == p5["8.4"].replace("\r\n", "\n") != "" and bool(gaps) and gaps.groups()[4:] == ("0.78", "3.1", "6.9", "12.2")
          and all(agrees(gaps.group(k + 5), gaps.group(k + 1)) for k in range(4)) and not agrees("7.0", gaps.group(3)),
          "formula " + ", ".join(gaps.groups()[:4]) + " mm" if gaps else "")
    c, c5 = between(math_, "## 1. ", "## 2. "), between(math5, "## 1. ", "## 2. ")
    check("no solver setting was changed, the contact softness included: section 1 of MATH.md, with the table of constants, is character for character what fix run 5 left",
          c == c5 and "| `CONTACT_HERTZ` | 30 Hz |" in c and "| `FRICTION_NEWTON_STEPS` | 5 |" in c and len(c) > 2000)
    rule, rule5 = between(math_, "**9.1 Coulomb friction with two tangents.**", "- **What five steps leave**"), between(math5, "**9.1 Coulomb friction with two tangents.**", "- **What five steps leave**")
    never = (' ("Never" is to rounding:', "unreviewed (fix run 6).)\n  (At a condition")       # finding m3's one note in that stretch
    check("the friction rule itself is character for character what fix run 5 left: 9.1 from its start down to the bullet on what five steps leave, "
          "but for one marked note of fix run 6 on 'c never fell' (finding m3)",
          never[0] in rule and cut(rule, never[0], never[1], " (At a condition") == rule5 and len(rule5) > 3000)
    for rel in ("docs/BRIEF.md", "docs/ROADMAP.md", "README.md", "CLAUDE.md", "tools/gate/gate.py", "tools/guard/protect_files.py", "docs/spec/ARCHITECTURE.md",
                "docs/spec/DETERMINISM.md", "docs/spec/NETCODE.md", "docs/spec/FFI.md"):
        check(f"{rel} is character for character what fix run 5 left", len(read(rel)) > 500 and read(rel).replace("\r\n", "\n") == at_rev(rel, REV5).replace("\r\n", "\n"))
    bench, found = bench_but_run6(read("docs/benchmarks/BENCHMARKS.md"))
    check("docs/benchmarks/BENCHMARKS.md is character for character what fix run 5 left, but for one marked sentence of fix run 6 in each of the rows B9 and B15",
          found == 2 and len(bench) > 500 and bench == at_rev("docs/benchmarks/BENCHMARKS.md", REV5).replace("\r\n", "\n"))


def d23():
    """Fix run 6: the user's decisions of 2026-12-04 on review 4 are recorded in D-023 in the user's words; what the run
    did with them, and what it chose itself, is said there as the run's own; nothing else was approved in that run.
    Approval run: the user approved those choices on 2026-12-05 (group APPROVAL7). The entry's text is kept as the record of
    its day, so the checks on it stand; the one that compares approval lines takes the approval run's paragraphs back first."""
    dec = read("docs/DECISIONS.md")
    raw = between(dec, "### D-023", "### D-024")
    d, head = flat(raw), raw.split("\n")[0]
    check("D-023 is there, dated 2026-12-04; its heading names fix run 6 and says that what the run wrote is unreviewed",
          "2026-12-04" in head and "fix run 6" in head and "unreviewed (fix run 6)" in head and "review 4's findings M1 and m1 to m5" in head and "G1.8, E8 and E11" in head)
    for name, words in (("KT-2's settle rule (point 1 a)",
                         'The settle rule measures each cube\'s drift from its SETTLED pose, not its start pose. Define "settled" precisely and in a way that does not depend on '
                         "the engine: the pose at a fixed tick (state the tick and why it is long enough for a stack of 20 at 30 Hz to settle), the same for every engine. The "
                         "50 mm limit is unchanged. Write the physical reason: soft contacts sink under load by design (MATH 8.2 and 8.4), and the test is about drift and "
                         "falling, not about the static sink. Show in your model what the static sink is at 30 and 60 Hz, and that it is no longer counted."),
                        ("what stays in KT-2 and KT-3 (point 1 b)", "Stack heights stay as they are (20 and 10). Do not change any other KT-2 or KT-3 number or rule."),
                        ("the expected failure (point 1 c)",
                         "Write down plainly, in KT-2, D-015 and STATUS.md, that the spec engine is expected to FAIL the 20-cube run at 30 Hz by tipping (review 4's model: "
                         "stands up to 12 cubes at 30 Hz, 19 at 60 Hz), that this is a known limit for Phase 9, and that the G2.7 decision (Path A against Path B) must take "
                         'into account that our own design is expected to fail this run too. Add the line "G2.7 must report this engine\'s expected result next to the outside '
                         'engines\' results" to STATUS.md for Phase 2.'),
                        ("when the change is made (point 1 d)", "This change is made before any outside engine has been run. Say so in D-023 and in KT-2."),
                        ("O-1 (point 2)",
                         "O-1: mark exactly the failing group PROVISIONAL, settled in Phase 8: 60 Hz, box height within 6% of the tallest allowed, slope under 19 degrees, "
                         "tan/mu_s above 0.86. Use review 4's m1: count with contact depth measured as MATH 8.4 writes it (5 of 950), and fix the project model to measure it "
                         "that way. Add the row to the PROVISIONAL table. Nothing else becomes PROVISIONAL."),
                        ("O-5 (point 3)",
                         "O-5 (15-cube stack, AT-09-01): known limit for Phase 9. Write it in AT-09-01's notes, STATUS.md and the Phase 9 reminder list. Do not change contact "
                         "softness or any rule."),
                        ("m2", 'm2: correct the "condition number at most 7" claim to "for points on or inside the box"; state the measured outside value (about 41) and that '
                               "the friction direction changes by under 1e-4 degrees there."),
                        ("m3", 'm3: replace sampled maxima in the error table with what they are: label them "largest in N samples", give N, and include review 4\'s 7.5 degrees.'),
                        ("m4", "m4: fix as review 4 states it."),
                        ("m5", "m5: for each of the 34 checks that cannot fail, either make it a real check that fails when the spec text or number it guards is wrong (show it "
                               "failing on purpose once), or remove it and list it in NOTES.md as removed. No check may compare a model with itself."),
                        ("the flag --full", "Make the model script run in under 5 minutes if possible (put the slow sweeps behind a flag, `--full`, and say which checks need "
                                            "it); report both run times."),
                        ("the gate items (point 5)",
                         "Gate items G1.8, E8 and E11, which review 4 says are not met: for each, say exactly what the item requires, fix what a document can fix, and say "
                         "plainly what only I can do (for example: a passing review, or my approval)."),
                        ("the rules of the run", 'commit after each item; update NOTES.md as you go; mark changed text "unreviewed (fix run 6)". Do not lock ACCEPTANCE.md; do not run '
                                                 "gate.py " "report, lock or unlock; do not run G2.7; do not edit locked files, BRIEF.md or README.md; claim nothing about Rust. No "
                                                 "limit may be widened except item 1a, and no case removed from any range.")):
        check(f"D-023 has the user's words on {name}", words in d)
    check("D-023's approval line of 2026-12-04 is kept: it approved the user's five points and the rules, and nothing the run chose; the user's yes of 2026-12-05 "
          "for those choices follows it",
          "Approved by user: yes, 2026-12-04, for the five points and the rules as worded above." in d and 'are proposals and stay "not yet"' in d
          and "D-009 to D-018 keep the approval lines they had." in d
          and "**Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice the run made inside this entry" in d)

    def approval(entry):
        found = re.search(r"^- Approved by user:.*$", entry, re.M)
        return found.group(0) if found else ""
    now, then5 = decision_entries(decisions_but_approval(dec)), decision_entries(at_rev("docs/DECISIONS.md", REV5))
    moved = [k for k in then5 if k != "end" and approval(now.get(k, "")) != approval(then5[k])]
    check("fix run 6 approved nothing else (the approval run's paragraphs taken back): the approval line of every decision from D-000 to D-022 is what fix run 5 "
          "left, but for D-015's count of the differences to read first (twenty became twenty-one)",
          moved == ["D-015"] and "Read the twenty-one differences before you lock the file" in approval(now["D-015"])
          and sorted(k for k in then5 if k != "end") == [f"D-{k:03d}" for k in range(23)]
          and all(approval(then5[k]) != "" for k in then5 if k != "end"), "changed: " + " ".join(moved))
    acc = read("docs/spec/ACCEPTANCE.md")
    settle = flat(settle_bullet(between(acc, "### KT-2.", "### KT-3.")))
    check("D-023 says that the change to KT-2 was made before any outside engine has been run, and KT-2 says so too (point 1 d); the folder of the comparison tool does not exist",
          "**Made before any outside engine has been run** (point 1 d)" in d and "`tools/comparison` does not exist. G2.7 has not run." in d
          and "**Made before any outside engine has been run**" in settle and not os.path.exists(os.path.join(ROOT, "tools", "comparison")))
    check("D-023 says how each of its five points was carried out",
          all(f"**Point {k}, carried out.**" in d for k in ("1 (KT-2)", "2 (O-1)", "3 (O-5)", "4 (m2 to m5 and `--full`)", "5 (G1.8, E8, E11)")))
    check("what the run chose inside the points is listed in D-023 as the run's own, not approved on its day (the user approved it on 2026-12-05: group APPROVAL7): "
          "the tick, the retry and the centre-only pose, and three readings of the group",
          "**Chosen by me, not yet approved: the tick, 60.**" in d and "**Also chosen by me:**" in d
          and '**Chosen by me, not yet approved:** (a) "within 6%" is read as "at least 0.94 of the tallest allowed height", the boundary included' in d
          and "(b) the same cases are judged in runs at 120 Hz ticks" in d and "(c) the older corner row of D-021 was left exactly as it was" in d)


def kt6():
    """Fix run 6, D-023 point 1 (review 4, finding M1): KT-2's settle check measures from the settled pose; the static sink and
    the choice of the tick are the model's numbers (check script V, saved output); the expected failure with 20 cubes is
    written where the user ordered it."""
    acc, dec, out = read("docs/spec/ACCEPTANCE.md"), read("docs/DECISIONS.md"), read("docs/phases/phase-01/check_spec_math.out.txt")
    status, script = flat(read("docs/STATUS.md")), read("docs/spec/check_spec_math.py")
    sec2 = between(acc, "## 2. The two kill tests", "## 3. Tests by phase")
    kt2 = between(sec2, "### KT-2.", "### KT-3.")
    bullet = settle_bullet(kt2)
    rule, s = flat(bullet.split("\n  - ")[0]), flat(bullet)
    check("KT-2's settle rule reads: the settled pose is the centre at the end of tick 60 of the settle, the same for every engine; at the end of the settle the centre "
          "must be within 0.05 m of it; the retry uses the same tick",
          "A cube's **settled pose** is its centre at the end of tick 60 of the settle: the same tick for every engine and every grid point." in rule
          and "and its centre within 0.05 m of its settled pose" in rule and "the settled pose is again the centre at the end of tick 60" in rule
          and "where it started" not in rule)
    token = re.compile(r"(?<![A-Za-z0-9-])\d[\d,]*(?:\.\d+)?")
    rule5_ = flat(settle_bullet(between(between(at_rev("docs/spec/ACCEPTANCE.md", REV5), "## 2. The two kill tests", "## 3. Tests by phase"), "### KT-2.", "### KT-3.")))
    check("the settle rule kept every number it had: the 300 and 600 ticks, the two speed limits and the 0.05 m; the one new number is the tick, 60 (the 50 mm limit is unchanged)",
          {t.rstrip(".,") for t in token.findall(rule5_)} == {"300", "0.01", "0.05", "600"} and {t.rstrip(".,") for t in token.findall(rule)} == {"300", "0.01", "0.05", "600", "60"},
          " ".join(sorted({t.rstrip(".,") for t in token.findall(rule)})))
    check("KT-2 gives the physical reason in the user's terms: soft contacts sink under load by design (MATH 8.2 and 8.4); the test is about drift and falling, not the static sink",
          "Soft contacts sink under load by design (`MATH.md` 8.2 and 8.4)." in s and "KT-2 is about drift and falling under corrections. It is not about the static sink." in s)
    v = out[out.index("\nV. KT-2's settle rule"):] if "\nV. KT-2's settle rule" in out else ""
    sink = {(int(n), int(hz)): (st, model.split(", "), more, speed) for n, hz, st, model, more, speed in
            re.findall(r"n = (\d+), contact at (\d+) Hz: statics\s+([\d.]+) mm; model ([\d., ]+) mm; after tick 60 the stack sinks ([\d.]+) mm more, and at tick 60 it moves at ([\d.]+) m/s", v)}
    order = ((10, 30), (10, 60), (20, 30), (20, 60))
    said = re.search(r"\*\*10 cubes: ([\d.]+) mm at 30 Hz, ([\d.]+) mm at 60 Hz\. 20 cubes: ([\d.]+) mm at 30 Hz, ([\d.]+) mm at 60 Hz\.\*\*", s)
    check("the static sink at 30 and 60 Hz, for 10 and 20 cubes: KT-2's four numbers are the saved output's, from statics and from the model of the sink alone at tick 300",
          bool(said) and len(sink) == 4 and all(agrees(said.group(k + 1), sink[key][0]) and agrees(said.group(k + 1), sink[key][1][-1]) for k, key in enumerate(order)),
          "; ".join(f"n = {n} at {hz} Hz: {sink[(n, hz)][0]} mm" for n, hz in order if (n, hz) in sink))
    left = re.search(r"within 0\.9 mm \(([\d.]+), ([\d.]+), ([\d.]+) and ([\d.]+) mm\): the static sink is no longer counted", s)
    counted = ok_lines(out, "the rule up to fix run 5 counted the static sink") + ok_lines(out, "measured from the pose at tick 60 the static sink is no longer counted")
    check("that it is no longer counted: measured from the pose at tick 60 the same four stacks are within 0.9 mm, with the saved output's four numbers, and the saved "
          "output has both rules on the same traces",
          bool(left) and len(sink) == 4 and all(agrees(left.group(k + 1), sink[key][2]) and float(sink[key][2]) < 0.9 for k, key in enumerate(order)) and len(counted) == 2
          and "Measured from the settled pose the same four stacks are within 0.9 mm" in s)
    fast = re.search(r"how fast: 20 cubes at 30 Hz have ([\d.]+) mm left at tick 30, .*?([\d.]+) mm left at tick 80, ([\d.]+) mm left at tick 120: what is left falls to about ([\d.]+) of itself every 10 ticks", v)
    soft = re.search(r"n = 20, contact at 20 Hz: statics ([\d.]+) mm; after tick 60 the stack sinks ([\d.]+) mm more \(after tick 120: ([\d.]+) mm\)", v)
    big = sink.get((20, 30), ("0", ["0"] * 6, "0", "0"))
    check("why tick 60 is long enough for a stack of 20 at 30 Hz: KT-2's numbers are the saved output's (how much has sunk at tick 60, what is left, the speed, how fast "
          "the rest falls, and the softest contact of MATH 8.7's list)",
          bool(fast) and bool(soft) and f"has sunk {big[1][2]} mm of its {big[0]} mm at the end of tick 60" in s and agrees("0.88", big[2])
          and f"It has 0.88 mm left and moves at {big[3]} m/s, below this check's own 0.01 m/s" in s and float(big[3]) < 0.01
          and f"what is left falls to about {fast.group(4)} of itself every 10 ticks" in s and agrees("11.9", fast.group(1)) and agrees("0.16", fast.group(2))
          and "(11.9 mm at tick 30, 0.16 mm at tick 80)" in s and agrees("0.40", sink[(20, 60)][2]) and "At 60 Hz 0.40 mm is left at tick 60." in s
          and agrees("288", soft.group(1)) and agrees("10.6", soft.group(2)) and "the stack sinks 288 mm and has 10.6 mm left at tick 60" in s)
    d23 = flat(between(dec, "### D-023", "## Questions to post"))
    check("D-023 gives the same reasons for tick 60 and names the other choice, tick 120, with the saved output's numbers",
          bool(fast) and bool(soft) and "has 0.88 mm of its 150.4 mm left at the end of tick 60 and moves at 0.0046 m/s" in d23 and agrees("0.005", fast.group(3))
          and "The other choice I looked at is tick 120: 0.005 mm left" in d23 and agrees("0.33", soft.group(3)) and "10.6 mm are left at tick 60 and 0.33 mm at tick 120" in d23)
    runs = {(int(n), int(hz)): rest for n, hz, *rest in
            re.findall(r"n = (\d+), (\d+) Hz: at tick 300\s+([\d.]+) mm from the pose at tick 60, ([\d.]+) m/s, ([\d.]+) rad/s: (settled|did not settle); at tick 600\s+([\d.]+) mm, "
                       r"([\d.]+) m/s: (settled|did not settle); farthest sideways at tick 300: ([\d.]+) mm; from the start at tick 300: ([\d.]+) mm", v)}
    exp = between(s, "- **Expected result of this engine**", '"Before Phase 2").') if "- **Expected result of this engine**" in s else ""
    lines = ok_lines(out, "EXPECTED TO FAIL, a known limit for Phase 9: KT-2 with 20 cubes at CONTACT_HERTZ 30 'did not settle' at the first try and at the retry, by TIPPING") \
        + ok_lines(out, "KT-2 with 10 cubes at CONTACT_HERTZ 30: the stack settles by the rule of D-023 at the first try")
    r = [runs.get(key, ["0", "0", "0", "", "0", "0", "", "0", "0"]) for key in order]
    check("KT-2 states this engine's expected result with the saved output's numbers: 20 cubes tip over at 30 Hz (first try and retry) and at 60 Hz; 10 cubes settle at "
          "the first try; the statics put the tallest standing stack at 12 cubes (30 Hz) and 19 (60 Hz)",
          len(runs) == 4 and len(lines) == 2 and r[2][3] == r[2][6] == "did not settle" and r[3][3] == r[3][6] == "did not settle" and r[0][3] == "settled"
          and agrees("5.6", str(float(r[2][0]) / 1000)) and "the 20 cubes are 5.6 m from their settled pose at tick 300, and the retry fails as well" in exp
          and agrees("0.24", str(float(r[3][0]) / 1000)) and agrees("7", str(float(r[3][4]) / 1000)) and "(0.24 m at tick 300, 7 m at tick 600)" in exp
          and agrees("16", r[0][0]) and agrees("48.8", r[0][8]) and abs(50.0 - float(r[0][8]) - 1.2) < 0.051
          and "16 mm from the settled pose at tick 300, with 48.8 mm from the start, 1.2 mm inside the limit as it stood" in exp
          and "a stack of 0.5 m cubes stands up to 12 cubes at 30 Hz and up to 19 at 60 Hz" in v and "stands up to 12 cubes, and up to 19 at 60 Hz" in exp)
    d15 = flat(between(dec, "### D-015", "### D-016"))
    a1404 = flat(dict(at_blocks(acc))["AT-14-04"])
    fail_ = "expected to FAIL KT-2's run with 20 cubes"
    check("the expected failure of the 20-cube run by tipping is written plainly in KT-2, D-015, AT-14-04 and STATUS.md, as a known limit for Phase 9 (point 1 c)",
          f"**The engine as `MATH.md` specifies it is {fail_}, at this settle check, by tipping over.**" in exp and "**This is a known limit for Phase 9**" in exp
          and f"**The engine as `docs/spec/MATH.md` specifies it is {fail_}, by tipping over at the settle check.**" in d15 and "This is a **known limit for Phase 9**" in d15
          and "expected to FAIL this test in KT-2's run with 20 cubes, by tipping" in a1404
          and f"**The engine as `MATH.md` specifies it is {fail_}, by tipping over at the settle check**" in status and "It is a known limit for Phase 9." in status)
    g27 = "**The G2.7 decision between Path A and Path B must take into account that our own design is expected to fail this run too"
    before2 = flat(between(read("docs/STATUS.md"), "- Before Phase 2:", "- Before Phase 5:"))
    check("that the G2.7 decision must take it into account is written in KT-2, D-015 and STATUS.md; STATUS.md has the user's line for Phase 2",
          g27 + ":**" in exp and g27 + ".**" in d15 and g27 + ".**" in before2
          and "**G2.7 must report this engine's expected result next to the outside engines' results**" in before2
          and "G2.7 must report this engine's expected result next to the outside engines' results" in exp)
    item21 = flat(acc[acc.index("\n21. **KT-2's settle check after fix run 6**"):] if "\n21. **KT-2's settle check after fix run 6**" in acc else "")
    review = read("docs/phases/phase-01/P01-fresh-context-REVIEW-4.md")
    check("section 10, item 21 says what stays uncertain: the tick is the run's choice; no kill test judges the sink any more; the 10-cube run at 60 Hz is near the "
          "speed limit (the model's 0.0095 m/s and review 4's 0.0110 m/s)",
          "**The tick, 60, is my choice.**" in item21 and "**No kill test judges how deep a stack sinks any more.**" in item21 and len(runs) == 4
          and f"({r[1][1]} m/s at tick 300 in the project's model, 0.0110 m/s in review 4's)" in item21 and "0.0110 m/s" in review)
    tick = re.search(r"^KT2_SETTLED_TICK = (\d+)\b", script, re.M)
    places = (("KT-2", rule), ("Diff-21", flat(between(sec2, "- Diff-21 ", "\n\n"))), ("D-015, item 21", d15), ("AT-14-04", a1404), ("D-023", d23), ("STATUS.md", status))
    check("the tick is one number: 60 in KT-2, Diff-21, D-015's item 21, AT-14-04, D-023, STATUS.md and the model script",
          bool(tick) and tick.group(1) == "60" and all("the end of tick 60" in text for _, text in places), "; ".join(name for name, text in places if "the end of tick 60" not in text))


def prov6():
    """Fix run 6, D-023 point 2 (review 4, finding m1): exactly the failing group of AT-08-03 is PROVISIONAL at 60 Hz; the
    group's three numbers are the user's and the model script's; its counts are the saved output's."""
    acc, out, script = read("docs/spec/ACCEPTANCE.md"), read("docs/phases/phase-01/check_spec_math.out.txt"), read("docs/spec/check_spec_math.py")
    status = read("docs/STATUS.md")
    part, rows = provisional_rule(acc)
    row = group_row(rows)
    cells = [flat(c) for c in row[0]] if len(row) == 1 else [""] * 5
    check("ACCEPTANCE section 1: the table has a third row, for AT-08-03 at 60 Hz ticks, with the group as the user described it: height within 6% of the tallest "
          "allowed, slope under 19 degrees, tan / mu_s above 0.86",
          len(rows) == 3 and len(row) == 1 and cells[0] == "AT-08-03 (G8.2, Phase 8)" and cells[1].startswith("**At 60 Hz ticks only:**")
          and "at least 0.94 of the tallest height the stay range allows for it" in cells[1] and '("within 6% of the tallest allowed")' in cells[1]
          and "a slope under 19 degrees" in cells[1] and "`tan(theta) / mu_s` above 0.86" in cells[1])
    check("the row says what is not judged and what still is: the stay rule for these cases at 60 Hz ticks only; the same cases are judged at 120 Hz; every other case at both rates",
          "The stay rule for these cases in runs at 60 Hz ticks" in cells[2] and "The same cases are judged in runs at 120 Hz ticks." in cells[2]
          and "Every stay case outside the group is judged at both rates" in cells[2])
    check("the row names the user's decision, carries the run's mark and names Phase 8 as the phase that settles it",
          "D-023, point 2" in cells[3] and "unreviewed (fix run 6)" in cells[3] and cells[4].startswith("**Phase 8.**") and "before its own gate is reported" in cells[4])
    group = ok_lines(out, "the group of D-023, point 2, counted with MATH 8.4's reading")
    every = ok_lines(out, "every case that fails is in the group of D-023, point 2")
    g = re.search(r"(\d+) of the (\d+) cases are in it, and at 60 Hz (\d+) of the (\d+) fail.*: (\d+) of (\d+); (\d+) slide away$", group[0] if group else "")
    e = re.search(r"outside the group 0 of (\d+) fail at 60 Hz, and 0 of (\d+) at 120 Hz: the five: height at least ([\d.]+) of the tallest allowed; slope at most ([\d.]+) degrees; "
                  r"tan / mu_s at least ([\d.]+);", every[0] if every else "")
    n = [int(x) for x in g.groups()] if g else [0] * 7
    in_group, cases, fails, away = n[0], n[1], n[4], n[6]
    check("the saved output has the group's counts, and they add up: the cases in the group and the cases outside it are all the cases; what the line names is what the model counted",
          bool(g) and bool(e) and n[2] == fails and n[3] == n[5] == in_group and int(e.group(1)) == cases - in_group and int(e.group(2)) == cases and 0 < fails < in_group < cases,
          f"{in_group} of {cases} in the group; {fails} fail, {away} slide away; outside it 0 of {cases - in_group}")
    check("the row's reason has the saved output's counts: the failures at each rate, the size of the group, none outside it, how many slide away",
          cases > 0 and f"{fails} of {cases} stay cases fail at 60 Hz and 0 of {cases} at 120 Hz" in cells[3]
          and f"All {fails} are in this group; {in_group} of the {cases} modelled cases are in the group, and outside it 0 of {cases - in_group} fail." in cells[3]
          and f"{away} of the {fails} slide away" in cells[3] and "A model is not an engine." in cells[3] and "No range was narrowed and no limit widened" in cells[3])
    block = dict(at_blocks(acc))["AT-08-03"]
    second = flat(block[block.index("\n- PROVISIONAL (fix run 6;"):]).strip() if "\n- PROVISIONAL (fix run 6;" in block else ""
    check("AT-08-03 has a second PROVISIONAL line that defines the group with the same three numbers and says that the same cases are judged in full at 120 Hz",
          second.startswith("- PROVISIONAL (fix run 6; the user's decision of 2026-12-04, D-023, point 2; unreviewed (fix run 6))")
          and "1. its height `c` is at least 0.94 of the tallest height the stay range allows for it." in second and "2. its slope is under 19 degrees;" in second
          and "3. `tan(theta) / mu_s` is above 0.86." in second and "**In a run at 120 Hz ticks the same cases are judged in full.**" in second
          and "Nothing else in this test is PROVISIONAL." in second)
    check("the line has the saved output's counts and says what the group costs: it is wider than the cases that fail",
          cases > 0 and f"{fails} of {cases} stay cases at 60 Hz, all {fails} in the group, 0 of {cases - in_group} outside it, 0 of {cases} at 120 Hz" in second
          and f"{in_group} of the {cases} modelled cases are in it and {in_group - fails} of those stay" in second
          and "The three numbers of the group (6%, 19 degrees, 0.86) are the user's." in second and "they are not derived" in second)
    consts = {name: re.search(r"^%s = ([\d.]+)\b" % name, script, re.M) for name in ("O1_HEIGHT_SHARE", "O1_SLOPE_DEG", "O1_TAN_SHARE")}
    c = {name: float(found.group(1)) if found else -1.0 for name, found in consts.items()}
    check("the model script draws the group with the same three numbers (0.94, 19 degrees, 0.86), and all five failing cases of the saved output are inside each of them",
          (c["O1_HEIGHT_SHARE"], c["O1_SLOPE_DEG"], c["O1_TAN_SHARE"]) == (0.94, 19.0, 0.86) and bool(e) and float(e.group(3)) >= 0.94 and float(e.group(4)) < 19.0
          and float(e.group(5)) > 0.86 and "the one that is not at the tallest height has 0.943 of it" in flat(read("docs/DECISIONS.md")) and agrees("0.943", e.group(3)),
          f"the five: height at least {e.group(3) if e else '?'}, slope at most {e.group(4) if e else '?'} degrees, tan / mu_s at least {e.group(5) if e else '?'}")
    sec3 = between(acc, "## 3. Tests by phase", "## 4. Gate items that are not automated tests")
    start8 = flat(between(sec3, "### Phase 8.", "\n**AT-08-01"))
    in8 = flat(between(status, "- **In Phase 8: settle the PROVISIONAL items**", "- **In Phase 9: deal with the known limits**"))
    check("the start of Phase 8 names the third item, and STATUS.md has it under 'In Phase 8' with the same numbers",
          cases > 0 and "**A third PROVISIONAL item, added in fix run 6" in start8 and "The table now has three rows" in start8
          and "3. **AT-08-03, at 60 Hz ticks: the group of stay cases that fails in the model**" in in8
          and f"{fails} of {cases} modelled stay cases fail at 60 Hz, all in this group, and 0 of {cases} at 120 Hz" in in8
          and f"{in_group} of the {cases} cases are in the group; outside it 0 of {cases - in_group} fail" in in8 and "three rows" in in8)
    corner = corner_row(rows)
    l60 = ok_lines(out, "dense sweep, 60 Hz, MATH 8.4's reading: NOT 0 FAILURES.")
    at_corner = re.search(r"and (\d+) of (\d+) at the corner; (\d+) of the (\d+) slide away", l60[0] if l60 else "")
    check("the older row for the corner cases was left as the user wrote it; its reason gained the count with MATH 8.4's reading, and says that the two rows overlap",
          len(corner) == 1 and bool(at_corner) and f"{at_corner.group(1)} of {at_corner.group(2)} such boxes fail at 60 Hz" in flat(corner[0][3])
          and "This row was not changed by D-023; the row below overlaps it" in flat(corner[0][3]) and "It overlaps the line above." in second)
    said3 = " (Fix run 6, the user's decision D-023, point 2; unreviewed (fix run 6): the table has three rows. The third is new.)"
    head_row = "\n| Test, and the gate that runs it |"
    para, para5 = flat(part.split(head_row)[0]), flat(provisional_rule(at_rev("docs/spec/ACCEPTANCE.md", REV5))[0].split(head_row)[0])
    check("nothing else became PROVISIONAL: three rows, three lines, and the paragraph that defines PROVISIONAL is the text fix run 5 left plus one marked sentence "
          "that counts the rows",
          len(rows) == 3 and sorted(t for t, b in at_blocks(acc) for _ in provisionals(b)) == ["AT-08-03", "AT-08-03", "AT-10-08"]
          and para.count(said3) == 1 and para.replace(said3, "") == para5 != "")


def limits6():
    """Fix run 6, D-023 point 3: O-5 is a known limit for Phase 9, written in AT-09-01's notes, STATUS.md and the Phase 9
    reminder list; the numbers are the saved output's and review 4's; nothing was changed for it."""
    acc, out, status = read("docs/spec/ACCEPTANCE.md"), read("docs/phases/phase-01/check_spec_math.out.txt"), read("docs/STATUS.md")
    review = flat(read("docs/phases/phase-01/P01-fresh-context-REVIEW-4.md"))
    block = dict(at_blocks(acc))["AT-09-01"]
    note = flat(block.split("\n- Known limit for Phase 9 (")[1]) if "\n- Known limit for Phase 9 (" in block else ""
    check("AT-09-01 has the note 'Known limit for Phase 9' with the user's decision and the run's mark: the engine as MATH.md specifies it is expected to FAIL this test",
          note.startswith("the user's decision of 2026-12-04, D-023, point 3; unreviewed (fix run 6)): **O-5. The engine as `MATH.md` specifies it is expected to FAIL this test.**")
          and "All of this is from models and statics; no engine exists." in note)
    stat = re.search(r"leaning up to n = (\d+), (\d+), (\d+) and (\d+) at a contact frequency of 20, 30, 45 and 60 Hz", out)
    edge = ok_lines(out, "where the edge is: n = 12 creeps")
    m12 = re.search(r": n = 12 moves ([\d.]+) mm; n = 13 moves (\d+) mm$", edge[0] if edge else "")
    hz = ok_lines(out, "a higher contact frequency alone does not make the 15 cubes rest in this model")
    mm = re.search(r": ([\d.]+) mm at 45 Hz and ([\d.]+) mm at 60 Hz", hz[0] if hz else "")
    fall = ok_lines(out, "NOT met in this model: AT-09-01's own scene, n = 15, falls over with the rule")
    check("what the models say, with the saved output's numbers and review 4's: 12 cubes stand at 30 Hz and 15 do not; 12 creep 15 mm (the review's model: 19 mm); at 45 Hz "
          "the 15 move 5.8 mm (9.3 mm) and at 60 Hz about 20 mm in the 1,000 ticks",
          bool(stat) and stat.groups() == ("9", "12", "15", "19") and bool(m12) and bool(mm) and len(fall) == 1 and agrees("15", m12.group(1)) and agrees("5.8", mm.group(1))
          and 19.5 < float(mm.group(2)) < 24.5 and "stands up to 12 cubes and tips over above that; this test's own scene has 15" in note
          and "10 cubes rest, 12 creep 15 to 19 mm in the 1,000 ticks, 13 and 15 fall over" in note and "| 12 | 30 Hz | 18.86 mm |" in review
          and "move 5.8 to 9.3 mm in the 1,000 ticks, against the 2 mm" in note and "| 15 | 45 Hz | 9.30 mm |" in review
          and "At 60 Hz they move about 20 mm in every 1,000 ticks" in note and "| 15 | 60 Hz | 23.92 mm |" in review)
    check("the note gives review 4's statics as the review has them: the tallest stable stack at 30 Hz is 10 cubes of 0.3 m, 12 of 0.5 m and 14 of 0.8 m",
          "the tallest stable stack at 30 Hz is 10 cubes of 0.3 m, 12 of 0.5 m and 14 of 0.8 m" in note and "0.5 m cubes: 9, 12, 15 and 19 at 20, 30, 45 and 60 Hz" in review
          and "0.3 m cubes: 7, 10, 13 and 16." in review and "0.8 m cubes: 10, 14, 18 and 22." in review)
    check("the note says what was NOT done, as the user ordered, and that the test is judged as written",
          "What was NOT done, as the user ordered: the contact softness is unchanged and so is every rule of `MATH.md`." in note
          and "No limit, range or number of this test changed, and no case was taken out." in note and "**This test is judged as written. It is not on the table of section 1.**" in note
          and "A failure at gate G9.1 is a failure and is reported as one." in note)
    sec3 = between(acc, "## 3. Tests by phase", "## 4. Gate items that are not automated tests")
    start9 = flat(between(sec3, "### Phase 9.", "\n**AT-09-01"))
    check("Phase 9 of ACCEPTANCE.md starts with the known limits: AT-09-01 (O-5) and KT-2's run with 20 cubes with AT-14-04; both judged as written, neither PROVISIONAL",
          "**Known limits that Phase 9 has to deal with (the user's decisions of 2026-12-04, D-023, points 1 c and 3; unreviewed (fix run 6)).**" in start9
          and "**AT-09-01, the stack of 15 cubes (O-5)**" in start9 and "**KT-2's run with 20 cubes**" in start9 and "AT-14-04" in start9
          and "Both are judged as written, and neither is PROVISIONAL." in start9 and "No contact softness and no rule of `MATH.md` was changed for either." in start9)
    in9 = flat(between(status, "- **In Phase 9: deal with the known limits**", "- Later (your list of 2026-12-02"))
    check("STATUS.md has the Phase 9 reminder list with both known limits, and says that a known limit is not PROVISIONAL",
          "This is the Phase 9 reminder list." in in9 and "1. **O-5: AT-09-01, the stack of 15 cubes (gate G9.1)." in in9
          and "2. **KT-2's run with 20 cubes, and with it AT-14-04 (gate G14.4)." in in9 and "A known limit is not PROVISIONAL: the test is judged as written" in in9
          and "By your decision nothing was changed: not the contact softness, not a rule, not a number of the test." in in9)
    item20 = flat(acc[acc.index("\n20. **O-5"):acc.index("\n21. ")] if "\n20. **O-5" in acc and "\n21. " in acc else "")
    check("section 10, item 20 says what was decided for O-5 and what stays uncertain",
          "**O-5 after fix run 6: a known limit for Phase 9 (the user's decision of 2026-12-04, D-023, point 3; unreviewed (fix run 6)).**" in item20
          and "The test is judged as written and is not PROVISIONAL." in item20 and "What stays uncertain:" in item20)
    then = dict(at_blocks(at_rev("docs/spec/ACCEPTANCE.md", REV5))).get("AT-09-01", "")
    check("no limit, range or number of AT-09-01 changed: its seven fields are word for word what fix run 5 left",
          then != "" and all(field(block, f) == field(then, f) != "" for f in FIELDS), ", ".join(f for f in FIELDS if field(block, f) != field(then, f)))


def minor6():
    """Fix run 6, D-023 point 4: review 4's minor findings m2, m3 and m4 as they stand in MATH.md, each number against the saved
    model output or against the review's own file; m5's audit and the flag --full as NOTES.md reports them."""
    math_, out = read("docs/spec/MATH.md"), read("docs/phases/phase-01/check_spec_math.out.txt")
    review = flat(read("docs/phases/phase-01/P01-fresh-context-REVIEW-4.md"))
    s91 = flat(between(math_, "**9.1 Coulomb friction with two tangents.**", "**9.2 Tangent basis"))
    # ---- m2
    box = ok_lines(out, "a box's K_t has a condition number of at most 7 FOR A CONTACT POINT ON OR INSIDE THE BOX")
    rep = ok_lines(out, "m2 reproduced: for a point OUTSIDE the box the bound does not hold.")
    at41 = ok_lines(out, "at that condition number (41.55) the 5 steps change the friction direction by under 1e-4 degrees")
    two = re.search(r": corners (\d\.\d+); inside (\d\.\d+)$", box[0] if box else "")
    outside = re.search(r": ([\d.]+), ([\d.]+), ([\d.]+); 2 mm out: ([\d.]+)$", rep[0] if rep else "")
    left = re.search(r": largest in ([\d,]+) samples ([\d.e-]+) degrees$", at41[0] if at41 else "")
    face = re.search(r"20 mm out: sides 0\.01 to 0\.05 m: ([\d.]+) \(([\d.]+)\);", out)
    check("m2: MATH 9.1 says the bound of 7 holds for a contact point on or inside the box, and why (the first step of the derivation needs |r_i| <= h_i); the model's "
          "samples of such points stay under 7",
          "- *Every box, for a contact point on or inside the box.*" in s91 and "contact point `r` on its surface or inside it (`|r_i| <= h_i` in the box's axes)" in s91
          and "**Corrected in fix run 6 (review 4, finding m2; unreviewed (fix run 6)).**" in s91 and "**Outside, `kappa` is not bounded by 7.**" in s91
          and bool(two) and float(two.group(2)) <= float(two.group(1)) <= 7.0 and agrees("6.994", two.group(1)))
    check("m2: the measured outside value is the saved output's and review 4's: about 41 with a corner 20 mm out of a face on the smallest boxes (41.09; the review: 41.55), "
          "10.9 and 7.4 on larger ones, 8.2 with 2 mm out, 9.0 for K_t with the face's own normal",
          bool(outside) and bool(face) and f"about 41 on boxes with sides of 1 to 5 cm ({outside.group(1)}; review 4's own sample: 41.55)" in s91 and 40.5 <= float(outside.group(1)) < 41.5
          and face.group(1) == outside.group(1) and agrees("10.9", outside.group(2)) and agrees("7.4", outside.group(3)) and agrees("8.2", outside.group(4))
          and "10.9 on sides of 4 to 20 cm, 7.4 on sides of 20 cm to 1 m; with 2 mm out, 8.2 on the smallest boxes" in s91 and agrees("9.0", face.group(2))
          and "With the face's own normal `K_t` reaches 9.0 there." in s91 and "41.55" in review)
    check("m2: the friction direction changes by under 1e-4 degrees there: MATH 9.1 has the saved output's largest error at kappa 41.55 and the review's",
          bool(left) and float(left.group(2)) < 1e-4 and left.group(1) == "20,000" and agrees("2.0e-5", left.group(2))
          and "at `kappa` 41.55 five steps leave at most 2.0e-5 degrees (the largest in 20,000 samples; review 4: 1.7e-5 in 4,000), so the friction direction changes by "
              "under 1e-4 degrees there" in s91 and "five steps leave at most 1.7e-5 degrees" in review)
    # ---- m3
    rows = {m.group(1): [m.group(k) for k in range(2, 9)] for m in
            re.finditer(r"kappa (\S+)\s+([\d.e+-]+)\s+([\d.e+-]+)\s+([\d.e+-]+)\s+([\d.e+-]+)\s+([\d.e+-]+)\s+largest in 20,000: ([\d.e+-]+)\s+review 4: ([\d.e+-]+)", out)}
    keys = ("16", "30", "100", "1000", "10000", "1e+06")

    def cells(start):
        line = [l for l in between(math_, "**9.1 Coulomb friction with two tangents.**", "**9.2 Tangent basis").split("\n") if l.strip().startswith(start)]
        return [c.strip().strip("*") for c in line[0].strip().strip("|").split("|")][1:] if len(line) == 1 else []
    own, more, theirs = cells("| largest in the table's 4,000 samples |"), cells("| largest in 20,000 samples (the table's and four more sets of 4,000) |"), cells("| largest in review 4's 4,000 samples |")
    check("m3: MATH 9.1 says what the table's entries are: each is the largest value in N = 4,000 samples (N = 1,500 in single precision), a sample maximum and not a bound",
          "**Every entry of the table is the largest value in N = 4,000 samples**" in s91 and "It is a sample maximum. It is not a bound" in s91
          and "Every entry is the largest in N = 1,500 samples for its row" in s91 and "4,000 random solves per row" in out and "1,500 random solves per row" in out
          and "EVERY ENTRY IS THE LARGEST VALUE IN THOSE 4,000 SAMPLES" in out)
    check("m3: the second table of 9.1 is the saved output's, cell by cell: the largest in the table's 4,000 samples and the largest in 20,000, for six condition numbers",
          len(rows) == 6 and len(own) == len(more) == 6 and all(agrees(own[k], rows[key][0]) and agrees(more[k], rows[key][5]) for k, key in enumerate(keys))
          and all(float(rows[key][5]) == max(float(x) for x in rows[key][:5]) for key in keys),
          "; ".join(f"kappa {key}: {rows[key][0]} and {rows[key][5]}" for key in keys if key in rows))
    review_row = re.search(r"\| five steps, my rerun \| ([\d.e-]+) \| ([\d.e-]+) \| ([\d.e-]+) \| ([\d.e-]+) \| ([\d.e-]+) \| ([\d.e-]+) \|", review)
    check("m3: the row with review 4's own sample is the review's, number for number, with its 7.50 degrees at a condition number of 1,000,000; the model script "
          "carries the same six numbers",
          bool(review_row) and len(theirs) == 6 and list(review_row.groups()) == theirs and theirs[5] == "7.50" and len(rows) == 6
          and all(float(rows[key][6]) == float(theirs[k]) for k, key in enumerate(keys))
          and "The largest error anyone has found there is review 4's 7.5 degrees." in s91, " ".join(theirs))
    big = rows.get("1e+06", ["0"] * 7)
    spread = ok_lines(out, "m3 reproduced: the table's entries are sample maxima.")
    check("m3: the five samples at a condition number of 1,000,000 are quoted as the saved output has them, and the output shows how far a sample maximum moves",
          len(spread) == 1 and len(rows) == 6 and "the five sets of 4,000 gave " + ", ".join(f"{float(x):.2f}" for x in big[:4]) + f" and {float(big[4]):.2f} degrees" in s91)
    # ---- m4
    s102 = flat(between(math_, "**10.2 ", "**10.3 "))
    m4 = ok_lines(out, "m4 reproduced: a body too slow to be swept is not held by the sweep.")
    band = ok_lines(out, "the band that is not swept, 4000 boxes:")
    swept = ok_lines(out, "fixed rule, the boxes of these that ARE SWEPT:")
    two4 = re.search(r": ([\d.]+) and ([\d.]+) mm$", m4[0] if m4 else "")
    b = re.search(r": (\d+) of 4000 over 15 mm; deepest ([\d.]+) mm; the closest any comes to \(start depth \+ the threshold\): ([\d.]+) mm under it$", band[0] if band else "")
    sw = re.search(r": deepest ([\d.]+) mm; (\d+) of the 4000 move too little to be swept", swept[0] if swept else "")
    check("m4: MATH 10.2 says that the 15 mm holds for a swept body only, and what holds for a body too slow to be swept, as review 4 states it",
          "**Corrected in fix run 6 (review 4, finding m4; unreviewed (fix run 6)).**" in s102 and "It is not a bound for every pair in contact." in s102
          and "**step 2 bounds the overlap of a swept body by `TOI_ALLOWED_OVERLAP`; for a body too slow to be swept the sweep bounds nothing, and the pair's rows are what "
              "hold it.**" in s102 and "No rule, constant or limit is changed by this correction." in s102)
    check("m4: review 4's two cases and the sample inside the slow band are the saved output's numbers: 19.17 and 23.33 mm; 41 of 4,000 over 15 mm, the deepest 19.23 mm; "
          "the swept sample's 14.95 mm had no body that slow",
          bool(two4) and bool(b) and bool(sw) and f"moves {two4.group(1)} mm, is not swept and ends {two4.group(1)} mm deep" in s102 and f"ends {two4.group(2)} mm deep" in s102
          and float(two4.group(1)) > 15.0 and float(two4.group(2)) > 15.0
          and f"In a sample of 4,000 boxes drawn inside that slow band, {b.group(1)} end more than 15 mm deep, the deepest {b.group(2)} mm" in s102
          and f"deepest {sw.group(1)} mm with the three steps" in s102 and sw.group(2) == "0" and "not one of its 4,000 boxes was that slow" in s102)
    s104, s105 = flat(between(math_, "**10.4 ", "**10.5 ")), flat(between(math_, "**10.5 ", "**10.6 "))
    check("m4: the table of 10.4 and point (d) of 10.5 carry the same correction",
          bool(two4) and "Corrected in fix run 6 (review 4, finding m4; unreviewed (fix run 6)): this holds for a body that is swept." in s104
          and f"({two4.group(1)} and {two4.group(2)} mm in review 4's two cases)" in s104
          and "the 15 mm is for a body that is swept" in s105 and "would end the tick up to 20 mm deeper than it started" in s105)
    # ---- m5 and --full, as NOTES.md reports them
    notes, mut_out = read("docs/phases/phase-01/NOTES.md"), read("docs/phases/phase-01/check_spec_math_mutations.out.txt")
    mut = read("docs/phases/phase-01/check_spec_math_mutations.py")
    n = flat(notes)
    total = re.search(r"^(\d+) of (\d+) mutations make their check fail; (\d+) different checks are named", mut_out, re.M)
    entries = len(re.findall(r'^    \("[A-Z]", "', mut, re.M))
    check("m5: each check that fix run 6 made real is shown failing on purpose once: the saved output of the mutation script has every one of its mutations making its "
          "check fail, and none is left as not shown",
          bool(total) and total.group(1) == total.group(2) == str(entries) and entries >= 40 and "EVERY NAMED CHECK WAS SHOWN TO FAIL" in mut_out
          and "NOT SHOWN" not in mut_out and "ERROR" not in mut_out and mut_out.count("-> FAIL as wanted") == entries,
          f"{total.group(1) if total else '?'} of {entries} mutations; {total.group(3) if total else '?'} checks named")
    script = read("docs/spec/check_spec_math.py")
    check("m5: the check that compared a model with itself is removed and NOTES.md lists it as removed; the model script says so where it stood",
          '"no gyroscopic term -> no flip" could not fail' in script and 'check("no gyroscopic term -> no flip"' not in script
          and "### Checks removed in fix run 6" in notes and '"no gyroscopic term -> no flip"' in between(notes, "### Checks removed in fix run 6", "\n### ") )
    counts = re.search(r"Of the (\d+) checks of sections A to D and G to Q: (\d+) were real and are unchanged, (\d+) could not fail and are real now, (\d+) was removed, "
                       r"(\d+) were partly vacuous and are fixed, and (\d+) are review 4's finding m4 and were rewritten for it", n)
    c = [int(x) for x in counts.groups()] if counts else [0] * 6
    check("m5: NOTES.md gives the audit's count of all 89 checks, the count adds up, and it says plainly that the count is not the review's 34",
          bool(counts) and c[0] == 89 == sum(c[1:]) and "**My count is not review 4's.**" in n and "The review gives no list" in n)
    first = out.split("\n")[:4]
    quick = re.search(r"without `--full`: (\d+) s", n)
    full = re.search(r"with `--full`: ([\d,]+) s", n)
    check("--full: the saved output is a run with the flag, so it has every check and no line 'NOT RUN'; NOTES.md reports both run times and the one without the flag "
          "is under 5 minutes",
          any(l.startswith("Run with --full: every check is run.") for l in first) and "NOT RUN without --full" not in out and out.rstrip().endswith("ALL CHECKS PASSED")
          and bool(quick) and bool(full) and int(quick.group(1)) < 300 < int(full.group(1).replace(",", "")),
          f"without the flag {quick.group(1) if quick else '?'} s; with it {full.group(1) if full else '?'} s")
    blocks = re.findall(r'^\s+not_run\("([A-Z])", .*?, (\d+)\)\s*$', script, re.M | re.S)
    said = re.search(r"leaves out (\d+) checks in (\d+) blocks", n)
    check("--full: NOTES.md says which checks need the flag, and its count is the model script's own: the blocks the script leaves out without the flag and their checks",
          bool(said) and len(blocks) == int(said.group(2)) > 0 and sum(int(k) for _, k in blocks) == int(said.group(1))
          and all(f"section {letter}" in n for letter, _ in blocks), f"{sum(int(k) for _, k in blocks)} checks in {len(blocks)} blocks: " + " ".join(l for l, _ in blocks))
    # The numbers the script declares were wrong once in this run (41, with 27 and 9 for two blocks, where the two outputs differ by 39).
    # So the count is taken from the two saved outputs as well: the checks a run without the flag has, plus the checks it says it left
    # out, are the checks a run with the flag has.
    quick_out = read("docs/phases/phase-01/check_spec_math.quick.out.txt").replace("\r", "")
    oks_full, oks_quick = sum(l.startswith("    ok   ") for l in out.split("\n")), sum(l.startswith("    ok   ") for l in quick_out.split("\n"))
    stood = [int(k) for k in re.findall(r"^    NOT RUN without --full \((\d+) checks?\): ", quick_out, re.M)]
    last = re.search(r"ALL CHECKS THAT RUN WITHOUT --full PASSED \((\d+) checks NOT RUN\)\s*$", quick_out)
    times = re.search(r"without `--full`: \d+ s \((\d+) checks\); with `--full`: [\d,]+ s \((\d+) checks\)", n)
    check("--full: the count of the checks left out is what the two saved outputs show. The run without the flag has no FAIL, says NOT RUN once for each block "
          "with the block's count, and its checks plus the checks it left out are the checks of the run with the flag; NOTES.md gives both counts",
          bool(last) and stood == [int(k) for _, k in blocks] and sum(stood) == int(last.group(1)) == oks_full - oks_quick > 0
          and not any(l.startswith("    FAIL") for l in quick_out.split("\n")) and any(l.startswith("Run WITHOUT --full") for l in quick_out.split("\n")[:4])
          and bool(times) and (int(times.group(1)), int(times.group(2))) == (oks_quick, oks_full),
          f"{oks_quick} checks without the flag + {sum(stood)} left out = {oks_full} with it")


def gate6():
    """Fix run 6, D-023 point 5: gate items G1.8, E8 and E11, which review 4 rated NOT MET. What each requires is written out
    with the roadmap's own words; what a document can fix is fixed; what only the user can do is said plainly.
    Approval run: the user has done part of it (the approvals; D-024 for G1.8). The two checks on STATUS.md and on the gate
    table of NOTES.md required "NOT MET" and "Only you" for all three items; they now require what stands after that run."""
    acc, bench, road = read("docs/spec/ACCEPTANCE.md"), read("docs/benchmarks/BENCHMARKS.md"), flat(read("docs/ROADMAP.md"))
    status, notes, readme = read("docs/STATUS.md"), read("docs/phases/phase-01/NOTES.md"), read("README.md")
    sec5 = between(acc, '## 5. "Every gate" E1 to E11', "## 6. Tests I found missing")
    head5 = "### What G1.8, E8 and E11 require, written out (unreviewed (fix run 6))"
    table = sec5[sec5.index(head5):] if head5 in sec5 else sec5[:0]
    rows = {l.split("|")[1].strip(): [c.strip() for c in l.strip().strip("|").split("|")] for l in table.split("\n") if l.startswith("| G1.8 |") or l.startswith("| E8 |") or l.startswith("| E11 |")}
    quotes = {"G1.8": "Benchmark plan with no invented numbers. A fresh-context review of all documents.",
              "E8": "Known limits are written down. README.md matches what exists, and each capability it lists names a passing test or benchmark.",
              "E11": "I approve: tag and lock, following PROMPTS.md."}
    check("ACCEPTANCE section 5 has a table for G1.8, E8 and E11, and each row quotes the roadmap's own words for the item",
          sorted(rows) == ["E11", "E8", "G1.8"] and all(len(rows[k]) == 4 and rows[k][1] == f'"{q}"' and q in road for k, q in quotes.items()))
    check("each row says who can do what: a document for the plan and the limits; only the user for the review, for README.md and for the approval",
          len(rows) == 3 and "only the user can order the review" in rows["G1.8"][3] and "A fix run cannot review its own text" in rows["G1.8"][3]
          and "Fix run 6 was told not to edit README.md." in rows["E8"][3] and "is the user's to say" in rows["E8"][3] and rows["E11"][3].startswith("only the user."))
    b_rows = [l for l in bench.split("\n") if re.match(r"\| B\d+ \|", l)]
    goals = [l for l in between(bench, "## 3. Goals to report as met or missed (G15.4)", "\nReminder of the arithmetic").split("\n") if l.startswith("| ") and not l.startswith("| Goal") and not l.startswith("|---")]
    check("G1.8, the plan: every result cell of the benchmark plan says NOT RUN, all 15 scenes and all 4 goals, and the plan's first lines say that it holds no results",
          len(b_rows) == 15 and [l.split("|")[1].strip() for l in b_rows] == [f"B{k}" for k in range(1, 16)] and all(l.rstrip().endswith("| NOT RUN |") for l in b_rows)
          and len(goals) == 4 and all(l.strip().strip("|").split("|")[-1].strip().startswith("NOT RUN") for l in goals)
          and "**This is a plan. It contains no results.**" in bench and "Every result cell below says NOT RUN." in flat(bench), f"{len(b_rows)} scenes, {len(goals)} goals")
    # "No invented numbers": every time in the plan is the frame time of the reporting rule (16.7 ms), a goal with its source,
    # or the arithmetic that the text itself calls "not a measurement". With those three places taken out, no number with a
    # unit of time or a percent sign is left anywhere in the plan.
    rest = re.sub(r"(?s)## 3\. Goals to report as met or missed \(G15\.4\).*?## 4\. ", "## 4. ", bench.replace("the count of ticks over 16.7 ms", ""))
    timed = re.findall(r"\d[\d.,]*\s*(?:ms|µs|us|ns|%)(?![A-Za-z])", rest)
    check("G1.8, the plan: no measured or estimated time stands in it. Every time in the plan is the frame time of the reporting rule, a goal that names its source "
          "(the brief or a brief change), or the arithmetic the text calls 'not a measurement'",
          len(bench) > 3000 and len(rest) < len(bench) and timed == [] and all(("BRIEF" in l.split("|")[2] or "BC-" in l.split("|")[2]) for l in goals) and len(goals) == 4
          and "These are goals from BRIEF section 8 and BRIEF_CHANGES.md. None is a claim." in bench
          and "Reminder of the arithmetic (RESEARCH.md section 11, not a measurement)" in bench, " ".join(timed))
    d23 = flat(between(read("docs/DECISIONS.md"), "### D-023", "### D-024"))
    wait = flat(between(status, "- Waiting on: you.", "- Open BLOCKED items:"))
    check("what only the user can do is said plainly, item by item, in D-023 (as fix run 6 wrote it) and, after the approval run, in STATUS.md under 'Waiting on: "
          "you': the lock, the brief patch, the outside report and the approval (gate items E1 and E11), with BC-37 and README.md (E8) named",
          d23.count("**What only the user can do:**") == 3 and "(gate items E1 and E11)" in wait and "**Lock `docs/spec/ACCEPTANCE.md`**" in wait
          and "**Apply `docs/phases/phase-01/P01-brief.patch`**" in wait and "**Make the report**" in wait and "**Approve Phase 1:**" in wait and "**BC-37**" in wait
          and "README.md (gate item E8)." in wait)
    gate_rows = {k: [l for l in notes.split("\n") if l.startswith(f"| {k} ")] for k in ("G1.8", "E8", "E11")}
    g = {k: (v[0] if len(v) == 1 else "") for k, v in gate_rows.items()}
    check("NOTES.md rates the three items as they stand after the approval run and claims no more: G1.8 met by the user's decision D-024 and not by a review of all "
          "documents, with the gap named; E8 met as review 5 rated it; E11 NOT MET, with what only the user can still do",
          "**MET by your decision (D-024)**" in g["G1.8"] and "no review has read every document" in g["G1.8"] and "had no second read" in g["G1.8"]
          and "| MET (review 5" in g["E8"] and "NOT MET" not in g["E8"] and "**NOT MET" in g["E11"] and "Only you" in g["E11"] and "recorded" in g["E11"])
    check("E8: README.md was not edited (it is what fix run 5 left), lists no engine capability and says that there is no engine yet",
          readme.replace("\r\n", "\n") == at_rev("README.md", REV5).replace("\r\n", "\n") and "**Status: planning. There is no engine yet.**" in readme and "There is no engine code." in readme)
    known = between(notes, "## Known limits", "\n## ")
    check("E8: NOTES.md lists the known limits: the two for Phase 9, the three PROVISIONAL rows for Phase 8, and the limits of the models themselves",
          all(w in known for w in ("O-5", "KT-2", "AT-14-04", "O-1", "O-4", "PROVISIONAL", "AT-10-08", "Phase 8", "Phase 9", "no engine")))


def approval7():
    """The approval run, the user's item 1 (the order dated 2026-12-05): "Record my approvals with today's date (2026-12-05),
    'Approved by user: yes'": D-009 to D-018 with three additions, D-018 in full, and every choice inside D-019 to D-023.
    The run changed approval paragraphs and added D-024, and nothing else in DECISIONS.md."""
    dec, then = read("docs/DECISIONS.md"), at_rev("docs/DECISIONS.md", REV6).replace("\r\n", "\n")
    now_e, then_e = decision_entries(dec), decision_entries(then)
    differ = sorted(k for k in then_e if now_e.get(k) != then_e[k])
    check("DECISIONS.md is character for character what fix run 6 left (9d989b1), but for the approval paragraphs of D-005 and of D-009 to D-023 and for the new entry "
          "D-024: with those taken back nothing differs, in the text above every approval line and in the questions at the end",
          len(dec) > 100000 and decisions_but_approval(dec) == then and sorted(set(now_e) - set(then_e)) == ["D-024"]
          and differ == ["D-005"] + [f"D-{k:03d}" for k in range(9, 24)], "differ: " + " ".join(differ))
    pars = {k: flat(approval_par(v)[1]) for k, v in now_e.items() if k != "end"}
    olds = {k: flat(approval_par(v)[1]) for k, v in then_e.items() if k != "end"}
    plain_yes = [k for k in ("D-009", "D-012", "D-013", "D-014") if pars.get(k, "").strip() == "- " + YES7 + "."]
    check("D-009, D-012, D-013 and D-014: the approval line is 'Approved by user: yes, 2026-12-05 (recorded in the approval run).' and nothing more",
          plain_yes == ["D-009", "D-012", "D-013", "D-014"], " ".join(plain_yes))
    adds = (("D-010", "because the decision reverses Phase 0's suggestion in BC-25"),
            ("D-011", 'with the user\'s addition: "with caution: AT-03-06 in Phase 3 checks it".'),
            ("D-016", 'with the user\'s addition: "cbindgen licence decided in Phase 5".'),
            ("D-017", 'with the user\'s addition: "cost measured in Phase 10".'))
    for k, words in adds:
        check(f"{k}: approved on 2026-12-05, with these words on its approval line: {words[:70]}",
              pars.get(k, "").startswith("- " + YES7) and words in pars.get(k, "") and "not yet" not in pars.get(k, ""))
    acc = read("docs/spec/ACCEPTANCE.md")
    check("the test that the user's addition to D-011 names exists: AT-03-06 is a Phase 3 test of the orientation update",
          "AT-03-06 in Phase 3" in pars.get("D-011", "") and "**AT-03-06. Orientation update accuracy** (G3.1, G3.3" in acc)
    p15 = pars.get("D-015", "")
    check("D-015: approved on 2026-12-05 with all twenty-one differences, the tick of item 21 among them; final when the user locks ACCEPTANCE.md, which the approval "
          "run did not do; what the line said before is kept as history",
          p15.startswith("- " + YES7 + ": the kill-test numbers with all twenty-one differences from D-002's text, the tick of item 21, 60, among them (D-023).")
          and "They become final when the user locks `docs/spec/ACCEPTANCE.md`" in p15 and "the approval run did not lock it" in p15
          and '(Until the approval run this line read "not yet"' in p15 and "Approved by user: not yet" not in p15)
    p18 = pars.get("D-018", "")
    check("D-018: approved in full on 2026-12-05: point 1 as it is written out (the division, Newton's method, five steps, the scaling) and points 2 and 3; the rule at "
          "the limit has had the user's yes since 2026-12-04 (D-022, point 1)",
          p18.startswith("- " + YES7 + ", **in full**: point 1 as it is written out (the division by `|j*|`, Newton's method, five steps, the scaling at the end) and points 2 and 3.")
          and "has had the user's yes since 2026-12-04 (D-022, point 1)" in p18 and "Not yet approved" not in p18)
    inside = "**Approved by user: yes, 2026-12-05 (recorded in the approval run), for every choice the run made inside this entry"
    names = (("D-019", ("the derived impact-speed bound of AT-13-07, `v + (1 - 1/(2 n_sub)) g h_tick`", "in place of the fix the user had preferred")),
             ("D-020", ('(listed above as "chosen by me")',)),
             ("D-021", ("what PROVISIONAL means", "which cases are the corner cases")),
             ("D-022", ('the run\'s reading of "STOP"',)),
             ("D-023", ("**tick 60 for KT-2's settled pose**", "**the three readings of the O-1 group:**",
                        '(a) "within 6%" is "at least 0.94 of the tallest allowed height", the boundary included',
                        "(b) the same cases are judged in runs at 120 Hz ticks", "(c) the older corner row of D-021 stays as it was")))
    for k, words in names:
        p, old = pars.get(k, ""), olds.get(k, "")
        check(f"{k}: the approval line of its day is kept word for word, and after it stands the user's yes of 2026-12-05 for every choice the run made inside the entry"
              + (", naming: " + "; ".join(w[:45] for w in words) if k in ("D-019", "D-023") else ""),
              old != "" and p.startswith(old.strip()) and p.count(inside) == 1 and all(w in p for w in words) and 'is "not yet" any more' in p)
    p5, old5 = pars.get("D-005", ""), olds.get("D-005", "")
    check("D-005: its approval line is kept and has gained BC-36, accepted on 2026-12-05 and not applied",
          old5 != "" and p5.startswith(old5.strip()) and "BC-36: accepted on 2026-12-05 (recorded in the approval run" in p5 and "`docs/BRIEF.md` is locked and still has the old line" in p5)
    dated = [k for k, p in pars.items() if k != "D-000" and "Approved by user: yes" in p and re.search(r"2026-12-0\d", p)]
    check("every decision from D-001 to D-024 has 'Approved by user: yes' with a date on its approval line (the file's rule: a decision is final only when "
          "'Approved' has a date), and no approval line says 'Approved by user: not yet'",
          sorted(dated) == [f"D-{k:03d}" for k in range(1, 25)] and not any("Approved by user: not yet" in p for k, p in pars.items() if k != "D-000"),
          f"{len(dated)} of {len(pars) - 1}")
    check("the approvals carry the user's date, 2026-12-05: fifteen approval lines say 'yes, 2026-12-05 (recorded in the approval run)' (D-009 to D-018 and the five "
          "entries D-019 to D-023), and the two later days on which the run itself took place stand nowhere in the file",
          dec.count("yes, 2026-12-05 (recorded in the approval run)") == 15 and "2026-12-06" not in dec and "2026-12-07" not in dec,
          f"{dec.count('yes, 2026-12-05 (recorded in the approval run)')} times")


def d24():
    """The approval run, the user's item 2: D-024 in the user's words: gate item G1.8 is met by the series of fresh-context
    reviews 1 to 5, with the gap stated; the sub-agent's patch of fix run 6 is accepted; the rule for the guard from now on."""
    dec, status, acc = read("docs/DECISIONS.md"), flat(read("docs/STATUS.md")), read("docs/spec/ACCEPTANCE.md")
    raw = between(dec, "### D-024", "\n---\n\n## Questions to post")
    d, head = flat(raw), raw.split("\n")[0]
    check("D-024 is there, the last entry; its heading has the date 2026-12-05, names gate item G1.8 and the sub-agent's patch, and carries the run's mark",
          "2026-12-05" in head and "G1.8" in head and "sub-agent's patch of fix run 6" in head and "approval run" in head and sorted(decision_entries(dec))[-2] == "D-024")
    for name, words in (("G1.8 and the gap", "G1.8 is met by the series of fresh-context reviews 1 to 5 (review 1 read all documents; reviews 2 to 5 reviewed every fix). Gap stated: "
                                             "the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read; Phases 2 and 3 test them in code."),
                        ("the sub-agent's patch and the guard", "applying the sub-agent's patch in fix run 6 is accepted; from now on, if the guard blocks a sub-agent, stop and report.")):
        check(f"D-024 has the user's words on {name}", f'"{words}"' in d)
    check("D-024 is approved by the user on 2026-12-05, and says what answer it gives to: review 5's rating of G1.8 and its finding n5",
          "Approved by user: yes, 2026-12-05 (the user's own decision; recorded in the approval run)." in d and "rates G1.8 NOT MET" in d and "finding n5" in d)
    revs = {k: flat(read(f"docs/phases/phase-01/P01-fresh-context-REVIEW{'' if k == 1 else '-' + str(k)}.md")) for k in range(1, 6)}
    check("the five review files are there, and the verdicts D-024 gives for reviews 2 to 5 are the ones in the files: FAIL, FAIL, FAIL, PASS with known limits",
          all(len(v) > 5000 for v in revs.values()) and "**Result: FAIL.**" in revs[2] and "**Verdict: FAIL.**" in revs[3] and "**Verdict: FAIL.**" in revs[4]
          and "**Verdict: PASS with known limits.**" in revs[5] and "Verdicts: FAIL, FAIL, FAIL, PASS with known limits (VERIFIED)." in d)
    check("what D-024 quotes from the reviews is in them: review 5's 'no review has read every document' and its two options; review 2's 'Read in full' for NETCODE.md; "
          "and review 1 names all seven documents in its findings and none as unread",
          '"no review has read every document"' in d and "no review has read every document" in revs[5]
          and "order a full review, or decide that the series of reviews is enough and have DECISIONS.md record it" in revs[5] and "Read in full" in revs[2]
          and all(w in revs[1] for w in ("ACCEPTANCE.md", "MATH.md", "ARCHITECTURE.md", "NETCODE.md", "FFI.md", "DETERMINISM.md", "BENCHMARKS.md")))
    import subprocess
    log = subprocess.run(["git", "-C", ROOT, "log", "--format=%h", "--", "docs/spec/ARCHITECTURE.md", "docs/spec/NETCODE.md"], capture_output=True, text=True).stdout.split()
    listed = sorted(re.findall(r"\b[0-9a-f]{7}\b", between(d, "- The gap.", "- Review 5 says") if "- The gap." in d and "- Review 5 says" in d else ""))
    check("the gap, against git: the commits that changed ARCHITECTURE.md or NETCODE.md are the six D-024 lists (the docs run, four of the first fix run, one of fix "
          "run 3) and no other, so no run after fix run 3 changed either file",
          len(log) == 6 and sorted(log) == listed, f"git: {' '.join(sorted(log))}; D-024: {' '.join(listed)}")
    sec5 = between(acc, '## 5. "Every gate" E1 to E11', "## 6. Tests I found missing")
    check("the gap is carried where D-024 says: STATUS.md has it in the table of known limits and under 'Before Phase 2'; ACCEPTANCE section 5 says how G1.8 is met",
          status.count("the ARCHITECTURE and NETCODE edits of fix runs 1 and 3 had no second read") >= 2 and "Phases 2 and 3** test them in code" in status
          and "G1.8 is met by the series of reviews 1 to 5, and stated the gap that leaves (D-024)" in flat(sec5))
    check("the rule for the guard is carried into STATUS.md: from now on a run stops and reports when the guard blocks a sub-agent",
          "from now on a run stops and reports when the guard blocks a sub-agent" in status and "It does not apply the sub-agent's change itself" in d)


def bc36():
    """The approval run, the user's item 1: "BC-36 accepted. Update BRIEF_CHANGES.md and P01-brief.patch's header to say BC-36
    is accepted. Do not change the patch's content." The brief itself is locked and was not touched."""
    import subprocess
    changes, patch = read("docs/research/BRIEF_CHANGES.md"), read("docs/phases/phase-01/P01-brief.patch").replace("\r\n", "\n")
    then = at_rev("docs/phases/phase-01/P01-brief.patch", REV6).replace("\r\n", "\n")

    def split(text):
        i = text.find("\ndiff --git ")
        return (text[:i + 1], text[i + 1:]) if i != -1 else (text, "")
    (head, body), (head6, body6) = split(patch), split(then)
    check("the patch's content was not changed: from its first 'diff' line to its end it is byte for byte what fix run 6 left (9d989b1)",
          body != "" and body == body6 and len(body) > 5000 and body.startswith("diff --git a/docs/BRIEF.md b/docs/BRIEF.md\n"), f"{len(body)} characters")
    check("the patch's header says that BC-36 is accepted, with the date: in its title, in a paragraph of its own, in the list of blocks and under 'BC-36'; and that "
          "the patch is still not applied",
          head.split("\n")[0] == "P01 brief changes: BC-01 to BC-04 and BC-36 (all accepted)" and "BC-36 IS ACCEPTED. You accepted it on 2026-12-05" in head
          and "  Block 1  section 1            BC-36   accepted on 2026-12-05." in head and "BC-36: accepted on 2026-12-05, and changed since Phase 0" in head
          and "STATUS: NOT APPLIED." in head)
    check("no line of the header calls BC-36 proposed or undecided any more (the word still stands, rightly, for the rollback goal's tag and for BC-37), and no header "
          "line starts with 'diff' (git would take it for the start of the patch)",
          head != "" and not any("BC-36" in l and ("PROPOSED" in l or "proposed" in l) for l in head.split("\n")) and "You have not decided" not in head
          and "To apply everything EXCEPT BC-36" not in head and "(PROPOSED)" not in head and not any(l.startswith("diff") for l in head.split("\n")))
    hashes, hashes6 = re.findall(r"\b[0-9a-f]{64}\b", head), re.findall(r"\b[0-9a-f]{64}\b", head6)
    check("the header's hashes of the brief (before, with all four blocks, without block 1) are the ones fix run 6 left: the diff did not change, so neither did they",
          len(hashes6) >= 3 and hashes == hashes6, f"{len(hashes)} hashes")
    applies = subprocess.run(["git", "-C", ROOT, "apply", "--check", "docs/phases/phase-01/P01-brief.patch"], capture_output=True, text=True)
    brief = read("docs/BRIEF.md")
    check("the patch still fits the brief as it is today (`git apply --check`, which changes nothing), and the brief is not changed: it is what fix run 6 left and still "
          "has the line that BC-36 removes",
          applies.returncode == 0 and len(brief) > 20000 and brief.replace("\r\n", "\n") == at_rev("docs/BRIEF.md", REV6).replace("\r\n", "\n")
          and "It is a resume project." in brief, applies.stderr.strip()[:200])
    blocks, _, _, deletions = changed_blocks(at_rev("docs/research/BRIEF_CHANGES.md", REV6), changes)
    heads = [l for l in changes.split("\n") if l.startswith("### BC-36.") or l.startswith("### BC-37.")]
    check("BRIEF_CHANGES.md says that BC-36 is accepted (2026-12-05) and not applied, in its status list, in BC-36's heading and in a first line under it; BC-37 is "
          "still proposed; and nothing else in the file changed (four blocks differ from fix run 6's text, each with the date; no line was taken out)",
          len(heads) == 2 and heads[0].endswith("(accepted on 2026-12-05; not applied yet)") and heads[1].endswith("(new; proposed, no patch)")
          and "**Accepted by the user on 2026-12-05** (recorded in the approval run; `docs/DECISIONS.md`, D-005):" in flat(changes)
          and '- **Accepted by the user on 2026-12-05** ("BC-36 accepted"; recorded in the Phase 1 approval run;' in flat(changes)
          and len(blocks) == 4 and all("2026-12-05" in " ".join(lines) for _, lines, _ in blocks) and not deletions,
          f"{len(blocks)} blocks differ; {len(deletions)} places with lines taken out")
    d5 = flat(between(read("docs/DECISIONS.md"), "### D-005", "### D-006"))
    check("DECISIONS.md records it on D-005's approval line, and STATUS.md says that BC-36 is accepted and not applied",
          'BC-36: accepted on 2026-12-05 (recorded in the approval run; the user: "BC-36 accepted").' in d5
          and "**BC-36 accepted.**" in read("docs/STATUS.md") and "BC-36 is accepted (2026-12-05) and not applied" in flat(read("docs/STATUS.md")))


def wording7():
    """The approval run, the user's item 3: "Review 5's minor findings 1 to 4, wording only, no number or rule changes."
    ACCEPTANCE.md gained marked notes and lost nothing; each note says what the user ordered, with the numbers of review 5's
    own file, of the saved model output or of the model script."""
    import difflib
    acc, acc6 = read("docs/spec/ACCEPTANCE.md"), at_rev("docs/spec/ACCEPTANCE.md", REV6).replace("\r\n", "\n")
    review = flat(read("docs/phases/phase-01/P01-fresh-context-REVIEW-5.md"))
    out, script = read("docs/phases/phase-01/check_spec_math.out.txt"), read("docs/spec/check_spec_math.py")
    ops = difflib.SequenceMatcher(None, acc6.split("\n"), acc.split("\n"), autojunk=False).get_opcodes()
    added = sum(j2 - j1 for tag, i1, i2, j1, j2 in ops if tag == "insert")
    check("ACCEPTANCE.md only gained lines in the approval run: every line fix run 6 left (9d989b1) is still there, unchanged and in order; no line was taken out or reworded",
          len(acc) > len(acc6) > 100000 and all(tag in ("equal", "insert") for tag, *_ in ops) and added > 50, f"{added} lines added in {sum(tag == 'insert' for tag, *_ in ops)} places")
    now, then = dict(at_blocks(acc)), dict(at_blocks(acc6))
    off = [f"{t} {f}" for t in now for f in FIELDS if field(now[t], f) != field(then.get(t, ""), f) or field(now[t], f) == ""]
    check("no number or rule of a test changed: no test was added or removed, and the seven fields of all 93 tests (setup, step and platforms, ranges, expected, "
          "tolerance, catches, negative check) are word for word what fix run 6 left",
          sorted(now) == sorted(then) and len(now) == 93 and not off, f"{len(now)} tests; fields that differ: {len(off)}" + (": " + "; ".join(off[:6]) if off else ""))
    differ = sorted(t for t in now if now[t] != then.get(t))
    b, side, edges = at0803_but_approval(now.get("AT-08-03", ""))
    check("AT-08-03 is the one test that differs from fix run 6's text, and with its two marked pieces of the approval run taken out (the bullet 'Which side is `b`', "
          "the note on the group's edges) it is character for character what fix run 6 left",
          differ == ["AT-08-03"] and side != "" and edges != "" and b == then.get("AT-08-03", "") != "", " ".join(differ))
    sec2, sec2_6 = between(acc, "## 2. The two kill tests", "## 3. Tests by phase"), between(acc6, "## 2. The two kill tests", "## 3. Tests by phase")
    kt2, kt2_6 = between(sec2, "### KT-2.", "### KT-3."), between(sec2_6, "### KT-2.", "### KT-3.")
    s, s6 = settle_bullet(kt2), settle_bullet(kt2_6)
    ends = (("n2", "(D-023) and is unchanged.)"), ("n1", "The rule is\n    unchanged.)"), ("n4", "and not a margin of the design.)"))
    bare, notes, sf = s, {}, flat(s)
    for f, end in ends:
        start = f"\n    (Approval run, 2026-12-05; review 5, finding {f}; wording only; unreviewed (approval\n    run)."
        notes[f] = flat(between(s, start, end) + end) if start in s and end in s[s.index(start):] else ""
        bare = cut(bare, start, end)
    check("the kill tests: KT-3 is character for character what fix run 6 left; so is KT-2 outside its bullet 'Settle'; so is the rule of that bullet (its text down to "
          "the first sub-bullet); and the whole bullet is, once its three marked notes of the approval run are taken out",
          sec2[sec2.index("### KT-3."):] == sec2_6[sec2_6.index("### KT-3."):] and kt2.replace(s, "") == kt2_6.replace(s6, "") and len(kt2_6) > 3000
          and s.split("\n  - ")[0] == s6.split("\n  - ")[0] != "" and s != s6 and bare == s6 and all(notes.values()), f"notes found: {' '.join(k for k, v in notes.items() if v)}")
    check("n1: KT-2 says that the settle check misses any movement that ends before tick 60, a slide or a lean as well as a deep sink; the note stands under 'What is no "
          "longer caught' and changes no rule",
          'the check misses any movement that ends before tick 60, in any direction: a stack that slides or leans in the first 60 ticks and then lies still is "settled", '
          "not only one that sinks deep." in notes["n1"] and notes["n1"].endswith("The rule is unchanged.)")
          and "What is no longer caught: a stack that sinks deep in the first second and then lies still." in sf and "finding n1;" in sf
          and sf.index("What is no longer caught: a stack that sinks deep in the first second and then lies still.") < sf.index("finding n1;")
          and "it misses any movement that ends before tick 60" in review)
    v = re.search(r"\| 10 \| 20 Hz \| [\d.]+ mm \| [\d.]+ mm \| \*\*([\d.]+) m/s\*\* \|.*?\| 20 \| 20 Hz \| [\d.]+ mm \| [\d.]+ mm \| \*\*([\d.]+) m/s\*\* \|", review)
    check("n2: KT-2 says that with contacts at 20 Hz the stack is still sinking at tick 60, with review 5's two speeds (0.0117 m/s for 10 cubes, 0.037 m/s for 20), "
          "faster than the check's 0.01 m/s; a known limit for Phase 9; the tick is unchanged. The note stands under 'Why tick 60'",
          bool(v) and v.group(1) == "0.0117" and agrees("0.037", v.group(2)) and "With contacts at 20 Hz the sink is not over at tick 60. The stack is still sinking then: "
          "at 0.0117 m/s for 10 cubes and 0.037 m/s for 20 in review 5's model of the sink alone, faster than this check's own 0.01 m/s limit." in notes["n2"]
          and "This is a known limit for Phase 9." in notes["n2"] and "20 Hz is not a default." in notes["n2"]
          and all(w in sf for w in ("- **Why tick 60.**", "finding n2;", "- **What the check still catches, and what it no longer does.**"))
          and sf.index("- **Why tick 60.**") < sf.index("finding n2;") < sf.index("- **What the check still catches, and what it no longer does.**"),
          f"review 5: {v.group(1) if v else '?'} and {v.group(2) if v else '?'} m/s")
    sec3 = between(acc, "## 3. Tests by phase", "## 4. Gate items that are not automated tests")
    start9 = flat(between(sec3, "### Phase 9.", "\n**AT-09-01"))
    in9 = flat(between(read("docs/STATUS.md"), "- **In Phase 9: deal with the known limits**", "- Later (your list of 2026-12-02"))
    check("n2 as a known limit for Phase 9: the start of Phase 9 in ACCEPTANCE.md names it as a third known limit, marked, and STATUS.md has it as item 3 of the Phase 9 "
          "list, both with the same two speeds",
          "**A third known limit for Phase 9, named in the approval run (2026-12-05; review 5, finding n2; unreviewed (approval run)).**" in start9
          and "(0.0117 m/s for 10 cubes and 0.037 m/s for 20 in review 5's model of the sink alone)" in start9 and "The tick and the check are unchanged." in start9
          and "3. **KT-2's settle check with contacts at 20 Hz**" in in9 and "at 0.0117 m/s for 10 cubes and 0.037 m/s for 20" in in9)
    l10 = ok_lines(out, "KT-2 with 10 cubes at CONTACT_HERTZ 30: the stack settles by the rule of D-023 at the first try")
    m10 = re.search(r": ([\d.]+) mm from the pose at tick 60; ([\d.]+) mm from the start", l10[0] if l10 else "")
    check("n4: KT-2 says that the margins of its 10-cube run come from one model, the project's, and gives review 5's numbers next to them (24.6 mm and 54.7 mm, with "
          "which the rule up to fix run 5 would have failed the run) and review 4's 48.76 mm; the project's two numbers are the saved model output's",
          bool(m10) and agrees("16", m10.group(1)) and agrees("48.8", m10.group(2))
          and "The margins of the 10-cube run, 16 mm and 48.8 mm, come from one model, the project's." in notes["n4"]
          and "Review 5's own model of the same run gives 24.6 mm from the settled pose and 54.7 mm from the start, so there the rule as it stood up to fix run 5 would "
          "have failed the run." in notes["n4"] and "Review 4's model gives 48.76 mm from the start." in notes["n4"]
          and "| mine (10 cubes, 30 Hz contacts) | 24.6 mm | 54.7 mm | would have failed |" in review and "| review 4's | not given | 48.76 mm | passed |" in review
          and "- **Expected result of this engine**" in sf and "finding n4;" in sf and sf.index("- **Expected result of this engine**") < sf.index("finding n4;"), f"saved output: {m10.group(1) if m10 else '?'} and {m10.group(2) if m10 else '?'} mm")
    side_f = flat(side)
    check("n3, which side is `b`: AT-08-03 says that `b` is the smaller side of a base that is not square, wherever the test writes `b`, and that the models used it so; "
          "the model script does take the smaller side in the three functions the bullet names; the bullet stands outside the seven fields and says that no range changed",
          "If the two sides of the base differ, **`b` is the smaller one**, wherever this test writes `b`" in side_f and "(`incline_cases`, `incline_band`, `in_o1_group`)" in side_f
          and "No range changed: this states what the Ranges line left open." in side_f and "unreviewed (approval run)" in side_f
          and script.count("b1, b2 = rng.uniform(0.2, 2.0), rng.uniform(0.2, 2.0)") == 2 and script.count("height = min(b1, b2) / (1.5 * max(tan, mu_k) * ") == 2
          and "tallest = 2 * min(c[4][0], c[4][2]) / (1.5 * max(tan, c[3]))" in script
          and all(f"def {name}(" in script for name in ("incline_cases", "incline_band", "in_o1_group")) and "min(c[4][0], c[4][2])" in review)
    l5 = ok_lines(out, "every case that fails is in the group of D-023, point 2")
    e = re.search(r"height at least ([\d.]+) of the tallest allowed; slope at most ([\d.]+) degrees; tan / mu_s at least ([\d.]+)", l5[0] if l5 else "")
    edges_f = flat(edges)
    check("n3, the edges: AT-08-03 says that the failing cases C[94] and D2[15] sit 0.003 and 0.006 inside the group's edges, with review 5's two numbers (0.94298 of the "
          "tallest height; tan / mu_s 0.8659), which agree with the saved model output's; it says which reading of 'within 6%' stands and what the other would do",
          bool(e) and agrees(e.group(1), "0.94298") and e.group(3) == "0.8659"
          and "Case C[94] has a height of 0.94298 of the tallest allowed: 0.003 inside the edge at 0.94." in edges_f
          and "Case D2[15] has `tan(theta) / mu_s` = 0.8659: 0.006 inside the edge at 0.86." in edges_f
          and '"Within 6%" stands as "at least 0.94 of the tallest allowed height, the boundary included"' in edges_f and "(`c` at least 0.9434 of the tallest), C[94] would be outside the group" in edges_f
          and "That would be reported as a failure.)" in edges_f
          and "C[94] is 0.003 inside the height edge (0.94298 against 0.94)." in review and "D2[15] is 0.006 inside the edge of `tan / mu_s` (0.8659 against 0.86)." in review
          and "(`c >= 0.9434` of the tallest), C[94] falls outside the group." in review,
          f"saved output: height at least {e.group(1) if e else '?'}, tan / mu_s at least {e.group(3) if e else '?'}")
    (part, rows), (part6, rows6) = provisional_rule(acc), provisional_rule(acc6)
    check("nothing became PROVISIONAL and no group edge moved: section 1's part on PROVISIONAL limits and cases, with its table of three rows, is character for "
          "character what fix run 6 left",
          part == part6 and len(rows) == 3 and len(part6) > 2000)
    head_ = flat(acc[:acc.index("\n## ")]) if "\n## " in acc else ""
    item21 = flat(acc[acc.index("\n21. **KT-2's settle check after fix run 6**"):] if "\n21. **KT-2's settle check after fix run 6**" in acc else "")
    check("the file's first lines and section 10, item 21 say what the approval run did: wording only, no number, range, limit or rule changed, nothing taken out, "
          "nothing locked; item 21 has the three additions of review 5 and that the tick is approved",
          "**Approval run (2026-12-05).**" in head_ and "**No number, range, limit or rule of any test changed, and no sentence was taken out.**" in head_
          and "The approval run did not lock this file." in head_ and "**After the approval run (2026-12-05; unreviewed (approval run)).**" in item21
          and "The user approved the tick, 60 (D-023), so (a) is no longer only my choice." in item21 and all(f"({f})" in item21 for f in ("n1", "n2", "n4")))
    for rel in ("docs/spec/MATH.md", "docs/spec/ARCHITECTURE.md", "docs/spec/DETERMINISM.md", "docs/spec/NETCODE.md", "docs/spec/FFI.md", "docs/benchmarks/BENCHMARKS.md",
                "docs/spec/check_spec_math.py", "docs/phases/phase-01/check_spec_math_mutations.py", "README.md", "docs/BRIEF.md", "docs/ROADMAP.md", "CLAUDE.md",
                "tools/gate/gate.py", "tools/gate/gate.json", "tools/gate/core-clippy.toml", "tools/guard/protect_files.py"):
        check(f"{rel} is character for character what fix run 6 left", len(read(rel)) > 500 and read(rel).replace("\r\n", "\n") == at_rev(rel, REV6).replace("\r\n", "\n"))


def status7():
    """The approval run, the user's item 4: "Update STATUS.md: Phase 1 ready for lock; list every PROVISIONAL item and known
    limit with the phase that settles it; Phase 2 reminders (install Rust and pin the toolchain, add the 8 deferred lint
    entries, G2.7 reports this engine's expected KT-2 result next to the outside engines)."."""
    status, acc, out = read("docs/STATUS.md"), read("docs/spec/ACCEPTANCE.md"), read("docs/phases/phase-01/check_spec_math.out.txt")
    s = flat(status)
    check("STATUS.md says in its first lines that Phase 1 is ready for the user to lock, that the last run is the approval run, and that it locked nothing",
          "**Phase 1 is ready for you to lock.**" in flat(status[:400]) and "Last run: Phase 1 **approval run**" in s and "It locked nothing, edited no locked file" in s
          and "It is protected and **not locked**" in s)
    sec = between(status, "## PROVISIONAL items and known limits, each with the phase that settles it", "\n## ") if "## PROVISIONAL items and known limits" in status else ""
    rows = [[c.strip() for c in l.strip().strip("|").split("|")] for l in sec.split("\n") if re.match(r"\| [PK]\d+ \|", l)]
    p_rows, k_rows = [r for r in rows if r[0].startswith("P")], [r for r in rows if r[0].startswith("K")]
    _, acc_rows = provisional_rule(acc)
    check("the table lists every PROVISIONAL item: three rows, for the same tests as the three rows of the table in ACCEPTANCE section 1 (AT-10-08, AT-08-03 twice), "
          "and each names Phase 8 as the phase that settles it, as that table does",
          [r[0] for r in p_rows] == ["P1", "P2", "P3"] and all(len(r) == 5 for r in p_rows) and [r[1][:8] for r in p_rows] == ["AT-10-08", "AT-08-03", "AT-08-03"]
          and sorted(r[0][:8] for r in acc_rows) == ["AT-08-03", "AT-08-03", "AT-10-08"] and all(r[4].startswith("**Phase 8**") for r in p_rows)
          and all("Phase 8" in r[-1] for r in acc_rows), f"{len(p_rows)} rows; ACCEPTANCE has {len(acc_rows)}")
    l60 = ok_lines(out, "dense sweep, 60 Hz, MATH 8.4's reading: NOT 0 FAILURES.")
    m = re.search(r"NOT 0 FAILURES\. (\d+) of (\d+):.*? and (\d+) of (\d+) at the corner", l60[0] if l60 else "")
    lg = ok_lines(out, "the group of D-023, point 2, counted with MATH 8.4's reading:")
    g = re.search(r": (\d+) of the (\d+) cases are in it", lg[0] if lg else "")
    check("the numbers in the three PROVISIONAL rows are the saved model output's: the corner's count, the sweep's count, the size of the group, and O-4's 306 of 900",
          bool(m) and bool(g) and len(p_rows) == 3 and f"{m.group(3)} of {m.group(4)} fail at 60 Hz, 0 of {m.group(4)} at 120 Hz" in p_rows[1][2]
          and f"{m.group(1)} of {m.group(2)} stay cases fail at 60 Hz, all in the group ({g.group(1)} cases); 0 of {int(m.group(2)) - int(g.group(1))} outside it; "
              f"0 of {m.group(2)} at 120 Hz" in p_rows[2][2] and "306 of 900 leave faster than the bound" in p_rows[0][2]
          and "= 306 of 900" in flat(read("docs/DECISIONS.md")))
    check("the table lists the known limits, each row with a place where it is written and a last cell that names a phase or says plainly that none is named",
          [r[0] for r in k_rows] == [f"K{k}" for k in range(1, len(k_rows) + 1)] and len(k_rows) >= 12 and all(len(r) == 4 and r[1] and r[2] for r in k_rows)
          and all(re.search(r"\*\*Phases? \d+", r[3]) or r[3].startswith(("None", "No ")) for r in k_rows), f"{len(k_rows)} rows")
    k = {r[0]: r for r in k_rows}

    def row(name, *words):
        return all(w in " | ".join(k.get(name, [])) for w in words) and name in k
    check("the known limits that a decision gives to Phase 9 are there with that phase: O-5 (AT-09-01), KT-2's run with 20 cubes with AT-14-04, and KT-2's settle check "
          "with contacts at 20 Hz, with review 5's two speeds",
          row("K1", "O-5", "AT-09-01", "expected to FAIL", "**Phase 9.**") and row("K2", "KT-2's run with 20 cubes", "AT-14-04", "expected to FAIL", "**Phase 9.**", "G2.7")
          and row("K3", "contacts at 20 Hz", "0.0117 m/s for 10 cubes, 0.037 m/s for 20", "**Phase 9**"))
    check("the limits that came with the approvals of 2026-12-05 are there with the phases the user named: D-011 in Phase 3 (AT-03-06), D-016's licence in Phase 5, "
          "D-017's cost in Phase 10; and D-024's gap in Phases 2 and 3",
          row("K6", "D-011", "**Phase 3:** AT-03-06") and row("K7", "D-016", "MPL-2.0", "**Phase 5**") and row("K8", "D-017", "**Phase 10**")
          and row("K11", "D-024", "had no second read", "**Phases 2 and 3**"))
    check("what review 5 found and no decision gives to a phase is listed too, and says so: the settle check misses movement that ends before tick 60 (n1), and the "
          "margins of the 10-cube run are one model's (n4)",
          row("K4", "misses any movement that ends before tick 60", "None.") and row("K5", "its margins are one model's", "24.6 mm and 54.7 mm", "No decision names one."))
    before2 = flat(between(status, "- Before Phase 2:", "- Before Phase 5:"))
    check("the reminders for Phase 2 are the three the user ordered: install Rust and pin the toolchain; add the 8 deferred lint entries (the four functions, for f32 "
          "and f64; the lint file is locked); G2.7 reports this engine's expected KT-2 result next to the outside engines'",
          "**Install Rust on this PC and pin the toolchain**" in before2 and "`rust-toolchain.toml`" in before2
          and "**Add the 8 deferred lint entries** (`gamma`, `ln_gamma`, `erf`, `erfc`, for `f32` and `f64`)" in before2 and "`tools/gate/core-clippy.toml`" in before2
          and "**G2.7 must report this engine's expected result next to the outside engines' results**" in before2
          and "expected to FAIL KT-2's run with 20 cubes" in before2)
    lint = read("tools/gate/core-clippy.toml")
    check("the 8 lint entries are still deferred: the locked lint file has no entry for gamma, ln_gamma, erf or erfc",
          len(lint) > 500 and '{ path = "f32::sin",' in lint and not any(f'"{ty}::{name}"' in lint for ty in ("f32", "f64") for name in ("gamma", "ln_gamma", "erf", "erfc")))
    wait = flat(between(status, "- Waiting on: you.", "- Open BLOCKED items:"))
    check("STATUS.md says what is left for the user, in order: lock ACCEPTANCE.md, apply the brief patch, BC-37, the outside report, the approval; and that G2.7 must "
          "not run before the lock",
          wait.index("1. **Lock `docs/spec/ACCEPTANCE.md`**") < wait.index("2. **Apply `docs/phases/phase-01/P01-brief.patch`**") < wait.index("3. **BC-37**")
          < wait.index("4. **Make the report**") < wait.index("5. **Approve Phase 1:**") and "**G2.7 must not run before this file is locked.**" in wait
          if all(w in wait for w in ("1. **Lock `docs/spec/ACCEPTANCE.md`**", "2. **Apply `docs/phases/phase-01/P01-brief.patch`**", "3. **BC-37**", "4. **Make the report**",
                                     "5. **Approve Phase 1:**")) else False)
    check("STATUS.md says when the run took place and which date the approvals carry: the PC's clock said 2026-12-07, the approvals are recorded with the user's date",
          "It ran on 2026-12-07 by this PC's clock; every approval is recorded with your date, 2026-12-05." in s)


def notes7():
    """The approval run: NOTES.md is the report of this run, from the template, and STATUS.md says where the project stands.
    (It takes the place of group NOTES6: NOTES.md is rewritten every run, and fix run 6's report is in git at 9d989b1.)"""
    import subprocess
    notes, status = read("docs/phases/phase-01/NOTES.md"), read("docs/STATUS.md")
    n, s = flat(notes), flat(status)
    heads = ["## Result in three lines", "## Gate criteria and evidence", "## Review findings handled (fix runs only)", "## Deviations from the spec or plan", "## BLOCKED",
             "## Known limits", "## Benchmarks", "## Scenes to open", "## What I am least sure about", "## Questions for the user", "## Plain-language explanation"]
    got = [l for l in notes.split("\n") if l.startswith("## ")]
    check("NOTES.md has the template's eleven sections, in the template's order, and after them the files changed and what is still unfixed",
          [h for h in got if h in heads] == heads and "## Files changed in the approval run" in got and "## Still unfixed" in got, f"{len(got)} sections")
    check("NOTES.md says what run this is and what did not happen: the approval run, a docs run on the user's order dated 2026-12-05 and on review 5; no engine code; "
          "nothing compiled; no Rust test; and when it ran",
          "- Run type: **docs** (the approval run" in notes and "P01-fresh-context-REVIEW-5.md" in n and "D-024" in n and "No engine code was written." in n
          and "Nothing was compiled. No Rust test ran." in n and "2026-12-07 by this PC's clock" in n)
    table = between(notes, "## Review findings handled (fix runs only)", "\n## ")
    rows = [l.split("|")[1].strip() for l in table.split("\n") if l.startswith("| ") and not l.startswith("| Finding") and not l.startswith("|---")]
    check("the table of findings has a row for each of review 5's minor findings n1 to n5",
          all(any(r == want or r.startswith(want + " ") or r.startswith(want + ",") for r in rows) for want in ("n1", "n2", "n3", "n4", "n5")), "; ".join(r[:40] for r in rows))
    three = flat(between(notes, "## Result in three lines", "## Gate criteria and evidence"))
    check("the result in three lines reports the approvals, D-024 and BC-36; that the wording changed no number or rule; and that nothing is locked yet",
          all(w in three for w in ("D-009 to D-018", "D-019 to D-023", "D-024", "BC-36", "n1 to n4", "no number", "not locked", "NEEDS YOUR APPROVAL")))
    out, quick = read("docs/phases/phase-01/check_spec_math.out.txt"), read("docs/phases/phase-01/check_spec_math.quick.out.txt")
    oks, oks_quick = len([l for l in out.split("\n") if l.startswith("    ok   ")]), len([l for l in quick.split("\n") if l.startswith("    ok   ")])
    check("NOTES.md and STATUS.md give the number of checks of the saved model output as it is, and NOTES.md says that the run with `--full` was NOT RUN in this run "
          "and gives the count of the run without the flag",
          oks > 200 and f"{oks} checks" in n and f"{oks} checks" in s and not any(l.startswith("    FAIL") for l in out.split("\n"))
          and oks_quick > 150 and f"{oks_quick} checks" in n and "`--full`: NOT RUN in this run" in n, f"{oks} ok lines with the flag, {oks_quick} without")
    dev = flat(between(notes, "## Deviations from the spec or plan", "\n## "))
    changed = ("R10", "R19", "N1", "N2", "N10", "O1", "O3", "D21", "PLAIN", "D22", "D23", "GATE6", "KEEP6", "MARKS", "NOTES6")
    check("the deviations list the text checks of earlier runs that were changed because the text they quote changed, group by group, and say that NOTES6 gave way to NOTES7",
          all(re.search(r"\b" + g + r"\b", dev) for g in changed) and "NOTES7" in dev and "No acceptance test, tolerance or range was touched" in dev,
          "not named: " + " ".join(g for g in changed if not re.search(r"\b" + g + r"\b", dev)))
    files = between(notes, "## Files changed in the approval run", "\n## ")
    names = subprocess.run(["git", "diff", "--name-only", REV6], cwd=ROOT, capture_output=True, text=True).stdout.split()
    names += subprocess.run(["git", "ls-files", "--others", "--exclude-standard"], cwd=ROOT, capture_output=True, text=True).stdout.split()
    names = [x for x in names if x != "docs/phases/phase-01/P01-fresh-context-REVIEW-5.md"]         # the review's own file, added by its commit
    missing = [x for x in names if f"`{x}`" not in files]
    check("'Files changed in the approval run' lists every file that differs from the end of fix run 6 in git (9d989b1), and no locked file is among them",
          len(names) >= 8 and not missing and not any(x.startswith(("tools/", ".claude/", "acceptance/")) or x in ("docs/BRIEF.md", "docs/ROADMAP.md", "README.md", "CLAUDE.md") for x in names),
          f"{len(names)} files" + ("; not listed: " + " ".join(missing) if missing else ""))
    unfixed = flat(between(notes, "## Still unfixed", "\nFINAL GATE CHECK") if "\nFINAL GATE CHECK" in notes else "")
    check("'Still unfixed' names what is left: the known limits for Phase 9 (the one at 20 Hz among them), the PROVISIONAL items, D-024's gap, BC-37, and that nothing "
          "is locked and nobody has reviewed this run's wording",
          all(w in unfixed for w in ("O-5", "KT-2", "20 Hz", "PROVISIONAL", "D-024", "BC-37", "not locked", "Nobody has reviewed")))
    last = notes[notes.index("FINAL GATE CHECK OF THE APPROVAL RUN"):] if "FINAL GATE CHECK OF THE APPROVAL RUN" in notes else ""
    check("NOTES.md ends with the final gate check of the approval run and its output: the command, a verdict and the lock code that STATUS.md gives",
          "tools/gate/gate.py check --phase 1 --type docs" in last and re.search(r"^VERDICT: ", last, re.M) is not None
          and re.search(r"^Lock code: ([0-9a-f]{12})$", last, re.M) is not None and re.search(r"^Lock code: ([0-9a-f]{12})$", last, re.M).group(1) in s)
    check("STATUS.md: the last run is the approval run; Phase 1 is ready for the user to lock; ACCEPTANCE.md is not locked; the line for G2.7 is there",
          "Last run: Phase 1 **approval run**" in s and "**Phase 1 is ready for you to lock.**" in s and "**not locked**" in s
          and "G2.7 must report this engine's expected result next to the outside engines' results" in s)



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


def unread_checks():
    """Review 3, finding m3: the check() calls of this script whose condition cannot depend on a file as it is today.
    A data-flow pass over this script's own text. A value "reads today's files" if it comes from read(), from a
    function of this script whose body calls read(), or from an expression that uses such a value. A check() whose
    condition uses no such value reads only git history or only constants: it cannot fail on today's text.
    The pass errs on one side only. Every name bound from an expression that reads is taken to read, wherever else in
    the function the same name is used. So it can miss a check that cannot fail. It does not report one that can.
    self_test is left out: its checks are about the checks. Returns [(line, function)]."""
    import ast
    tree = ast.parse(read("docs/phases/phase-01/check_spec_docs.py"))
    funcs = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    readers, grew = {"read"}, True
    while grew:
        grew = False
        for name, fn in funcs.items():
            calls = {c.func.id for c in ast.walk(fn) if isinstance(c, ast.Call) and isinstance(c.func, ast.Name)}
            if name not in readers and calls & readers:
                readers.add(name)
                grew = True

    def reads(expr, env):
        return any((isinstance(n, ast.Name) and n.id in env) or (isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id in readers)
                   for n in ast.walk(expr))

    def names(target):
        return {n.id for n in ast.walk(target) if isinstance(n, ast.Name)}
    out = []
    for name, fn in funcs.items():
        if name in ("self_test", "unread_checks"):
            continue
        env = set()
        for _ in range(6):                                              # to a fixed point: a loop can use a name bound further down
            for node in ast.walk(fn):
                if isinstance(node, ast.Assign):
                    for t in node.targets:
                        if isinstance(t, ast.Tuple) and isinstance(node.value, ast.Tuple) and len(t.elts) == len(node.value.elts):
                            for te, ve in zip(t.elts, node.value.elts):   # a, b = read(..), at_rev(..): only a reads
                                if reads(ve, env):
                                    env |= names(te)
                        elif reads(node.value, env):
                            env |= names(t)
                elif isinstance(node, ast.AugAssign) and reads(node.value, env):
                    env |= names(node.target)
                elif isinstance(node, (ast.For, ast.comprehension)) and reads(node.iter, env):
                    env |= names(node.target)
                elif isinstance(node, ast.FunctionDef) and node is not fn and any(reads(b, env) for b in node.body):
                    env.add(node.name)                                    # a local helper that uses a value that reads
        for node in ast.walk(fn):
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == "check" and len(node.args) >= 2 and not reads(node.args[1], env):
                out.append((node.lineno, name))
    return sorted(out)


def self_test():
    """Review 3, finding m3. It found that 61 of this script's 560 ok lines still printed ok when every current file was
    read as empty text, and that 25 check() calls read only git history or only constants. Fix run 5 took those checks
    out. This group fails if one comes back.
    1. The data-flow pass of unread_checks: no check() may have a condition that uses no file as it is today.
    2. The review's own probe, run here: every group is run again with every current file read as empty text (git
       history is left as it is), each group on its own, an exception ending that group only. No line may print ok.
       A group that stops at an exception hides the checks after it from this probe; the pass of point 1 does not
       have that gap, and has the one its docstring states."""
    global PROBE
    unread = unread_checks()
    check("every check() of this script has a condition that uses a file as it is today (data-flow pass over the script's own text)",
          not unread and "def unread_checks" in read("docs/phases/phase-01/check_spec_docs.py"),
          "; ".join(f"line {line} in {fn}" for line, fn in unread[:12]) + (f" ... {len(unread)} in all" if len(unread) > 12 else ""))
    still, groups, kept = [], 0, list(FAILS)
    PROBE = True
    try:
        for key, fn in CHECKS.items():
            if key.startswith("NUMBERS") or key == "SELF":
                continue
            groups += 1
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                try:
                    fn()
                except Exception:                                         # noqa: the probe goes on with the next group
                    pass
            still += [f"{key}: {line.strip()[5:75]}" for line in buf.getvalue().split("\n") if line.startswith("    ok  ")]
    finally:
        PROBE = False
        FAILS[:] = kept
    script_now = read("docs/phases/phase-01/check_spec_docs.py")
    check(f"with every current file read as empty text, no check of the other {groups} groups prints ok (review 3 found 61 such lines)",
          not still and "PROBE = True" in script_now, f"{len(still)} lines" + (": " + "; ".join(still[:8]) if still else ""))


CHECKS = {"R1": r1, "R2": r2, "R3": r3, "R4": r4, "R5": r5, "R6": r6, "R7": r7, "R8": r8, "R9": r9, "R10": r10, "R11": r11, "R12": r12, "R13": r13, "R14": r14, "R15": r15, "R16": r16, "R17": r17, "R18": r18, "R19": r19, "R20": r20, "R21": r21, "R22": r22,
          "N1": n1, "N2": n2, "N3": n3, "N4": n4, "N5": n5, "N6": n6, "N7": n7, "N8": n8, "N9": n9, "N10": n10, "N11": n11, "O1": o1, "O2": o2, "O3": o3,
          "D21": d21, "O4": o4, "O1P": o1p, "NEAR": near, "PROV": prov, "PLAIN": plain,
          "D22": d22, "RULE5": rule5, "SWEEP5": sweep5, "T5": tnumbers5, "MINOR5": minor5, "KEEP5": keep5,
          "D23": d23, "KT6": kt6, "PROV6": prov6, "LIMITS6": limits6, "MINOR6": minor6, "GATE6": gate6, "KEEP6": keep6,
          "APPROVAL7": approval7, "D24": d24, "BC36": bc36, "WORDING7": wording7, "STATUS7": status7, "NOTES7": notes7,
          "MARKS": marks, "SELF": self_test, "NUMBERS": numbers,
          "NUMBERS2": lambda: numbers("fe78bcd"),       # the same report against the text that review 2 read (fix run 2)
          "NUMBERS3": lambda: numbers(REV2),            # and against the text that fix run 3 started from
          "NUMBERS4": lambda: numbers(REV3),            # and against the text that fix run 4 started from
          "NUMBERS5": lambda: numbers(REV4),            # and against the text that fix run 5 started from
          "NUMBERS6": lambda: numbers(REV5),            # and against the text that fix run 6 started from
          "NUMBERS7": lambda: numbers(REV6)}            # and against the text that the approval run started from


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
