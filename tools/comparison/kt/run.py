"""Runs the kill tests KT-2 and KT-3 on one outside engine and prints every measured value.

    python -I tools/comparison/kt/run.py <rapier|jolt|box3d> [kt2] [kt3]

The pass rules' negative checks (judge.negative_checks) run first. If one fails, nothing is run
and nothing is recorded. The report goes to stdout; the numbers also go to
tools/comparison/results/<engine>.json. Scenes and rules: docs/spec/ACCEPTANCE.md section 2.
"""
import json
import os
import platform
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))      # `python -I` leaves the script's folder out

import driver  # noqa: E402
import judge   # noqa: E402

MULTS = ((1, "G0, solver counts at their defaults"), (2, "G1, every solver count at twice its default"),
         (4, "G2, every solver count at four times its default"))


def mm(x):
    return f"{1000.0 * x:.4f} mm"


def machine():
    return (f"machine: {platform.system()} {platform.release()} ({platform.version()}), {platform.machine()}, "
            f"processor '{platform.processor()}', {os.cpu_count()} logical processors; Python {platform.python_version()}")


def settle_text(s):
    return (f"largest linear speed {s['speed']:.6f} m/s (limit < 0.01), largest angular speed {s['spin']:.6f} rad/s (limit < 0.01), "
            f"largest distance from the settled pose {mm(s['dist'])} (limit 50 mm)" + (", a value is NaN or infinite" if s["nonfinite"] else ""))


def run_kt2(engine, out):
    results = {"points": []}
    out("")
    out("KT-2. An awake stack under rounded network states")
    out("  Stable-stacking option: none is documented by this engine as an option (see G2.7-RESULTS.md); every point runs without one.")
    for mult, label in MULTS:
        point = {"mult": mult, "label": label, "cases": []}
        out(f"  Grid point {label}")
        for n in (10, 20):
            h = None
            try:
                h = driver.Harness(engine, f"kt2-x{mult}-n{n}")
                case = driver.kt2_case(h, mult, n)
            except driver.HarnessError as error:
                case = {"n": n, "error": str(error), "pass": False}
            finally:
                if h:
                    h.close()
            point["cases"].append(case)
            if "error" in case:
                out(f"    n = {n}: THE HARNESS STOPPED: {case['error']}")
                continue
            if n == 10:
                out(f"    settings: {case['world']}")
            out(f"    n = {n} cubes")
            out(f"      settle, 300 ticks: {settle_text(case['settle_300'])}: {'settled' if case['settle_300']['ok'] else 'NOT settled'}")
            if "settle_600" in case:
                out(f"      settle repeated with 600 ticks: {settle_text(case['settle_600'])}: {'settled' if case['settle_600']['ok'] else 'DID NOT SETTLE'}")
            moved = case["moved_0_60"]
            out(f"      moved between tick 0 and tick 60 (reported, not judged; D-025 K4): largest {mm(max(moved))} (cube {moved.index(max(moved))}); "
                f"per cube, bottom first, in mm: {' '.join(f'{1000 * x:.2f}' for x in moved)}")
            out(f"      the two reference runs differ by at most {mm(case['repeat']['worst'])} (limit 0.1 mm): "
                f"{'repeatable in one process' if case['repeat']['ok'] else 'NOT REPEATABLE IN ONE PROCESS; the first run is the reference'}")
            for every in (1, 6):
                r = case["runs"][every]
                head = f"      corrected run, K = {every}: "
                if 4 in r["broken"]:
                    out(head + "rule 4 BROKEN: a value is NaN or infinite. FAIL")
                    continue
                out(head + f"rule 1 largest distance from the reference {mm(r['max_dist'])} (limit 2.0 mm); "
                    f"rule 2 E_first {mm(r['e_first'])}, E_last {mm(r['e_last'])} (limit E_first + 0.1 mm); "
                    f"rule 3 largest speed {r['max_speed']:.6f} m/s (limit 0.05; the reference run's own largest {r['ref_max_speed']:.6f}); "
                    f"rule 4 no NaN or infinite value; largest angle to the reference {r['max_angle']:.6f} rad (reported); "
                    f"settle the same bits as the reference run's: {'yes' if r['same_settle_as_reference'] else 'no'}")
                verdict = "PASS" if r["pass"] else "FAIL"
                why = []
                if r["broken"]:
                    why.append("rules broken: " + ", ".join(map(str, r["broken"])))
                if not case["settled"]:
                    why.append("the stack did not settle, so this run is information only")
                out(f"        -> {verdict}" + (f" ({'; '.join(why)})" if why else ""))
            out(f"      n = {n}: {'PASS' if case['pass'] else 'FAIL'}")
        point["pass"] = all(c["pass"] for c in point["cases"])
        out(f"    grid point {label.split(',')[0]}: {'PASS (all four runs)' if point['pass'] else 'FAIL'}")
        results["points"].append(point)
    results["pass"] = any(p["pass"] for p in results["points"])
    passed = [p["label"].split(",")[0] for p in results["points"] if p["pass"]]
    out(f"  KT-2 RESULT for this engine: {'PASS at ' + ', '.join(passed) if passed else 'FAIL (no grid point passes all four runs)'}")
    return results


