"""The scenes of the two kill tests, KT-2 and KT-3, run on a harness. One copy for every engine.

Source of every scene, number and input here: docs/spec/ACCEPTANCE.md section 2 (locked).
A harness (tools/comparison/rapier, jolt, box3d) only builds bodies and joints, steps, and
prints raw states. This file decides what is built and when, does the rounding of KT-2 and the
host loops of KT-3 part A, and hands the traces to judge.py.

Tick numbers: the state "at tick k" is the state after k steps; tick 0 is the scene as built.
An input "at tick k" (attach, release, a target's place) is applied to the state at tick k,
before the step that leads to tick k + 1.

Plain Python, standard library only.
"""
import math
import os
import subprocess

import judge

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))                       # tools/comparison
LOGS = os.path.join(ROOT, "target", "logs")

ENGINES = {
    "rapier": {
        "title": "Rapier (crate rapier3d 0.36.1)",
        "exe": os.path.join(ROOT, "rapier", "target", "release", "kt_rapier.exe"),
        "slop": True,
        "candidates": (("spring", "SpringJoint with rest length 0 (three linear axes coupled, force-based position motor), motor max_force 400 N"),
                       ("motors", "GenericJoint with no locked axis and a force-based position motor on each linear axis, each max_force 400 N")),
    },
    "jolt": {
        "title": "Jolt Physics v5.7.0",
        "exe": os.path.join(ROOT, "target", "build", "jolt", "kt_jolt.exe"),
        "slop": True,
        "candidates": (("sixdof", "SixDOFConstraint with every axis free and a position motor on each translation axis, each force limit 400 N"),),
    },
    "box3d": {
        "title": "Box3D v0.1.0",
        "exe": os.path.join(ROOT, "target", "build", "box3d", "kt_box3d.exe"),
        "slop": False,                                                  # B3_LINEAR_SLOP is a constant of the library
        "candidates": (("motor", "motor joint with a linear spring (5 Hz, ratio 1), maxSpringForce 400 N, no angular part"),
                       ("distance", "distance joint as a spring (5 Hz, ratio 1), length 0 asked (the engine's smallest length is 5 mm), spring force range -400 N to 400 N")),
    },
}
# How the test moves a grabber's world end (KT-3, "What counts as a grabber", point (a)).
MODES = (("anchor", "a point fixed in the world: the joint's anchor on a fixed body, moved to the target each tick"),
         ("kinematic", "a kinematic body that the test moves to the target each tick"))

FRICTION, RESTITUTION = 0.6, 0.0
GROUND = ("static", 10.0, 0.5, 10.0, 0.0, -0.5, 0.0, FRICTION, RESTITUTION)     # top face at y = 0


class HarnessError(Exception):
    pass


def fmt(word):
    return repr(word) if isinstance(word, float) else str(word)


class Harness:
    """One harness process. Commands are queued and sent when an answer is needed."""

    def __init__(self, engine, tag):
        os.makedirs(LOGS, exist_ok=True)
        self.err_path = os.path.join(LOGS, f"stderr-{engine}-{tag}.txt")
        self.err = open(self.err_path, "w", encoding="utf-8")
        exe = ENGINES[engine]["exe"]
        if not os.path.isfile(exe):
            raise HarnessError(f"the harness is not built: {exe}")
        self.proc = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err)
        self.pending = []

    def send(self, *words):
        self.pending.append(" ".join(fmt(w) for w in words))

    def ask(self, *words):
        self.send(*words)
        data = ("\n".join(self.pending) + "\n").encode("ascii")
        self.pending = []
        try:
            self.proc.stdin.write(data)
            self.proc.stdin.flush()
            line = self.proc.stdout.readline()
        except OSError as error:
            raise HarnessError(f"the harness stopped ({error}); see {self.err_path}")
        if not line:
            raise HarnessError(f"the harness stopped with exit code {self.proc.wait()}: {self.stderr_text()}")
        return line.decode("ascii").strip()

    def stderr_text(self):
        self.err.flush()
        with open(self.err_path, encoding="utf-8", errors="replace") as f:
            return " ".join(f.read().split())[:400] or "(nothing on stderr)"

    def get(self, count):
        """Returns (the raw line, one 13-value state per cube)."""
        line = self.ask("get")
        words = line.split()
        if words[0] != "s" or len(words) != 1 + 13 * count:
            raise HarnessError(f"unexpected answer to get: {line[:80]}")
        values = judge.hex_to_floats(words[1:])
        return line, [values[13 * i:13 * i + 13] for i in range(count)]

    def force(self, gid):
        words = self.ask("force", gid).split()
        return judge.hex_to_floats(words[1:4])

    def close(self):
        try:
            self.proc.stdin.write(b"quit\n")
            self.proc.stdin.flush()
            self.proc.stdin.close()
            self.proc.wait(timeout=20)
        except (OSError, subprocess.TimeoutExpired):
            self.proc.kill()
        self.err.close()


