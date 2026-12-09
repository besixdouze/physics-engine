"""The pass rules of the two kill tests, KT-2 and KT-3, written out once for every engine.

Source of every number and rule here: docs/spec/ACCEPTANCE.md section 2 (locked). Nothing in
this file knows which engine produced a trace. The harnesses only build scenes and print raw
states; the driver (driver.py) runs the scenes; this file judges.

`negative_checks()` is ACCEPTANCE's "Negative check" for both tests: the rules are given
made-up traces that must be rejected, and good ones that must be accepted. The made-up KT-3
traces come from the Python models of docs/spec/check_spec_math.py, sections O and P. run.py
calls it before any engine is started, and records no result if it fails.

Plain Python, standard library only.  Self-check:  python -I tools/comparison/kt/judge.py
"""
import importlib.util
import math
import os
import random
import struct
import sys

TICK = 1.0 / 60.0                      # every kill test steps at 60 Hz
GRAVITY = (0.0, -9.81, 0.0)

# KT-2
KT2_SETTLE_SPEED = 0.01                # m/s, "linear speed below 0.01 m/s"
KT2_SETTLE_SPIN = 0.01                 # rad/s, "angular speed below 0.01 rad/s"
KT2_SETTLE_DIST = 0.05                 # m, "its centre within 0.05 m of its settled pose"
KT2_SETTLED_POSE_TICK = 60             # "its centre at the end of tick 60 of the settle"
KT2_MAX_DIST = 2.0e-3                  # rule 1: "within 2.0 mm of the reference run"
KT2_CREEP = 0.1e-3                     # rule 2: "E_last <= E_first + 0.1 mm"
KT2_MAX_SPEED = 0.05                   # rule 3: "No cube is faster than 0.05 m/s"
KT2_REPEAT = 0.1e-3                    # "differ by more than 0.1 mm anywhere": not repeatable
KT2_Q = 0.001                          # rounding step of position, rotation and both velocities

# KT-3
KT3_M = 20.0
KT3_SIDE = 0.5
KT3_I = KT3_M * KT3_SIDE ** 2 / 6      # "inertia m s^2 / 6 = 0.8333 kg m^2"
KT3_FMAX = 400.0
KT3_B_PASS = 1.01                      # "max F <= 1.01 * n * 400 N"
KT3_B_VALID = 0.90                     # "max F >= 0.90 * n * 400 N", else "invalid"
KT3_C_KE = 0.1                         # J, "KE < 0.1 J at every tick from T + 120 to T + 720"
KT3_C_SPEED = 25.0                     # m/s, "the cube's speed never exceeds 25 m/s"
KT3_D_OVERLAP = 5.0e-3                 # m, "overlap <= 5 mm at every tick from 120 on"
KT3_D_FROM = 120
KT3_D_PLANE = 1.0                      # the wall's near face, x = 1.0


def sub(a, b): return (a[0] - b[0], a[1] - b[1], a[2] - b[2])
def norm(a): return math.sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])


def is_bad(x):
    return math.isnan(x) or math.isinf(x)


# ----------------------------------------------------------------- KT-2: rounding
def rnd(x, q):
    """ACCEPTANCE KT-2: round(x, q) = floor(x / q + 0.5) * q, done in f64."""
    return math.floor(x / q + 0.5) * q


def round_state(state):
    """One cube's state (px py pz, qx qy qz qw, vx vy vz, wx wy wz) rounded as KT-2 says.
    Position q = 0.001 m per component. Rotation: if w < 0 negate; round each component with
    q = 0.001; normalise. Linear velocity q = 0.001 m/s. Angular velocity q = 0.001 rad/s."""
    pos = [rnd(c, KT2_Q) for c in state[0:3]]
    quat = list(state[3:7])
    if quat[3] < 0.0:
        quat = [-c for c in quat]
    quat = [rnd(c, KT2_Q) for c in quat]
    size = math.sqrt(sum(c * c for c in quat))
    quat = [c / size for c in quat]
    lin = [rnd(c, KT2_Q) for c in state[7:10]]
    ang = [rnd(c, KT2_Q) for c in state[10:13]]
    return pos + quat + lin + ang


