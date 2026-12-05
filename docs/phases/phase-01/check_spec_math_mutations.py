#!/usr/bin/env python3
"""Shows that the checks of docs/spec/check_spec_math.py that fix run 6 made real can fail (review 4, finding m5;
D-023, point 4: "show it failing on purpose once").

NOT engine code. Plain Python 3.9+, standard library only. It writes nothing: every change is made in memory.
Run:  python -I docs/phases/phase-01/check_spec_math_mutations.py

For each entry of MUTATIONS below it
  1. reads the model script, or one document, as text;
  2. replaces `old` by `new` in memory. `old` must be there exactly once; if not, the entry is an ERROR;
  3. runs the one section of the model script with that text, its output caught;
  4. requires that the named check prints FAIL, and counts how many other checks of the section failed too.
A check that fails already WITHOUT the mutation proves nothing and is counted as not shown. Each section is
therefore run once unchanged first.

An entry is (section letter, a piece of the check's name, where, old, new, what the mutation does).
`where` is "script" for docs/spec/check_spec_math.py, or a path under docs/ for a document. A document is
mutated after its white space is folded to single spaces, the form in which the model script reads it, so `old`
and `new` for a document are written with single spaces.

The exit code is 1 if any named check was not shown to fail.

To try a model script that is not in the repository yet:
  python -I check_spec_math_mutations.py <the script to read> <the place it stands for, docs/spec/check_spec_math.py>
"""
import contextlib
import io
import os
import sys
import time

FLIP = 'e, dl, ang, ferr = run_rule("split-cayley", inertia, wb0, hz, seconds={} * flip_interval(inertia, wb0))'

