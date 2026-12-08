"""Makes the tables of docs/phases/phase-02/G2.7-RESULTS.md from tools/comparison/results/*.json.

    python -I tools/comparison/kt/summary.py

It only reads the numbers that run.py recorded and lays them out. It runs no engine, holds no
pass rule and changes no number. Markdown goes to stdout.
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINES = ("rapier", "jolt", "box3d")
GRID = {1: "G0 (x1)", 2: "G1 (x2)", 4: "G2 (x4)"}


def load():
    out = []
    for name in ENGINES:
        path = os.path.join(ROOT, "results", f"{name}.json")
        if os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                out.append(json.load(f))
    return out


def mm(x, digits=2):
    return f"{1000.0 * x:.{digits}f}"


def settle(case):
    """The settle check that decided the case: the retry's values if there was a retry."""
    last = case.get("settle_600", case["settle_300"])
    how = f"{case['settle_ticks']} ticks" if case["settled"] else "DID NOT SETTLE (300 and 600 ticks)"
    return how, last


def kt2_tables(results):
    print("### KT-2, every run\n")
    print("Rule 1: every centre within 2.0 mm of the reference run at every tick. Rule 2: `E_last <= E_first + 0.1 mm`. "
          "Rule 3: no cube faster than 0.05 m/s. Rule 4: no NaN or infinite value. The column of rule 1 is also the largest "
          "value seen. \"did not settle\" is a fail for that grid point; the numbers of its corrected runs are information only.\n")
    print("| Engine | Grid point | Cubes | Settle | Settle: largest speed (m/s), distance from the settled pose (mm) | K "
          "| Rule 1: largest distance (mm) | Rule 2: E_first, E_last (mm) | Rule 3: largest speed (m/s) | Rule 4 | Rules broken | Run |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in results:
        for point in r["kt2"]["points"]:
            for case in point["cases"]:
                if "error" in case:
                    print(f"| {r['title']} | {GRID[point['mult']]} | {case['n']} | harness stopped: {case['error']} | | | | | | | | FAIL |")
                    continue
                how, last = settle(case)
                for every in ("1", "6"):
                    run = case["runs"][every]
                    broken = ", ".join(map(str, run["broken"])) or "none"
                    nan = "NaN or infinite" if 4 in run["broken"] else "ok"
                    print(f"| {r['title']} | {GRID[point['mult']]} | {case['n']} | {how} | {last['speed']:.4f}, {mm(last['dist'])} | {every} "
                          f"| {mm(run['max_dist'])} | {mm(run['e_first'])}, {mm(run['e_last'])} | {run['max_speed']:.4f} | {nan} | {broken} "
                          f"| {'PASS' if run['pass'] else 'FAIL'} |")
    print()
    print("### KT-2, per grid point\n")
    print("| Engine | Grid point | 10 cubes | 20 cubes | Grid point |")
    print("| --- | --- | --- | --- | --- |")
    for r in results:
        for point in r["kt2"]["points"]:
            cells = []
            for case in point["cases"]:
                if "error" in case:
                    cells.append("harness stopped")
                    continue
                worst = max(case["runs"][k]["max_dist"] for k in ("1", "6"))
                if not case["settled"]:
                    last = case["settle_600"]
                    cells.append(f"FAIL: did not settle ({last['speed']:.4f} m/s, {mm(last['dist'], 1)} mm at tick 600)")
                elif case["pass"]:
                    cells.append(f"PASS: rule 1 at most {mm(worst)} mm")
                else:
                    cells.append(f"FAIL: rule 1 up to {mm(worst, 1)} mm (limit 2.0)")
            print(f"| {r['title']} | {GRID[point['mult']]} | {cells[0]} | {cells[1]} | {'PASS' if point['pass'] else 'FAIL'} |")
        print(f"| **{r['title']}** | | | | **KT-2: {'PASS' if r['kt2']['pass'] else 'FAIL'}** |")
    print()
    print("### KT-2, movement between tick 0 and tick 60 (reported, not judged; D-025, K4)\n")
    print("| Engine | Grid point | 10 cubes: largest (mm) | 20 cubes: largest (mm) |")
    print("| --- | --- | --- | --- |")
    for r in results:
        for point in r["kt2"]["points"]:
            cells = [mm(max(c["moved_0_60"]), 1) if "moved_0_60" in c else "-" for c in point["cases"]]
            print(f"| {r['title']} | {GRID[point['mult']]} | {cells[0]} | {cells[1]} |")
    print()
    print("### KT-2, largest angle to the reference run (reported, not judged)\n")
    print("| Engine | Grid point | 10 cubes, K = 1 / K = 6 (rad) | 20 cubes, K = 1 / K = 6 (rad) |")
    print("| --- | --- | --- | --- |")
    for r in results:
        for point in r["kt2"]["points"]:
            cells = [" / ".join(f"{c['runs'][k]['max_angle']:.5f}" for k in ("1", "6")) if "runs" in c else "-" for c in point["cases"]]
            print(f"| {r['title']} | {GRID[point['mult']]} | {cells[0]} | {cells[1]} |")
    print()


def stopped(part):
    return isinstance(part, dict) and "error" in part


def kt3_tables(results):
    print("### KT-3, per candidate\n")
    print("\"n of m\": at how many of the grid points this part passes. The numbers are the largest over the whole grid, "
          "with the smallest next to it for part B (a run under 0.90 is invalid).\n")
    print("| Engine | Grabber candidate | World end | A: bit-identical | B: force, share of n x 400 N (0.90 to 1.01) "
          "| C: largest KE in the window (< 0.1 J); largest speed (25 m/s) | D: largest overlap from tick 120 (5 mm); largest centre x (1.0 m) "
          "| D: largest overlap in ticks 0 to 119 (reported) | A to D together |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in results:
        for entry in r["kt3"]["candidates"]:
            pts = entry["points"]
            m = len(pts)
            ok = {k: sum(1 for p in pts if k not in p["failed"]) for k in "ABCD"}
            b = [x for p in pts if not stopped(p["parts"]["B"]) for x in p["parts"]["B"]]
            c = [x for p in pts if not stopped(p["parts"]["C"]) for x in p["parts"]["C"]]
            d = [x for p in pts if not stopped(p["parts"]["D"]) for x in p["parts"]["D"]]
            both = sum(1 for p in pts if p["pass"])
            print(f"| {r['title']} | `{entry['candidate']}` | {entry['mode']} | {ok['A']} of {m} "
                  f"| {ok['B']} of {m}; {min(x['share'] for x in b):.4f} to {max(x['share'] for x in b):.4f} "
                  f"| {ok['C']} of {m}; {max(x['window_ke'] for x in c):.3g} J; {max(x['max_speed'] for x in c):.2f} m/s "
                  f"| {ok['D']} of {m}; {mm(max(x['late'] for x in d))} mm; {max(x['centre_x'] for x in d):.3f} m "
                  f"| {mm(max(x['early'] for x in d), 1)} mm | {both} of {m}: {'PASS' if entry['pass'] else 'FAIL'} |")
        print(f"| **{r['title']}** | | | | | | | | **KT-3: {'PASS' if r['kt3']['pass'] else 'FAIL'}** |")
    print()
    print("### KT-3, every grid point\n")
    print("B: the five cases in the order n = 1, 2, 3, 4 and the opposing case, as the share of n x 400 N (of 400 N for the "
          "opposing case). C: the largest kinetic energy in the window in J, in the order cooperating n = 1, 2, 3, 4, opposing "
          "n = 2, opposing n = 4. D: largest overlap from tick 120 on in mm, in the order centre, one off-centre grabber, four "
          "grabbers. **Bold** marks a value that breaks its rule.\n")
    for r in results:
        print(f"#### {r['title']}\n")
        print("| Candidate | World end | Solver counts | Slop | CCD | A | B | C | D | Fails |")
        print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
        for entry in r["kt3"]["candidates"]:
            for p in entry["points"]:
                a, b, c, d = (p["parts"][k] for k in "ABCD")

                def cells(part, text, bad):
                    if stopped(part):
                        return "harness stopped"
                    return " ".join(f"**{text(x)}**" if bad(x) else text(x) for x in part)

                a_text = "harness stopped" if "error" in a else ("identical" if a["ok"] else f"**differs at tick {a['tick']}**")
                slop = "no setting" if (p["slop"] == "default" and "no_setting" in r["info"]) else str(p["slop"])
                print(f"| `{entry['candidate']}` | {entry['mode']} | x{p['mult']} | {slop} | {p['ccd']} | {a_text} "
                      f"| {cells(b, lambda x: format(x['share'], '.3f'), lambda x: x['verdict'] != 'pass')} "
                      f"| {cells(c, lambda x: format(x['window_ke'], '.1e'), lambda x: not x['ok'])} "
                      f"| {cells(d, lambda x: mm(x['late']), lambda x: not x['ok'])} "
                      f"| {', '.join(p['failed']) or 'none: PASS'} |")
        print()


def main():
    results = load()
    if not results:
        print("no results found; run kt/run.py first")
        return 1
    kt2_tables([r for r in results if "kt2" in r])
    kt3_tables([r for r in results if "kt3" in r])
    return 0


if __name__ == "__main__":
    sys.exit(main())