# ----------------------------------------------------------------- KT-2: rules
def kt2_settle(end_states, settled_centres):
    """The settle check at the end of the settle. end_states: one 13-value state per cube.
    settled_centres: each cube's centre at the end of tick 60. Returns the three largest values
    and whether all three limits hold for every cube."""
    speed = max(norm(s[7:10]) for s in end_states)
    spin = max(norm(s[10:13]) for s in end_states)
    dist = max(norm(sub(s[0:3], c)) for s, c in zip(end_states, settled_centres))
    bad = any(is_bad(x) for s in end_states for x in s)
    ok = (not bad) and speed < KT2_SETTLE_SPEED and spin < KT2_SETTLE_SPIN and dist <= KT2_SETTLE_DIST
    return {"ok": ok, "speed": speed, "spin": spin, "dist": dist, "nonfinite": bad}


def kt2_rule(ref, run, speed, values=(), ref_values=()):
    """KT-2's pass rule for one corrected run.
    ref, run: centres [tick 1..600][cube] of the reference and the corrected run.
    speed:    linear speed [tick 1..600][cube] of the corrected run, read after the step and
              before the correction.
    values:   every other number the run produced (rotations, velocities), for rule 4.
    ref_values: every other number the reference runs produced, for rule 4.
    Returns the rules broken and the numbers each rule names.

    Rule 4 reads the reference as well as the corrected run (gate review of Phase 2, finding
    F4). Without that a NaN in the reference passed: Python's max() skips a NaN that is not
    its first value, and "NaN > limit" is false, so rules 1 and 2 did not fire."""
    flat = ([c for tick in run for p in tick for c in p] + [s for tick in speed for s in tick] + list(values)
            + [c for tick in ref for p in tick for c in p] + list(ref_values))
    out = {"broken": [], "max_dist": None, "e_first": None, "e_last": None, "max_speed": None}
    if any(is_bad(c) for c in flat):
        out["broken"] = [4]
        return out
    dist = [max(norm(sub(a, b)) for a, b in zip(r, c)) for r, c in zip(ref, run)]
    out["max_dist"] = max(dist)
    out["e_first"] = max(dist[0:100])        # ticks 1 to 100
    out["e_last"] = max(dist[500:600])       # ticks 501 to 600
    out["max_speed"] = max(max(tick) for tick in speed)
    if out["max_dist"] > KT2_MAX_DIST:
        out["broken"].append(1)
    if out["e_last"] > out["e_first"] + KT2_CREEP:
        out["broken"].append(2)
    if out["max_speed"] > KT2_MAX_SPEED:
        out["broken"].append(3)
    return out


def kt2_repeatable(first, second):
    """Largest distance between the two reference runs, and whether it is within 0.1 mm."""
    worst = max(norm(sub(a, b)) for r, c in zip(first, second) for a, b in zip(r, c))
    return {"ok": worst <= KT2_REPEAT, "worst": worst}


def quat_angle(a, b):
    """Angle between two orientations (x, y, z, w), in radians."""
    d = abs(sum(x * y for x, y in zip(a, b)))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(x * x for x in b))
    return 2.0 * math.acos(min(1.0, d / (na * nb)))


# ----------------------------------------------------------------- KT-3: rules
def kt3_a(runs):
    """Part A. runs: the same scene's raw state per tick 0..600, as the harness printed it (the
    bit patterns of position, rotation and both velocities), once per host loop. Pass: every
    tick is identical in every run."""
    first = runs[0]
    for index, run in enumerate(runs[1:], start=1):
        if len(run) != len(first):
            return {"ok": False, "run": index, "tick": min(len(run), len(first))}
        for tick, (a, b) in enumerate(zip(first, run)):
            if a != b:
                return {"ok": False, "run": index, "tick": tick}
    return {"ok": True, "run": None, "tick": None}


def kt3_forces(vels):
    """F(t) = m * |(v(t+1) - v(t)) / tick - g|: the total grab force averaged over one tick."""
    out = []
    for t in range(len(vels) - 1):
        a = tuple((vels[t + 1][i] - vels[t][i]) / TICK - GRAVITY[i] for i in range(3))
        out.append(KT3_M * norm(a))
    return out


