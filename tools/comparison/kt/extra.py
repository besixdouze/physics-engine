"""An extra run that is OUTSIDE the kill test's settings grid. It is not counted as a result.

    python -I tools/comparison/kt/extra.py

Rapier's documentation of `IntegrationParameters::num_solver_iterations` says: "8-12: Use for
demanding scenarios (stacks of objects, complex machinery)". KT-2's grid already has 8 and 16
solver iterations, but with the engine's two other solver counts doubled and quadrupled as well
(ACCEPTANCE: "every solver count the engine has"). This run answers one question for the reader:
does KT-2 come out differently with that advice taken alone, 8 or 12 solver iterations and every
other setting at its default? The scene and the pass rules are the kill test's own.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import driver  # noqa: E402
import judge   # noqa: E402
import run     # noqa: E402


def main():
    lines = []

    def out(text=""):
        print(text, flush=True)
        lines.append(text)

    out("EXTRA RUN, OUTSIDE THE KILL TEST'S GRID, NOT COUNTED: KT-2 on Rapier (rapier3d 0.36.1)")
    out("with num_solver_iterations alone raised to 8 and to 12 (its documentation's advice for stacks)")
    out(run.machine())
    if not judge.negative_checks(lambda text: None):
        out("THE PASS RULES FAILED THEIR NEGATIVE CHECKS. Nothing was run.")
        return 1
    results = []
    for iters in (8, 12):
        out(f"  num_solver_iterations = {iters}, every other setting at its default")
        for n in (10, 20):
            h = driver.Harness("rapier", f"extra-i{iters}-n{n}")
            try:
                case = driver.kt2_case(h, 1, n, (f"iters={iters}",))
            finally:
                h.close()
            if n == 10:
                out(f"    settings: {case['world']}")
            first = case["settle_300"]
            out(f"    n = {n}: settle, 300 ticks: {run.settle_text(first)}: {'settled' if first['ok'] else 'NOT settled'}")
            if "settle_600" in case:
                out(f"      settle repeated with 600 ticks: {run.settle_text(case['settle_600'])}: {'settled' if case['settle_600']['ok'] else 'DID NOT SETTLE'}")
            for every in (1, 6):
                r = case["runs"][every]
                if 4 in r["broken"]:
                    out(f"      K = {every}: a value is NaN or infinite")
                    continue
                out(f"      K = {every}: largest distance from the reference {run.mm(r['max_dist'])} (limit 2.0 mm); E_first {run.mm(r['e_first'])}, "
                    f"E_last {run.mm(r['e_last'])}; largest speed {r['max_speed']:.6f} m/s (limit 0.05): "
                    f"{'would pass' if r['pass'] else 'would fail' + (' (rules ' + ', '.join(map(str, r['broken'])) + ')' if r['broken'] else ' (did not settle)')}")
            results.append({"iters": iters, "n": n, "case": case})
        both = all(r["case"]["pass"] for r in results if r["iters"] == iters)
        out(f"    with {iters} solver iterations all four runs {'WOULD PASS' if both else 'would not pass'}")
    folder = os.path.join(driver.ROOT, "results")
    with open(os.path.join(folder, "rapier-extra.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(folder, "rapier-extra.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(results, f, indent=1, default=str)
        f.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