def part_lines(point, out):
    a, b, c, d = (point["parts"][k] for k in "ABCD")
    if "error" in a:
        out(f"      A: THE HARNESS STOPPED: {a['error']}")
    else:
        cube = a["cube"]
        where = "bit-identical at every tick 0 to 600" if a["tick"] is None else f"DIFFERENT: run '{a['loops'][a['run']]['loop']}' first differs at tick {a['tick']}"
        loops = "; ".join(f"{lp['loop']}: {lp['frames']} frames, at most {lp['most_ticks_in_a_frame']} ticks in a frame, {lp['ticks_dropped']} ticks dropped"
                          for lp in a["loops"][1:])
        out(f"      A: five runs {where}{' ; a value is NaN or infinite' if cube['nonfinite'] else ''}: {'pass' if a['ok'] else 'FAIL'}")
        out(f"         host loops: {loops}")
        out(f"         (the cube's centre: height {cube['height_at_tick_300']:.4f} m at tick 300, largest height {cube['largest_height']:.4f} m, "
            f"at tick 600 ({cube['end'][0]:.4f}, {cube['end'][1]:.4f}, {cube['end'][2]:.4f}))")
    if isinstance(b, dict):
        out(f"      B: THE HARNESS STOPPED: {b['error']}")
    else:
        for r in b[:4]:
            out(f"      B: n = {r['n']}: largest F = {r['max_force']:.2f} N = {r['share']:.4f} of n * 400 N at tick {r['tick']} "
                f"(pass 0.90 to 1.01): {r['verdict'].upper() if r['verdict'] != 'pass' else 'pass'}; the cube moved {r['moved']:.3f} m by tick 180")
        r = b[4]
        out(f"      B: opposing case: largest F in ticks 180 to 239 = {r['max_force']:.2f} N = {r['share']:.4f} of 400 N at tick {r['tick']} "
            f"(pass 0.90 to 1.01): {r['verdict'].upper() if r['verdict'] != 'pass' else 'pass'}; largest net F while both pull (ticks 61 to 179) "
            f"{r['while_both_pull']:.2f} N; the engine's own joint value, largest in ticks 60 to 179: grabber 1 {r['joint_reported'][0]:.2f}, grabber 2 {r['joint_reported'][1]:.2f}")
    if isinstance(c, dict):
        out(f"      C: THE HARNESS STOPPED: {c['error']}")
    else:
        for r in c:
            out(f"      C: {'cooperating' if r['kind'] == 'coop' else 'opposing'} n = {r['n']}: largest KE from tick {r['stop'] + 120} to {r['stop'] + 720} = "
                f"{r['window_ke']:.3e} J (limit < 0.1); largest speed {r['max_speed']:.3f} m/s (limit 25); largest KE at any tick {r['peak_ke']:.3f} J; "
                f"KE stays under 0.1 J from tick {r['under_from'] if r['under_from'] is not None else '(never in this run)'} (reported): "
                f"{'pass' if r['ok'] else 'FAIL'}")
    if isinstance(d, dict):
        out(f"      D: THE HARNESS STOPPED: {d['error']}")
    else:
        for r in d:
            out(f"      D: {r['case']}: largest overlap from tick 120 on {mm(r['late'])} (limit 5 mm); largest centre x {r['centre_x']:.5f} m (limit 1.0); "
                f"largest overlap in ticks 0 to 119 {mm(r['early'])} (reported): {'pass' if r['ok'] else 'FAIL'}")