def add(a, b): return (a[0] + b[0], a[1] + b[1], a[2] + b[2])
def mul(a, s): return (a[0] * s, a[1] * s, a[2] * s)
def dist(a, b): return judge.norm(judge.sub(a, b))


# ================================================================= KT-2
def kt2_run(h, mult, n, settle_ticks, every, extra=()):
    """One run of KT-2: build, settle, then 600 ticks. every = None: reference run, no corrections.
    every = K: after every K-th step each cube's state is read, rounded and written back.
    extra: more words for the harness's `world` command; empty for every run of the kill test."""
    world = h.ask("world", 0.0, -9.81, 0.0, mult, "default", "default", "none", "anchor", *extra)
    h.send(*GROUND)
    for i in range(n):
        # side 0.5 m, 125 kg (density 1000 kg/m^3), centre (0, 0.25 + 0.5 i, 0), no rotation, no gap
        h.send("cube", i, 0.5, 125.0, 0.0, 0.25 + 0.5 * i, 0.0, FRICTION, RESTITUTION)
    _, start = h.get(n)
    pose, states, raw = None, start, ""
    for tick in range(1, settle_ticks + 1):
        h.send("step")
        raw, states = h.get(n)
        if tick == judge.KT2_SETTLED_POSE_TICK:
            pose = [s[0:3] for s in states]
    settle = judge.kt2_settle(states, pose)
    moved = [dist(a[0:3], b) for a, b in zip(start, pose)]             # tick 0 to tick 60 (D-025, K4): reported, not judged
    centres, speeds, quats, values = [], [], [], []
    for tick in range(1, 601):
        h.send("step")
        _, states = h.get(n)
        speeds.append([judge.norm(s[7:10]) for s in states])           # rule 3: after the step, before the correction
        for s in states:
            values.extend(s)
        if every and tick % every == 0:
            for i, s in enumerate(states):
                h.send("set", i, *judge.round_state(s))
            _, states = h.get(n)                                        # rule 1: the state a player would be shown
            for s in states:
                values.extend(s)
        centres.append([s[0:3] for s in states])
        quats.append([s[3:7] for s in states])
    return {"world": world, "settle": settle, "settle_raw": raw, "moved": moved, "centres": centres, "speeds": speeds,
            "quats": quats, "values": values}


def kt2_case(h, mult, n, extra=()):
    """KT-2 for one stack height at one grid point: the settle, two reference runs, K = 1 and 6."""
    out = {"n": n}
    ref = kt2_run(h, mult, n, 300, None, extra)
    out["world"] = ref["world"]
    out["settle_300"] = ref["settle"]
    out["settle_ticks"] = 300
    if not ref["settle"]["ok"]:
        # "the whole run is repeated once with 600 settle ticks"
        ref = kt2_run(h, mult, n, 600, None, extra)
        out["settle_600"] = ref["settle"]
        out["settle_ticks"] = 600
    out["settled"] = ref["settle"]["ok"]
    out["moved_0_60"] = ref["moved"]
    second = kt2_run(h, mult, n, out["settle_ticks"], None, extra)      # "Run it twice."
    out["repeat"] = judge.kt2_repeatable(ref["centres"], second["centres"])
    out["runs"] = {}
    for every in (1, 6):
        run = kt2_run(h, mult, n, out["settle_ticks"], every, extra)
        # rule 4 reads both reference runs too (gate review of Phase 2, finding F4)
        rule = judge.kt2_rule(ref["centres"], run["centres"], run["speeds"], run["values"], ref["values"] + second["values"])
        rule["same_settle_as_reference"] = run["settle_raw"] == ref["settle_raw"]
        rule["settle_ok"] = run["settle"]["ok"]
        if 4 not in rule["broken"]:
            rule["max_angle"] = max(judge.quat_angle(a, b) for r, c in zip(ref["quats"], run["quats"]) for a, b in zip(r, c))
            rule["ref_max_speed"] = max(max(tick) for tick in ref["speeds"])
        rule["pass"] = out["settled"] and run["settle"]["ok"] and not rule["broken"]
        out["runs"][every] = rule
    out["pass"] = out["settled"] and all(r["pass"] for r in out["runs"].values())
    return out