MUTATIONS = [
    # ---- A. free fall
    ("A", "below the exact parabola", "script",
     "            v -= g * h\n            y += h * v\n", "            y += h * v\n            v -= g * h\n",
     "position before velocity (explicit Euler)"),
    ("A", "the bound is larger than the difference", "script",
     "+ h * n * n * ulp32(vmax)", "+ h * n * ulp32(vmax)", "the rounding bound loses a factor N"),
    ("A", "the bound is larger than the difference", "spec/ACCEPTANCE.md",
     "bound 0.1465 m, difference 0.0833 m", "bound 0.1565 m, difference 0.0833 m", "AT-03-01 prints another bound"),
    ("A", "fewer than half of the cases resolve", "script",
     "+ h * n * n * ulp32(vmax)", "+ h * n * ulp32(vmax)", "the rounding bound loses a factor N"),
    ("A", "fewer than half of the cases resolve", "spec/ACCEPTANCE.md",
     "94.0% and 41.5% of the cases", "94.0% and 51.5% of the cases", "AT-03-01 prints another share"),
    ("A", "at least 90% of the cases resolve", "script",
     "return (n + 1) * ulp32(max(ys))", "return 8 * (n + 1) * ulp32(max(ys))", "the first term of the rounding bound is 8 times too large"),
    ("A", "at least 90% of the cases resolve", "spec/ACCEPTANCE.md",
     "100%, 100%, 100% and 99.0%.", "100%, 100%, 100% and 97.0%.", "AT-03-01 prints another share"),
    # ---- C. free rotation
    ("C", "shrinks at every halving", "script",
     "1.0 / hz, 3.2 * want", "1.0 / 60, 3.2 * want", "the step is not halved"),
    ("C", "shrinks at every halving", "script",
     "1.0 / hz, 3.2 * want", "1.0 / hz, 1.2 * want", "the run is too short for a second flip (the error is NaN)"),
    ("C", "doubles the energy within 60 s", "script",
     "wexp = add(wexp, mul(d, 1 / 60))", "wexp = add(wexp, mul(d, 1 / 120))", "half the step"),
    ("C", "doubles the energy within 60 s", "spec/ACCEPTANCE.md",
     "energy doubles in 15 s in the model", "energy doubles in 25 s in the model", "AT-03-05 prints another time"),
    ("C", "energy, |L| and flip interval all within 2%", "script",
     "e, dl, ang, ferr = run_rule(rule, inertia, wb0, hz)", "e, dl, ang, ferr = run_rule(rule, inertia, wb0, hz, seconds=1.0)",
     "the runs are too short for a second flip (NaN)"),
    ("C", "direction change below 1e-6 degrees", "script",
     "        l0 = qrot(q, pi)\n        e0 = energy(inertia, wb)", '        l0 = mul(qrot(q, pi), float("inf"))\n        e0 = energy(inertia, wb)',
     "the angle between the two momenta is NaN"),
    ("C", "direction change below 1e-6 degrees", "script",
     "            pi = qrot(qconj(dq), pi)\n            q = qnorm(qmul(q, dq))", "            pi = qrot(dq, pi)\n            q = qnorm(qmul(q, dq))",
     "the momentum is turned the wrong way"),
    ("C", "AT-03-04 bounds hold", "script", FLIP.format("4.2"), FLIP.format("1.2"),
     "the runs are too short for a second flip (NaN)"),
    ("C", "cannot catch a first-order update", "script",
     "        t = mul(w_world, 0.5 * h)\n", "        t = mul(w_world, h)\n", "the rule turns twice the angle"),
    ("C", "cannot catch a first-order update", "spec/ACCEPTANCE.md",
     "angle error at most `(w h)^2 / 10` of the angle turned", "angle error at most `(w h)^2 / 14` of the angle turned",
     "AT-03-06 prints a tighter tolerance"),
    # ---- G. soft contacts
    ("G", "AT-09-01's 10 mm can be met", "script",
     "depth = {n: 1000 * 2 * (n - 1) * g_doc", "depth = {n: 1000 * (n - 1) * g_doc", "k of a box on a box loses its factor 2"),
    ("G", "AT-09-01's 10 mm can be met", "spec/MATH.md",
     "| `CONTACT_HERTZ` | 30 Hz |", "| `CONTACT_HERTZ` | 40 Hz |", "MATH section 1 gives another contact frequency"),
    ("G", "4/m against the ground and 8/m", "script",
     "inertia = m_box * (2 * a_half) ** 2 / 6.0", "inertia = m_box * (2 * a_half) ** 2 / 12.0", "half the cube's inertia"),
    ("G", "at 100:1 the sag alone uses", "script",
     "            k = 1.0 / masses[i] + (1.0 / masses[i - 1] if i > 0 else 0.0)\n            sags.append",
     "            k = 1.0 / masses[i]\n            sags.append", "k of a joint between two bodies loses one body"),
    ("G", "at 100:1 the sag alone uses", "spec/MATH.md",
     "| 59.64 mm | 14.91 mm | 3.73 mm |", "| 59.64 mm | 14.91 mm | 3.78 mm |", "the table of MATH 8.3 prints another number"),
    ("G", "an anchor turned with the ball", "script",
     "(1 - math.cos(w_ball * k / 240))", "(1 - math.cos(w_ball * k / 480))", "the formula uses half the angle"),
    ("G", "the four gaps are the numbers MATH 8.4 prints", "script",
     "(1 - math.cos(w_ball * k / 240))", "(1 - math.cos(w_ball * k / 480))", "the formula uses half the angle"),
    ("G", "Soft Step clears the 10 mm hurdle", "script",
     "grid = {f: 1000 * 28 * g_doc", "grid = {f: 1000 * 30 * g_doc", "one box too many above the contact"),
    ("G", "Soft Step clears the 10 mm hurdle", "spec/MATH.md",
     "at 19.4, 9.73, 5.44 and 3.93 mm for its four frequencies", "at 19.4, 9.83, 5.44 and 3.93 mm for its four frequencies",
     "MATH 8.7 prints another depth"),
    # ---- H. wire rounding
    ("H", "position moves by at most", "script",
     "def rnd(x, q): return math.floor(x / q + 0.5) * q", "def rnd(x, q): return math.floor(x / q) * q", "rounding down, not to nearest"),
    ("H", "position moves by at most", "script",
     "pr = tuple(rnd(c, 1e-3) for c in p)", "pr = tuple(rnd(c, 1e-4) for c in p)", "a step of 0.1 mm (the 0.866 mm is then ten times too large)"),
    ("H", "orientation moves by at most", "script",
     "def rnd(x, q): return math.floor(x / q + 0.5) * q", "def rnd(x, q): return math.floor(x / q) * q", "rounding down, not to nearest"),
    ("H", "orientation moves by at most", "script",
     "qr = qnorm(tuple(rnd(c, 1e-3) for c in q))", "qr = qnorm(tuple(rnd(c, 1e-4) for c in q))", "a step of 0.0001 (the 0.002 rad is then ten times too large)"),
    # ---- J. the amount of AT-10-02 and the grab yank of AT-13-09
    ("J", "parting at e times the approach speed", "spec/ACCEPTANCE.md",
     "changes by `m1 m2 (1 + e) (u1 - u2) / (m1 + m2)`", "changes by `m1 m2 e (u1 - u2) / (m1 + m2)`", "AT-10-02 prints the formula without its 1 +"),
    ("J", "at 300 N/kg the first 60 Hz tick", "script",
     "                v += a * hs\n                x += v * hs\n", "                x += v * hs\n                v += a * hs\n",
     "position before velocity (explicit Euler)"),
    ("J", "at 300 N/kg the first 60 Hz tick", "spec/ACCEPTANCE.md",
     "a body at rest moves 52 mm in its first 60 Hz tick", "a body at rest moves 62 mm in its first 60 Hz tick", "AT-13-09 prints another move"),
    ("J", "a body 21 to 30 mm from the wall", "script",
     "                v += a * hs\n                x += v * hs\n", "                x += v * hs\n                v += a * hs\n",
     "position before velocity (explicit Euler)"),
    ("J", "a body 21 to 30 mm from the wall", "spec/ACCEPTANCE.md",
     "end its first tick 22 to 31 mm past the wall's face", "end its first tick 24 to 31 mm past the wall's face", "AT-13-09 prints another end"),
    # ---- J. the four checks of review 4's finding m4 (rewritten or added in fix run 6)
    ("J", "pairs that start with a row AND ARE SWEPT", "script",
     "    if core_only or gap(t) > -TOI_OVERLAP:\n        return t\n", "    if True or core_only or gap(t) > -TOI_OVERLAP:\n        return t\n",
     "the sweep stops at the centre sphere and never looks at the full shape"),
    ("J", "the boxes of these that ARE SWEPT", "script",
     "    if core_only or gap(t) > -TOI_OVERLAP:\n        return t\n", "    if True or core_only or gap(t) > -TOI_OVERLAP:\n        return t\n",
     "the sweep stops at the centre sphere and never looks at the full shape"),
    ("J", "m4 reproduced", "script",
     "    if travel <= min(SPEC_MARGIN, 0.5 * r_min):\n        return h\n", "    if travel <= 0.0:\n        return h\n",
     "every moving body is swept, as the sentence of MATH 10.2 read up to fix run 5"),
    ("J", "the band that is not swept", "script",
     "    if travel <= min(SPEC_MARGIN, 0.5 * r_min):\n        return h\n", "    if travel <= 0.0:\n        return h\n",
     "every moving body is swept, as the sentence of MATH 10.2 read up to fix run 5"),
    # ---- L. float facts
    ("L", "a*a + c for the a and c", "spec/DETERMINISM.md",
     "`a = 1 + 2^-12`, `c = -1`", "`a = 1 + 2^-10`, `c = -1`", "DETERMINISM.md gives an example in which the two forms do not differ"),
    ("L", "tangent basis rule", "script",
     "        if abs(n[0]) >= limit:\n            raw = (n[1], -n[0], 0.0)", "        if abs(n[0]) < limit:\n            raw = (n[1], -n[0], 0.0)",
     "the two branches are swapped"),
    ("L", "tangent basis rule", "spec/MATH.md",
     "If `|n.x| >= 0.57735`:", "If `|n.x| >= 0.57753`:", "MATH 9.2 prints two digits of the limit the wrong way round"),
    # ---- P. kill test 3, part C
    ("P", "part C's rule", "script",
     'kt3_run_continuous("coop", KT3_TOP[:n], 900), 180)[0] for n in (1, 2)]', 'kt3_run_continuous("coop", KT3_CARRY[n], 900), 180)[0] for n in (1, 2)]',
     "the wrong anchors are replaced by the right ones, so there is nothing to reject"),
    ("P", "part C's rule", "spec/ACCEPTANCE.md",
     "Pass: `KE < 0.1 J` at every tick", "Pass: `KE < 50 J` at every tick", "KT-3 prints a limit that lets the wrong models pass"),
    ("P", "part C's rule", "spec/ACCEPTANCE.md",
     "(43 J and 10 J)", "(43 J and 12 J)", "KT-3 prints another energy"),
    # ---- Q. narrow-phase oracles
    ("Q", "the separating-axis value is the distance when", "script",
     "            if dot(c, c) > 1e-18:\n                axes.append(unit(c))", "            if dot(c, c) > 1e18:\n                axes.append(unit(c))",
     "the overlap checker loses its edge-pair axes"),
    ("Q", "the separating-axis value is the distance when", "script",
     '{3: "vertex", 2: "edge", 1: "face"}', '{3: "vertex", 2: "edge", 1: "side"}', "no pair is ever counted as vertex-face"),
    ("Q", "the first text's oracle", "script",
     "r, half, far, length = 0.05, 0.01, 37.0, 100.0", "r, half, far, length = 0.05, 0.01, 50.0, 100.0",
     "the plate stands where the first bisection step looks, so the first text's oracle finds the touch"),
]


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    stands_for = os.path.normpath(os.path.join(here, "..", "..", "spec", "check_spec_math.py"))
    read_from = stands_for
    if len(sys.argv) == 3:
        read_from, stands_for = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    elif len(sys.argv) != 1:
        print(__doc__)
        return 2
    with open(read_from, encoding="utf-8") as f:
        source = f.read()

    def run(letter, text, doc=None):
        """Runs one section of the model script given as text. doc: (path, old, new) for a document. Returns the
        printed lines, or raises ValueError if the document's `old` is not there exactly once."""
        space = {"__name__": "check_spec_math_mutated", "__file__": stands_for}
        exec(compile(text, stands_for, "exec"), space)
        if doc is not None:
            path, old, new = doc
            folded = space["doc_text"](path)
            if folded.count(old) != 1:
                raise ValueError(f"the old text is in docs/{path} {folded.count(old)} times, not once")
            space["DOC_TEXT"][path] = folded.replace(old, new)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                space["section_" + letter.lower()]()
            except Exception as err:                      # a mutation may break more than a check
                print(f"    CRASH {type(err).__name__}: {err}")
        return out.getvalue().splitlines()

    def checks(lines):
        return [ln for ln in lines if ln.startswith("    ok   ") or ln.startswith("    FAIL ")]

    print("check_spec_math_mutations.py: each check that fix run 6 made real, made to fail on purpose")
    print(f"Python {sys.version.split()[0]}; model script read from {os.path.basename(read_from)}; nothing is written")
    t0 = time.time()
    base = {}
    for letter in sorted({m[0] for m in MUTATIONS}):
        base[letter] = checks(run(letter, source))
        failing = [ln[9:] for ln in base[letter] if ln.startswith("    FAIL ")]
        print(f"  section {letter} unchanged: {len(base[letter])} checks, {len(failing)} failing"
              + "".join(f"\n    fails without any mutation: {name[:110]}" for name in failing))
    print()
    shown, not_shown, named = 0, [], set()
    for number_, (letter, piece, where, old, new, what) in enumerate(MUTATIONS, 1):
        label = f"{number_:2d}. {letter} \"{piece}\" [{where}: {what}]"
        named.add((letter, piece))
        mine = [ln for ln in base[letter] if piece in ln]
        if len(mine) != 1:
            result = f"ERROR: {len(mine)} checks of section {letter} have this piece in their name, not one"
        elif mine[0].startswith("    FAIL "):
            result = "NOT SHOWN: the check fails already without the mutation"
        else:
            try:
                if where == "script":
                    if source.count(old) != 1:
                        raise ValueError(f"the old text is in the script {source.count(old)} times, not once")
                    lines = run(letter, source.replace(old, new))
                else:
                    lines = run(letter, source, (where, old, new))
                crash = [ln.strip() for ln in lines if ln.startswith("    CRASH ")]
                after = checks(lines)
                hit = [ln for ln in after if piece in ln]
                others = sum(1 for ln in after if ln.startswith("    FAIL ") and piece not in ln)
                others -= sum(1 for ln in base[letter] if ln.startswith("    FAIL ") and piece not in ln)
                if len(hit) == 1 and hit[0].startswith("    FAIL "):
                    result = f"FAIL as wanted; {others} other check(s) of the section fail with it" + (f"; then {crash[0]}" if crash else "")
                elif crash:
                    result = f"NOT SHOWN: {crash[0]}"
                else:
                    result = "NOT SHOWN: the check still prints ok"
            except ValueError as err:
                result = f"ERROR: {err}"
        if result.startswith("FAIL as wanted"):
            shown += 1
        else:
            not_shown.append(label)
        print(f"{label}\n      -> {result}")
    print()
    print(f"{shown} of {len(MUTATIONS)} mutations make their check fail; {len(named)} different checks are named; "
          f"run time {time.time() - t0:.0f} s")
    if not_shown:
        print(f"{len(not_shown)} NOT SHOWN:")
        for label in not_shown:
            print("  - " + label)
        return 1
    print("EVERY NAMED CHECK WAS SHOWN TO FAIL")
    return 0


if __name__ == "__main__":
    sys.exit(main())