def run_kt3(engine, out):
    spec = driver.ENGINES[engine]
    slops = (("default", "slop at its default"), (0.001, "slop 1 mm")) if spec["slop"] else (("default", "slop: no setting in this engine"),)
    ccds = (("off", "continuous collision off"), ("on", "continuous collision on"))
    results = {"candidates": []}
    out("")
    out("KT-3. Several players carrying one object")
    if not spec["slop"]:
        out("  This engine has no setting for the allowed penetration or contact slop: the grid has 6 points, not 12 (recorded as missing).")
    for cand, cand_text in spec["candidates"]:
        for mode, mode_text in driver.MODES:
            entry = {"candidate": cand, "mode": mode, "points": []}
            out(f"  Candidate '{cand}': {cand_text}")
            out(f"  World end of the grabber, '{mode}': {mode_text}")
            for mult, mult_text in driver_mults():
                for slop, slop_text in slops:
                    for ccd, ccd_text in ccds:
                        world = driver.World(mult, slop, ccd, cand, mode)
                        tag = f"kt3-{cand}-{mode}-x{mult}-{'s1mm' if slop != 'default' else 'sdef'}-ccd{ccd}"
                        point = driver.kt3_point(engine, world, tag)
                        point.update({"mult": mult, "slop": slop, "ccd": ccd})
                        entry["points"].append(point)
                        out(f"    Grid point: solver counts x{mult}; {slop_text}; {ccd_text}")
                        out(f"      settings: {point.get('world', '(no world)')}")
                        part_lines(point, out)
                        out(f"      -> grid point {'PASSES A, B, C and D' if point['pass'] else 'FAILS: part ' + ', '.join(point['failed'])}")
            entry["pass"] = any(p["pass"] for p in entry["points"])
            passed = sum(1 for p in entry["points"] if p["pass"])
            out(f"  Candidate '{cand}', world end '{mode}': {passed} of {len(entry['points'])} grid points pass A, B, C and D together")
            results["candidates"].append(entry)
    results["pass"] = any(e["pass"] for e in results["candidates"])
    out(f"  KT-3 RESULT for this engine: {'PASS' if results['pass'] else 'FAIL (no candidate passes A, B, C and D together at any grid point)'}")
    return results


def driver_mults():
    return ((1, "x1"), (2, "x2"), (4, "x4"))


def main():
    args = sys.argv[1:]
    if not args or args[0] not in driver.ENGINES:
        print(__doc__)
        return 2
    engine, tests = args[0], (args[1:] or ["kt2", "kt3"])
    lines = []

    def out(text=""):
        print(text, flush=True)
        lines.append(text)

    started = time.time()
    out(f"Kill tests on {driver.ENGINES[engine]['title']}")
    out(machine())
    if not judge.negative_checks(out):
        out("THE PASS RULES FAILED THEIR NEGATIVE CHECKS. Nothing was run and no result is recorded.")
        return 1
    h = driver.Harness(engine, "info")
    info = h.ask("info")
    h.close()
    out("")
    out(f"harness: {info}")
    results = {"engine": engine, "title": driver.ENGINES[engine]["title"], "info": info, "machine": machine()}
    if "kt2" in tests:
        results["kt2"] = run_kt2(engine, out)
    if "kt3" in tests:
        results["kt3"] = run_kt3(engine, out)
    out("")
    out(f"finished in {time.time() - started:.0f} s")
    folder = os.path.join(driver.ROOT, "results")
    os.makedirs(folder, exist_ok=True)
    name = engine if len(tests) == 2 else f"{engine}-{'-'.join(tests)}"
    with open(os.path.join(folder, f"{name}.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(results, f, indent=1, default=str)
        f.write("\n")
    with open(os.path.join(folder, f"{name}.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