# ================================================================= KT-3
KT3_TOP = ((0.25, 0.25, 0.25), (-0.25, 0.25, -0.25), (0.25, 0.25, -0.25), (-0.25, 0.25, 0.25))      # T1 to T4
KT3_CARRY = {1: ((0.0, 0.0, 0.0),), 2: ((0.25, 0.0, 0.25), (-0.25, 0.0, -0.25)), 3: KT3_TOP[:3], 4: KT3_TOP}
KT3_DIRS = ((1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 0.0, -1.0), (0.0, 0.0, 1.0))                  # opposing pulls of part C
KT3_WALL = ("static", 0.1, 2.0, 2.0, 1.1, 0.0, 0.0, FRICTION, RESTITUTION)                         # near face: the plane x = 1.0
KT3_D_CASES = (("one grabber at the centre", ((0.0, 0.0, 0.0),)),
               ("one grabber at (-0.25, 0.25, 0.25)", ((-0.25, 0.25, 0.25),)),
               ("four grabbers at (-0.25, +-0.25, +-0.25)", ((-0.25, 0.25, 0.25), (-0.25, 0.25, -0.25), (-0.25, -0.25, 0.25), (-0.25, -0.25, -0.25))))
TICK_NS = 16_666_667


class World:
    """One grid point of KT-3 for one candidate: the arguments of the harness's `world` command."""

    def __init__(self, mult, slop, ccd, candidate, mode):
        self.mult, self.slop, self.ccd, self.candidate, self.mode = mult, slop, ccd, candidate, mode

    def build(self, h, gravity):
        return h.ask("world", *gravity, self.mult, self.slop, self.ccd, self.candidate, self.mode)


def kt3_cube(h, centre):
    # one cube of side 0.5 m and mass 20 kg, friction 0.6, restitution 0
    h.send("cube", 0, 0.5, 20.0, *centre, FRICTION, RESTITUTION)


def run_ticks(h, last_tick, inputs, after_step=None):
    """Steps to last_tick. inputs(k): the commands applied at tick k. Returns the raw line and
    the cube's state at every tick 0..last_tick."""
    raw, states = h.get(1)
    raws, trace = [raw], [states[0]]
    for k in range(last_tick):
        for command in inputs(k):
            h.send(*command)
        h.send("step")
        raw, states = h.get(1)
        raws.append(raw)
        trace.append(states[0])
        if after_step:
            after_step(k)
    return raws, trace


def p1(k):
    """Part A, target 1 at tick k (30 to 400), computed in f64."""
    if k <= 90:
        return (0.25, 0.5 + (k - 30) / 60, 0.25)
    a = 2 * math.pi * (k - 90) / 120
    return (-0.75 + math.cos(a), 1.5, 0.25 + math.sin(a))


def p2(k):
    """Part A, target 2 at tick k (150 to 400)."""
    b = 2 * (k - 150) / 60
    return add(p1(k), (0.7 * math.cos(b), 0.0, 0.7 * math.sin(b)))


def inputs_a(k):
    out = []
    if k == 30:
        out.append(("grab", 0, 0, *KT3_TOP[0], *p1(30)))
    elif 30 < k < 400:
        out.append(("target", 0, *p1(k)))
    if k == 150:
        out.append(("grab", 1, 0, *KT3_TOP[1], *p2(150)))
    elif 150 < k < 400:
        out.append(("target", 1, *p2(k)))
    if k == 400:
        out += [("release", 0), ("release", 1)]
    return out


def frames_fixed(ns):
    while True:
        yield ns


def frames_irregular():
    """Frame length in ms = 2 + (x mod 49), x from x' = (1103515245 x + 12345) mod 2^31, start
    12345, plus one 250 ms frame at frame 100 (frames are counted from 0; the long frame is an
    extra frame and does not use up a number of the sequence)."""
    x, frame = 12345, 0
    while True:
        if frame == 100:
            yield 250_000_000
        else:
            x = (1103515245 * x + 12345) % 2 ** 31
            yield (2 + x % 49) * 1_000_000
        frame += 1


