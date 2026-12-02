#!/usr/bin/env python3
"""Document checks for the Phase 1 fix run (review file P01-fresh-context-REVIEW.md).

NOT engine code. Plain Python, standard library only. It reads the spec documents and tests
statements about their TEXT (is a field there, is a number the same in two files). It cannot
tell whether a sentence is true.
Run:  python -I docs/phases/phase-01/check_spec_docs.py            (every check)
      python -I docs/phases/phase-01/check_spec_docs.py R8 R11     (only those findings)
Exit code 1 if any check fails.
"""
import io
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


def between(text, start, end):
    i = text.index(start)
    return text[i:text.index(end, i + len(start))]


def at_blocks(acc):
    sec3 = between(acc, "## 3. Tests by phase", "## 4. Gate items that are not automated tests")
    blocks = re.split(r"\n(?=\*\*AT-\d\d-\d\d)", sec3)[1:]
    return [(re.match(r"\*\*(AT-\d\d-\d\d)", b).group(1), b) for b in blocks]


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


CHECKS = {"R1": r1, "R8": r8, "NUMBERS": numbers}


def main():
    wanted = [a.upper() for a in sys.argv[1:]] or [k for k in CHECKS if k != "NUMBERS"]
    print("check_spec_docs.py: text checks for the Phase 1 fix run")
    for key in wanted:
        print(f"\n{key}")
        CHECKS[key]()
    print()
    if FAILS:
        print(f"{len(FAILS)} CHECK(S) FAILED")
        sys.exit(1)
    if wanted != ["NUMBERS"]:
        print("ALL TEXT CHECKS PASSED" if not sys.argv[1:] else "TEXT CHECKS OF " + " ".join(wanted) + " PASSED")


if __name__ == "__main__":
    main()