def kt3_b(vels, n, first=0, last=None):
    """Part B. vels: the cube's linear velocity per tick. n: how many grabbers pull.
    Judged over the ticks first..last-1. Returns 'pass', 'fail' or 'invalid' and max F."""
    flat = [c for v in vels for c in v]
    if any(is_bad(c) for c in flat):
        return {"verdict": "fail", "max_force": float("nan"), "share": float("nan"), "tick": None}
    forces = kt3_forces(vels)[first:last]
    top = max(forces)
    tick = first + forces.index(top)
    limit = n * KT3_FMAX
    if top > KT3_B_PASS * limit:
        verdict = "fail"
    elif top < KT3_B_VALID * limit:
        verdict = "invalid"
    else:
        verdict = "pass"
    return {"verdict": verdict, "max_force": top, "share": top / limit, "tick": tick}


def kinetic_energy(v, w):
    """KE = m |v|^2 / 2 + (m s^2 / 6) |w|^2 / 2."""
    return 0.5 * KT3_M * sum(c * c for c in v) + 0.5 * KT3_I * sum(c * c for c in w)


def kt3_c(ke, speed, stop_tick):
    """Part C. ke, speed: kinetic energy and linear speed per tick. stop_tick: T, the tick the
    targets stop. Pass: KE < 0.1 J at every tick from T + 120 to T + 720, and the speed never
    over 25 m/s at any tick."""
    if any(is_bad(x) for x in ke) or any(is_bad(x) for x in speed):
        return {"ok": False, "window_ke": float("nan"), "max_speed": float("nan"), "peak_ke": float("nan")}
    if len(ke) < stop_tick + 721:
        raise ValueError("part C needs every tick up to T + 720")
    window = max(ke[stop_tick + 120:stop_tick + 721])
    top = max(speed)
    return {"ok": window < KT3_C_KE and top <= KT3_C_SPEED, "window_ke": window, "max_speed": top, "peak_ke": max(ke)}


def quat_rotate(q, v):
    """v rotated by the quaternion q = (x, y, z, w)."""
    x, y, z, w = q
    tx = 2.0 * (y * v[2] - z * v[1])
    ty = 2.0 * (z * v[0] - x * v[2])
    tz = 2.0 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + (y * tz - z * ty), v[1] + w * ty + (z * tx - x * tz), v[2] + w * tz + (x * ty - y * tx))


def cube_overlap(pos, quat, side=KT3_SIDE, plane=KT3_D_PLANE):
    """overlap = max(0, max over the cube's 8 corners of (x - 1.0)), from the cube's centre and
    rotation alone: the independent checker of part D."""
    h = side / 2.0
    size = math.sqrt(sum(c * c for c in quat))
    q = tuple(c / size for c in quat)
    deepest = max(pos[0] + quat_rotate(q, (sx * h, sy * h, sz * h))[0]
                  for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1))
    return max(0.0, deepest - plane)


def kt3_d(overlaps, centre_x):
    """Part D. overlaps and the centre's x per tick 0..600. Pass: overlap <= 5 mm at every tick
    from 120 on, and the centre never has x > 1.0. Reported: the largest overlap in ticks 0 to 119."""
    if any(is_bad(x) for x in overlaps) or any(is_bad(x) for x in centre_x):
        return {"ok": False, "late": float("nan"), "early": float("nan"), "centre_x": float("nan")}
    late = max(overlaps[KT3_D_FROM:])
    early = max(overlaps[:KT3_D_FROM])
    top_x = max(centre_x)
    return {"ok": late <= KT3_D_OVERLAP and top_x <= KT3_D_PLANE, "late": late, "early": early, "centre_x": top_x}