HOST_LOOPS = (("600 steps, no host loop", None),
              ("frames of 1/30 s", lambda: frames_fixed(33_333_333)),
              ("frames of 1/60 s", lambda: frames_fixed(16_666_667)),
              ("frames of 1/144 s", lambda: frames_fixed(6_944_444)),
              ("irregular frames", frames_irregular))


def part_a(h, world):
    """Same inputs, same state at any host frame rate. Five runs in one process."""
    runs, loops, lifted = [], [], None
    for name, frames in HOST_LOOPS:
        world.build(h, judge.GRAVITY)
        h.send(*GROUND)
        kt3_cube(h, (0.0, 0.25, 0.0))
        raw, states = h.get(1)
        raws, trace = [raw], [states[0]]

        def tick(k):
            for command in inputs_a(k):
                h.send(*command)
            h.send("step")
            line, st = h.get(1)
            raws.append(line)
            trace.append(st[0])

        info = {"loop": name, "frames": 0, "most_ticks_in_a_frame": 0, "ticks_dropped": 0}
        if frames is None:
            for k in range(600):
                tick(k)
        else:
            # The loop adds frame time in whole nanoseconds, runs whole ticks, at most 4 per
            # frame, and drops the rest of a backlog.
            acc, done = 0, 0
            for ns in frames():
                acc += ns
                info["frames"] += 1
                owed = acc // TICK_NS
                run = min(owed, 4, 600 - done)
                for _ in range(run):
                    tick(done)
                    done += 1
                acc -= owed * TICK_NS
                info["ticks_dropped"] += max(0, owed - 4)
                info["most_ticks_in_a_frame"] = max(info["most_ticks_in_a_frame"], run)
                if done == 600:
                    break
        runs.append(raws)
        loops.append(info)
        if lifted is None:
            lifted = {"height_at_tick_300": trace[300][1], "largest_height": max(s[1] for s in trace),
                      "end": list(trace[600][0:3]), "nonfinite": any(judge.is_bad(x) for s in trace for x in s)}
    verdict = judge.kt3_a(runs)
    verdict["loops"] = loops
    verdict["cube"] = lifted
    verdict["ok"] = verdict["ok"] and not lifted["nonfinite"]
    return verdict


def part_b(h, world, n):
    """The force limit holds: n grabbers, every target jumps by (+3, +1, 0) m at tick 60."""
    world.build(h, judge.GRAVITY)
    kt3_cube(h, (0.0, 5.0, 0.0))
    base = [add((0.0, 5.0, 0.0), a) for a in KT3_CARRY[n]]

    def inputs(k):
        if k == 0:
            return [("grab", i, 0, *a, *base[i]) for i, a in enumerate(KT3_CARRY[n])]
        jump = (3.0, 1.0, 0.0) if k >= 60 else (0.0, 0.0, 0.0)
        return [("target", i, *add(p, jump)) for i, p in enumerate(base)]

    _, trace = run_ticks(h, 180, inputs)
    out = judge.kt3_b([s[7:10] for s in trace], n)
    out["n"] = n
    out["moved"] = dist(trace[180][0:3], trace[0][0:3])
    return out


def part_b_opposing(h, world):
    """Two grabbers pull apart with 3 m jumps at tick 60; grabber 2 is removed at tick 180."""
    world.build(h, judge.GRAVITY)
    kt3_cube(h, (0.0, 5.0, 0.0))
    base = [add((0.0, 5.0, 0.0), a) for a in KT3_CARRY[2]]
    jumps = ((3.0, 0.0, 0.0), (-3.0, 0.0, 0.0))
    joint = [0.0, 0.0]

    def inputs(k):
        if k == 0:
            return [("grab", i, 0, *a, *base[i]) for i, a in enumerate(KT3_CARRY[2])]
        out = [("release", 1)] if k == 180 else []
        for i in ((0, 1) if k < 180 else (0,)):
            out.append(("target", i, *(add(base[i], jumps[i]) if k >= 60 else base[i])))
        return out

    def after_step(k):
        if 60 <= k < 180:                                   # "it is recorded for ticks 60 to 179 as well"
            for i in (0, 1):
                joint[i] = max(joint[i], judge.norm(h.force(i)))

    _, trace = run_ticks(h, 240, inputs, after_step)
    vels = [s[7:10] for s in trace]
    out = judge.kt3_b(vels, 1, 180, 240)
    out["while_both_pull"] = judge.kt3_b(vels, 2, 61, 180)["max_force"]
    out["joint_reported"] = joint
    return out