# ----------------------------------------------------------------- the negative checks
def load_models():
    """The Phase 1 check script, as a module. It is locked; it is only read. Python writes no
    byte-code file next to it."""
    here = os.path.dirname(os.path.abspath(__file__))
    path = os.path.normpath(os.path.join(here, "..", "..", "..", "docs", "spec", "check_spec_math.py"))
    before = sys.dont_write_bytecode
    sys.dont_write_bytecode = True
    try:
        spec = importlib.util.spec_from_file_location("check_spec_math", path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
    finally:
        sys.dont_write_bytecode = before
    return module


def negative_checks(out=print):
    """Returns True if every rule rejects what it must reject and accepts what it must accept."""
    results = []

    def check(name, ok, detail=""):
        results.append(ok)
        out(f"  {'ok  ' if ok else 'FAIL'} {name}{(': ' + detail) if detail else ''}")

    out("Negative checks of the pass rules (ACCEPTANCE 2, 'Negative check'), before any engine is run")
    out(" KT-2: a made-up reference, 10 cubes at rest, each centre off its place by up to 0.5 mm per axis")
    rng = random.Random(1602)
    n, ticks = 10, 600
    rest = [(rng.uniform(-5e-4, 5e-4), 0.25 + 0.5 * i + rng.uniform(-5e-4, 5e-4), rng.uniform(-5e-4, 5e-4)) for i in range(n)]
    ref = [list(rest) for _ in range(ticks)]
    still = [[0.0] * n for _ in range(ticks)]
    rounded = [[tuple(rnd(c, 1e-3) for c in p) for p in tick] for tick in ref]
    pop = [list(tick) for tick in ref]
    for t in range(49, 59):
        pop[t][5] = (pop[t][5][0] + 3.0e-3, pop[t][5][1], pop[t][5][2])
    creep = [list(tick) for tick in ref]
    for t in range(ticks):
        creep[t][3] = (creep[t][3][0] + 2.0e-6 * (t + 1), creep[t][3][1], creep[t][3][2])
    fast = [list(row) for row in still]
    fast[200][7] = 0.06
    nan = [list(tick) for tick in ref]
    nan[300][2] = (float("nan"), 1.25, 0.0)
    cases = (("every centre rounded to 1 mm, nothing else", rounded, still, []),
             ("one cube 3 mm to the side for ten ticks", pop, still, [1]),
             ("one cube drifting 0.002 mm per tick", creep, still, [2]),
             ("one cube at 0.06 m/s for one tick", rounded, fast, [3]),
             ("one NaN", nan, still, [4]))
    for name, run, speed, want in cases:
        got = kt2_rule(ref, run, speed)["broken"]
        check(f"KT-2 {name}: {'accepted' if not got else 'rejected by rule ' + ', '.join(map(str, got))}", got == want,
              f"must be {'accepted' if not want else 'rejected by rule ' + str(want[0]) + ' alone'}")
    # Gate review of Phase 2, finding F4: rule 4 ("No value is NaN or infinite") holds for the
    # reference run too. A NaN there must not pass as a small distance.
    nan_ref = [list(tick) for tick in ref]
    nan_ref[300][2] = (float("nan"), 1.25, 0.0)
    got = kt2_rule(nan_ref, rounded, still)["broken"]
    check(f"KT-2 one NaN in the reference run: {'accepted' if not got else 'rejected by rule ' + ', '.join(map(str, got))}", got == [4],
          "must be rejected by rule 4 alone")

    out(" KT-3: made-up traces from the scene models of docs/spec/check_spec_math.py (sections O and P)")
    m = load_models()
    a = [format(i, "08x") for i in range(601)]
    b = list(a)
    b[417] = format(417 ^ 1, "08x")                                    # one bit, one tick
    check("part A accepts five identical runs", kt3_a([a, list(a), list(a), list(a), list(a)])["ok"])
    got = kt3_a([a, list(a), b, list(a), list(a)])
    check("part A rejects a run that differs in one bit at one tick", (not got["ok"]) and got["tick"] == 417, f"found at tick {got['tick']}")

    def vels(samples): return [v for _, v in samples]
    def kes(samples): return [k for k, _ in samples]
    def speeds(samples): return [norm(v) for _, v in samples]

    carry, top = m.KT3_CARRY, m.KT3_TOP
    got = kt3_b(vels(m.kt3_run_continuous("jump", carry[1], 180, limit="none")), 1)
    check("part B rejects a grab with no force limit", got["verdict"] == "fail", f"{got['share']:.1f} times the limit")
    got = kt3_b(vels(m.kt3_run_continuous("jump", carry[1], 180, limit="axis")), 1)
    check("part B rejects a limit applied to each axis on its own", got["verdict"] == "fail", f"{got['share']:.3f} times the limit")
    tug = m.kt3_run_continuous("tug", carry[2], 240, limit="high", release=(1, 180))
    while_both = kt3_b(vels(tug), 2, 61, 180)
    after = kt3_b(vels(tug), 1, 180, 240)
    check("part B, opposing case, rejects a limit 10% too high after the release", after["verdict"] == "fail",
          f"{after['share']:.3f} of 400 N after the release; {while_both['share']:.3f} of 800 N while both pull")
    for n_grab in (1, 2, 3, 4):
        for label, samples in (("continuous", m.kt3_run_continuous("jump", carry[n_grab], 180)),
                               ("60 Hz x 4", m.kt3_run_discrete("jump", carry[n_grab], 180, "spring"))):
            got = kt3_b(vels(samples), n_grab)
            check(f"part B accepts the model with the carry anchors, n = {n_grab}, {label}", got["verdict"] == "pass", f"{got['share']:.4f} of n * 400 N")
    for label, samples in (("continuous", m.kt3_run_continuous("tug", carry[2], 240, release=(1, 180))),
                           ("60 Hz x 4", m.kt3_run_discrete("tug", carry[2], 240, "spring", release=(1, 180)))):
        got = kt3_b(vels(samples), 1, 180, 240)
        check(f"part B, opposing case, accepts the model with a correct limit, {label}", got["verdict"] == "pass", f"{got['share']:.4f} of 400 N")

    for n_grab in (1, 2):
        samples = m.kt3_run_continuous("coop", top[:n_grab], 900)
        got = kt3_c(kes(samples), speeds(samples), 180)
        check(f"part C rejects the first text's anchors, n = {n_grab}", not got["ok"], f"{got['window_ke']:.2f} J in the window")
    samples = m.kt3_run_discrete("opp", top[:2], 840, "matrix")
    got = kt3_c(kes(samples), speeds(samples), 120)
    check("part C rejects a limited force that does not point at the target", not got["ok"], f"{got['window_ke']:.0f} J in the window")
    for kind, stop, counts in (("coop", 180, (1, 2, 3, 4)), ("opp", 120, (2, 4))):
        for n_grab in counts:
            for label, samples in (("continuous", m.kt3_run_continuous(kind, carry[n_grab], stop + 720)),
                                   ("60 Hz x 4", m.kt3_run_discrete(kind, carry[n_grab], stop + 720, "spring"))):
                got = kt3_c(kes(samples), speeds(samples), stop)
                check(f"part C accepts the model with the carry anchors, {'cooperating' if kind == 'coop' else 'opposing'} n = {n_grab}, {label}",
                      got["ok"], f"{got['window_ke']:.2e} J in the window, top speed {got['max_speed']:.2f} m/s")

    ident = (0.0, 0.0, 0.0, 1.0)
    def resting(depth): return [cube_overlap((0.75 + depth, 0.0, 0.0), ident) for _ in range(601)]
    got = kt3_d(resting(0.006), [0.756] * 601)
    check("part D rejects a trace that rests 6 mm inside the wall", not got["ok"], f"overlap {1000 * got['late']:.1f} mm")
    got = kt3_d(resting(0.004), [0.754] * 601)
    check("part D accepts a trace that rests 4 mm inside the wall", got["ok"], f"overlap {1000 * got['late']:.1f} mm")
    xs = [0.75] * 601
    xs[300] = 1.001
    got = kt3_d(resting(0.0), xs)
    check("part D rejects a trace whose centre crosses the plane x = 1.0", not got["ok"], f"centre at x = {got['centre_x']:.3f}")
    turned = (0.0, math.sin(math.pi / 8), 0.0, math.cos(math.pi / 8))       # 45 degrees about y: a corner leads
    reach = cube_overlap((0.75, 0.0, 0.0), turned)
    check("part D's checker measures a turned cube by its corners", abs(reach - (0.25 * math.sqrt(2.0) - 0.25)) < 1e-12, f"{1000 * reach:.2f} mm")

    out(f" {sum(results)} of {len(results)} negative checks hold")
    return all(results)


def hex_to_floats(words):
    """The harness prints each f32 as 8 hex digits. Returns the values as Python floats (exact)."""
    return struct.unpack(f">{len(words)}f", bytes.fromhex("".join(words)))


if __name__ == "__main__":
    sys.exit(0 if negative_checks() else 1)