def part_c(h, world, kind, n):
    """No energy blow-up. kind 'coop': every target moves +x at 1 m/s for 120 ticks. kind 'opp':
    the targets move apart at 1 m/s for 60 ticks."""
    world.build(h, judge.GRAVITY)
    kt3_cube(h, (0.0, 5.0, 0.0))
    base = [add((0.0, 5.0, 0.0), a) for a in KT3_CARRY[n]]
    stop = 180 if kind == "coop" else 120

    def inputs(k):
        if k == 0:
            return [("grab", i, 0, *a, *base[i]) for i, a in enumerate(KT3_CARRY[n])]
        d = min(max((k - 60) / 60, 0.0), (stop - 60) / 60)            # 1 m/s from tick 60 to the stop
        if kind == "coop":
            return [("target", i, *add(p, (d, 0.0, 0.0))) for i, p in enumerate(base)]
        return [("target", i, *add(p, mul(KT3_DIRS[i], d))) for i, p in enumerate(base)]

    _, trace = run_ticks(h, stop + 720, inputs)
    ke = [judge.kinetic_energy(s[7:10], s[10:13]) for s in trace]
    out = judge.kt3_c(ke, [judge.norm(s[7:10]) for s in trace], stop)
    out["kind"], out["n"], out["stop"] = kind, n, stop
    # Reported, not judged: the first tick from which the kinetic energy stays under the limit.
    over = [k for k, e in enumerate(ke) if not e < judge.KT3_C_KE]
    out["under_from"] = (over[-1] + 1 if over else 0) if (not over or over[-1] < stop + 720) else None
    return out


def part_d(h, world, anchors):
    """Pressed into a wall at maximum force. Gravity off."""
    world.build(h, (0.0, 0.0, 0.0))
    h.send(*KT3_WALL)
    kt3_cube(h, (0.5, 0.0, 0.0))
    targets = [add(add((0.5, 0.0, 0.0), a), (2.0, 0.0, 0.0)) for a in anchors]

    def inputs(k):
        if k == 0:
            return [("grab", i, 0, *a, *targets[i]) for i, a in enumerate(anchors)]
        return [("target", i, *t) for i, t in enumerate(targets)]

    _, trace = run_ticks(h, 600, inputs)
    if any(judge.is_bad(x) for s in trace for x in s):
        return {"ok": False, "late": float("nan"), "early": float("nan"), "centre_x": float("nan")}
    out = judge.kt3_d([judge.cube_overlap(s[0:3], s[3:7]) for s in trace], [s[0] for s in trace])
    out["end_x"] = trace[600][0]
    return out


def kt3_point(engine, world, tag):
    """KT-3, parts A to D, at one grid point for one candidate. Each part in its own process, so
    a harness that stops in one part does not take the others with it."""
    out = {"parts": {}, "failed": []}

    def guarded(name, fn):
        h = None
        try:
            h = Harness(engine, f"{tag}-{name}")
            out["world"] = world.build(h, judge.GRAVITY)
            return fn(h)
        except HarnessError as error:
            return {"error": str(error)}
        finally:
            if h:
                h.close()

    a = guarded("A", lambda h: part_a(h, world))
    out["parts"]["A"] = a
    if not a.get("ok"):
        out["failed"].append("A")
    b = guarded("B", lambda h: [part_b(h, world, n) for n in (1, 2, 3, 4)] + [part_b_opposing(h, world)])
    out["parts"]["B"] = b
    if isinstance(b, dict) or any(r["verdict"] != "pass" for r in b):
        out["failed"].append("B")
    c = guarded("C", lambda h: [part_c(h, world, "coop", n) for n in (1, 2, 3, 4)] + [part_c(h, world, "opp", n) for n in (2, 4)])
    out["parts"]["C"] = c
    if isinstance(c, dict) or any(not r["ok"] for r in c):
        out["failed"].append("C")
    d = guarded("D", lambda h: [dict(part_d(h, world, anchors), case=name) for name, anchors in KT3_D_CASES])
    out["parts"]["D"] = d
    if isinstance(d, dict) or any(not r["ok"] for r in d):
        out["failed"].append("D")
    out["pass"] = not out["failed"]
    return out
