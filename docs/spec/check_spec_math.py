#!/usr/bin/env python3
"""Numeric checks for docs/spec/MATH.md and docs/spec/ACCEPTANCE.md (Phase 1).

NOT engine code. Plain Python 3.9+, standard library only, fixed seeds.
Run:  python -I docs/spec/check_spec_math.py            (a few minutes; the slow sweeps say NOT RUN)
      python -I docs/spec/check_spec_math.py --full     (every check; about half an hour)
      Section letters after it run those sections only, for example:  --full u

Three kinds of line:
  [independent]  integrates the equations of motion, or a volume integral, with a method that
                 does not use the formula under test, and compares with the formula.
  [arithmetic]   only evaluates a formula. It shows numbers; it does not prove the formula.
  [model]        a small Python model of an update rule that MATH.md specifies (for example the
                 gyroscopic step). It shows what the specified rule does in double precision.
                 It is not the engine, and no acceptance value is copied from it without saying so.
In sections A to Q, a check that would otherwise only evaluate a formula on this script's own constants also
reads the number the document prints, out of the document's own text (quoted() and agrees() below), and fails
if the two differ. That still does not prove the formula: it proves that the document quotes what the formula
gives. docs/phases/phase-01/check_spec_math_mutations.py makes each of these checks fail on purpose.
The script exits with code 1 if any internal check fails.
"""
import math
import os
import random
import re
import struct
import sys

FAILS = []


def check(name, ok, detail=""):
    if not ok:
        FAILS.append(name)
    print(f"    {'ok  ' if ok else 'FAIL'} {name}{(': ' + detail) if detail else ''}")


# ----------------------------------------------------------------- small vector helpers
def add(a, b): return (a[0] + b[0], a[1] + b[1], a[2] + b[2])
def sub(a, b): return (a[0] - b[0], a[1] - b[1], a[2] - b[2])
def mul(a, s): return (a[0] * s, a[1] * s, a[2] * s)
def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def cross(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
def norm(a): return math.sqrt(dot(a, a))
def unit(a): return mul(a, 1.0 / norm(a))


def qmul(a, b):  # Hamilton product, (x, y, z, w)
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz)


def qnorm(q):
    n = math.sqrt(sum(c * c for c in q))
    return tuple(c / n for c in q)


def qconj(q): return (-q[0], -q[1], -q[2], q[3])


def qrot(q, v):  # v' = q v q^-1
    r = qmul(qmul(q, (v[0], v[1], v[2], 0.0)), qconj(q))
    return (r[0], r[1], r[2])


def qexp(w, h):  # rotation by angle |w| h about w
    th = norm(w) * h
    if th < 1e-12:
        return qnorm((0.5 * h * w[0], 0.5 * h * w[1], 0.5 * h * w[2], 1.0))
    s = math.sin(0.5 * th) / norm(w)
    return (w[0] * s, w[1] * s, w[2] * s, math.cos(0.5 * th))


def qmat(q):  # rows of the rotation matrix
    x, y, z, w = q
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)),
            (2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)),
            (2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)))


def mat_vec(m, v): return tuple(dot(r, v) for r in m)
def mat_t(m): return tuple(tuple(m[j][i] for j in range(3)) for i in range(3))
def mat_mul(a, b): return tuple(tuple(sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)) for i in range(3))


def det3(m):
    return (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))


def solve3(m, b):  # Cramer's rule
    d = det3(m)
    out = []
    for c in range(3):
        mm = [list(r) for r in m]
        for r in range(3):
            mm[r][c] = b[r]
        out.append(det3(mm) / d)
    return tuple(out)


def rand_unit(rng):
    while True:
        v = (rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-1, 1))
        n = norm(v)
        if 1e-3 < n <= 1.0:
            return mul(v, 1.0 / n)


def rand_quat(rng):
    return qnorm(tuple(rng.gauss(0, 1) for _ in range(4)))


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


# ----------------------------------------------------------------- the documents' own numbers (review 4, finding m5)
# A check that only evaluates a formula on this script's own constants cannot fail: its limits were written to fit
# its result. Such checks in sections A to Q now also read the number that the DOCUMENT prints, out of the
# document's text, and compare. They fail when the document and the formula stop agreeing, whichever of the two
# was changed. A sentence that is quoted here must stay word for word in its document, or the check fails.
DOC_TEXT = {}                        # path under docs/ -> its text, white space folded; filled on first use
NUMBER = r"([-+]?[0-9][0-9,]*(?:\.[0-9]+)?)"
ACC, MATH_MD, DET_MD = "spec/ACCEPTANCE.md", "spec/MATH.md", "spec/DETERMINISM.md"


def doc_text(path):
    """The text of docs/<path>, every run of white space folded to one space (a sentence may break over two lines).
    The empty string if the file cannot be read: every check that needs it then FAILS and the script still runs
    to its end."""
    if path not in DOC_TEXT:
        try:
            docs = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
            with open(os.path.join(docs, *path.split("/")), encoding="utf-8") as f:
                DOC_TEXT[path] = " ".join(f.read().split())
        except OSError:
            DOC_TEXT[path] = ""
    return DOC_TEXT[path]


def quoted(path, piece):
    """The numbers docs/<path> prints in one place. `piece` is that place as it is written there, with {} where each
    wanted number stands. Returns the numbers as the document's own strings ("0.1465", "1,226"), one per {}. If
    the piece is not in the document, or is there with different numbers in different places, every entry is
    None, and agrees() and number() below then make the check fail."""
    parts = " ".join(piece.split()).split("{}")
    found = set(re.findall(NUMBER.join(re.escape(p) for p in parts), doc_text(path)))
    if len(found) != 1:
        return (None,) * (len(parts) - 1)
    hit = found.pop()
    return (hit,) if isinstance(hit, str) else hit


def number(text):
    """A document's number as a float. NaN for None, so that every comparison with it is false."""
    return float("nan") if text is None else float(text.replace(",", ""))


def agrees(value, text):
    """True if `value`, rounded to the digits the document prints, is the document's number `text`. A value half
    way between two printed numbers agrees with both. False if the document's number was not found (None)."""
    if text is None or value != value:
        return False
    digits = len(text.split(".")[1]) if "." in text else 0
    return abs(value - number(text)) <= 0.5 * 10.0 ** -digits * (1.0 + 1e-9)


def worst_of(*values):
    """max() that keeps a NaN. Python's max(a, nan) is a, so a running maximum drops a value that was never
    measured, and the check on it passes (review 4, finding m5). A NaN makes every '<' on the result false."""
    return float("nan") if any(v != v for v in values) else max(values)


# ================================================================= A. free fall
def ulp32(x):
    """Gap between neighbouring f32 values at size |x| (normal range)."""
    x = abs(x)
    if x < 2.0 ** -126:
        return 2.0 ** -149
    return 2.0 ** (math.floor(math.log2(x)) - 23)


def at0301_tol(g, v0, y0, h, n):
    """AT-03-01's rounding bound after n steps: (n + 1) ulp(Ymax) + h n^2 ulp(Vmax), with Ymax and Vmax the
    largest sizes on the path of the recurrence up to step n."""
    def y_at(k): return y0 + v0 * k * h - g * h * h * k * (k + 1) / 2
    ys = [abs(y0), abs(y_at(n))]
    k_top = v0 / (g * h)                       # the step where the velocity changes sign
    if 0 < k_top < n:
        ys.append(max(abs(y_at(math.floor(k_top))), abs(y_at(math.ceil(k_top)))))
    vmax = max(abs(v0), abs(v0 - g * h * n))
    return (n + 1) * ulp32(max(ys)) + h * n * n * ulp32(vmax)


def section_a():
    print("\nA. Semi-implicit Euler free fall (MATH 3.1, AT-03-01)")
    rng = random.Random(101)
    worst = 0.0
    worst_gap = 0.0
    for _ in range(200):
        g = rng.uniform(1.0, 30.0)
        h = 1.0 / rng.choice([30, 60, 120, 240])
        n = rng.randint(1, 600)
        y0, v0 = rng.uniform(-50, 50), rng.uniform(-20, 20)
        y, v = y0, v0
        for _ in range(n):
            v -= g * h
            y += h * v
        closed = y0 + v0 * n * h - g * h * h * n * (n + 1) / 2
        t = n * h
        exact = y0 + v0 * t - g * t * t / 2
        worst = max(worst, abs(y - closed) / max(1.0, abs(closed)))
        worst_gap = max(worst_gap, abs((exact - y) - g * h * t / 2))
    print(f"  [independent] 200 random cases (g 1-30, h 1/30-1/240, 1-600 steps, any v0), stepped one step at a time")
    check("recurrence equals y0 + v0 N h - g h^2 N (N+1)/2", worst < 1e-12, f"worst relative difference {worst:.1e}")
    # The name said "above" until fix run 6 (review 4, finding m5). The condition is and was: exact - stepped = g h t / 2,
    # so the stepped body is BELOW the parabola, as AT-03-01 says.
    check("the stepped result is g h t / 2 below the exact parabola for any v0", worst_gap < 1e-9, f"worst difference {worst_gap:.1e} m")
    for sub in (1, 4):
        h = 1.0 / 60 / sub
        print(f"  [arithmetic] g=9.81, tick 1/60, {sub} substep(s): gap after 1 s = {9.81 * h * 1.0 / 2:.5f} m")
    # review finding R18: is the rounding bound smaller than what the test must tell apart?
    print("  [arithmetic] review finding R18: AT-03-01's rounding bound against the difference to explicit Euler, g h^2 N")
    h, n = 1.0 / 960, 3840
    tol = at0301_tol(20.0, 10.0, 10.0, h, n)
    print(f"    the review's case (tick 1/240, 4 substeps, t = 4 s, g = 20, v0 = 10, y0 = 10): bound {tol:.4f} m; "
          f"g h t / 2 = {20 * h * 4 / 2:.4f} m; explicit Euler differs by {20 * h * h * n:.4f} m")
    said = quoted(ACC, "tick 1/240, 4 s, g = 20: bound {} m, difference {} m")
    check("at the end of that case the bound is larger than the difference to explicit Euler (the finding), and both are the "
          "numbers AT-03-01 prints", tol > 20 * h * h * n and agrees(tol, said[0]) and agrees(20 * h * h * n, said[1]),
          f"ACCEPTANCE.md prints bound {said[0]} m and difference {said[1]} m")
    rng = random.Random(1801)
    cases = 2000
    print(f"    share of cases in which explicit Euler can be told apart (difference > 2 x bound), {cases} cases per tick rate,")
    print("    g 1-20, v0 and y0 -10 to 10, 0.5 to 4 s, 4 substeps:")
    print("      tick      only at the end of the run    after some tick (the fix)   first tick alone")
    shares = {}
    for tick in (30, 60, 120, 240):
        h = 1.0 / tick / 4
        end = some = first = 0
        for _ in range(cases):
            g, v0, y0 = rng.uniform(1, 20), rng.uniform(-10, 10), rng.uniform(-10, 10)
            ticks = rng.randint(tick // 2, 4 * tick)
            if g * h * h * 4 * ticks > 2 * at0301_tol(g, v0, y0, h, 4 * ticks):
                end += 1
            if g * h * h * 4 > 2 * at0301_tol(g, v0, y0, h, 4):
                first += 1
            if any(g * h * h * 4 * k > 2 * at0301_tol(g, v0, y0, h, 4 * k) for k in range(1, ticks + 1)):
                some += 1
        shares[tick] = (end / cases, some / cases, first / cases)
        print(f"      1/{tick:<4}    {100 * end / cases:5.1f}%                        {100 * some / cases:5.1f}%"
              f"                      {100 * first / cases:5.1f}%")
    said = quoted(ACC, "looking only at the end of the run, {}%, {}%, {}% and {}% of the cases resolve at ticks 1/30, 1/60, 1/120 "
                       "and 1/240; looking after every tick, {}%, {}%, {}% and {}%.")
    rates = (30, 60, 120, 240)
    check("at a 1/240 tick fewer than half of the cases resolve at the end of the run (the finding), and the four shares are "
          "the ones AT-03-01 prints", shares[240][0] < 0.5 and all(agrees(100 * shares[t][0], said[i]) for i, t in enumerate(rates)),
          "ACCEPTANCE.md prints " + ", ".join(f"{s}%" for s in said[:4]))
    check("compared after every tick, at least 90% of the cases resolve at every tick rate (AT-03-01 draws until it has 100), "
          "and the four shares are the ones AT-03-01 prints",
          min(v[1] for v in shares.values()) >= 0.90 and all(agrees(100 * shares[t][1], said[4 + i]) for i, t in enumerate(rates)),
          f"smallest share {min(v[1] for v in shares.values()) * 100:.2f}%; ACCEPTANCE.md prints " + ", ".join(f"{s}%" for s in said[4:]))


# ================================================================= B. quaternion update
def section_b():
    print("\nB. Orientation convention and a first-order update (MATH 2.3; AT-03-03)")
    rng = random.Random(202)
    # convention: world-frame w, q_dot = 1/2 (w,0) * q  (left multiply)
    worst_left, worst_right = 0.0, 0.0
    for _ in range(100):
        q = rand_quat(rng)
        w = mul(rand_unit(rng), rng.uniform(0.5, 20))
        p_body = mul(rand_unit(rng), rng.uniform(0.1, 2))
        dt = 1e-6
        p0 = qrot(q, p_body)
        ql = qnorm(tuple(q[i] + 0.5 * dt * qmul((w[0], w[1], w[2], 0.0), q)[i] for i in range(4)))
        qr = qnorm(tuple(q[i] + 0.5 * dt * qmul(q, (w[0], w[1], w[2], 0.0))[i] for i in range(4)))
        want = cross(w, p0)
        got_l = mul(sub(qrot(ql, p_body), p0), 1 / dt)
        got_r = mul(sub(qrot(qr, p_body), p0), 1 / dt)
        worst_left = max(worst_left, norm(sub(got_l, want)) / norm(want))
        worst_right = max(worst_right, norm(sub(got_r, want)) / norm(want))
    print("  [independent] finite differences, 100 random states: velocity of a body point must be w x r")
    check("left form q_dot = 1/2 (w,0) q matches w x r for world-frame w", worst_left < 1e-4, f"worst relative error {worst_left:.1e}")
    check("right form q_dot = 1/2 q (w,0) does NOT (it is the body-frame form)", worst_right > 0.1, f"worst relative error {worst_right:.2f}")
    # exponential map against first order + normalize
    print("  [independent] constant w, N steps: rotation angle reached against |w| N h")
    worst_first = 0.0
    for wmag, hz in ((10.0, 60), (50.0, 60), (50.0, 240), (100.0, 60), (100.0, 240)):
        h = 1.0 / hz
        w = mul(unit((0.3, -0.8, 0.52)), wmag)
        n = hz  # one second
        qe, qf = (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, 1.0)
        for _ in range(n):
            qe = qnorm(qmul(qexp(w, h), qe))
            d = qmul((w[0], w[1], w[2], 0.0), qf)
            qf = qnorm(tuple(qf[i] + 0.5 * h * d[i] for i in range(4)))
        th = wmag * h
        per_step_first = 2 * math.atan(th / 2)
        one = qmul((w[0], w[1], w[2], 0.0), (0.0, 0.0, 0.0, 1.0))             # one first-order step from the identity,
        one = qnorm(tuple((0.0, 0.0, 0.0, 1.0)[i] + 0.5 * h * one[i] for i in range(4)))   # then normalised
        worst_first = max(worst_first, abs(2 * math.atan2(norm(one[:3]), one[3]) - per_step_first))
        # compare accumulated angle (unwrapped) through the per-step angle
        exp_err = abs(2 * math.atan2(norm(qexp(w, h)[:3]), qexp(w, h)[3]) - th) / th
        first_err = (th - per_step_first) / th
        print(f"    |w|={wmag:5.1f} rad/s at {hz:3d} Hz: step angle {th:.4f} rad; exponential map error {exp_err:.1e}; "
              f"first-order+normalize turns {first_err * 100:.3f}% too little (theta^2/12 = {th * th / 12 * 100:.3f}%)")
    check("first-order + normalize turns 2 atan(theta/2) per step (the angle is read from the step's own quaternion)",
          worst_first < 1e-12, f"largest difference {worst_first:.1e} rad")


# ================================================================= C. free rotation
def agm_k(m):  # complete elliptic integral of the first kind, parameter m = k^2
    a, b = 1.0, math.sqrt(1.0 - m)
    for _ in range(60):
        a, b = (a + b) / 2, math.sqrt(a * b)
    return math.pi / (2 * a)


def flip_interval(inertia, w):
    """Time between two sign changes of the middle-axis angular velocity (half a period).
    Landau and Lifshitz, Mechanics, section 37. inertia sorted ascending; w in the principal frame."""
    i1, i2, i3 = inertia
    l2 = sum((inertia[i] * w[i]) ** 2 for i in range(3))
    e2 = sum(inertia[i] * w[i] ** 2 for i in range(3))  # 2E
    if l2 > e2 * i2:
        m = (i2 - i1) * (e2 * i3 - l2) / ((i3 - i2) * (l2 - e2 * i1))
        period = 4 * agm_k(m) * math.sqrt(i1 * i2 * i3 / ((i3 - i2) * (l2 - e2 * i1)))
    else:
        m = (i3 - i2) * (l2 - e2 * i1) / ((i2 - i1) * (e2 * i3 - l2))
        period = 4 * agm_k(m) * math.sqrt(i1 * i2 * i3 / ((i2 - i1) * (e2 * i3 - l2)))
    return period / 2


def euler_rhs(inertia, w):
    lw = (inertia[0] * w[0], inertia[1] * w[1], inertia[2] * w[2])
    t = cross(w, lw)
    return (-t[0] / inertia[0], -t[1] / inertia[1], -t[2] / inertia[2])


def rk4_flips(inertia, w, t_end, dt=1e-4):
    flips, t = [], 0.0
    while t < t_end:
        k1 = euler_rhs(inertia, w)
        k2 = euler_rhs(inertia, add(w, mul(k1, dt / 2)))
        k3 = euler_rhs(inertia, add(w, mul(k2, dt / 2)))
        k4 = euler_rhs(inertia, add(w, mul(k3, dt)))
        wn = add(w, mul(add(add(k1, mul(k2, 2)), add(mul(k3, 2), k4)), dt / 6))
        if w[1] * wn[1] < 0:
            flips.append(t + dt * w[1] / (w[1] - wn[1]))
        w, t = wn, t + dt
    return flips


def gyro_step(inertia, w, h, newton=1):
    """Implicit Euler on I w_dot = -w x I w in the principal frame, solved by Newton steps that
    start from the old w. newton=1 is the rule in MATH.md (Catto, GDC 2015)."""
    w0, x = w, w
    for _ in range(newton):
        lx = (inertia[0] * x[0], inertia[1] * x[1], inertia[2] * x[2])
        f = add((inertia[0] * (x[0] - w0[0]), inertia[1] * (x[1] - w0[1]), inertia[2] * (x[2] - w0[2])),
                mul(cross(x, lx), h))
        # J = I + h (skew(x) I - skew(I x))
        sk = lambda v: ((0, -v[2], v[1]), (v[2], 0, -v[0]), (-v[1], v[0], 0))
        sx, sl = sk(x), sk(lx)
        jac = tuple(tuple((inertia[c] if r == c else 0.0) + h * (sx[r][c] * inertia[c] - sl[r][c]) for c in range(3))
                    for r in range(3))
        x = sub(x, solve3(jac, f))
    return x


def energy(inertia, w): return 0.5 * sum(inertia[i] * w[i] ** 2 for i in range(3))
def momentum(inertia, w): return math.sqrt(sum((inertia[i] * w[i]) ** 2 for i in range(3)))


def model_flips(inertia, w, h, t_end, step):
    flips, t = [], 0.0
    while t < t_end:
        wn = step(inertia, w, h)
        if w[1] * wn[1] < 0:
            flips.append(t + h * w[1] / (w[1] - wn[1]))
        w, t = wn, t + h
    return flips, w


def section_c():
    print("\nC. Free rotation: the flip interval and four candidate rules (MATH 3.3, 3.4; AT-03-04, AT-03-05, AT-03-06)")
    rng = random.Random(303)
    # 1. oracle: closed form against RK4
    worst = 0.0
    for _ in range(12):
        i1 = rng.uniform(0.5, 2.0)
        i2 = i1 * rng.uniform(1.3, 2.5)
        i3 = i2 * rng.uniform(1.3, 2.5)
        w2 = rng.uniform(2.0, 10.0)
        eps = rng.uniform(0.02, 0.3)
        w = (eps * w2 * rng.choice([-1, 1]), w2, eps * w2 * rng.uniform(0.2, 1.0))
        want = flip_interval((i1, i2, i3), w)
        fl = rk4_flips((i1, i2, i3), w, 5.2 * want)
        got = (fl[-1] - fl[0]) / (len(fl) - 1)
        worst = max(worst, abs(got - want) / want)
    print("  [independent] closed-form flip interval (elliptic integral by AGM) against RK4 at dt = 1e-4 s")
    check("12 random bodies (inertia ratios 1.3-2.5, spin 2-10 rad/s, perturbation 2-30%)", worst < 1e-5, f"worst relative difference {worst:.1e}")
    ref = (1.0, 2.0, 3.0)
    for eps in (1e-1, 1e-2):
        t = 2 * flip_interval(ref, (eps, 5.0, eps))
        print(f"    inertias (1,2,3), 5 rad/s, perturbation {eps:g} rad/s on both other axes: full period {t:.3f} s "
              f"(Phase 0's integration gave {'6.859' if eps == 1e-1 else '10.052'} s)")
    # 2. the specified gyroscopic step
    print("  [model] one-Newton-step implicit gyroscopic update (MATH 3.3), principal frame, double precision")
    inc_e, inc_l, inc_e_exact, inc_l_exact = 0.0, 0.0, 0.0, 0.0
    for _ in range(4000):
        i1 = rng.uniform(0.2, 2.0)
        inertia = (i1, i1 * rng.uniform(1.0, 4.0), i1 * rng.uniform(1.0, 4.0))
        w = mul(rand_unit(rng), rng.uniform(0.1, 60.0))
        h = 1.0 / rng.choice([60, 120, 240])
        e0, l0 = energy(inertia, w), momentum(inertia, w)
        w1 = gyro_step(inertia, w, h, 1)
        wx = gyro_step(inertia, w, h, 30)
        inc_e = max(inc_e, (energy(inertia, w1) - e0) / e0)
        inc_l = max(inc_l, (momentum(inertia, w1) - l0) / l0)
        inc_e_exact = max(inc_e_exact, (energy(inertia, wx) - e0) / e0)
        inc_l_exact = max(inc_l_exact, (momentum(inertia, wx) - l0) / l0)
    print("    4000 random states (inertia ratios up to 4, spin 0.1-60 rad/s, h 1/60-1/240), one step each:")
    check("fully solved implicit step never raises energy", inc_e_exact < 1e-12, f"largest relative rise {inc_e_exact:.1e}")
    check("fully solved implicit step never raises |L|", inc_l_exact < 1e-12, f"largest relative rise {inc_l_exact:.1e}")
    print(f"    one Newton step: largest relative rise of energy in one step {inc_e:.2e}, of |L| {inc_l:.2e}")
    print("    (so the one-step rule is not strictly non-increasing in a single step)")
    # long-run energy of the one-step rule: does it ever climb above the start?
    worst_peak = 0.0
    for _ in range(40):
        i1 = rng.uniform(0.2, 2.0)
        inertia = tuple(sorted((i1, i1 * rng.uniform(1.2, 4.0), i1 * rng.uniform(1.2, 4.0))))
        w = mul(rand_unit(rng), rng.uniform(1.0, 30.0))
        h = 1.0 / rng.choice([60, 240])
        e0 = energy(inertia, w)
        peak = e0
        for _ in range(int(20.0 / h)):
            w = gyro_step(inertia, w, h, 1)
            peak = max(peak, energy(inertia, w))
        worst_peak = max(worst_peak, peak / e0 - 1.0)
    check("one-step rule, 40 random bodies for 20 s: energy never climbs above its start by more than 0.1%",
          worst_peak < 1e-3, f"largest climb above the start {worst_peak:.2e}")
    # flip interval of the model against the oracle
    print("    first flip interval of the implicit rule against the closed form:")
    cases = [((1.0, 2.0, 3.0), 5.0, 0.10), ((1.0, 2.0, 3.0), 5.0, 0.30), ((0.4, 0.9, 1.1), 8.0, 0.20), ((2.0, 2.6, 5.0), 3.0, 0.15)]
    worst_by_hz = {}
    rows = []
    for inertia, w2, eps in cases:
        row = []
        for hz in (60, 120, 240, 480):
            w = (eps * w2, w2, eps * w2)
            want = flip_interval(inertia, w)
            fl, _ = model_flips(inertia, w, 1.0 / hz, 3.2 * want, lambda i, x, hh: gyro_step(i, x, hh, 1))
            got = fl[1] - fl[0] if len(fl) > 1 else float("nan")
            err = abs(got - want) / want
            row.append(err)
            worst_by_hz[hz] = worst_of(worst_by_hz.get(hz, 0.0), err)
        rows.append(row)
        print(f"      inertias {inertia}, spin {w2} rad/s, perturbation {eps * 100:.0f}%: closed form {want:.4f} s; "
              "relative error at 60/120/240/480 Hz: " + " / ".join(f"{e * 100:.2f}%" for e in row))
    print("      worst over the four cases: " + ", ".join(f"{hz} Hz {e * 100:.2f}%" for hz, e in worst_by_hz.items()))
    # Until fix run 6 this check compared only the worst case at 480 Hz with the worst case at 60 Hz, which is not what
    # its name said, and max() dropped a run that had no second flip (an error of NaN): review 4, finding m5.
    check("the error shrinks at every halving of the step in each of the four cases (60 -> 120 -> 240 -> 480 Hz), "
          "and every run has a flip interval to measure",
          all(e == e for row in rows for e in row) and all(row[i + 1] < row[i] for row in rows for i in range(3)))
    # losses over 10 s, and their scaling with h
    print("    energy and |L| lost over 10 s by the model, inertias (1,2,3), spin 5 rad/s, perturbation 10%:")
    prev = None
    for hz in (60, 120, 240, 480):
        w = (0.5, 5.0, 0.5)
        e0, l0 = energy(ref, w), momentum(ref, w)
        for _ in range(10 * hz):
            w = gyro_step(ref, w, 1.0 / hz, 1)
        le, ll = 1 - energy(ref, w) / e0, 1 - momentum(ref, w) / l0
        note = "" if prev is None else f"  (ratio to the row above: energy {le / prev[0]:.2f}, |L| {ll / prev[1]:.2f})"
        print(f"      {hz:3d} Hz: energy lost {le * 100:.3f}%, |L| lost {ll * 100:.3f}%{note}")
        prev = (le, ll)
    # analytic loss rate bound: |L2|^2 = |L1|^2 - h^2 |w2 x L2|^2 for the fully solved step
    rngb = random.Random(304)
    worst_id = 0.0
    for _ in range(500):
        inertia = (rngb.uniform(0.2, 2), rngb.uniform(0.2, 2), rngb.uniform(0.2, 2))
        w = mul(rand_unit(rngb), rngb.uniform(0.1, 30.0))
        h = 1.0 / 60
        w2 = gyro_step(inertia, w, h, 40)
        l1 = (inertia[0] * w[0], inertia[1] * w[1], inertia[2] * w[2])
        l2 = (inertia[0] * w2[0], inertia[1] * w2[1], inertia[2] * w2[2])
        lhs = dot(l2, l2)
        rhs = dot(l1, l1) - h * h * dot(cross(w2, l2), cross(w2, l2))
        worst_id = max(worst_id, abs(lhs - rhs) / dot(l1, l1))
    check("[independent] identity |L2|^2 = |L1|^2 - h^2 |w2 x L2|^2 for the fully solved step", worst_id < 1e-10, f"worst relative residual {worst_id:.1e}")
    # negative checks
    w = (0.5, 5.0, 0.5)
    fl_none, _ = model_flips(ref, w, 1 / 60, 30.0, lambda i, x, hh: x)
    print(f"  [model] negative check, gyroscopic term dropped: {len(fl_none)} sign flips in 30 s (the closed form expects "
          f"{int(30.0 / flip_interval(ref, w))})")
    # No check here since fix run 6 (review 4, finding m5). "no gyroscopic term -> no flip" could not fail: the model
    # above keeps w constant, and a constant never changes sign. The printed line stays.
    wexp = (0.5, 5.0, 0.5)
    e0 = energy(ref, wexp)
    grow_t = None
    for k in range(60 * 60):
        d = euler_rhs(ref, wexp)
        wexp = add(wexp, mul(d, 1 / 60))
        if energy(ref, wexp) > 2 * e0:
            grow_t = (k + 1) / 60
            break
    # The name was "gains energy without bound" until fix run 6. The condition never tested that: it tests that the
    # energy doubles inside 60 s (review 4, finding m5). The name now says so, and the time is compared with AT-03-05's.
    said = quoted(ACC, "explicit integration of the gyroscopic term (energy doubles in {} s in the model)")
    check("explicit Euler on the gyroscopic term doubles the energy within 60 s at 60 Hz, after the time AT-03-05 prints",
          grow_t is not None and agrees(grow_t, said[0]),
          (f"energy doubled after {grow_t:.2f} s" if grow_t else "did not double in 60 s") + f"; ACCEPTANCE.md prints {said[0]} s")
    # ---- comparison of four candidate rules for free rotation (MATH 3.3) -----------------------
    print("  [model] four candidate rules for free rotation, full update with orientation, tilted body, double precision.")
    print("          Columns: largest energy change over 10 s; |L| change at 10 s; world L direction change at 10 s;")
    print("          error of the first flip interval against the closed form.")

    def axis_quat(i, ang, cayley):
        t = 0.5 * ang
        if cayley:  # rotation by 2 atan(ang/2): only + - * / and sqrt
            s = 1.0 / math.sqrt(1.0 + t * t)
            q = [0.0, 0.0, 0.0, s]
            q[i] = t * s
        else:
            q = [0.0, 0.0, 0.0, math.cos(t)]
            q[i] = math.sin(t)
        return tuple(q)

    def split_flow(inertia, pi, q, h, cayley):
        """Strang splitting of H = sum pi_i^2 / (2 I_i), body frame. The sub-flow of term i turns the body
        about its own axis i by a = h pi_i / I_i and turns pi by -a, so R pi (world L) does not change."""
        for i, frac in ((0, 0.5), (1, 0.5), (2, 1.0), (1, 0.5), (0, 0.5)):
            a = frac * h * pi[i] / inertia[i]
            dq = axis_quat(i, a, cayley)
            pi = qrot(qconj(dq), pi)
            q = qnorm(qmul(q, dq))
        return pi, q

    def run_rule(rule, inertia, wb0, hz, seconds=10.0):
        h = 1.0 / hz
        q = qnorm((0.3, -0.2, 0.5, 0.78))
        wb = wb0
        pi = tuple(inertia[i] * wb[i] for i in range(3))
        l0 = qrot(q, pi)
        e0 = energy(inertia, wb)
        worst_e, flips, t = 0.0, [], 0.0
        for _ in range(int(seconds * hz)):
            old = wb
            if rule == "implicit":      # Catto: implicit Euler, one Newton step, then exponential map
                wb = gyro_step(inertia, wb, h, 1)
                q = qnorm(qmul(qexp(qrot(q, wb), h), q))
            elif rule == "renorm":      # explicit Euler on body momentum, length restored, then exponential map
                pi = tuple(inertia[i] * wb[i] for i in range(3))
                p2 = add(pi, mul(cross(pi, wb), h))
                p2 = mul(p2, norm(pi) / norm(p2))
                wb = tuple(p2[i] / inertia[i] for i in range(3))
                q = qnorm(qmul(qexp(qrot(q, wb), h), q))
            else:                       # splitting: body momentum and orientation advance together
                pi = tuple(inertia[i] * wb[i] for i in range(3))
                pi, q = split_flow(inertia, pi, q, h, rule == "split-cayley")
                wb = tuple(pi[i] / inertia[i] for i in range(3))
            if old[1] * wb[1] < 0:
                flips.append(t + h * old[1] / (old[1] - wb[1]))
            t += h
            worst_e = worst_of(worst_e, abs(energy(inertia, wb) / e0 - 1.0))
        l1 = qrot(q, tuple(inertia[i] * wb[i] for i in range(3)))
        cos_l = dot(l0, l1) / (norm(l0) * norm(l1))
        ang = math.degrees(math.acos(max(-1.0, min(1.0, cos_l)))) if cos_l == cos_l else float("nan")   # min() would turn a NaN into 1
        ferr = float("nan")
        if len(flips) > 1 and inertia[0] < inertia[1] < inertia[2]:
            want = flip_interval(inertia, wb0)
            ferr = abs((flips[1] - flips[0]) - want) / want
        return worst_e, norm(l1) / norm(l0) - 1.0, ang, ferr

    names = {"implicit": "implicit Euler, one Newton step (Catto)", "renorm": "explicit, |L| restored (as Jolt does)",
             "split-exact": "splitting, sin and cos", "split-cayley": "splitting, rational rotations"}
    table = {}
    for inertia, wb0, label in ((ref, (0.5, 5.0, 0.5), "inertias (1,2,3), spin 5 rad/s, perturbation 10%"),
                                ((0.4, 0.9, 1.1), (1.6, 8.0, 1.6), "inertias (0.4,0.9,1.1), spin 8 rad/s, perturbation 20%")):
        print(f"      {label}:")
        for rule in ("implicit", "renorm", "split-exact", "split-cayley"):
            for hz in (60, 240):
                e, dl, ang, ferr = run_rule(rule, inertia, wb0, hz)
                table[(label, rule, hz)] = (e, dl, ang, ferr)
                print(f"        {names[rule]:<40s} {hz:3d} Hz: energy {e * 100:8.4f}%   |L| {dl * 100:+9.5f}%   "
                      f"direction {ang:7.4f} deg   flip interval {ferr * 100:6.3f}%")
    # worst_of keeps a NaN (a run with no flip interval, or a run that blew up); max() dropped it: review 4, finding m5
    worst_split = worst_of(*(worst_of(v[0], abs(v[1]), v[3]) for (lab, rule, hz), v in table.items() if rule == "split-cayley" and hz == 60))
    worst_dir = worst_of(*(v[2] for (lab, rule, hz), v in table.items() if rule.startswith("split")))
    check("splitting with rational rotations at 60 Hz: energy, |L| and flip interval all within 2%", worst_split < 0.02,
          f"worst of the three {worst_split * 100:.3f}%")
    check("splitting keeps the world angular momentum vector (direction change below 1e-6 degrees)", worst_dir < 1e-6,
          f"largest {worst_dir:.1e} degrees")
    # random sweep of the proposed rule: the bounds used by AT-03-04 and AT-03-05
    # The flip interval grows like log(1/perturbation), so a small perturbation magnifies any error.
    # (A first guess here, "flip error below 1.0 (w h)^2 for perturbations from 5%", FAILED at 7.9 and
    # was withdrawn: the error is not a fixed multiple of (w h)^2.) AT-03-04 therefore keeps the
    # perturbation at 10% or more and states its tolerance per rate.
    rngc = random.Random(305)
    by_hz = {60: [0.0, 0.0], 120: [0.0, 0.0], 240: [0.0, 0.0]}
    sweep_l = sweep_ratio = 0.0
    for k in range(90):
        i1 = rngc.uniform(0.2, 2.0)
        i2 = i1 * rngc.uniform(1.3, 2.5)
        inertia = (i1, i2, i2 * rngc.uniform(1.3, 2.5))
        w2 = rngc.uniform(2.0, 10.0)
        eps = rngc.uniform(0.10, 0.30)
        wb0 = (eps * w2, w2, eps * w2 * rngc.uniform(0.3, 1.0))
        hz = (60, 120, 240)[k % 3]
        e, dl, ang, ferr = run_rule("split-cayley", inertia, wb0, hz, seconds=4.2 * flip_interval(inertia, wb0))
        by_hz[hz][0] = worst_of(by_hz[hz][0], e)
        by_hz[hz][1] = worst_of(by_hz[hz][1], ferr)        # ferr is NaN for a run with fewer than two flips; max() dropped that run
        sweep_l = worst_of(sweep_l, abs(dl))
        sweep_ratio = worst_of(sweep_ratio, e / (w2 / hz) ** 2)
    print("    proposed rule over 90 random bodies (inertia ratios 1.3-2.5, spin 2-10 rad/s, perturbation 10-30%), 30 per rate:")
    for hz in (60, 120, 240):
        print(f"      {hz:3d} Hz: largest energy change {by_hz[hz][0] * 100:.4f}%, largest flip-interval error {by_hz[hz][1] * 100:.3f}%")
    print(f"      largest energy change / (w h)^2 = {sweep_ratio:.3f}; largest |L| change {sweep_l:.1e}")
    check("AT-03-04 bounds hold in the model: flip interval within 2% at 60 Hz, 1% at 120 Hz, 0.5% at 240 Hz, "
          "and every one of the 90 runs has a flip interval to measure",
          by_hz[60][1] < 0.02 and by_hz[120][1] < 0.01 and by_hz[240][1] < 0.005)
    check("AT-03-05 bounds hold in the model: energy within 0.5% at every rate, |L| within 1e-9",
          max(v[0] for v in by_hz.values()) < 0.005 and sweep_l < 1e-9)
    # the same sweep for the implicit rule, to show which bounds it would miss
    rngc = random.Random(305)
    imp = {60: [0.0, 0.0], 240: [0.0, 0.0]}
    for k in range(40):
        i1 = rngc.uniform(0.2, 2.0)
        i2 = i1 * rngc.uniform(1.3, 2.5)
        inertia = (i1, i2, i2 * rngc.uniform(1.3, 2.5))
        w2 = rngc.uniform(2.0, 10.0)
        eps = rngc.uniform(0.10, 0.30)
        wb0 = (eps * w2, w2, eps * w2 * rngc.uniform(0.3, 1.0))
        hz = (60, 240)[k % 2]
        e, dl, ang, ferr = run_rule("implicit", inertia, wb0, hz, seconds=4.2 * flip_interval(inertia, wb0))
        imp[hz][0] = worst_of(imp[hz][0], e)
        imp[hz][1] = worst_of(imp[hz][1], ferr)
    print("    implicit rule, 40 random bodies from the same ranges: "
          + "; ".join(f"{hz} Hz: energy change up to {v[0] * 100:.1f}%, flip-interval error up to {v[1] * 100:.2f}%" for hz, v in imp.items()))
    # orientation accuracy of the proposed rule where the exact answer is known: a sphere, whose
    # world angular velocity is constant, so after time t it has turned by |w| t about w.
    print("    five turns on a sphere, orientation after 1 s against the exact rotation (angle between them, as a share of |w| t):")
    for wmag in (5.0, 20.0, 50.0):
        row = []
        for hz in (60, 240):
            h = 1.0 / hz
            q0 = qnorm((0.3, -0.2, 0.5, 0.78))
            w_world = mul(unit((0.3, -0.8, 0.52)), wmag)
            q, pi = q0, qrot(qconj(q0), w_world)          # inertia 1: body momentum = body angular velocity
            for _ in range(hz):
                pi, q = split_flow((1.0, 1.0, 1.0), pi, q, h, True)   # five turns; the rule for equal moments is one turn: see R14 below
            exact = qnorm(qmul(qexp(w_world, 1.0), q0))
            d = abs(sum(q[i] * exact[i] for i in range(4)))
            row.append(f"{hz} Hz {2 * math.acos(min(1.0, d)) / wmag * 100:.3f}%")
            w_end = qrot(q, pi)
            assert norm(sub(w_end, w_world)) < 1e-9 * wmag
        print(f"      |w| = {wmag:4.1f} rad/s: " + ", ".join(row) + f"   ((w h)^2/12 at 60 Hz = {(wmag / 60) ** 2 / 12 * 100:.3f}%)")
    # the splitting rule on a symmetric top and on a sphere: nothing to do, nothing changes
    for inertia, name in (((1.0, 1.0, 1.0), "sphere"), ((1.0, 1.0, 2.5), "symmetric top")):
        e, dl, ang, _ = run_rule("split-cayley", inertia, (1.0, 3.0, 7.0), 60, seconds=5.0)
        print(f"    proposed rule on a {name}, 5 s at 60 Hz: energy change {e:.1e}, |L| change {abs(dl):.1e}, direction change {ang:.1e} deg")

    # ---- review finding R9: a body whose principal axes are turned against its body frame (q_p is not the identity)
    def split_flow_qp(inertia, pi, q, qp, h, with_qp):
        """MATH 3.3 for a principal frame turned by q_p. with_qp False: the first text, q <- q * (t e_i, 1), which
        turns the body about its BODY axis i. with_qp True: the fixed text, q <- q * q_p * (t e_i, 1) * q_p^-1."""
        for i, frac in ((0, 0.5), (1, 0.5), (2, 1.0), (1, 0.5), (0, 0.5)):
            dq = axis_quat(i, frac * h * pi[i] / inertia[i], True)
            pi = qrot(qconj(dq), pi)
            q = qnorm(qmul(q, qmul(qmul(qp, dq), qconj(qp)) if with_qp else dq))
        return pi, q

    print("  [model] review finding R9: 20 random bodies whose principal axes are tilted against the body frame, 10 s at 60 Hz")
    rngp = random.Random(306)
    drift = {False: [0.0, 0.0], True: [0.0, 0.0]}
    frame_diff = 0.0
    for _ in range(20):
        i1 = rngp.uniform(0.2, 2.0)
        i2 = i1 * rngp.uniform(1.3, 2.5)
        inertia = (i1, i2, i2 * rngp.uniform(1.3, 2.5))
        w2, eps = rngp.uniform(2.0, 10.0), rngp.uniform(0.10, 0.30)
        pi0 = (inertia[0] * eps * w2, inertia[1] * w2, inertia[2] * eps * w2)
        qp, q0 = rand_quat(rngp), rand_quat(rngp)
        for with_qp in (False, True):
            pi, q = pi0, q0
            l0 = qrot(q, qrot(qp, pi))                    # world L = R(q) R(q_p) P
            for _ in range(600):
                pi, q = split_flow_qp(inertia, pi, q, qp, 1.0 / 60, with_qp)
            l1 = qrot(q, qrot(qp, pi))
            drift[with_qp][0] = max(drift[with_qp][0], norm(sub(l1, l0)) / norm(l0))
            drift[with_qp][1] = max(drift[with_qp][1], math.degrees(math.acos(max(-1.0, min(1.0, dot(l0, l1) / (norm(l0) * norm(l1)))))))
        pa, qa, pb, qb = pi0, qnorm(qmul(q0, qp)), pi0, q0      # a: the same body with its body frame ON its principal frame
        for _ in range(600):
            pa, qa = split_flow(inertia, pa, qa, 1.0 / 60, True)
            pb, qb = split_flow_qp(inertia, pb, qb, qp, 1.0 / 60, True)
        frame_diff = max(frame_diff, 1.0 - abs(sum(qa[k] * qnorm(qmul(qb, qp))[k] for k in range(4))))
    print(f"    first text, q <- q * (t e_i, 1): world L changes by up to {drift[False][0]:.3f} of its size, direction by {drift[False][1]:.1f} degrees")
    print(f"    fixed text, q <- q * q_p * (t e_i, 1) * q_p^-1: {drift[True][0]:.1e} of its size, {drift[True][1]:.1e} degrees")
    check("R9: the first text's update loses the world angular momentum when the principal axes are tilted", drift[False][0] > 0.1)
    check("with q_p in the update the world angular momentum is kept to rounding", drift[True][0] < 1e-10, f"largest change {drift[True][0]:.1e}")
    check("and the motion is the same whatever q_p is (compared with the body frame put on the principal frame)", frame_diff < 1e-10,
          f"largest difference {frame_diff:.1e}")

    # ---- review finding R14: three equal moments
    def one_turn(q, w_world, h):
        """Three equal moments (MATH 3.3, fix run): ONE rational turn about w, by 2 atan(|w| h / 2)."""
        t = mul(w_world, 0.5 * h)
        k = 1.0 / math.sqrt(1.0 + dot(t, t))
        return qnorm(qmul((t[0] * k, t[1] * k, t[2] * k, k), q))

    print("  [model] review finding R14: a body with three equal moments, |w| = 20 rad/s, 60 Hz, 1 s.")
    print("          Angle between the result and the exact rotation, as a share of |w| t:")
    five, single = [], []
    for axis, name in (((1.0, 0.0, 0.0), "axis 1"), ((0.0, 0.0, 1.0), "axis 3"), (unit((1.0, 1.0, 1.0)), "(1,1,1)"), (unit((0.3, -0.8, 0.52)), "(0.3,-0.8,0.52)")):
        q0 = (0.0, 0.0, 0.0, 1.0)
        w_world = mul(axis, 20.0)
        q5, pi, q1 = q0, w_world, q0
        for _ in range(60):
            pi, q5 = split_flow((1.0, 1.0, 1.0), pi, q5, 1.0 / 60, True)
            q1 = one_turn(q1, w_world, 1.0 / 60)
        exact = qnorm(qmul(qexp(w_world, 1.0), q0))
        e5 = 2 * math.acos(min(1.0, abs(sum(q5[k] * exact[k] for k in range(4))))) / 20.0
        e1 = 2 * math.acos(min(1.0, abs(sum(q1[k] * exact[k] for k in range(4))))) / 20.0
        five.append(e5)
        single.append(e1)
        print(f"      spin about {name:<16s}: five turns {e5 * 100:.4f}%, one turn about w {e1 * 100:.4f}%")
    th = 20.0 / 60
    print(f"      (w h)^2 / 12 = {th * th / 12 * 100:.4f}%; one turn at 240 Hz: {(1.0 - 2 * math.atan(20.0 / 480) / (20.0 / 240)) * 100:.4f}%")
    check("R14: with five turns the error of an equal-moment body depends on the axis (so the first text's claims were wrong)",
          max(five) > 2 * min(five), f"from {min(five) * 100:.4f}% to {max(five) * 100:.4f}%")
    check("one rational turn about w gives the same error for every axis, (w h)^2 / 12 to within 2%",
          max(single) - min(single) < 1e-9 and abs(single[0] / (th * th / 12) - 1.0) < 0.02)
    # Until fix run 6 this check compared the closed form 1 - 2 atan(a/2) / a with a tolerance typed in here, and never
    # ran the update it is named after (review 4, finding m5). Now both updates are stepped and compared, the angle is
    # read from the first-order step's own quaternion, and the tolerance's divisor is read from AT-03-06's text.
    rngo = random.Random(307)
    same = 0.0
    for _ in range(200):
        q, w, h = rand_quat(rngo), mul(rand_unit(rngo), rngo.uniform(0.1, 50.0)), 1.0 / rngo.choice([60, 120, 240, 480])
        d = qmul((w[0], w[1], w[2], 0.0), q)
        first = qnorm(tuple(q[i] + 0.5 * h * d[i] for i in range(4)))
        rule = one_turn(q, w, h)
        same = worst_of(same, max(abs(first[i] - rule[i]) for i in range(4)))
    th50 = 50.0 / 60
    step = qnorm((0.0, 0.5 * th50, 0.0, 1.0))                  # one first-order step from the identity, 50 rad/s about y, normalised
    first_order = 1.0 - 2 * math.atan2(norm(step[:3]), step[3]) / th50
    said = quoted(ACC, "angle error at most `(w h)^2 / {}` of the angle turned")
    print(f"    AT-03-06 at 50 rad/s and 60 Hz: a first-order update with normalisation is off by {first_order * 100:.4f}% of the angle; "
          f"the tolerance is (w h)^2 / {said[0]} = {th50 * th50 / number(said[0]) * 100:.4f}%")
    check("so AT-03-06 cannot catch a first-order update with normalisation: it turns the same angle as the rule "
          "(200 random steps of both, compared), and that is inside the tolerance AT-03-06 prints",
          same < 1e-12 and first_order < th50 * th50 / number(said[0]), f"largest difference between the two quaternions {same:.1e}")
    grow, qn = 1.0, (0.0, 0.0, 0.0, 1.0)
    for _ in range(60):
        d = qmul((0.0, 50.0, 0.0, 0.0), qn)
        qn = tuple(qn[i] + 0.5 / 60 * d[i] for i in range(4))
    grow = math.sqrt(sum(c * c for c in qn))
    check("AT-03-06's negative check: a first-order update with NO normalisation breaks the unit-length rule (1e-6)", abs(grow - 1.0) > 1e-6,
          f"|q| after 1 s at 50 rad/s and 60 Hz: {grow:.3g}")


# ================================================================= D. mass properties
def box_mesh(a, b, c):
    x, y, z = a / 2, b / 2, c / 2
    v = [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)]
    quads = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (0, 4, 7, 3)]  # outward
    tris = []
    for q in quads:
        tris += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    return v, tris


def mesh_mass_properties(verts, tris, density):
    """Signed tetrahedra from the origin. Covariance of a tetrahedron (0, a, b, c):
    det/120 * A M A^T with A = [a b c] and M = [[2,1,1],[1,2,1],[1,1,2]]."""
    vol, first = 0.0, (0.0, 0.0, 0.0)
    cov = [[0.0] * 3 for _ in range(3)]
    for i, j, k in tris:
        a, b, c = verts[i], verts[j], verts[k]
        d = dot(a, cross(b, c))
        vol += d / 6
        first = add(first, mul(add(add(a, b), c), d / 24))
        pts = (a, b, c)
        for r in range(3):
            for s in range(3):
                acc = 0.0
                for p in range(3):
                    for q in range(3):
                        acc += pts[p][r] * (2.0 if p == q else 1.0) * pts[q][s]
                cov[r][s] += d / 120 * acc
    mass = density * vol
    com = mul(first, 1.0 / vol)
    # inertia about the origin, then shift to the centre of mass
    tr = cov[0][0] + cov[1][1] + cov[2][2]
    io = [[density * ((tr if r == s else 0.0) - cov[r][s]) for s in range(3)] for r in range(3)]
    d2 = dot(com, com)
    ic = [[io[r][s] - mass * ((d2 if r == s else 0.0) - com[r] * com[s]) for s in range(3)] for r in range(3)]
    return mass, com, ic


def jacobi_eigen(m, sweeps):
    """Cyclic Jacobi with a fixed number of sweeps (no data-dependent stop)."""
    a = [list(r) for r in m]
    v = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    for _ in range(sweeps):
        for p, q in ((0, 1), (0, 2), (1, 2)):
            if a[p][q] == 0.0:
                continue
            theta = (a[q][q] - a[p][p]) / (2 * a[p][q])
            t = (1.0 if theta >= 0 else -1.0) / (abs(theta) + math.sqrt(theta * theta + 1))
            c = 1 / math.sqrt(t * t + 1)
            s = t * c
            for k in range(3):
                akp, akq = a[k][p], a[k][q]
                a[k][p], a[k][q] = c * akp - s * akq, s * akp + c * akq
            for k in range(3):
                apk, aqk = a[p][k], a[q][k]
                a[p][k], a[q][k] = c * apk - s * aqk, s * apk + c * aqk
            for k in range(3):
                vkp, vkq = v[k][p], v[k][q]
                v[k][p], v[k][q] = c * vkp - s * vkq, s * vkp + c * vkq
    return [a[0][0], a[1][1], a[2][2]], v, max(abs(a[0][1]), abs(a[0][2]), abs(a[1][2]))


def section_d():
    print("\nD. Mass properties (MATH 4, AT-03-02)")
    rng = random.Random(404)
    # capsule against slice integration
    worst = 0.0
    for _ in range(20):
        r, length, rho = rng.uniform(0.05, 1.0), rng.uniform(0.0, 3.0), rng.uniform(100, 3000)
        mc, mh = rho * math.pi * r * r * length, rho * 2 / 3 * math.pi * r ** 3
        iyy = mc * r * r / 2 + 2 * 0.4 * mh * r * r
        ixx = mc * (r * r / 4 + length * length / 12) + 2 * mh * (83 / 320 * r * r + (length / 2 + 3 * r / 8) ** 2)
        n = 20000
        top = length / 2 + r
        m_num = iy_num = ix_num = 0.0
        for k in range(n):
            y = -top + (k + 0.5) * 2 * top / n
            rr = r if abs(y) <= length / 2 else math.sqrt(max(0.0, r * r - (abs(y) - length / 2) ** 2))
            dm = rho * math.pi * rr * rr * 2 * top / n
            m_num += dm
            iy_num += dm * rr * rr / 2
            ix_num += dm * (rr * rr / 4 + y * y)
        worst = max(worst, abs(m_num - (mc + 2 * mh)) / (mc + 2 * mh), abs(iy_num - iyy) / iyy, abs(ix_num - ixx) / ixx)
    print("  [independent] capsule formulas against 20,000-slice integration, 20 random capsules (length 0 allowed)")
    check("mass, Iyy and Ixx", worst < 1e-6, f"worst relative difference {worst:.1e}")
    # signed-tetrahedron mesh integration against a rotated, shifted box
    worst = 0.0
    for _ in range(50):
        a, b, c = rng.uniform(0.1, 3), rng.uniform(0.1, 3), rng.uniform(0.1, 3)
        rho = rng.uniform(100, 3000)
        q, shift = rand_quat(rng), mul(rand_unit(rng), rng.uniform(0, 20))
        verts, tris = box_mesh(a, b, c)
        verts = [add(qrot(q, p), shift) for p in verts]
        mass, com, ic = mesh_mass_properties(verts, tris, rho)
        m_true = rho * a * b * c
        diag = (m_true * (b * b + c * c) / 12, m_true * (a * a + c * c) / 12, m_true * (a * a + b * b) / 12)
        rm = qmat(q)
        want = mat_mul(mat_mul(rm, ((diag[0], 0, 0), (0, diag[1], 0), (0, 0, diag[2]))), mat_t(rm))
        scale = max(diag)
        err = max(abs(ic[r][s] - want[r][s]) for r in range(3) for s in range(3)) / scale
        worst = max(worst, err, abs(mass - m_true) / m_true, norm(sub(com, shift)) / max(a, b, c))
    print("  [independent] signed-tetrahedron integration of a 12-triangle box mesh, rotated and moved up to 20 m off the origin,")
    print("                against the analytic box tensor R diag R^T (50 random boxes)")
    check("mass, centre of mass and full 3x3 tensor about the centre of mass", worst < 1e-9, f"worst relative difference {worst:.1e}")
    verts, tris = box_mesh(1, 2, 3)
    flipped = [(i, k, j) for i, j, k in tris]
    m_neg, _, _ = mesh_mass_properties(verts, flipped, 1000.0)
    check("inward winding gives negative mass (must be rejected as an error)", m_neg < 0, f"mass {m_neg:.0f} kg for a 6000 kg box")
    # fixed-sweep Jacobi
    worst_off = {s: 0.0 for s in (4, 6, 8, 10)}
    worst_rec = 0.0
    for _ in range(2000):
        q = rand_quat(rng)
        dvals = sorted(rng.uniform(0.01, 10) for _ in range(3))
        if rng.random() < 0.3:
            dvals[1] = dvals[0] * (1 + rng.uniform(0, 1e-6))  # nearly equal pair
        rm = qmat(q)
        m = mat_mul(mat_mul(rm, ((dvals[0], 0, 0), (0, dvals[1], 0), (0, 0, dvals[2]))), mat_t(rm))
        m = tuple(tuple((m[r][s] + m[s][r]) / 2 for s in range(3)) for r in range(3))
        for s in worst_off:
            vals, vec, off = jacobi_eigen(m, s)
            worst_off[s] = max(worst_off[s], off / max(dvals))
        vals, vec, _ = jacobi_eigen(m, 8)
        worst_rec = max(worst_rec, max(abs(sorted(vals)[i] - dvals[i]) / max(dvals) for i in range(3)))
    print("  [independent] cyclic Jacobi with a FIXED sweep count on 2000 random symmetric tensors (30% with a nearly equal pair):")
    print("    largest remaining off-diagonal term, relative: " + ", ".join(f"{s} sweeps {v:.1e}" for s, v in worst_off.items()))
    check("8 sweeps recover the principal moments", worst_rec < 1e-12, f"worst relative difference {worst_rec:.1e}")


# ================================================================= E. friction and rolling oracles
def tangent_basis(n):
    """MATH 9.2."""
    t1 = unit((n[1], -n[0], 0.0)) if abs(n[0]) >= 0.57735 else unit((0.0, n[2], -n[1]))
    return t1, cross(n, t1)


def point_k(m, inertia, q, r):
    """K of MATH 11.2 for one body against a fixed one: an impulse j at arm r changes the point's velocity by K j.
    Returned as rows."""
    rot = qmat(q)

    def inv_inertia(v):
        local = mat_vec(mat_t(rot), v)
        return mat_vec(rot, tuple(local[i] / inertia[i] for i in range(3)))
    cols = [add(mul(e, 1.0 / m), cross(inv_inertia(cross(r, e)), r)) for e in ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))]
    return tuple(tuple(cols[j][i] for j in range(3)) for i in range(3))


def friction_rows(k, v, t1, t2, passes):
    """The first text of MATH 9.1: the two tangents one after the other, each with its own 1 / k_t. No clamp.
    Returns the world impulse."""
    total = (0.0, 0.0, 0.0)
    for _ in range(passes):
        for t in (t1, t2):
            total = add(total, mul(t, -dot(add(v, mat_vec(k, total)), t) / dot(t, mat_vec(k, t))))
    return total


def friction_block(k, v, t1, t2):
    """The fixed rule: one 2x2 solve in the tangent plane. No clamp. Returns the world impulse."""
    a, b, c = dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2))
    r1, r2 = -dot(v, t1), -dot(v, t2)
    det = a * c - b * b
    return add(mul(t1, (c * r1 - b * r2) / det), mul(t2, (a * r2 - b * r1) / det))


def section_e():
    print("\nE. Sliding, rolling and friction oracles (MATH 9, AT-08-01 to AT-08-09)")
    rng = random.Random(505)
    g = 9.81
    # sliding sphere -> rolling, regularised Coulomb friction, small steps
    # Friction force per unit mass: -mu g * clamp(slip / eps, -1, 1). eps is small against the speeds
    # in the test and large enough that the explicit step is stable (3.5 mu g dt / eps < 1).
    def clamp1(x): return max(-1.0, min(1.0, x))
    worst = 0.0
    for _ in range(4):
        v0, mu, r = rng.uniform(1, 6), rng.uniform(0.2, 0.9), rng.uniform(0.05, 0.5)
        dt, eps, v, w, x, t = 2e-6, 2e-4, v0, 0.0, 0.0, 0.0
        t_roll = None
        t_end = 1.3 * 2 * v0 / (7 * mu * g)
        while t < t_end:
            slip = v - w * r
            f = -mu * g * clamp1(slip / eps)
            v += f * dt
            w += (-f * r) / (0.4 * r * r) * dt
            x += v * dt
            t += dt
            if t_roll is None and slip <= eps:
                t_roll, x_roll = t, x
        worst = max(worst, abs(v - 5 * v0 / 7) / v0, abs(t_roll - 2 * v0 / (7 * mu * g)) / (2 * v0 / (7 * mu * g)),
                    abs(x_roll - 12 * v0 * v0 / (49 * mu * g)) / (12 * v0 * v0 / (49 * mu * g)))
    print("  [independent] sliding solid sphere, regularised friction force integrated with 2e-6 s steps (4 random cases)")
    check("v = 5 v0/7, t = 2 v0/(7 mu g), d = 12 v0^2/(49 mu g)", worst < 2e-3, f"worst relative difference {worst:.1e}")
    # incline: rolling without slip, and slipping
    worst_roll, worst_slip = 0.0, 0.0
    for _ in range(8):
        th = math.radians(rng.uniform(5, 50))
        r = rng.uniform(0.05, 0.5)
        mu_min = 2 * math.tan(th) / 7
        for regime in ("roll", "slip"):
            mu = mu_min * (rng.uniform(1.3, 3.0) if regime == "roll" else rng.uniform(0.2, 0.8))
            v = w = 0.0
            dt, eps = 1e-5, 1e-3
            n = int(0.5 / dt)
            for k in range(n):
                if k == n // 2:
                    v_mid, w_mid = v, w
                slip = v - w * r
                f = -mu * g * math.cos(th) * clamp1(slip / eps)
                v += (g * math.sin(th) + f) * dt
                w += (-f * r) / (0.4 * r * r) * dt
            a, alpha = (v - v_mid) / 0.25, (w - w_mid) / 0.25  # measured over the second half, after the start-up
            if regime == "roll":
                worst_roll = max(worst_roll, abs(a - 5 * g * math.sin(th) / 7) / a, abs(alpha * r - a) / a)
            else:
                want_a = g * (math.sin(th) - mu * math.cos(th))
                want_al = 5 * mu * g * math.cos(th) / (2 * r)
                worst_slip = max(worst_slip, abs(a - want_a) / want_a, abs(alpha - want_al) / want_al)
    print("  [independent] sphere on an incline, same friction model, 8 random slopes (5-50 degrees) and radii")
    check("mu above 2 tan(theta)/7: a = 5 g sin(theta)/7 and no slip", worst_roll < 2e-3, f"worst relative difference {worst_roll:.1e}")
    check("mu below it: a = g (sin - mu cos), angular acceleration 5 mu g cos/(2 r)", worst_slip < 2e-3, f"worst relative difference {worst_slip:.1e}")
    # rolling resistance: torque cap mu_r * r * N, no slip. Unknowns a and friction force f.
    worst = 0.0
    for _ in range(50):
        m, r, mu_r = rng.uniform(0.1, 50), rng.uniform(0.05, 1), rng.uniform(0.01, 0.3)
        tau = mu_r * r * m * g
        inertia = 0.4 * m * r * r
        # m a = f ; I a / r = -f r - tau  ->  solve the 2x2 system directly
        a = -tau / r / (m + inertia / (r * r))
        f = m * a
        worst = max(worst, abs(a + 5 * mu_r * g / 7) / (5 * mu_r * g / 7), abs(abs(f) / (m * g) - 5 * mu_r / 7) / (5 * mu_r / 7))
    print("  [arithmetic] rolling resistance (torque limit mu_r r N): solving the two equations of motion")
    check("a = -5 mu_r g/7, stopping distance 7 v0^2/(10 mu_r g), needs static friction >= 5 mu_r/7", worst < 1e-12, f"residual {worst:.1e}")
    print(f"    example: v0 = 3 m/s, mu_r = 0.05 -> stops in {7 * 9 / (10 * 0.05 * g):.3f} m after {3 / (5 * 0.05 * g / 7):.3f} s")
    print(f"    spinning resistance (torque limit mu_s rho N) on a sphere: stops after I w0/(mu_s rho m g); "
          f"r = 0.1 m, w0 = 20 rad/s, mu_s rho = 0.002 m -> {0.4 * 0.01 * 20 / (0.002 * g):.3f} s")
    # friction at the limit: what each clamp rule does to a sliding cube (review 2, finding N1)
    # The first form of this block printed "cone clamp (specified): 1.000 / 1.000 / 1.000" as a constant string. It computed
    # nothing, so it could not show that the rule then specified (the solved vector scaled to the limit) gives 0.936.
    print("  [model] friction at the limit, computed (review 2, finding N1). A cube on the ground, its four bottom corners sliding")
    print("          together at 0/30/45 degrees to a face axis, far above the limit, no stored impulse. Friction force along the")
    print("          motion, in units of mu N (1.000 is Coulomb), and the angle between the total force and the motion:")
    table = {}
    for rule in ("spec", "bisect", "run4", "first", "axis"):
        table[rule] = [cube_limit_force(rule, d) for d in (0, 30, 45)]
        label = {"spec": "the exact law for one point, 5 Newton steps (MATH 9.1 now, fix run 5)", "bisect": "the exact law for one point, by bisection (the reference)",
                 "run4": "against the slip (MATH 9.1 of fix runs 2 to 4)", "first": "solved vector scaled (D-018 as first written)",
                 "axis": "each tangent clamped alone (forbidden)"}[rule]
        print(f"    {label}: " + " / ".join(f"{f:.3f}" for f, _ in table[rule])
              + "   off the motion by " + " / ".join(f"{a:.2f}" for _, a in table[rule]) + " degrees")
    # Fix run 5: the rule of MATH 9.1 is the exact law for one point. It opposes the slip the impulse LEAVES, so at a slip of
    # 1000 m/s it is against the motion to within the share of the slip that the impulse takes away, about 2e-10 here.
    short = max(1.0 - f for f, _ in table["spec"])
    check("MATH 9.1 now (fix run 5): the force is mu N along the motion at every angle, and equal to the bisection's",
          all(abs(1.0 - f) < 1e-9 and a < 1e-6 for f, a in table["spec"])
          and all(abs(f - fb) < 1e-12 for (f, _), (fb, _) in zip(table["spec"], table["bisect"])),
          f"short of mu N by at most {short:.1e}; largest difference from the bisection {max(abs(f - fb) for (f, _), (fb, _) in zip(table['spec'], table['bisect'])):.1e}")
    # Review 3, finding m4 (fix run 5). Two lines here were checks that held by construction: the rule of fix runs 2 to 4
    # returns L against the slip whatever K_t is, and a clamp of each tangent alone returns L on both axes at 45 degrees.
    # They are lines of output now (the table above has the numbers) and are not counted.
    print("    (not checks, by construction of the two rules: 'against the slip' gives mu N along the motion at every angle, and a per-axis")
    print(f"     clamp gives {table['axis'][2][0]:.3f} times mu N at 45 degrees, so it stops {100 * (1 - 1 / math.sqrt(2)):.1f}% short; forbidden: BRIEF 5.6.4, CLAUDE.md rule 4)")
    check("the solved vector scaled to the limit gives less than mu N along a face axis (the finding: 0.936)",
          abs(table["first"][0][0] - 0.9363) < 1e-4, f"{table['first'][0][0]:.4f}, so a cube stops {100 * (1 / table['first'][0][0] - 1):.2f}% late")
    # review finding R19: does the friction solve depend on the tangent basis, and what does a stored impulse mean after a switch?
    rng = random.Random(1919)
    worst_rows = {1: 0.0, 4: 0.0, 16: 0.0}
    per_case = []
    worst_block = 0.0
    cases = 1000
    for _ in range(cases):
        m = rng.uniform(1.0, 10.0)
        hx = [rng.uniform(0.05, 1.0) for _ in range(3)]
        inertia = (m / 3 * (hx[1] ** 2 + hx[2] ** 2), m / 3 * (hx[0] ** 2 + hx[2] ** 2), m / 3 * (hx[0] ** 2 + hx[1] ** 2))
        k = point_k(m, inertia, rand_quat(rng), mul(rand_unit(rng), rng.uniform(0.05, 1.0)))
        n, v = rand_unit(rng), rand_unit(rng)
        t1, t2 = tangent_basis(n)
        base_block = friction_block(k, v, t1, t2)
        base_rows = {p: friction_rows(k, v, t1, t2, p) for p in worst_rows}
        per_case.append(0.0)
        for deg in (15, 30, 45, 60, 75):
            c, s_ = math.cos(math.radians(deg)), math.sin(math.radians(deg))
            u1 = add(mul(t1, c), mul(t2, s_))
            u2 = cross(n, u1)
            worst_block = max(worst_block, norm(sub(friction_block(k, v, u1, u2), base_block)) / norm(base_block))
            for p in worst_rows:
                change = norm(sub(friction_rows(k, v, u1, u2, p), base_rows[p])) / norm(base_rows[p])
                worst_rows[p] = max(worst_rows[p], change)
                if p == 1:
                    per_case[-1] = max(per_case[-1], change)
    print(f"  [model] review finding R19: friction impulse at one contact point of a box (random arm, inertia, normal), no clamp,")
    print(f"          solved in the basis of MATH 9.2 and in the same basis turned by 15 to 75 degrees; {cases} cases")
    print("    two rows one after the other (first text): largest change of the impulse with the basis: "
          + "; ".join(f"{p} pass{'es' if p > 1 else ''} {100 * worst_rows[p]:.1f}%" for p in sorted(worst_rows)))
    per_case.sort()
    print(f"    those are the worst cases (thin boxes, long arms). One pass, per case: median {100 * per_case[len(per_case) // 2]:.1f}%, "
          f"9 cases in 10 below {100 * per_case[9 * len(per_case) // 10]:.1f}%")
    check("first text: before the clamp the result depends on the basis (the finding)", worst_rows[1] > 0.01)
    check("one 2x2 solve gives the same impulse in every basis", worst_block < 1e-9, f"largest change {worst_block:.1e}")
    # review 2, finding N1: the check above runs with no clamp. The same question WITH the limit, for both branches of MATH 9.1
    # as it is from fix run 5 on (inside the limit; at the limit by the exact law for one point).
    rng = random.Random(2020)
    worst_clamped, seen = 0.0, {"stick": 0, "limit": 0}
    cases = 3000
    for _ in range(cases):
        m = rng.uniform(1.0, 10.0)
        hx = [rng.uniform(0.05, 1.0) for _ in range(3)]
        inertia = (m / 3 * (hx[1] ** 2 + hx[2] ** 2), m / 3 * (hx[0] ** 2 + hx[2] ** 2), m / 3 * (hx[0] ** 2 + hx[1] ** 2))
        k = point_k(m, inertia, rand_quat(rng), mul(rand_unit(rng), rng.uniform(0.05, 1.0)))
        n = rand_unit(rng)
        t1, t2 = tangent_basis(n)
        slip = rng.choice((1e-4, 3e-3, 0.02, 0.3, 5.0)) * rng.uniform(0.5, 2.0)
        ang = rng.uniform(0.0, 2 * math.pi)
        v = add(mul(t1, slip * math.cos(ang)), mul(t2, slip * math.sin(ang)))          # the slip in the row, a world vector
        ang = rng.uniform(0.0, 2 * math.pi)
        stored = mul(add(mul(t1, math.cos(ang)), mul(t2, math.sin(ang))), rng.uniform(0.0, 2.0) * slip * m)   # world vector of 9.2
        lim = rng.choice((0.0, 0.05, 0.5, 5.0)) * slip * m
        kinetic = rng.random() < 0.7

        def world_impulse(u1, u2):
            jt, branch = friction_limit("spec", (dot(stored, u1), dot(stored, u2)), (dot(v, u1), dot(v, u2)),
                                        dot(u1, mat_vec(k, u1)), dot(u1, mat_vec(k, u2)), dot(u2, mat_vec(k, u2)), lim, kinetic)
            return add(mul(u1, jt[0]), mul(u2, jt[1])), branch
        base, branch = world_impulse(t1, t2)
        seen[branch] += 1
        for deg in (15, 30, 45, 60, 75):
            c, s_ = math.cos(math.radians(deg)), math.sin(math.radians(deg))
            u1 = add(mul(t1, c), mul(t2, s_))
            got, branch2 = world_impulse(u1, cross(n, u1))
            worst_clamped = max(worst_clamped, norm(sub(got, base)) / max(norm(base), 1e-6 * slip * m), float(branch2 != branch))
    print(f"  [model] review 2, finding N1: the same comparison WITH the limit (MATH 9.1 as it is from fix run 5 on), {cases} cases:")
    print(f"          the 2x2 solve was inside the limit in {seen['stick']} and over it in {seen['limit']} (the arms and normals are random, so")
    print(f"          K_t is far more uneven here than at a box corner: section U has the numbers)")
    check("both branches of the rule are exercised", min(seen.values()) >= 100)
    check("with the limit the impulse is still the same world vector in every basis, in both branches", worst_clamped < 1e-9,
          f"largest change {worst_clamped:.1e}")
    turned = kept = between_normals = 0.0
    for _ in range(1000):
        ang = rng.uniform(0.0, 2 * math.pi)
        pair = []
        for x in (0.57735 - 1e-6, 0.57735 + 1e-6):
            rad = math.sqrt(1.0 - x * x)
            pair.append((x, rad * math.cos(ang), rad * math.sin(ang)))
        (a1, a2), (b1, b2) = tangent_basis(pair[0]), tangent_basis(pair[1])
        th = rng.uniform(0.0, 2 * math.pi)
        j1, j2 = math.cos(th), math.sin(th)
        before = add(mul(a1, j1), mul(a2, j2))
        as_pair = add(mul(b1, j1), mul(b2, j2))                      # the two stored numbers used in the new basis
        as_vector = add(mul(b1, dot(before, b1)), mul(b2, dot(before, b2)))   # the stored world vector, projected
        turned = max(turned, math.degrees(math.acos(max(-1.0, min(1.0, dot(before, as_pair))))))
        kept = max(kept, math.degrees(math.acos(max(-1.0, min(1.0, dot(before, unit(as_vector)))))))
        between_normals = max(between_normals, math.degrees(math.acos(max(-1.0, min(1.0, dot(pair[0], pair[1]))))))
    print(f"    stored friction impulse when the normal crosses |n.x| = 0.57735 (two normals {between_normals:.5f} degrees apart, 1000 cases):")
    check("first text (two stored numbers): the impulse points somewhere else after the switch (the finding)", turned > 10.0,
          f"turned by up to {turned:.1f} degrees")
    check("stored as a world vector and projected on the new tangents: it turns no more than the normal did", kept <= between_normals + 1e-6,
          f"at most {kept:.5f} degrees")
    # box on incline, tipping
    print("  [arithmetic] box on an incline, base b along the slope, height c: the normal force acts")
    print("    c tan(theta)/2 from the centre at rest and mu_k c/2 while sliding, so it stays flat while")
    print("    tan(theta) < b/c (rest) and mu_k < b/c (sliding)")
    for th, mk in ((20, 0.2), (35, 0.5), (50, 0.9)):
        print(f"    theta={th} mu_k={mk}: a = {g * (math.sin(math.radians(th)) - mk * math.cos(math.radians(th))):.4f} m/s^2")
    # review finding R15: the tipping rule was only printed. Test it: the box as 40 x 40 point masses, gravity torque about its lower edge.
    rng = random.Random(606)
    wrong = 0
    for _ in range(400):
        th = math.radians(rng.uniform(5, 50))
        b = rng.uniform(0.2, 2.0)
        c = b / (math.tan(th) * rng.uniform(0.5, 1.5))
        gx, gy = math.sin(th), -math.cos(th)        # slope frame: x down the slope, y out of it; the pivot is the lower edge
        torque = 0.0
        for i in range(40):
            for j in range(40):
                px, py = -b * (i + 0.5) / 40, c * (j + 0.5) / 40
                torque += px * gy - py * gx           # negative turns the top of the box down the slope
        wrong += (torque < 0) != (math.tan(th) > b / c)
    print("  [model] review finding R15: a box as 1,600 point masses on a slope, 400 random cases on both sides of the rule")
    check("gravity turns it over its lower edge exactly when tan(theta) > b/c", wrong == 0, f"{wrong} of 400 disagree")
    slow, kept, cases, slowest = 0, 0, 0, float("inf")
    for i in range(12):
        for j in range(10):
            for k in range(6):
                th = math.radians(5 + 45 * i / 11)
                b = 0.2 + 1.8 * j / 9
                c = b / (math.tan(th) * (0.3 + 0.5 * k / 5))
                t_half, w2 = tip_time(th, b, c)
                cases += 1
                slow += t_half > 2.0
                kept += t_half <= 1.0
                slowest = min(slowest, w2)
    _, w_corner = tip_time(math.radians(5), 2.0, 2.0 / (0.8 * math.tan(math.radians(5))))
    print("  [model] the same box pivoting about its lower edge without slipping (RK4), over the tipping ranges of AT-08-03 as first written")
    print(f"          (slope 5 to 50 degrees, base 0.2 to 2 m, b/c from 0.3 to 0.8 of tan(theta)), {cases} cases on a grid")
    check("first text: in part of its own ranges a correct box cannot reach 0.5 rad/s in 2 s (found under R8, checked for R15)", slow > 0,
          f"{slow} of {cases}; slowest {slowest:.3f} rad/s; 5 degrees with a 2 m base is a {2.0 / (0.8 * math.tan(math.radians(5))):.1f} m box at {w_corner:.3f} rad/s")
    check("fixed text: cases are drawn only where this model reaches 0.5 rad/s within 1 s, which leaves a factor of two to the 2 s limit",
          0 < kept < cases, f"{kept} of {cases} cases qualify")


def tip_time(theta, b, c, g=9.81, target=0.5, dt=1e-3):
    """A rigid box of base b and height c on a slope, pivoting about its lower edge without slipping:
    phi'' = (3 g / (2 sqrt(b^2 + c^2))) sin(theta - atan(b/c) + phi). The model ends when the box lies on its side
    (phi = 90 degrees) or after 20 s. Returns (time at which the angular speed first reaches `target`, or infinity;
    the angular speed at 2 s, or when it landed if that was earlier)."""
    k, a0 = 3 * g / (2 * math.sqrt(b * b + c * c)), theta - math.atan2(b, c)
    if a0 <= 0:
        return float("inf"), 0.0
    phi, w, t, t_hit, w2 = 0.0, 0.0, 0.0, float("inf"), None
    acc = lambda p: k * math.sin(a0 + p)
    while t < 20.0 and phi < 0.5 * math.pi:
        k1p, k1w = w, acc(phi)
        k2p, k2w = w + 0.5 * dt * k1w, acc(phi + 0.5 * dt * k1p)
        k3p, k3w = w + 0.5 * dt * k2w, acc(phi + 0.5 * dt * k2p)
        k4p, k4w = w + dt * k3w, acc(phi + dt * k3p)
        phi += dt * (k1p + 2 * k2p + 2 * k3p + k4p) / 6
        w += dt * (k1w + 2 * k2w + 2 * k3w + k4w) / 6
        t += dt
        if w >= target and t_hit == float("inf"):
            t_hit = t
        if w2 is None and t >= 2.0:
            w2 = w
    return t_hit, (w if w2 is None else w2)


# ================================================================= F. collisions and restitution
def bounce_model(height, e, h, g, variant, threshold=1.0):
    """1D ball. variant 'spec': speculative contact, rebound from the velocity at the START of the
    impact tick (before gravity). variant 'late': impact noticed one tick later, after overlap."""
    y, v = height, 0.0
    for _ in range(100000):
        v_pre = v
        v -= g * h
        if variant == "spec":
            if y + v * h < 0.0:
                y = 0.0
                if -v_pre > threshold:
                    return 0.5 * (e * v_pre) ** 2 + g * y
                return 0.0
            y += v * h
        else:
            y += v * h
            if y < 0.0:
                # resolved at the end of this tick: rebound from the velocity that entered the tick
                if -v_pre > threshold:
                    return 0.5 * (e * v_pre) ** 2  # position reset to the surface
                return 0.0
    return float("nan")


def bounce_ticks(height, e, h_tick, nsub, g, threshold=1.0):
    """1D ball with substeps, MATH 8.4 and 9.6 (added for review finding R6). Each tick: remember the approach speed at
    its START. Each substep: gravity; the speculative row (the ball may close the gap and no more; impulse >= 0); move.
    After the substeps: if the row gave an impulse and the approach speed at the start of the TICK was above the
    threshold, the speed becomes e times that approach speed.
    Returns (energy per unit mass after the bounce, approach speed used, contact impulse per unit mass over the tick)."""
    y, v, h = height, 0.0, h_tick / nsub
    for _ in range(100000):
        v_start, impulse = v, 0.0
        for _ in range(nsub):
            v -= g * h
            if v < -y / h:
                impulse += -y / h - v
                v = -y / h
            y += v * h
        if impulse > 0.0:
            if -v_start > threshold:
                impulse += e * (-v_start) - v
                v = e * (-v_start)
            return 0.5 * v * v + g * y, -v_start, impulse
    return float("nan"), 0.0, 0.0


def bounce_sweep(height, e, h_tick, nsub, g, margin=0.020, toi_gap=0.005, r_min=0.25, threshold=1.0):
    """The ball of bounce_ticks with the two things MATH 10 adds (review 2, finding N2). (1) The speculative row exists
    only in a tick that STARTS with the gap inside SPECULATIVE_MARGIN (10.1). (2) A tick with no row is followed by the
    sweep of 10.2 to 10.4: if the ball travelled more than min(SPECULATIVE_MARGIN, 0.5 r_min), it is advanced along the
    straight line from its start pose to its end pose (10.3, `advance` of section J) and, at a hit, put back where the
    gap is the target and KEEPS its end-of-tick velocity (10.4). The scene follows the review's drop_sweep.py.
    Returns a dict: energy after the bounce (per unit mass); approach = the speed at the START of the landing tick,
    which is what 9.6 uses and 13.2 reports; impulse over the landing tick (per unit mass); swept = sweep stops before
    the landing; and two speeds for the options of N2: at_row = the speed with which the ball enters the substep in
    which the row first acts; at_hit = the speed on the stepped path at the moment the ball is first held (by the
    sweep's stop, or else by the row), taken as linear inside the substep."""
    y, v, h = height, 0.0, h_tick / nsub
    swept, carried = 0, None
    for _ in range(200000):
        row = y <= margin
        y0, v0, impulse = y, v, 0.0
        at_row = at_hit = None
        path = []
        for _ in range(nsub):
            v -= g * h
            if row and v < -y / h:
                if at_row is None:
                    at_row = -v
                    at_hit = -v - g * h * (1.0 - y / (-v * h))      # the free path reaches the ground after y / (|v| h) of this substep
                impulse += -y / h - v
                v = -y / h
            path.append((y, v))
            y += v * h
        if row:
            if impulse > 0.0:
                approach = -v0
                if approach > threshold:
                    impulse += e * approach - v
                    v = e * approach
                return dict(energy=0.5 * v * v + g * y, approach=approach, impulse=impulse, swept=swept, at_row=at_row,
                            at_hit=carried if carried is not None else at_hit)
            continue
        if y0 - y > min(margin, 0.5 * r_min) and y < toi_gap:
            y_end = y
            t, status, _ = advance(lambda t_: y0 + (y_end - y0) * t_ / h_tick, (y0 - y_end) / h_tick, h_tick, toi_gap)
            y = y0 + (y_end - y0) * t / h_tick                       # 10.4: the pose at t; the velocity stays the end velocity
            swept += 1
            for ys, vs in path:                                      # where the stepped path passes the stop height
                if ys + vs * h <= y:
                    carried = -vs - g * h * (1.0 - (ys - y) / (-vs * h))
                    break
    raise RuntimeError("the ball never landed")


def section_f():
    print("\nF. Restitution and two-body collisions (MATH 9.6, 9.7; AT-08-06, AT-08-07)")
    rng = random.Random(606)
    g = 9.81
    worst, worst_ratio, loosest = 0.0, 0.0, 0.0
    n_cases = 0
    for _ in range(3000):
        height, e = rng.uniform(0.5, 10.0), rng.uniform(0.2, 1.0)
        hz = rng.choice([60, 120, 240])
        h = 1.0 / hz
        vimp = math.sqrt(2 * g * height)
        tol = e * e * (1.5 * g * h * vimp + (g * h) ** 2)
        for variant in ("spec", "late"):
            got = bounce_model(height, e, h, g, variant)
            err = abs(got - e * e * g * height)
            worst = max(worst, err / (e * e * g * height))
            worst_ratio = max(worst_ratio, err / tol)
            n_cases += 1
        loosest = max(loosest, tol / (e * e * g * height))
    print("  [model] 1D ball dropped from H onto a plane, two ways of noticing the impact, 3000 random (H 0.5-10 m, e 0.2-1, 60-240 Hz)")
    print(f"    rebound energy per unit mass against e^2 g H: worst relative error {worst * 100:.1f}%")
    check("always inside the tolerance e^2 (1.5 g h sqrt(2 g H) + (g h)^2)", worst_ratio <= 1.0, f"largest error/tolerance {worst_ratio:.3f} over {n_cases} runs")
    print(f"    the tolerance itself, as a share of e^2 g H: at most {loosest * 100:.1f}% (H = 0.5 m at 60 Hz); "
          f"H = 2 m at 60 Hz: {100 * (1.5 * g / 60 * math.sqrt(2 * g * 2) + (g / 60) ** 2) / (g * 2):.1f}%; "
          f"H = 10 m at 240 Hz: {100 * (1.5 * g / 240 * math.sqrt(2 * g * 10) + (g / 240) ** 2) / (g * 10):.1f}%")
    halves = []
    for hz in (60, 120, 240, 480):
        errs = [abs(bounce_model(hh, 0.7, 1.0 / hz, g, "spec") - 0.49 * g * hh) / (0.49 * g * hh)
                for hh in [0.5 + 0.019 * k for k in range(500)]]
        halves.append(sum(errs) / len(errs))
    print("    mean relative error over 500 heights, e = 0.7: " + ", ".join(f"{hz} Hz {v * 100:.2f}%" for hz, v in zip((60, 120, 240, 480), halves)))
    check("mean error falls by about half when h is halved", all(0.35 < halves[i + 1] / halves[i] < 0.65 for i in range(3)))
    # negative check: a wrong restitution exponent. Review 3, finding m4 (fix run 5): this was arithmetic on three fixed heights
    # and could not fail. Now the model itself is run with the wrong coefficient, sqrt(e), over the test's heights and rates,
    # and judged with the expected value and the tolerance of e.
    wrong = [abs(bounce_model(hh, math.sqrt(0.5), 1.0 / hz, g, "spec") - 0.25 * g * hh) / (0.25 * (1.5 * g / hz * math.sqrt(2 * g * hh) + (g / hz) ** 2))
             for hz in (60, 120, 240) for hh in [0.5 + 0.095 * k for k in range(101)]]
    check("negative check: the model run with rebound speed sqrt(e) v (energy e, not e^2) is outside the tolerance for e = 0.5 at every height and rate",
          min(wrong) > 1.0, f"error/tolerance {min(wrong):.1f} to {max(wrong):.1f} over {len(wrong)} runs (H 0.5 to 10 m; 60, 120 and 240 Hz)")
    # ---- review finding R6: the engine has substeps, and 9.6 reads the approach speed once per TICK
    print("  [model] review finding R6: the same ball with substeps (MATH 8.4, 9.6). 4,000 random (H 0.5-10 m, e 0.2-1, tick 1/60-1/240)")
    rng6 = random.Random(607)
    out_sub = out_sub_add = out_tick = n4 = 0
    worst_tick = worst_imp = worst_v_lo = worst_v_hi = worst_imp_rule = 0.0
    for _ in range(4000):
        height, e, ht, nsub = rng6.uniform(0.5, 10.0), rng6.uniform(0.2, 1.0), 1.0 / rng6.choice([60, 120, 240]), rng6.choice([1, 2, 4, 8])
        vimp = math.sqrt(2 * g * height)
        got, v_used, imp = bounce_ticks(height, e, ht, nsub, g)
        err = abs(got - e * e * g * height)
        hs = ht / nsub
        if nsub == 4:
            n4 += 1
            out_sub += err > e * e * (1.5 * g * hs * vimp + (g * hs) ** 2)
            out_sub_add += err > e * e * (1.5 * g * hs * vimp + (g * hs) ** 2) + g * 0.025
        tol = e * e * (1.5 * g * ht * vimp + (g * ht) ** 2)
        out_tick += err > tol
        worst_tick = max(worst_tick, err / tol)
        worst_v_lo, worst_v_hi = max(worst_v_lo, (vimp - v_used) / (g * ht)), max(worst_v_hi, (v_used - vimp) / (g * ht))
        worst_imp = max(worst_imp, abs(imp - (1 + e) * vimp) / (g * ht))
        worst_imp_rule = max(worst_imp_rule, abs(imp - (1 + e) * vimp) / (0.02 * (1 + e) * vimp + 2 * g * ht))
    print(f"    first text (tolerance written with the SUBSTEP h), the {n4} cases with 4 substeps: {out_sub} outside; "
          f"with its extra g * 0.025 m: {out_sub_add} outside")
    check("R6: with substeps the spec'd engine fails the first text's tolerance", out_sub > n4 // 2)
    print(f"    fixed text (tolerance written with the TICK): {out_tick} of 4000 outside; largest error/tolerance {worst_tick:.3f}")
    check("the bounce stays inside e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2) for 1, 2, 4 and 8 substeps", out_tick == 0 and worst_tick <= 1.0)
    corner_old = 0.04 * (1.5 * g / 240 * math.sqrt(2 * g * 0.5) + (g / 240) ** 2) + g * 0.025
    corner_new = 0.04 * (1.5 * g / 60 * math.sqrt(2 * g * 0.5) + (g / 60) ** 2) + g * 0.002
    print(f"    corner e = 0.2, H = 0.5 m, 60 Hz: expected {0.04 * g * 0.5:.4f} J/kg. A ball that does not bounce is off by all of it.")
    print(f"      first text's tolerance (4 substeps, + g * 0.025 m): {corner_old:.4f} J/kg; fixed (tick, + g * LINEAR_SLOP): {corner_new:.4f} J/kg")
    # Review 3, finding m4 (fix run 5): the next two checks were arithmetic on the expected value alone ("off by all of it").
    # Now the model is run with e = 0 and its result is judged as if the pair had the e of the case.
    dead_corner = abs(bounce_ticks(0.5, 0.0, 1.0 / 60, 4, g)[0] - 0.04 * g * 0.5)
    check("a ball that does not bounce (the model run with e = 0, judged as e = 0.2) passed the first text's tolerance in that corner and fails the fixed one",
          corner_new < dead_corner < corner_old, f"its error is {dead_corner:.4f} J/kg")
    dead = min(abs(bounce_ticks(hh, 0.0, ht, 4, g)[0] - e * e * g * hh) / (e * e * (1.5 * g * ht * math.sqrt(2 * g * hh) + (g * ht) ** 2) + g * 0.002)
               for e in (0.2, 0.5, 1.0) for hh in (0.5, 2.0, 10.0) for ht in (1 / 60, 1 / 120, 1 / 240))
    check("negative check: no bounce at all (the model run with e = 0) is outside the fixed tolerance at every corner of the ranges", dead > 1.0,
          f"smallest error/tolerance {dead:.1f}")
    halves6 = []
    for hz in (60, 120, 240, 480):
        errs = [abs(bounce_ticks(hh, 0.7, 1.0 / hz, 4, g)[0] - 0.49 * g * hh) / (0.49 * g * hh) for hh in [0.5 + 0.019 * k for k in range(500)]]
        halves6.append(sum(errs) / len(errs))
    print("    mean relative error over 500 heights, e = 0.7, 4 substeps: " + ", ".join(f"{hz} Hz tick {v * 100:.2f}%" for hz, v in zip((60, 120, 240, 480), halves6)))
    check("with substeps the mean error still falls by about half when the TICK is halved", all(0.35 < halves6[i + 1] / halves6[i] < 0.65 for i in range(3)))
    print(f"    approach speed read at the start of the impact tick against sqrt(2 g H): lower by up to {worst_v_lo:.3f} g h_tick, higher by up to {max(worst_v_hi, 0.0):.3f} g h_tick")
    check("a model with a row in EVERY tick (no margin, so never a sweep): the approach speed is within 1.5 g h_tick below sqrt(2 g H) and never above",
          worst_v_lo <= 1.5 and worst_v_hi <= 1e-9, "this is not the engine MATH 10 specifies: see the block 'review 2, finding N2' below")
    print(f"    contact impulse of the impact tick against m (1 + e) sqrt(2 g H): off by up to {worst_imp:.3f} m g h_tick")
    check("AT-13-07: the impulse is within 2% + 2 m g h_tick of m (1 + e) sqrt(2 g H)", worst_imp_rule <= 1.0, f"largest error/bound {worst_imp_rule:.3f}")
    low = max(abs(bounce_ticks(hh, e, 1.0 / 60, 4, g)[2] / ((1 + e) * math.sqrt(2 * g * hh)) - 1.0)
              for hh in [0.1 + 0.0005 * k for k in range(200)] for e in (0.0, 0.5, 1.0))
    print(f"    drops of 0.1 to 0.2 m at 60 Hz: the impulse is off by up to {low * 100:.1f}% of m (1 + e) v")
    check("R6: the first text's flat 2% on the impulse could not hold for low drops", low > 0.02)
    # ---- review 2, finding N2: the same drop with the margin and the sweep of MATH 10
    print("  [model] review 2, finding N2: the drop again with what MATH 10 adds: a row only inside SPECULATIVE_MARGIN, and the sweep")
    print("          (stop 2.5 to 5 mm above the ground, END-of-tick velocity kept). The review's drops: seed 20261203, 4,000 per")
    print("          rate, H 0.1 to 10 m, e 0.2 to 1, 4 substeps, radius 0.25 m.")
    rng2 = random.Random(20261203)
    counts, drops2 = {}, {}
    for hz in (60, 120, 240):
        ht = 1.0 / hz
        drops2[hz] = [(rng2.uniform(0.1, 10.0), rng2.uniform(0.2, 1.0)) for _ in range(4000)]
        above = swept = 0
        lo = hi = 0.0
        for hh, e in drops2[hz]:
            out = bounce_sweep(hh, e, ht, 4, g)
            d = (out["approach"] - math.sqrt(2 * g * hh)) / (g * ht)
            lo, hi = min(lo, d), max(hi, d)
            above += out["approach"] > math.sqrt(2 * g * hh)
            swept += out["swept"] > 0
        counts[hz] = (above, swept, lo, hi)
        print(f"    {hz:3d} Hz: swept before landing in {swept}; approach speed minus sqrt(2 g H): from {lo:+.3f} to {hi:+.3f} g h_tick; "
              f"above sqrt(2 g H) in {above} of 4000")
    # Review 3, finding m4 (fix run 5): the check below pinned the review's three counts and nothing else, so it could fail only
    # for another seed or order of draws. The finding itself is now a check of its own, and the pin says that it is a pin.
    check("N2 reproduced: AT-13-07's upper bound `v` is broken at every rate, in more than a quarter of the drops and by more than a quarter of g h_tick",
          all(counts[hz][0] > 1000 and counts[hz][3] > 0.25 for hz in (60, 120, 240)),
          "highest " + ", ".join(f"{counts[hz][3]:+.3f}" for hz in (60, 120, 240)) + " g h_tick at 60, 120 and 240 Hz")
    check("the review's own counts (a pin on its seed and its order of draws; it adds nothing to the line above): 2,896 of 4,000 drops at 60 Hz, 2,318 at 120 Hz, 1,301 at 240 Hz",
          (counts[60][0], counts[120][0], counts[240][0]) == (2896, 2318, 1301),
          f"{counts[60][0]}, {counts[120][0]}, {counts[240][0]}; highest {counts[60][3]:+.3f} g h_tick (review: +0.787)")
    # the bound that follows from the step scheme
    print("  [derived] why, and how far. With semi-implicit Euler a free fall from rest satisfies, after every substep,")
    print("            (v + g h/2)^2 = 2 g (H - gap) + (g h/2)^2          (h = the substep; v = speed, gap = height left)")
    print("            A tick that is swept started with no row, so with gap > SPECULATIVE_MARGIN = M. Its start speed is therefore")
    print("            below sqrt(2 g (H - M) + (g h/2)^2) - g h/2, which is below sqrt(2 g H) - g h/2 as long as M >= g h^2 / 8.")
    print("            The ball keeps its END speed, one tick of gravity more: below sqrt(2 g H) + g h_tick - g h/2")
    print("            = sqrt(2 g H) + (1 - 1/(2 n_sub)) g h_tick. A landing tick that starts with a row starts below sqrt(2 g H).")
    rng3 = random.Random(1307)
    ident = 0.0
    for _ in range(300):
        hh, hsub = rng3.uniform(0.1, 10.0), 1.0 / rng3.choice([30, 60, 120, 240]) / rng3.choice([1, 2, 4, 8])
        vv, fall = 0.0, 0.0
        for _ in range(rng3.randrange(1, 400)):
            vv += g * hsub
            fall += vv * hsub
            ident = max(ident, abs((vv + g * hsub / 2) ** 2 - (2 * g * fall + (g * hsub / 2) ** 2)) / (vv + g * hsub / 2) ** 2)
    check("the identity (v + g h/2)^2 = 2 g fall + (g h/2)^2 holds after every substep (300 random falls)", ident < 1e-12, f"largest relative difference {ident:.1e}")
    # Review 3, finding m4 (fix run 5): a check on two numbers written into this line. It is a line of output now.
    print(f"    [arithmetic, not a check] the derivation's condition SPECULATIVE_MARGIN >= g h^2 / 8: g h^2 / 8 is at most {1000 * g * (1.0 / 30) ** 2 / 8:.2f} mm "
          "(30 Hz, 1 substep); the margin is 20 mm")
    over_new = over_old = under = 0
    tight = {}
    worst_lo = worst_imp_tol = worst_imp_raw = worst_en = worst_en_slop = 0.0
    runs = runs_en = 0
    for nsub in (1, 2, 4, 8):
        for hz in (60, 120, 240):
            ht = 1.0 / hz
            rngn = random.Random(1300 + 10 * nsub + hz)
            for _ in range(1000):
                hh, e = rngn.uniform(0.1, 10.0), rngn.uniform(0.2, 1.0)
                vimp = math.sqrt(2 * g * hh)
                out = bounce_sweep(hh, e, ht, nsub, g)
                d = (out["approach"] - vimp) / (g * ht)
                runs += 1
                over_old += d > 0.0
                over_new += d > 1.0 - 1.0 / (2 * nsub)
                under += d < -1.5
                tight[nsub] = max(tight.get(nsub, 0.0), d)
                worst_lo = min(worst_lo, d)
                worst_imp_raw = max(worst_imp_raw, abs(out["impulse"] - (1 + e) * vimp) / (g * ht))
                worst_imp_tol = max(worst_imp_tol, abs(out["impulse"] - (1 + e) * vimp) / (0.02 * (1 + e) * vimp + 2 * g * ht))
                if hh >= 0.5:
                    runs_en += 1
                    first_part = e * e * (1.5 * g * ht * vimp + (g * ht) ** 2)
                    worst_en = max(worst_en, abs(out["energy"] - e * e * g * hh) / first_part)
                    worst_en_slop = max(worst_en_slop, abs(out["energy"] - e * e * g * hh) / (first_part + g * 0.002))
    print(f"  [model] {runs} drops (H 0.1 to 10 m; 60, 120, 240 Hz; 1, 2, 4, 8 substeps; 1,000 each): above `v` in {over_old}; above")
    print(f"          v + (1 - 1/(2 n_sub)) g h_tick in {over_new}; more than 1.5 g h_tick below `v` in {under}.")
    print("          highest approach speed over sqrt(2 g H), in g h_tick, against the derived bound: "
          + "; ".join(f"{n_} substeps {tight[n_]:.3f} of {1 - 1 / (2 * n_):.4f}" for n_ in (1, 2, 4, 8)))
    check("AT-13-07, new upper bound v + (1 - 1/(2 n_sub)) g h_tick: 0 drops above it, for 1, 2, 4 and 8 substeps", over_new == 0 and over_old > runs // 4,
          f"0 of {runs} (the old bound `v`: {over_old})")
    check("AT-13-07, lower bound v - 1.5 g h_tick (unchanged): 0 drops below it with the sweep", under == 0, f"lowest {worst_lo:+.3f} g h_tick")
    check("the derived bound is not loose: with 4 substeps the model comes within 0.1 g h_tick of it", tight[4] > 0.875 - 0.1, f"{tight[4]:.3f} of 0.875")
    print(f"    impulse of the landing tick against m (1 + e) sqrt(2 g H), with the sweep: off by up to {worst_imp_raw:.3f} m g h_tick;")
    print(f"      against AT-13-07's 2% + 2 m g h_tick: largest error / tolerance {worst_imp_tol:.3f}")
    check("AT-13-07's impulse tolerance (2% + 2 m g h_tick, unchanged) holds with the sweep", worst_imp_tol <= 1.0, f"largest {worst_imp_tol:.3f}")
    check("but the impulse is NOT within 2 m g h_tick alone, as MATH 9.6 said in the fix run (corrected in fix run 2)", worst_imp_raw > 2.0, f"{worst_imp_raw:.3f} m g h_tick")
    print(f"    AT-08-06 with the sweep (the {runs_en} drops with H from 0.5 m): |energy error| / e^2 (1.5 g h_tick sqrt(2 g H) + (g h_tick)^2) at most {worst_en:.3f};")
    print(f"      with the + g * LINEAR_SLOP of the test: {worst_en_slop:.3f}")
    check("AT-08-06's tolerance (unchanged) holds with the sweep, for 1, 2, 4 and 8 substeps", worst_en_slop <= 1.0 and worst_en <= 1.0)
    # the two ways to redefine the reported speed
    late_over = hit_over = 0
    hit_lo = late_hi = 0.0
    for hh, e in drops2[60]:
        out = bounce_sweep(hh, e, 1.0 / 60, 4, g)
        vimp = math.sqrt(2 * g * hh)
        late_over += out["at_row"] > vimp
        late_hi = max(late_hi, (out["at_row"] - vimp) / (g / 60))
        hit_over += out["at_hit"] > vimp
        hit_lo = min(hit_lo, (out["at_hit"] - vimp) / (g / 60))
    print("  [model] the other option of N2, 'report the closing speed at the moment of the hit', on the 4,000 drops at 60 Hz:")
    print(f"    (i) read in the landing tick, when the row first acts (needs nothing new): above `v` in {late_over} of 4000, by up to {late_hi:+.3f} g h_tick.")
    print("        Worse: a swept ball enters its landing tick with the kept velocity already in it.")
    print(f"    (ii) read on the stepped path at the moment the sweep (or else the row) first holds the ball: above `v` in {hit_over} of 4000;")
    print(f"        lowest {hit_lo:+.3f} g h_tick. That needs each body's velocity after every substep, and the number kept for the next tick.")
    # Review 3, finding m4 (fix run 5): this was a check, `late_over > counts[60][0]`. The speed read when the row first acts is
    # at least the approach speed by construction, so it could not fail. It is a line of output now.
    print(f"    (not a check: by construction the speed of (i) is at least the approach speed, so (i) cannot repair the bound: {late_over} above `v` against {counts[60][0]})")
    check("N2, option (ii): the speed at the moment of the hit would keep the old bound `v` (0 above, within 1.5 g h_tick below)",
          hit_over == 0 and hit_lo >= -1.5, f"0 of 4000 above; lowest {hit_lo:+.3f} g h_tick")
    # ---- review 2, finding N6: which mean AT-08-06 means
    print("  [model] review 2, finding N6: AT-08-06's convergence rule with the sweep; 500 heights 0.5 to 10 m, 4 substeps:")
    conv_abs, conv_sgn, conv_rel = [], [], []
    for e in (0.2, 0.5, 1.0):
        rngc = random.Random(11)
        heights = [rngc.uniform(0.5, 10.0) for _ in range(500)]
        mean_abs, mean_sgn, mean_rel = {}, {}, {}
        for hz in (60, 120, 240):
            errs = [bounce_sweep(hh, e, 1.0 / hz, 4, g)["energy"] - e * e * g * hh for hh in heights]
            mean_abs[hz], mean_sgn[hz] = sum(abs(x) for x in errs) / len(errs), sum(errs) / len(errs)
            mean_rel[hz] = sum(abs(x) / (e * e * g * hh) for x, hh in zip(errs, heights)) / len(errs)
        conv_abs += [mean_abs[120] / mean_abs[60], mean_abs[240] / mean_abs[120]]
        conv_sgn += [mean_sgn[120] / mean_sgn[60], mean_sgn[240] / mean_sgn[120]]
        conv_rel += [mean_rel[120] / mean_rel[60], mean_rel[240] / mean_rel[120]]
        print(f"    e = {e}: mean ABSOLUTE error |E - e^2 g H|, 120 Hz / 60 Hz and 240 Hz / 120 Hz: {conv_abs[-2]:.3f}, {conv_abs[-1]:.3f};   "
              f"mean SIGNED error: {conv_sgn[-2]:.3f}, {conv_sgn[-1]:.3f};   mean absolute RELATIVE error: {conv_rel[-2]:.3f}, {conv_rel[-1]:.3f}")
    check("N6 reproduced: read as a signed mean, AT-08-06's ratio rule (0.35 to 0.65) fails for a correct ball", any(not 0.35 < x < 0.65 for x in conv_sgn))
    check("N6: read as the mean ABSOLUTE error, the ratio is inside 0.35 to 0.65 with the sweep", all(0.35 < x < 0.65 for x in conv_abs),
          f"{min(conv_abs):.3f} to {max(conv_abs):.3f}")
    check("N6: dividing each error by e^2 g H first is NOT the same rule: with the sweep that ratio leaves 0.35 to 0.65 for a correct ball",
          any(not 0.35 < x < 0.65 for x in conv_rel), f"{min(conv_rel):.3f} to {max(conv_rel):.3f}; so the test must say which mean it means")
    lo_abs, hi_abs, out_abs, out_rel = 9.0, 0.0, 0, 0
    for seed in range(10):
        rngc = random.Random(seed)
        heights = [rngc.uniform(0.5, 10.0) for _ in range(500)]
        mean_abs, mean_rel = {}, {}
        for hz in (60, 120, 240):
            errs = [bounce_sweep(hh, 0.7, 1.0 / hz, 4, g)["energy"] - 0.49 * g * hh for hh in heights]
            mean_abs[hz] = sum(abs(x) for x in errs) / len(errs)
            mean_rel[hz] = sum(abs(x) / (0.49 * g * hh) for x, hh in zip(errs, heights)) / len(errs)
        for a_, b_ in ((120, 60), (240, 120)):
            lo_abs, hi_abs = min(lo_abs, mean_abs[a_] / mean_abs[b_]), max(hi_abs, mean_abs[a_] / mean_abs[b_])
            out_abs += not 0.35 < mean_abs[a_] / mean_abs[b_] < 0.65
            out_rel += not 0.35 < mean_rel[a_] / mean_rel[b_] < 0.65
    print(f"    10 other sets of 500 random heights (e 0.7, 4 substeps), 20 ratios: mean of |E - e^2 g H| from {lo_abs:.3f} to {hi_abs:.3f}, "
          f"outside 0.35 to 0.65 in {out_abs}; the relative form outside in {out_rel}")
    check("N6: the mean of |E - e^2 g H| (J/kg) at the default 4 substeps is inside 0.35 to 0.65 for all 10 sets", out_abs == 0, f"{lo_abs:.3f} to {hi_abs:.3f}")
    heights = [0.5 + 0.019 * k for k in range(500)]
    by_sub = {}
    for nsub in (1, 2, 4, 8):
        mean_abs = {}
        for hz in (60, 120, 240):
            mean_abs[hz] = sum(abs(bounce_sweep(hh, 0.7, 1.0 / hz, nsub, g)["energy"] - 0.49 * g * hh) for hh in heights) / len(heights)
        by_sub[nsub] = (mean_abs[120] / mean_abs[60], mean_abs[240] / mean_abs[120])
    print("    known limit, stated: the same ratio by number of substeps (500 even heights, e 0.7): "
          + "; ".join(f"{n}: {a:.3f}, {b:.3f}" for n, (a, b) in by_sub.items()))
    check("N6, known limit: the ratio rule holds at 4 and 8 substeps and NOT at 1 substep in this model (AT-08-06 runs at the defaults: 4)",
          all(0.35 < x < 0.65 for n in (4, 8) for x in by_sub[n]) and any(not 0.35 < x < 0.65 for x in by_sub[1]))
    # head-on, general masses
    worst = 0.0
    for _ in range(1000):
        m1, m2 = rng.uniform(0.1, 100), rng.uniform(0.1, 100)
        u1, u2 = rng.uniform(0, 20), rng.uniform(-20, 0)
        e = rng.uniform(0, 1)
        v1 = (m1 * u1 + m2 * u2 - m2 * e * (u1 - u2)) / (m1 + m2)
        v2 = (m1 * u1 + m2 * u2 + m1 * e * (u1 - u2)) / (m1 + m2)
        red = m1 * m2 / (m1 + m2)
        loss = 0.5 * m1 * u1 * u1 + 0.5 * m2 * u2 * u2 - 0.5 * m1 * v1 * v1 - 0.5 * m2 * v2 * v2
        worst = max(worst, abs(m1 * v1 + m2 * v2 - m1 * u1 - m2 * u2) / (m1 * abs(u1) + m2 * abs(u2) + 1e-9),
                    abs((v2 - v1) - e * (u1 - u2)) / (abs(u1 - u2) + 1e-9),
                    abs(loss - 0.5 * red * (1 - e * e) * (u1 - u2) ** 2) / (0.5 * red * (u1 - u2) ** 2 + 1e-9))
    print("  [independent] head-on formulas for any masses and e (1000 random cases): momentum, v2 - v1 = e (u1 - u2),")
    check("and kinetic energy lost = 1/2 m_red (1 - e^2) (u1 - u2)^2 (the impact-energy definition in MATH 13.2)", worst < 1e-9, f"worst residual {worst:.1e}")


# ================================================================= G. soft constraints
def soft(hertz, zeta, h):
    om = 2 * math.pi * hertz
    a1 = 2 * zeta + h * om
    a2 = h * om * a1
    a3 = 1 / (1 + a2)
    return om / a1, a2 * a3, a3  # bias rate, mass scale, impulse scale


def section_g():
    print("\nG. Soft constraint coefficients and rest depth (MATH 8.2, 8.3)")
    rng = random.Random(707)
    worst = 0.0
    for _ in range(500):
        m, hz, zeta, h = rng.uniform(0.1, 100), rng.uniform(1, 120), rng.uniform(0.1, 20), 1.0 / rng.choice([60, 240, 480])
        c0, v0 = rng.uniform(-0.1, 0.1), rng.uniform(-5, 5)
        om = 2 * math.pi * hz
        k, d = m * om * om, 2 * m * zeta * om
        # implicit Euler on a spring-damper: lam = -h k (c0 + h v1) - h d v1, v1 = v0 + lam/m
        lam_direct = -(h * k * c0 + h * (h * k + d) * v0) / (1 + h * (h * k + d) / m)
        br, ms, isc = soft(hz, zeta, h)
        lam_formula = -m * ms * (v0 + br * c0)
        # the same total reached in three accumulated passes
        acc, v = 0.0, v0
        for _ in range(3):
            dl = -m * ms * (v + br * c0) - isc * acc
            acc += dl
            v += dl / m
        worst = max(worst, abs(lam_formula - lam_direct) / (abs(lam_direct) + 1e-12), abs(acc - lam_direct) / (abs(lam_direct) + 1e-12))
    print("  [independent] implicit spring-damper step solved directly, against the coefficient form (500 random cases)")
    check("bias rate w/a1, mass scale a2 a3, impulse scale a3; the accumulated form reaches the same impulse", worst < 1e-9, f"worst relative difference {worst:.1e}")
    # steady sag under a constant load
    worst = 0.0
    for _ in range(40):
        m, hz, zeta, h = rng.uniform(0.5, 50), rng.uniform(10, 60), rng.uniform(1, 10), 1.0 / 240
        acc_load = rng.uniform(1, 100)
        br, ms, isc = soft(hz, zeta, h)
        c, v, lam = 0.0, 0.0, 0.0
        for _ in range(20000):
            v -= acc_load * h          # the load pushes into the contact (C < 0 means overlap)
            v += lam / m               # warm start: last step's impulse is applied again as the first guess
            for _ in range(2):         # two solver passes, as an example; the fixed point does not depend on the count
                dl = -m * ms * (v + br * c) - isc * lam
                lam_new = max(0.0, lam + dl)
                v += (lam_new - lam) / m
                lam = lam_new
            c += v * h
        want = -acc_load / (2 * math.pi * hz) ** 2
        worst = max(worst, abs(c - want) / abs(want))
    print("  [model] one body pressed on a soft contact by a constant load: resting overlap against load acceleration / w^2")
    check("steady overlap = a_load / (2 pi f)^2", worst < 2e-2, f"worst relative difference {worst:.1e} over 40 random cases")
    g = 9.81
    for label, a_load in (("one box on the ground", g), ("bottom of a 15-box stack, effective mass m", 15 * g),
                          ("box pair under 14 boxes, effective mass m/2", 28 * g), ("grab press, 1600 N on 20 kg", 80.0)):
        print(f"    {label}: " + ", ".join(f"{f} Hz -> {1000 * a_load / (2 * math.pi * f) ** 2:.2f} mm" for f in (30, 60, 120)))
    # Until fix run 6 the checks of this section on [arithmetic] lines used only numbers typed in here, with limits
    # written to fit the result, so they could not fail (review 4, finding m5). They now take g, the contact frequency
    # and the slop from the table of MATH.md section 1, the limits from the tests' own text, and compare the result
    # with the numbers the documents print.
    g_doc = number(quoted(MATH_MD, "`g = {} m/s^2` by default")[0])
    hz_doc = number(quoted(MATH_MD, "| `CONTACT_HERTZ` | {} Hz |")[0])
    slop_doc = number(quoted(MATH_MD, "| `LINEAR_SLOP` | {} mm |")[0])
    print(f"  read from MATH.md section 1: g = {g_doc:g} m/s^2, CONTACT_HERTZ = {hz_doc:g} Hz, LINEAR_SLOP = {slop_doc:g} mm")
    depth = {n: 1000 * 2 * (n - 1) * g_doc / (2 * math.pi * hz_doc) ** 2 + slop_doc for n in (8, 15, 18)}
    print("  [arithmetic] lowest box-on-box contact of an n-box stack at the proposed defaults (30 Hz, slop 2 mm): "
          + ", ".join(f"n={n}: {d:.2f} mm" for n, d in depth.items()))
    said = quoted(ACC, "check script section G: {} mm at n = {} and {} mm at n = {} with the proposed defaults")
    limit = number(quoted(ACC, "overlap never above {} mm (overlap checker); no NaN")[0])
    check("AT-09-01's 10 mm can be met with 15 boxes and not with 18, so its varied runs stop at 15 (review finding R11); "
          "the limit is read from AT-09-01 and the two depths are the ones it prints",
          depth[15] < limit < depth[18] and said[1] == "15" and said[3] == "18" and agrees(depth[15], said[0]) and agrees(depth[18], said[2]),
          f"limit {limit:g} mm; ACCEPTANCE.md prints {said[0]} mm at n = {said[1]} and {said[2]} mm at n = {said[3]}")
    # review finding R15: the per-corner k of MATH 8.3 from the formula of 8.1, and four rows that share one body
    a_half, m_box = 0.25, 20.0
    inertia = m_box * (2 * a_half) ** 2 / 6.0
    corners = [(sx * a_half, -a_half, sz * a_half) for sx in (-1, 1) for sz in (-1, 1)]
    k_corner = 1 / m_box + dot(cross(corners[0], (0.0, 1.0, 0.0)), cross(corners[0], (0.0, 1.0, 0.0))) / inertia
    print("  [arithmetic] review finding R15: k = 1/m + (r x n) . I^-1 (r x n) for the corner of a cube resting on a face")
    # Until fix run 6 only the 4/m was computed; the 8/m was in the name alone (review 4, finding m5). Two equal cubes,
    # one on the other: the corner of the lower one's top face and the corner of the upper one's bottom face, one point.
    k_pair = sum(1 / m_box + dot(cross(r, (0.0, 1.0, 0.0)), cross(r, (0.0, 1.0, 0.0))) / inertia
                 for r in ((a_half, a_half, a_half), (a_half, -a_half, a_half)))
    said = quoted(MATH_MD, "computes a corner's `k` from 8.1, `{} / m` against the ground and so `{} / m` between two cubes")
    check("it is 4/m against the ground and 8/m between two equal cubes, each computed from 8.1, and both are the values MATH 8.3 prints",
          abs(k_corner * m_box - number(said[0])) < 1e-12 and abs(k_pair * m_box - number(said[1])) < 1e-12,
          f"k m = {k_corner * m_box:.6f} and {k_pair * m_box:.6f}; MATH.md prints {said[0]} / m and {said[1]} / m")
    br, ms, isc = soft(30.0, 10.0, 1.0 / 240)
    worst = 0.0
    for load in (1.0, 15.0):
        v, w = (0.0, 0.0, 0.0), (0.3, 0.0, -0.2)             # it starts with a small rocking motion, which must die out
        lam, depth = [0.0] * 4, [0.0] * 4
        for _ in range(40000):
            v = (v[0], v[1] - load * g / 240, v[2])
            for i, r in enumerate(corners):
                rxn = cross(r, (0.0, 1.0, 0.0))
                v, w = (v[0], v[1] + lam[i] / m_box, v[2]), add(w, mul(rxn, lam[i] / inertia))     # warm start
            for i, r in enumerate(corners):
                rxn = cross(r, (0.0, 1.0, 0.0))
                dl = -(ms / k_corner) * ((v[1] + dot(w, rxn)) + br * depth[i]) - isc * lam[i]
                new = max(0.0, lam[i] + dl)
                v, w = (v[0], v[1] + (new - lam[i]) / m_box, v[2]), add(w, mul(rxn, (new - lam[i]) / inertia))
                lam[i] = new
            for i, r in enumerate(corners):
                depth[i] += (v[1] + dot(w, cross(r, (0.0, 1.0, 0.0)))) / 240
        want = -load * g / (2 * math.pi * 30) ** 2
        worst = max(worst, max(abs(d - want) / abs(want) for d in depth))
    print("  [model] a cube on four corner rows that share its velocity and spin (rows solved one after the other, warm start), 30 Hz")
    check("each corner rests N g / w^2 deep under N cubes' weight, as 8.3 says for coupled rows", worst < 2e-2, f"worst relative difference {worst:.1e}")

    # review finding R12: joints are soft rows too (MATH 11.1: 60 Hz, damping ratio 2, then the rigid relax pass)
    print("  [arithmetic] review finding R12: a 10-body chain hanging from the world, joint softness 60 Hz. Joint i carries the weight below it;")
    print("          k is 1/m for the joint to the world and 1/m_a + 1/m_b otherwise; sag = F k / w^2")
    w2j = (2 * math.pi * 60) ** 2
    sag = {}
    for ratio in (1, 10, 100, 1000):
        masses = [1.0] * 9 + [float(ratio)]
        sags = []
        for i in range(10):
            k = 1.0 / masses[i] + (1.0 / masses[i - 1] if i > 0 else 0.0)
            sags.append(1000 * sum(masses[i:]) * g * k / w2j)
        sag[ratio] = sags
        print(f"    last body {ratio} times heavier: largest sag {max(sags):.2f} mm (joint {sags.index(max(sags)) + 1} from the top), "
              f"joint to the world {sags[0]:.2f} mm, last joint {sags[-1]:.2f} mm")
    # The bands are the ones this check always had (14.5 to 15.5 mm, 2 to 3 mm, over 100 mm), now as shares of the two
    # limits read from AT-12-02. New in fix run 6: the sags must be the numbers AT-12-02 and the table of MATH 8.3 print.
    lim10, lim100 = (number(s) for s in quoted(ACC, "anchor separation at most {} mm at 10:1 and {} mm at 100:1"))
    said = quoted(ACC, "the sag alone is {} mm at 10:1 and {} mm at 100:1, before motion and lever arms; at 1,000:1 it is {} mm")
    rows = {10: quoted(MATH_MD, "| second joint of a 10-body chain, last body 10 times heavier | {} mm | {} mm | {} mm |"),
            100: quoted(MATH_MD, "| the same, last body 100 times heavier | {} mm | {} mm | {} mm |"),
            1000: quoted(MATH_MD, "| the same, last body 1,000 times heavier | {} mm | {} mm | {} mm |")}
    in_table = all(agrees(max(sag[ratio]) * (60.0 / f) ** 2, rows[ratio][i]) for ratio in rows for i, f in enumerate((30, 60, 120)))
    check("at 100:1 the sag alone uses three quarters of AT-12-02's 20 mm; at 10:1 half of its 5 mm; at 1,000:1 it is far over; "
          "the limits are read from AT-12-02, and the sags are the ones AT-12-02 and the table of MATH 8.3 print",
          0.725 < max(sag[100]) / lim100 < 0.775 and 0.4 < max(sag[10]) / lim10 < 0.6 and max(sag[1000]) > 5 * lim100
          and all(agrees(max(sag[ratio]), said[i]) for i, ratio in enumerate((10, 100, 1000))) and in_table,
          f"limits {lim10:g} and {lim100:g} mm; ACCEPTANCE.md prints {said[0]}, {said[1]} and {said[2]} mm; MATH.md's table at 30, 60, 120 Hz: "
          + "; ".join(" / ".join(str(s) for s in rows[ratio]) for ratio in rows))
    br, ms, isc = soft(60.0, 2.0, 1.0 / 240)
    masses = [1.0] * 9 + [100.0]
    x, v, lam = [0.0] * 10, [0.0] * 10, [0.0] * 10          # x[i]: how far body i hangs below its place; joint i is above body i
    kk = [1.0 / masses[i] + (1.0 / masses[i - 1] if i > 0 else 0.0) for i in range(10)]
    def apply(i, dj):
        v[i] -= dj / masses[i]
        if i > 0:
            v[i - 1] += dj / masses[i - 1]
    for _ in range(40000):
        for i in range(10):
            v[i] += g / 240
        for i in range(10):
            apply(i, lam[i])                                   # warm start
        for i in range(10):                                    # solve with bias; stretch C = x[i] - x[i-1]
            c = x[i] - (x[i - 1] if i > 0 else 0.0)
            vc = v[i] - (v[i - 1] if i > 0 else 0.0)
            dj = (ms / kk[i]) * (vc + br * c) - isc * lam[i]
            lam[i] += dj
            apply(i, dj)
        for i in range(10):
            x[i] += v[i] / 240
        for i in range(10):                                    # relax: rigid, no bias
            vc = v[i] - (v[i - 1] if i > 0 else 0.0)
            dj = vc / kk[i]
            lam[i] += dj
            apply(i, dj)
    model = [1000 * (x[i] - (x[i - 1] if i > 0 else 0.0)) for i in range(10)]
    worst = max(abs(a - b) / b for a, b in zip(model, sag[100]))
    print("  [model] the same chain at 100:1 in one dimension: ten soft rows, warm start, solve, move, rigid relax, 4 substeps of a 60 Hz tick")
    check("every joint settles at the sag the formula gives", worst < 2e-2, f"worst relative difference {worst:.1e}; largest {max(model):.2f} mm")
    print(f"    KT-3 part D at the proposed defaults: 1,600 N on 20 kg at 30 Hz is {1000 * 80.0 / (2 * math.pi * 30) ** 2:.2f} mm, plus 2 mm of slop = "
          f"{1000 * 80.0 / (2 * math.pi * 30) ** 2 + 2:.2f} mm of its 5 mm, before any motion")

    # review finding R13: a contact anchor fixed in the body of a rolling ball turns away from the contact
    print("  [arithmetic] review finding R13: a ball of radius 0.1 m rolls at 3 m/s (30 rad/s), 4 substeps of a 60 Hz tick. With the anchor")
    r_ball, w_ball = 0.1, 30.0
    errs = [1000 * r_ball * (1 - math.cos(w_ball * k / 240)) for k in (1, 2, 3, 4)]
    print("          fixed in the body, the row reads a gap that is not there: " + ", ".join(f"{e:.2f} mm" for e in errs) + " after substeps 1 to 4")
    # Until fix run 6 this check compared the formula with nothing but the review's first number (review 4, finding m5).
    # Now the gap is also measured without the formula: the anchor starts at the lowest point of the ball and is turned
    # with it (the ball rolls toward +x, so it spins about -z); the centre stays r above the ground. And all four gaps
    # must be the numbers MATH 8.4 prints.
    turned = [1000 * (r_ball + qrot(qexp((0.0, 0.0, -w_ball), k / 240), (0.0, -r_ball, 0.0))[1]) for k in (1, 2, 3, 4)]
    said = quoted(MATH_MD, "would read a gap of {}, {}, {} and {} mm over the four substeps")
    check("it is r (1 - cos(w h k)): an anchor turned with the ball is that far above the ground; and it passes six times the slop "
          "inside one tick", max(abs(a - b) for a, b in zip(errs, turned)) < 1e-12 and errs[3] > 6 * slop_doc,
          f"largest difference between the formula and the turned anchor {max(abs(a - b) for a, b in zip(errs, turned)):.1e} mm")
    check("the four gaps are the numbers MATH 8.4 prints", all(agrees(e, s) for e, s in zip(errs, said)),
          "formula " + ", ".join(f"{e:.4f}" for e in errs) + " mm; MATH.md prints " + ", ".join(str(s) for s in said)
          + " mm (the first review printed 0.78, 3.1, 7.0 and 12.4 mm)")
    print("          with the anchor at the ball's centre and the radius added along the normal (MATH 8.4, round shapes) the error is zero:")
    print("          a ball's centre does not move when the ball turns")
    for hz_w in (143.0, 214.0):
        print(f"          AT-08-01/02 reach {hz_w:.0f} rad/s: {hz_w / 240:.2f} rad per substep")
    grid = {f: 1000 * 28 * g_doc / (2 * math.pi * f) ** 2 + slop_doc for f in (20, 30, 45, 60)}
    print("  [arithmetic] review finding R10: the same contact in a 15-box stack at Soft Step's four declared contact frequencies (MATH 8.7): "
          + ", ".join(f"{f} Hz: {d:.2f} mm" for f, d in grid.items()))
    hurdle = number(quoted(MATH_MD, "scene 1 drift under 2 mm and overlap at most {} mm")[0])
    said = quoted(MATH_MD, "puts Soft Step's scene-1 overlap at {}, {}, {} and {} mm for its four frequencies")
    room = quoted(MATH_MD, "its 30 Hz value has {} mm of room")
    check("on paper Soft Step clears the 10 mm hurdle of scene 1 at 30, 45 and 60 Hz and fails it at 20 Hz; at 30 Hz the room is under 0.3 mm; "
          "the hurdle is read from MATH 8.7, and the four depths and the room are the ones it prints",
          grid[20] > hurdle and max(grid[30], grid[45], grid[60]) < hurdle and hurdle - grid[30] < 0.3
          and all(agrees(grid[f], said[i]) for i, f in enumerate((20, 30, 45, 60))) and agrees(hurdle - grid[30], room[0]),
          f"hurdle {hurdle:g} mm; MATH.md prints " + ", ".join(str(s) for s in said) + f" mm and {room[0]} mm of room")


# ================================================================= H. wire rounding (kill test 2)
def rnd(x, q): return math.floor(x / q + 0.5) * q


def section_h():
    print("\nH. Wire rounding for kill test KT-2 (ACCEPTANCE 2)")
    rng = random.Random(808)
    worst_p = worst_a = worst_v = 0.0
    for _ in range(200000):
        p = (rng.uniform(-10, 10), rng.uniform(-10, 10), rng.uniform(-10, 10))
        pr = tuple(rnd(c, 1e-3) for c in p)
        worst_p = max(worst_p, norm(sub(p, pr)))
        q = rand_quat(rng)
        qr = qnorm(tuple(rnd(c, 1e-3) for c in q))
        d = abs(sum(q[i] * qr[i] for i in range(4)))
        worst_a = max(worst_a, 2 * math.acos(min(1.0, d)))
    print("  [independent] 200,000 random states rounded to 1 mm and to 0.001 per quaternion component (then normalised)")
    # Until fix run 6 these two checks had an upper limit only, so a rounding that moved nothing, or a step ten times
    # finer, passed them, and the 0.866 mm and 0.002 rad were typed in here (review 4, finding m5). Now the largest
    # move seen must also come within 10% of the limit (the limit is the right size), and the two limits are read
    # from KT-2's text. The first is also the closed form: half the diagonal of a 1 mm cube.
    said_p = quoted(ACC, "rounding alone moves a centre by up to {} mm (check script, section H)")
    said_a = quoted(ACC, "Rounding alone gives up to {} rad (check script, section H)")
    check("position moves by at most sqrt(3)/2 mm = 0.866 mm, the number KT-2 prints, and the largest move seen is within 10% of it",
          0.9 * math.sqrt(3) / 2 * 1e-3 <= worst_p <= math.sqrt(3) / 2 * 1e-3 + 1e-12 and agrees(math.sqrt(3) / 2, said_p[0]),
          f"largest seen {worst_p * 1000:.3f} mm; ACCEPTANCE.md prints {said_p[0]} mm")
    check("orientation moves by at most 0.002 rad, the number KT-2 prints, and the largest move seen is within 10% of it",
          worst_a <= 2.0e-3 and 0.9 * number(said_a[0]) <= worst_a <= number(said_a[0]),
          f"largest seen {worst_a * 1000:.3f} mrad; ACCEPTANCE.md prints {said_a[0]} rad")
    print(f"    0.002 rad moves the corner of a 0.5 m cube (0.433 m from its centre) by up to {0.5 * math.sqrt(3) / 2 * 2.0:.2f} mm")
    print(f"    velocity rounded to 1 mm/s moves by at most {math.sqrt(3) / 2:.3f} mm/s; over 6 ticks at 60 Hz that is {math.sqrt(3) / 2 * 0.1:.3f} mm of travel")


# ================================================================= I. kill test 3 numbers
def section_i():
    print("\nI. Numbers behind kill test KT-3 (ACCEPTANCE 2)")
    g, m, s, fmax = 9.81, 20.0, 0.5, 400.0
    inertia = m * s * s / 6
    print(f"  [arithmetic] cube {s} m, {m} kg: inertia about any axis through the centre m s^2/6 = {inertia:.4f} kg m^2; weight {m * g:.1f} N")
    side = math.sqrt(fmax ** 2 - (m * g) ** 2)
    print(f"    one grabber at {fmax:.0f} N holding the weight has {side:.1f} N left sideways: {side / m:.2f} m/s^2")
    for n in (1, 4):
        a = n * fmax / m
        v = math.sqrt(2 * a * 0.25)
        print(f"    wall press, {n} grabber(s), no gravity: {a:.0f} m/s^2 over a 0.25 m gap -> reaches the wall at {v:.2f} m/s, "
              f"{v / 60 * 100:.1f} cm per 60 Hz tick")
    print(f"    part C threshold 0.1 J on this cube is a speed of {math.sqrt(2 * 0.1 / m):.3f} m/s; at 1 m/s it has {0.5 * m:.0f} J")
    print(f"    part C speed guard: four grabbers cannot take it past sqrt(2 * {4 * fmax / m:.0f} * 3) = {math.sqrt(2 * 4 * fmax / m * 3):.1f} m/s within 3 m")
    jump = math.sqrt(3.0 ** 2 + 1.0 ** 2)
    print(f"    part B: a 5 Hz spring {jump:.2f} m from its target asks for (2 pi 5)^2 * {m:.0f} kg * {jump:.2f} m = "
          f"{(2 * math.pi * 5) ** 2 * m * jump / 1000:.1f} kN, far above {fmax:.0f} N, so the limit is reached")


# ================================================================= J. continuous collision
SPEC_MARGIN, TOI_GAP, TOI_OVERLAP, SLOP = 0.020, 0.005, 0.015, 0.002


def advance(gap, bound, h, target=TOI_GAP, cap=20):
    """Conservative advancement of MATH 10.3, as the text reads from fix run 2 on (review 2, finding N4). gap(t) is the
    distance at time t, bound the largest closing speed, h the end of the tick.
    Returns (t, status, steps): 'free' = no hit in this tick, 'hit' = stopped at the target gap, 'limit' = stopped
    early at the step limit. Nothing is divided before the test that the step ends inside the tick, so bound = 0
    (a body that slides along a surface, seen from its centre sphere) is 'free' without a division."""
    t, n = 0.0, 0
    while True:
        d = gap(t)
        if d <= target:
            return t, "hit", n
        if n == cap:
            return t, "limit", n
        step = d - 0.5 * target                    # > 0 here
        n += 1                                     # steps counted as before: every step that was worked out
        if step >= bound * (h - t):                # the gap cannot close to the target before the tick ends
            return h, "free", n
        t += step / bound                          # bound > 0 here, and the new t is inside the tick


def advance_fix_run(gap, bound, h, target=TOI_GAP, cap=20, guard=True):
    """The loop before fix run 2. guard=True: as this script had it (it returned 'free' for bound <= 0, which MATH did
    not say). guard=False: as MATH 10.3 was written, t <- t + (d - target/2) / bound and nothing else."""
    t, n = 0.0, 0
    while True:
        d = gap(t)
        if d <= target:
            return t, "hit", n
        if n == cap:
            return t, "limit", n
        if guard and bound <= 0.0:
            return h, "free", n
        t += (d - 0.5 * target) / bound
        n += 1
        if t >= h:
            return h, "free", n


def box_gap(hx, q, x, v, w):
    """Height of a moving box's lowest corner above the plane y = 0, as a function of time."""
    corners = [(sx * hx[0], sy * hx[1], sz * hx[2]) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]

    def gap(t):
        qt = qnorm(qmul(qexp(w, t), q))
        return x[1] + v[1] * t + min(qrot(qt, c)[1] for c in corners)
    return gap


def sweep_first_text(gap, travel, r_min, bound, h):
    """The first text of MATH 10.2 to 10.4: swept if travel > 0.5 r_min; stop where the gap is 5 mm. Returns the stop time."""
    if travel <= 0.5 * r_min:
        return h
    return advance(gap, bound, h)[0]


def sweep_fixed(gap, travel, r_min, bound, h, has_row, y_centre, vy, core_only=False):
    """The fixed rule. No contact row at the tick start: advance the full shape to the 5 mm gap. A row: advance the centre
    sphere (0.25 r_min, no rotation term); accept the end pose unless it is more than TOI_OVERLAP deep, and then advance
    the full shape against the plane moved back by TOI_OVERLAP. core_only=True leaves that last part out (what a rule with
    only a centre sphere would do). Returns the stop time."""
    if travel <= min(SPEC_MARGIN, 0.5 * r_min):
        return h
    if not has_row:
        return advance(gap, bound, h)[0]
    t = advance(lambda u: y_centre + vy * u - 0.25 * r_min, abs(vy), h)[0]
    if core_only or gap(t) > -TOI_OVERLAP:
        return t
    if gap(0.0) + TOI_OVERLAP <= TOI_GAP:
        return t
    return min(t, advance(lambda u: gap(u) + TOI_OVERLAP, bound, h)[0])


def plate_push(v_k, dist, length, h_tick, nsub, margin, ticks=40):
    """1D. A kinematic plate moves at v_k toward a resting body (mass 1) whose near face starts dist ahead.
    The pair has the contact row of MATH 8.4 in a tick only if the gap at the start of that tick is at most `margin`.
    Order of MATH 8.5 in each substep: warm start, solve with bias, move, relax. The stored impulse is carried to the next tick.
    Returns (largest overlap at the end of any tick, plate ended a tick beyond the body's centre, body speed at the end)."""
    w, z = 2 * math.pi * 30.0, 10.0
    h = h_tick / nsub
    a1 = 2 * z + h * w
    a2 = h * w * a1
    a3 = 1 / (1 + a2)
    bias_rate, mass_scale, impulse_scale = w / a1, a2 * a3, a3
    plate, face, u, j, worst, passed = 0.0, dist, 0.0, 0.0, 0.0, False
    for _ in range(ticks):
        row = (face - plate) <= margin
        if not row:
            j = 0.0
        for _ in range(nsub):
            if row:
                u += j                                        # warm start
                sep = face - plate
                if sep > 0:
                    dj = -((u - v_k) + sep / h)               # not touching yet: rigid, may close the gap and no more
                else:
                    dj = -mass_scale * ((u - v_k) + max(bias_rate * (sep + SLOP), -3.0)) - impulse_scale * j
                jn = max(j + dj, 0.0)
                u += jn - j
                j = jn
            plate += v_k * h
            face += u * h
            if row:                                           # relax: no bias, rigid
                sep = face - plate
                dj = -((u - v_k) + (sep / h if sep > 0 else 0.0))
                jn = max(j + dj, 0.0)
                u += jn - j
                j = jn
        worst = max(worst, plate - face)
        passed = passed or plate > face + 0.5 * length
    return worst, passed, u


def at1006_first_text(rng, cases=20000):
    """AT-10-06 as first written: the heavy body is not a bullet, so against the resting (dynamic) body there is no sweep.
    One dimension, along the line. The pair has a contact row in a tick only if its gap at the start of that tick is at
    most the contact margin. Returns the counts (row in time, ends 0 to 20 mm deep, ends deeper, centre past centre,
    never touched) and the smallest gap that the sweep of MATH 10.2 leaves in the same cases when the body is a bullet."""
    row = shallow = deep = past = skipped = 0
    bullet_gap = float("inf")
    for _ in range(cases):
        s1 = rng.uniform(0.1, 0.5)
        s2 = s1 * rng.uniform(10.0, 100.0) ** (1.0 / 3.0)      # same density: the test gives the mass ratio, not the size
        u, h = rng.uniform(5.0, 50.0), 1.0 / rng.choice([60, 120])
        travel = u * h
        gap = rng.uniform(0.0, travel)                          # gap at the start of the tick in which the faces meet
        if gap <= SPEC_MARGIN:
            row += 1
            continue
        overlap = travel - gap
        if overlap > s1 + s2:
            skipped += 1
        elif overlap > 0.5 * (s1 + s2):
            past += 1
        elif overlap > 0.020:
            deep += 1
        else:
            shallow += 1
        t = advance(lambda x: gap - u * x, u, h)[0]
        bullet_gap = min(bullet_gap, gap - u * t)
    return (row, shallow, deep, past, skipped), bullet_gap


def section_j():
    print("\nJ. Continuous collision: conservative advancement and the sweep rules (MATH 10; AT-10-01, 08, 09)")
    rng = random.Random(909)
    smallest, iters, capped = float("inf"), [], 0
    for _ in range(4000):
        hx = (rng.uniform(0.02, 0.5), rng.uniform(0.02, 0.5), rng.uniform(0.02, 1.0))
        rmax = norm(hx)
        q = rand_quat(rng)
        x = (0.0, rng.uniform(rmax + 0.05, rmax + 3.0), 0.0)
        v = (rng.uniform(-30, 30), -rng.uniform(0.5, 100), rng.uniform(-30, 30))
        w = mul(rand_unit(rng), rng.uniform(0, 100))
        h = 1.0 / 60
        gap = box_gap(hx, q, x, v, w)
        t, status, n = advance(gap, abs(v[1]) + norm(w) * rmax, h)
        capped += status == "limit"
        smallest = min(smallest, gap(t))
        iters.append(n)
    iters.sort()
    print("  [model] a spinning box (half extents 2 cm to 1 m, spin up to 100 rad/s, up to 100 m/s) that starts apart from a plane, advanced by")
    print("          steps of (gap - target/2) / (|v.n| + |w| r_max), target gap 5 mm, at most 20 steps, 4000 random cases")
    check("the box never ends below the plane (the bound is conservative)", smallest >= 0.0,
          f"smallest gap at the stop or at the end of the tick, over all cases: {smallest * 1000:.2f} mm")
    print(f"    steps used: median {iters[len(iters) // 2]}, 99th percentile {iters[int(len(iters) * 0.99)]}, most {iters[-1]}; "
          f"{capped} of 4000 stopped at the 20-step limit before reaching 5 mm (they stop early, on the safe side)")
    for r, wall, hz in ((0.05, 0.02, 60), (0.25, 0.10, 60)):
        print(f"  [arithmetic] discrete-only limits, ball radius {r} m, wall {wall} m, {hz} Hz: wrong side from {(r + wall / 2) * hz:.1f} m/s, "
              f"missed entirely from {(wall + 2 * r) * hz:.1f} m/s")

    # ---- review finding R4: the band between the contact margin and the first sweep threshold
    print("  [arithmetic] review finding R4. A cube flies straight at a wall at 60 Hz and starts a tick 21 mm from it: farther than the 20 mm")
    print("          contact margin, so it has no contact row. First text: swept only if it moves more than 0.5 r_min in the tick.")
    depths, gaps = [], []
    for a, v in ((0.5, 14.9), (0.25, 7.4), (0.1, 2.9)):
        h = 1.0 / 60
        gap = lambda t, v=v: 0.021 - v * t
        end_first = gap(sweep_first_text(gap, v * h, a, v, h))
        end_fixed = gap(sweep_fixed(gap, v * h, a, v, h, False, 0.0, 0.0))
        depths.append(-end_first)
        gaps.append(end_fixed)
        print(f"    half-extent {a} m at {v} m/s: moves {v * h * 1000:.1f} mm (0.5 r_min = {a * 500:.0f} mm). First text: not swept, ends "
              f"{-end_first * 1000:.1f} mm inside. Fixed rule: swept, ends {end_fixed * 1000:.2f} mm outside")
    check("the first text leaves all three more than 20 mm inside the wall: the finding is reproduced", min(depths) > 0.020,
          "the review gives 227, 102 and 27 mm")
    check("with the sweep threshold at min(SPECULATIVE_MARGIN, 0.5 r_min) all three stop outside the wall", min(gaps) >= 0.0)

    rng = random.Random(910)
    first_deep = first_worst = 0
    fixed_worst_norow, fixed_worst_row, core_worst, centre_worst, swept_first, swept_fixed, norow = float("inf"), 0.0, 0.0, float("inf"), 0, 0, 0
    row_unswept, row_unswept_deep = 0, 0.0                            # review 4, finding m4 (fix run 6)
    cases = 6000
    for i in range(cases):
        h = 1.0 / (60 if i % 2 == 0 else 120)
        half = rng.uniform(0.025, 0.5)
        hx = (half, half * rng.uniform(1.0, 2.0), half * rng.uniform(1.0, 4.0))
        r_min, rmax = half, norm(hx)
        q = rand_quat(rng)
        speed = rng.uniform(1.0, 100.0)
        tilt = math.radians(rng.uniform(0.0, 85.0))
        v = (speed * math.sin(tilt), -speed * math.cos(tilt), 0.0)
        w = mul(rand_unit(rng), rng.uniform(0.0, 50.0))
        gap0 = box_gap(hx, q, (0.0, 0.0, 0.0), v, w)
        start = rng.uniform(0.0, -v[1] * h)                  # start distance: within one tick of travel
        x = (0.0, start - gap0(0.0), 0.0)
        gap = box_gap(hx, q, x, v, w)
        bound = abs(v[1]) + norm(w) * rmax
        travel = speed * h + norm(w) * h * rmax
        has_row = start <= SPEC_MARGIN
        swept_first += travel > 0.5 * r_min
        swept_fixed += travel > min(SPEC_MARGIN, 0.5 * r_min)
        if not has_row:
            norow += 1
            end_first = gap(sweep_first_text(gap, travel, r_min, bound, h))
            first_deep += end_first < -0.020
            first_worst = max(first_worst, -end_first)
            fixed_worst_norow = min(fixed_worst_norow, gap(sweep_fixed(gap, travel, r_min, bound, h, False, x[1], v[1])))
        else:
            t = sweep_fixed(gap, travel, r_min, bound, h, True, x[1], v[1])
            if travel > min(SPEC_MARGIN, 0.5 * r_min):               # swept: steps 1 to 3 of MATH 10.2 act
                fixed_worst_row = max(fixed_worst_row, -gap(t))
            else:                                                    # not swept: nothing acts in this model (m4)
                row_unswept += 1
                row_unswept_deep = max(row_unswept_deep, -gap(t))
            centre_worst = min(centre_worst, x[1] + v[1] * t - 0.25 * r_min)
            core_worst = max(core_worst, -gap(sweep_fixed(gap, travel, r_min, bound, h, True, x[1], v[1], core_only=True)))
    print(f"  [model] the matrix of AT-10-01 against a plane: boxes 5 cm to 1 m thick, 1 to 100 m/s at 0 to 85 degrees, spin up to 50 rad/s,")
    print(f"          start distance within one tick of travel, 60 and 120 Hz, {cases} random cases. NO contact row acts in this model:")
    print(f"          it shows what the sweep alone does. {norow} cases start more than 20 mm away (no row), {cases - norow} start closer (a row exists).")
    print(f"    swept: {swept_first} of {cases} under the first text, {swept_fixed} under the fixed rule (the cost of the lower threshold)")
    check("first text: cases with no row and no sweep end more than 20 mm inside (the finding, in the test's own ranges)", first_deep > 0,
          f"{first_deep} of {norow}; deepest {first_worst * 1000:.0f} mm")
    check("fixed rule, pairs that start apart with no row: every one ends outside the plane", fixed_worst_norow >= 0.0,
          f"smallest gap {fixed_worst_norow * 1000:.2f} mm")
    check("fixed rule, pairs that start with a row AND ARE SWEPT: the sweep alone keeps the overlap at or under TOI_ALLOWED_OVERLAP (15 mm). "
          "(Up to fix run 5 this check said it of every pair with a row. That is false: review 4, finding m4, below)",
          fixed_worst_row <= TOI_OVERLAP + 1e-9 and row_unswept > 0,
          f"deepest {fixed_worst_row * 1000:.2f} mm; with only a centre sphere it would be {core_worst * 1000:.0f} mm; "
          f"{row_unswept} of the {cases - norow} pairs with a row move too little to be swept (deepest of those in this sample {row_unswept_deep * 1000:.2f} mm)")
    check("and the centre sphere never ends below the plane", centre_worst >= 0.0, f"smallest {centre_worst * 1000:.2f} mm")

    # ---- review finding R3 (a): bodies that start in contact
    print("  [arithmetic] review finding R3 (a). First-text sweep thresholds at 60 Hz: a 5 cm sphere is swept above "
          f"{0.5 * 0.05 * 60:.1f} m/s, a 0.5 m box above {0.5 * 0.25 * 60:.1f} m/s")
    rng = random.Random(911)
    frozen_first = swept = stopped_fixed = 0
    lost_fixed = 0.0
    cases = 2000
    for _ in range(cases):
        h = 1.0 / 60
        hx = (rng.uniform(0.025, 0.5), rng.uniform(0.025, 0.5), rng.uniform(0.025, 0.5))
        r_min, rmax = min(hx), norm(hx)
        yaw = rng.uniform(0, 2 * math.pi)
        q = (0.0, math.sin(yaw / 2), 0.0, math.cos(yaw / 2))
        depth = rng.uniform(0.0, 0.004)                      # resting: LINEAR_SLOP plus a little soft-contact depth
        x = (0.0, hx[1] - depth, 0.0)
        speed = rng.uniform(0.5, 30.0)
        v = (speed, 0.0, 0.0)
        w = (0.0, rng.uniform(-10.0, 10.0), 0.0)             # it may turn about the vertical while it slides
        gap = box_gap(hx, q, x, v, w)
        bound = abs(v[1]) + norm(w) * rmax
        travel = speed * h + norm(w) * h * rmax
        t_first = sweep_first_text(gap, travel, r_min, bound, h)
        swept += travel > 0.5 * r_min
        frozen_first += t_first == 0.0
        t_fixed = sweep_fixed(gap, travel, r_min, bound, h, True, x[1], v[1])
        stopped_fixed += t_fixed < h
        lost_fixed = max(lost_fixed, 1.0 - t_fixed / h)
    print(f"  [model] start in contact: {cases} boxes (5 cm to 1 m) rest on the plane 0 to 4 mm deep and slide along it at 0.5 to 30 m/s")
    check("first text: every swept one is stopped at t = 0, so it is put back where it started and never moves (the finding)",
          frozen_first == swept and swept > 0, f"{frozen_first} of {cases} are swept and all of those are frozen")
    check("fixed rule: none of them is stopped; each keeps its whole motion", stopped_fixed == 0, f"largest share of a tick lost: {lost_fixed:.3f}")

    rng = random.Random(912)
    deep_fixed = deep_core = 0.0
    contact_unswept, contact_unswept_deep = 0, 0.0                    # review 4, finding m4 (fix run 6)
    centre_low = float("inf")
    for _ in range(4000):
        h = 1.0 / 60
        half = rng.uniform(0.025, 0.5)
        hx = (half, half * rng.uniform(1.0, 2.0), half * rng.uniform(1.0, 4.0))
        r_min, rmax = half, norm(hx)
        q = rand_quat(rng)
        v = mul(rand_unit(rng), rng.uniform(0.0, 100.0))
        w = mul(rand_unit(rng), rng.uniform(0.0, 50.0))
        gap0 = box_gap(hx, q, (0.0, 0.0, 0.0), v, w)
        x = (0.0, rng.uniform(-0.005, 0.005) - gap0(0.0), 0.0)   # lowest corner 5 mm above to 5 mm below the plane
        gap = box_gap(hx, q, x, v, w)
        bound = abs(v[1]) + norm(w) * rmax
        travel = norm(v) * h + norm(w) * h * rmax
        t = sweep_fixed(gap, travel, r_min, bound, h, True, x[1], v[1])
        if travel > min(SPEC_MARGIN, 0.5 * r_min):                   # swept
            deep_fixed = max(deep_fixed, -gap(t))
        else:                                                        # not swept (m4)
            contact_unswept += 1
            contact_unswept_deep = max(contact_unswept_deep, -gap(t))
        centre_low = min(centre_low, x[1] + v[1] * t - 0.25 * r_min)
        deep_core = max(deep_core, -gap(sweep_fixed(gap, travel, r_min, bound, h, True, x[1], v[1], core_only=True)))
    print("  [model] start in contact, worst case: 4000 boxes touch the plane (lowest corner within 5 mm of it) with any velocity up to")
    print("          100 m/s and any spin up to 50 rad/s, and NO contact row acts (as if every row had failed)")
    check("fixed rule, the boxes of these that ARE SWEPT: the overlap at the end of the tick is at most TOI_ALLOWED_OVERLAP (15 mm). The deepest is "
          "the largest in this sample of 4,000 and not a bound for a body that is not swept (review 4, finding m4, below)",
          deep_fixed <= TOI_OVERLAP + 1e-9,
          f"deepest {deep_fixed * 1000:.2f} mm; {contact_unswept} of the 4000 move too little to be swept (deepest of those in this sample "
          f"{contact_unswept_deep * 1000:.2f} mm)")
    check("a rule with only a centre sphere would leave far more than 20 mm (why the full shape is also checked)", deep_core > 0.020,
          f"deepest {deep_core * 1000:.0f} mm")
    check("the centre sphere never ends below the plane", centre_low >= 0.0, f"smallest {centre_low * 1000:.2f} mm")

    # ---- review 4, finding m4 (fix run 6): a body that moves no more than min(SPECULATIVE_MARGIN, 0.5 r_min) in a tick is not swept
    # (MATH 10.2, "Which bodies"). With no row acting NOTHING holds it in this model, so "at most 15 mm with no row acting" is false.
    def m4_case(half, speed, hz, start):
        """A cube that falls square on the plane, with a row and with no row acting: (travel, share of the tick it keeps, end depth)."""
        h_ = 1.0 / hz
        hx_, v_ = (half, half, half), (0.0, -speed, 0.0)
        gap_ = box_gap(hx_, (0.0, 0.0, 0.0, 1.0), (0.0, start + half, 0.0), v_, (0.0, 0.0, 0.0))
        t_ = sweep_fixed(gap_, speed * h_, half, speed, h_, True, start + half, -speed)
        return speed * h_, t_ / h_, -gap_(t_)
    m4a, m4b = m4_case(0.05, 2.3, 120, 0.0), m4_case(0.05, 1.1, 60, -0.005)
    print("  [model] review 4, finding m4: a body too slow to be swept, with a row and with NO row acting. Review 4's two cases:")
    print(f"    cube of half extent 0.05 m, 2.3 m/s, 120 Hz, starts touching:    moves {1000 * m4a[0]:.2f} mm, keeps {m4a[1]:.3f} of the tick, ends {1000 * m4a[2]:.2f} mm deep")
    print(f"    the same cube, 1.1 m/s, 60 Hz, lowest corner 5 mm below the plane: moves {1000 * m4b[0]:.2f} mm, keeps {m4b[1]:.3f} of the tick, ends {1000 * m4b[2]:.2f} mm deep")
    rng = random.Random(914)
    band = band_over = 0
    band_deep, band_excess = 0.0, float("-inf")
    for _ in range(4000):
        h = 1.0 / rng.choice((60, 120))
        half = rng.uniform(0.025, 0.5)
        hx = (half, half * rng.uniform(1.0, 2.0), half * rng.uniform(1.0, 4.0))
        r_min, rmax = half, norm(hx)
        q = rand_quat(rng)
        limit = min(SPEC_MARGIN, 0.5 * r_min)
        share = rng.uniform(0.0, 1.0)                                # how much of the allowed travel is spin
        travel = limit * rng.uniform(0.5, 1.0)
        v = mul(rand_unit(rng), (1.0 - share) * travel / h)
        w = mul(rand_unit(rng), share * travel / (h * rmax))
        gap0 = box_gap(hx, q, (0.0, 0.0, 0.0), v, w)
        start = rng.uniform(-0.005, 0.005)
        x = (0.0, start - gap0(0.0), 0.0)
        gap = box_gap(hx, q, x, v, w)
        t = sweep_fixed(gap, norm(v) * h + norm(w) * h * rmax, r_min, abs(v[1]) + norm(w) * rmax, h, True, x[1], v[1])
        band += t == h
        deep = -gap(t)
        band_over += deep > TOI_OVERLAP
        band_deep = max(band_deep, deep)
        band_excess = max(band_excess, deep - (max(0.0, -start) + limit))
    print(f"    4000 boxes of the same ranges (5 cm to 1 m thick, lowest corner within 5 mm of the plane, 60 and 120 Hz) that move 0.5 to 1 times")
    print(f"    min(SPECULATIVE_MARGIN, 0.5 r_min) in the tick, in any direction, part of it as spin: {band} are not swept; {band_over} end more than 15 mm deep;")
    print(f"    deepest {1000 * band_deep:.2f} mm. This is the sweep alone. In an engine the rows own such a pair (MATH 10.2); that is not modelled here.")
    check("m4 reproduced: a body too slow to be swept is not held by the sweep. Review 4's two cases end 19.17 and 23.33 mm deep with no row "
          "acting, over TOI_ALLOWED_OVERLAP (15 mm), and keep the whole tick",
          abs(m4a[2] - 0.0191667) < 1e-6 and abs(m4b[2] - 0.0233333) < 1e-6 and m4a[1] == 1.0 and m4b[1] == 1.0 and min(m4a[2], m4b[2]) > TOI_OVERLAP,
          f"{1000 * m4a[2]:.2f} and {1000 * m4b[2]:.2f} mm")
    check("the band that is not swept, 4000 boxes: none is swept, some end more than 15 mm deep, and none ends deeper than its start depth plus "
          "min(SPECULATIVE_MARGIN, 0.5 r_min): what the sweep leaves to the rows there is the start depth plus at most 20 mm, not 15 mm",
          band == 4000 and band_over > 0 and band_deep > TOI_OVERLAP and band_excess <= 1e-9,
          f"{band_over} of 4000 over 15 mm; deepest {1000 * band_deep:.2f} mm; the closest any comes to (start depth + the threshold): {-1000 * band_excess:.3f} mm under it")

    # ---- review finding R3 (c): a fast kinematic body against a resting one
    rng = random.Random(913)
    worst_first = worst_fixed = 0.0
    passed_first = passed_fixed = 0
    slowest = float("inf")
    cases = 3000
    for i in range(cases):
        h_tick = 1.0 / (60 if i % 2 == 0 else 120)
        v_k = rng.uniform(1.0, 20.0)
        length = rng.uniform(0.05, 1.0)
        dist = rng.uniform(0.0, 2.0 * v_k * h_tick)
        o1, p1, _ = plate_push(v_k, dist, length, h_tick, 4, SPEC_MARGIN)
        o2, p2, u2 = plate_push(v_k, dist, length, h_tick, 4, SPEC_MARGIN + v_k * h_tick)
        worst_first, worst_fixed = max(worst_first, o1), max(worst_fixed, o2)
        passed_first += p1
        passed_fixed += p2
        slowest = min(slowest, u2 / v_k)
    print(f"  [model] review finding R3 (c): a kinematic plate at 1 to 20 m/s meets a resting body 5 cm to 1 m long, one dimension, 4 substeps,")
    print(f"          the contact row of MATH 8.4, {cases} random cases at 60 and 120 Hz. The resting body never moves on its own, so it is never swept.")
    check("first text (pair margin 20 mm): the plate ends ticks deep inside the body, and beyond the centre of small ones (the finding)",
          worst_first > 0.020 and passed_first > 0, f"deepest {worst_first * 1000:.0f} mm; beyond the centre in {passed_first} of {cases}")
    check("fixed rule (pair margin 20 mm + the plate's travel in the tick): the overlap stays under 20 mm and no centre is passed",
          worst_fixed < 0.020 and passed_fixed == 0, f"deepest {worst_fixed * 1000:.2f} mm")
    check("and the body leaves at the plate's speed or faster (it is pushed, not passed)", slowest >= 0.999, f"slowest {slowest:.4f} of the plate's speed")

    # ---- review finding R16: AT-10-06's heavy body was not a bullet; AT-10-02's amount was not defined
    rng = random.Random(1016)
    cases = 20000
    (row, shallow, deep, past, skipped), bullet_gap = at1006_first_text(rng, cases)
    print(f"  [model] review finding R16: AT-10-06 as first written, one dimension, {cases} cases over its ranges (resting body 0.1 to 0.5 m,")
    print("          the other 10 to 100 times heavier at the same density, 5 to 50 m/s, 60 and 120 Hz). The heavy body is not a bullet,")
    print("          so nothing sweeps it against the resting body.")
    print(f"    contact row in time {row}; ends the tick 0 to 20 mm inside {shallow}; deeper than 20 mm {deep}; "
          f"its centre beyond the resting body's centre {past}; never touches it {skipped}")
    check("first text: in some cases the heavy body's centre passes the resting body's centre, or it never touches it (the finding)",
          past + skipped > 0, f"{past + skipped} of {cases}; more than 20 mm deep before any row exists in {100.0 * (deep + past + skipped) / cases:.1f}%")
    check("with the bullet flag the sweep of MATH 10.2 stops it short of the resting body in every one of those cases",
          bullet_gap > 0.0, f"smallest gap left {bullet_gap * 1000:.2f} mm")
    # Until fix run 6 this check also asked that the total momentum is unchanged. That half cannot fail: v1 and v2 are
    # made from equal and opposite impulses, whatever j is (review 4, finding m5). It is printed now, not checked. And j
    # was typed in here; now the formula is read from AT-10-02's text (a product is written there with a space) and
    # evaluated, so a wrong formula in the document fails the check.
    found = re.search(r"the box's momentum along the line changes by `([-+*/() \w]+)`", doc_text(ACC))
    formula = found.group(1) if found and set(re.findall(r"[A-Za-z_]\w*", found.group(1))) <= {"m1", "m2", "e", "u1", "u2"} else None

    def amount(m1, m2, e, u1, u2):
        """AT-10-02's formula with these values; NaN if the text was not found or is not a formula."""
        try:
            return float(eval(re.sub(r"(?<=[\w)]) (?=[\w(])", " * ", formula), {"__builtins__": {}},
                              {"m1": m1, "m2": m2, "e": e, "u1": u1, "u2": u2}))
        except Exception:
            return float("nan")
    worst = worst_p = 0.0
    for _ in range(1000):
        m1, m2, e = rng.uniform(0.1, 50.0), rng.uniform(0.1, 50.0), rng.uniform(0.0, 1.0)
        u1, u2 = rng.uniform(10.0, 100.0), rng.uniform(-5.0, 5.0)
        j = amount(m1, m2, e, u1, u2)
        v1, v2 = u1 - j / m1, u2 + j / m2
        worst = worst_of(worst, abs((v2 - v1) - e * (u1 - u2)) / (u1 - u2))
        worst_p = worst_of(worst_p, abs(m1 * v1 + m2 * v2 - m1 * u1 - m2 * u2) / (m1 * u1))
    print(f"  [arithmetic] AT-10-02's amount for a hit through both centres, as AT-10-02 prints it: j = {formula}")
    check("it leaves the two bodies parting at e times the approach speed (the formula is read from AT-10-02's text)", worst < 1e-12,
          f"worst relative residual {worst:.1e}")
    print(f"    the total momentum is unchanged by ANY pair of equal and opposite impulses, so that is not a check: residual {worst_p:.1e}")
    # AT-13-09 (a grab yank next to a thin wall): what a force-limited grab can do in one tick, and what a lasting pull does
    w2 = (2 * math.pi * 30) ** 2
    print("  [arithmetic] AT-13-09: a grab at its force limit F on a body of mass m; a = F / m")
    stepped = {}
    for a in (20.0, 250.0, 300.0):
        moved = {}
        for rate in (60, 120):
            hs, x, v = 1.0 / rate / 4, 0.0, 0.0
            for _ in range(4):
                v += a * hs
                x += v * hs
            moved[rate] = x
        stepped[a] = moved
        print(f"    a = {a:5.0f} N/kg: from rest it moves {moved[60] * 1000:5.1f} mm in one 60 Hz tick and {moved[120] * 1000:5.1f} mm in one 120 Hz tick; "
              f"rest depth of a contact that carries it, a / w^2 at 30 Hz = {a / w2 * 1000:5.2f} mm, plus {SLOP * 1000:.0f} mm slop")
    a_limit = (0.020 - SLOP) * w2
    # Until fix run 6 the two checks below used 10 * 300 / 240^2 typed in twice and nothing else, so they could not
    # fail (review 4, finding m5). Now the move is the one stepped above, compared with that closed form
    # (4 substeps from rest: a hs^2 (1 + 2 + 3 + 4)), and every number is compared with the one AT-13-09 prints.
    first = stepped[300.0][60]
    top = quoted(ACC, "force limit 20 to {} N per kg of the body")
    said = quoted(ACC, "At {} N per kg a body at rest moves {} mm in its first 60 Hz tick (check script J), which is beyond the {} mm contact margin")
    said_d = quoted(ACC, "`F / (m w^2)` (`MATH.md` 8.3): {} mm at {} N per kg, plus the {} mm slop")
    said_a = quoted(ACC, "above about {} N per kg that rest depth alone passes {} mm")
    check("at 300 N/kg the first 60 Hz tick moves the body farther than the 20 mm contact margin, and its rest depth stays under 20 mm; "
          "the stepped move is the closed form, 300 N/kg is the top of AT-13-09's range, and the move, the rest depth and the 640 N/kg "
          "at which depth plus slop reaches 20 mm are the numbers AT-13-09 prints",
          first > SPEC_MARGIN and 300.0 / w2 + SLOP < 0.020 and abs(first - 10 * 300.0 / 240 ** 2) < 1e-12
          and number(top[0]) == 300.0 and number(said[0]) == 300.0 and agrees(first * 1000, said[1]) and agrees(SPEC_MARGIN * 1000, said[2])
          and agrees(300.0 / w2 * 1000, said_d[0]) and number(said_d[1]) == 300.0 and agrees(SLOP * 1000, said_d[2])
          and agrees(a_limit, said_a[0]) and agrees(0.020 * 1000, said_a[1]),
          f"{first * 1000:.1f} mm; {(300.0 / w2 + SLOP) * 1000:.1f} mm; ACCEPTANCE.md prints a move of {said[1]} mm, a rest depth of {said_d[0]} mm "
          f"and about {said_a[0]} N per kg")
    print(f"    the rest depth plus slop reaches 20 mm at a = {a_limit:.0f} N/kg: above that, a lasting pull alone breaks the 20 mm rule")
    said = quoted(ACC, "a body that starts {} to {} mm from the wall under a limit of {} N per kg must then end its first tick "
                       "{} to {} mm past the wall's face")
    near, far = number(said[0]) / 1000, number(said[1]) / 1000
    check("a body 21 to 30 mm from the wall under 300 N/kg ends its first unswept 60 Hz tick more than 20 mm inside (AT-13-09's mutation); "
          "the two starts are read from AT-13-09, and the two ends are the ones it prints",
          first - far > 0.020 and number(said[2]) == 300.0 and agrees((first - far) * 1000, said[3]) and agrees((first - near) * 1000, said[4]),
          f"it ends {(first - far) * 1000:.1f} to {(first - near) * 1000:.1f} mm past the wall's face; ACCEPTANCE.md prints {said[3]} to {said[4]} mm "
          f"for starts of {said[0]} to {said[1]} mm")
    print(f"    at 250 N/kg that would hold only for starts of 21 to {(10 * 250.0 / 240 ** 2 - 0.020) * 1000:.1f} mm; at 120 Hz the first tick moves"
          f" {10 * 300.0 / 480 ** 2 * 1000:.1f} mm and crosses nothing")


# ================================================================= K. coordinates
def section_k():
    print("\nK. Coordinate conversion (FFI 9, AT-05-01)")
    rng = random.Random(1010)

    def check_map(name, p_map, q_map, w_map, scale):
        worst_r = worst_w = 0.0
        for _ in range(1000):
            q = rand_quat(rng)
            v = (rng.uniform(-5, 5), rng.uniform(-5, 5), rng.uniform(-5, 5))
            want = p_map(qrot(q, v))
            got = qrot(q_map(q), p_map(v))
            worst_r = max(worst_r, norm(sub(want, got)) / scale)
            # angular velocity: host-side velocity of a point must be w_host x r_host
            w = (rng.uniform(-9, 9), rng.uniform(-9, 9), rng.uniform(-9, 9))
            r = (rng.uniform(-2, 2), rng.uniform(-2, 2), rng.uniform(-2, 2))
            vel_host = p_map(cross(w, r))
            # the host frame is left-handed; its own cross product uses the same component formula
            got_v = cross(w_map(w), p_map(r))
            worst_w = max(worst_w, norm(sub(vel_host, got_v)) / scale)
        check(f"{name}: rotation rule", worst_r < 1e-9, f"worst error {worst_r:.1e}")
        check(f"{name}: angular velocity rule", worst_w < 1e-9, f"worst error {worst_w:.1e}")
    print("  [independent] 1000 random rotations and angular velocities each")
    check_map("Unity (mirror z)", lambda p: (p[0], p[1], -p[2]), lambda q: (-q[0], -q[1], q[2], q[3]),
              lambda w: (-w[0], -w[1], w[2]), 1.0)
    check_map("Unreal (swap y and z, metres to centimetres)", lambda p: (100 * p[0], 100 * p[2], 100 * p[1]),
              lambda q: (-q[0], -q[2], -q[1], q[3]), lambda w: (-w[0], -w[2], -w[1]), 100.0)
    worst = 0.0
    for _ in range(1000):
        q = rand_quat(rng)
        v = (rng.uniform(-5, 5), rng.uniform(-5, 5), rng.uniform(-5, 5))
        want = qrot(q, v)
        naive = qrot((q[0], q[1], -q[2], q[3]), (v[0], v[1], -v[2]))
        worst = max(worst, norm(sub((want[0], want[1], -want[2]), naive)))
    check("negative check: the naive Unity rule (x, y, -z, w) is wrong", worst > 1.0, f"error up to {worst:.2f} on vectors of length up to 8.7")


# ================================================================= L. float facts
def section_l():
    print("\nL. 32-bit float facts (DETERMINISM 3, ARCHITECTURE 4.2)")
    print("  [arithmetic] spacing of neighbouring f32 values (position resolution) at a distance from the origin:")
    row = []
    for dist in (1.0, 100.0, 1000.0, 4000.0, 8000.0, 16000.0):
        bits = struct.unpack("<I", struct.pack("<f", dist))[0]
        nxt = struct.unpack("<f", struct.pack("<I", bits + 1))[0]
        row.append(f"{dist:g} m: {(nxt - dist) * 1000:.4f} mm")
    print("    " + "; ".join(row))
    # Until fix run 6 a and c were typed in here, so nothing tied this check to the example DETERMINISM.md gives
    # (review 4, finding m5). They are now read from row 2 of its table. The two results are worked out by hand:
    # a*a = 1 + 2^-11 + 2^-24. In f32 the last term is half a step at 1: a tie, which rounds to 1 + 2^-11.
    said = quoted(DET_MD, "Check script L shows the two forms differ for `a = 1 + 2^{}`, `c = {}`")
    a = f32(1 + 2.0 ** number(said[0]))
    c = number(said[1])
    unfused = f32(f32(a * a) + c)
    fused = f32(a * a + c)  # a*a is exact in double precision
    print(f"  [independent] fused multiply-add changes results: a = 1 + 2^{said[0]}, c = {said[1]} (read from DETERMINISM.md 3, row 2), in f32")
    check("a*a + c for the a and c that DETERMINISM.md gives: separate multiply and add gives 2^-11, fused gives 2^-11 + 2^-24",
          unfused == 2 ** -11 and fused == 2 ** -11 + 2 ** -24, f"unfused {unfused!r}, fused {fused!r}")
    print(f"    signed zero: 1/(+0.0) and 1/(-0.0) differ in sign, and atan2(+0.0, -1) = {math.atan2(0.0, -1.0):.4f}, atan2(-0.0, -1) = {math.atan2(-0.0, -1.0):.4f}")
    # tangent basis
    # Until fix run 6 this check asked only for an orthonormal basis. That cannot fail: t1 is made at right angles to n
    # and has length 1 whatever the limit is (review 4, finding m5). What the limit is FOR is that the vector which is
    # normalised is never short: with c the limit, its length is at least c in the first branch and sqrt(1 - c^2) in
    # the second. That is checked now, with c read from MATH 9.2. A wrong limit or swapped branches fail it.
    said = quoted(MATH_MD, "If `|n.x| >= {}`: `t1 = normalize(n.y, -n.x, 0)`, else `t1 = normalize(0, n.z, -n.y)`")
    limit = number(said[0])
    rng = random.Random(1212)
    worst, shortest = 0.0, 9.0
    for _ in range(100000):
        n = rand_unit(rng)
        if abs(n[0]) >= limit:
            raw = (n[1], -n[0], 0.0)
        else:
            raw = (0.0, n[2], -n[1])
        shortest = min(shortest, norm(raw))
        t1 = unit(raw)
        t2 = cross(n, t1)
        worst = max(worst, abs(dot(n, t1)), abs(dot(n, t2)), abs(dot(t1, t2)), abs(norm(t2) - 1))
    floor = min(limit, math.sqrt(max(0.0, 1.0 - limit * limit))) if limit == limit else float("nan")
    check("[independent] tangent basis rule (MATH 9.2), its limit read from MATH.md: orthonormal for 100,000 random normals, the "
          "vector it normalises is never shorter than min(c, sqrt(1 - c^2)), and c is 1/sqrt(3) to the digits printed",
          worst < 1e-12 and shortest >= floor - 1e-12 and agrees(1.0 / math.sqrt(3.0), said[0]),
          f"worst deviation {worst:.1e}; shortest vector normalised {shortest:.4f}, closed form {floor:.4f}; MATH.md prints the limit {said[0]}")


# ================================================================= M. pendulum oracle for joints
def section_m():
    print("\nM. Pendulum oracle for joint tests (MATH 11.6, AT-12-01)")
    rng = random.Random(1313)
    g = 9.81
    worst = 0.0
    for _ in range(10):
        length, th0 = rng.uniform(0.2, 3.0), math.radians(rng.uniform(5, 150))
        want = 4 * math.sqrt(length / g) * agm_k(math.sin(th0 / 2) ** 2)
        th, om, t, dt = th0, 0.0, 0.0, 2e-5
        crossings = []
        while len(crossings) < 3:
            def acc(a): return -g / length * math.sin(a)
            k1t, k1o = om, acc(th)
            k2t, k2o = om + k1o * dt / 2, acc(th + k1t * dt / 2)
            k3t, k3o = om + k2o * dt / 2, acc(th + k2t * dt / 2)
            k4t, k4o = om + k3o * dt, acc(th + k3t * dt)
            thn = th + dt * (k1t + 2 * k2t + 2 * k3t + k4t) / 6
            om = om + dt * (k1o + 2 * k2o + 2 * k3o + k4o) / 6
            if th > 0 >= thn:
                crossings.append(t + dt * th / (th - thn))
            th, t = thn, t + dt
        got = crossings[2] - crossings[1]
        worst = max(worst, abs(got - want) / want)
    print("  [independent] period 4 sqrt(L/g) K(sin^2(theta0/2)) against RK4, 10 random pendulums (5-150 degrees)")
    check("large-angle pendulum period", worst < 1e-6, f"worst relative difference {worst:.1e}")
    print(f"    a rigid body on a hinge: replace L by I_pivot/(m d). Example, 150 degrees is {agm_k(math.sin(math.radians(75)) ** 2) / (math.pi / 2):.3f} times the small-angle period")


# ================================================================= N. snapshot arithmetic
def section_n():
    print("\nN. Snapshot record sizes from the field lists in NETCODE.md section 3 (layout arithmetic, not a measurement)")
    body = [("position", 12), ("orientation", 16), ("linear velocity", 12), ("angular velocity", 12),
            ("force sum", 12), ("torque sum", 12), ("inverse mass", 4), ("inverse principal moments", 12),
            ("principal-frame rotation", 16), ("centre-of-mass offset", 12), ("gravity scale", 4),
            ("linear damping", 4), ("angular damping", 4), ("sleep timer", 4), ("flags", 4),
            ("first shape", 4), ("user tag", 8), ("generation", 4)]
    shape = [("generation", 4), ("kind", 4), ("size data or asset slot", 16), ("local pose", 28),
             ("friction x2, restitution, rolling, spinning", 20), ("combine modes", 4), ("material id", 4),
             ("filter", 12), ("trigger flag", 4), ("body index", 4), ("next shape", 4), ("enlarged AABB", 24)]
    manifold_fixed = [("key (A, B, child)", 12), ("normal", 12), ("pair material values", 16),
                      ("point count, and the four slip flags of MATH 9.3 as bits of the same word", 4),
                      ("rolling and spinning impulses", 12)]
    point = [("anchor on A (local)", 12), ("anchor on B (local)", 12), ("separation", 4), ("feature id", 4),
             ("normal impulse", 4), ("tangent impulse (world vector, MATH 9.2)", 12), ("approach speed at tick start", 4)]
    b = sum(n for _, n in body)
    m = sum(n for _, n in manifold_fixed) + 4 * sum(n for _, n in point)
    p = sum(n for _, n in shape)
    print(f"  [arithmetic] body record {b} bytes; shape record {p} bytes; manifold record with 4 points {m} bytes")
    for bodies, manifolds_per_body in ((200, 3), (1000, 3), (5000, 3)):
        total = bodies * (b + p) + bodies * manifolds_per_body * m
        print(f"    {bodies} bodies with one shape each and {manifolds_per_body} manifolds per body: {total / 1e6:.2f} MB before joints, events and headers")
    print(f"    5,000 body states copied out for drawing (position and rotation, 28 bytes each): {5000 * 28 / 1000:.0f} kB")
    print("    (three manifolds per body is an assumption for a pile, not a measurement; G14.2 measures the real sizes)")


# ================================================================= O. kill test KT-3, parts B and C
# Added in the fix run of 2026-12-02 (review findings R1 and R2). A model of the SCENE, not of an engine:
# one rigid cube, gravity, and grabbers that are spring-dampers with a force limit.
KT3_M, KT3_S, KT3_G = 20.0, 0.5, 9.81
KT3_I = KT3_M * KT3_S ** 2 / 6
KT3_FMAX, KT3_W, KT3_Z = 400.0, 2 * math.pi * 5.0, 1.0
KT3_KS, KT3_CS = KT3_M * KT3_W ** 2, 2 * KT3_M * KT3_Z * KT3_W          # stiffness and damping against the body's mass
KT3_TOP = ((0.25, 0.25, 0.25), (-0.25, 0.25, -0.25), (0.25, 0.25, -0.25), (-0.25, 0.25, 0.25))
KT3_CARRY = {1: ((0.0, 0.0, 0.0),), 2: ((0.25, 0.0, 0.25), (-0.25, 0.0, -0.25)), 3: KT3_TOP[:3], 4: KT3_TOP}
KT3_DIRS = ((1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 0.0, -1.0), (0.0, 0.0, 1.0))


def kt3_scene(side, mass):
    """Sets the model's cube: side (m), mass (kg), force limit 20 N per kg (the fixed scene's ratio), anchors scaled
    with the side. kt3_scene(0.5, 20.0) is the kill test's own scene."""
    global KT3_M, KT3_S, KT3_I, KT3_FMAX, KT3_KS, KT3_CS, KT3_TOP, KT3_CARRY
    q = side / 2
    KT3_M, KT3_S, KT3_I, KT3_FMAX = mass, side, mass * side ** 2 / 6, 20.0 * mass
    KT3_KS, KT3_CS = KT3_M * KT3_W ** 2, 2 * KT3_M * KT3_Z * KT3_W
    KT3_TOP = ((q, q, q), (-q, q, -q), (q, q, -q), (-q, q, q))
    KT3_CARRY = {1: ((0.0, 0.0, 0.0),), 2: ((q, 0.0, q), (-q, 0.0, -q)), 3: KT3_TOP[:3], 4: KT3_TOP}


def kt3_targets(kind, anchors, t):
    base = [add((0.0, 5.0, 0.0), a) for a in anchors]
    if kind == "coop":                               # hold 60 ticks, +x at 1 m/s for 120 ticks, stop
        d = min(max(t - 1.0, 0.0), 2.0)
        return [add(p, (d, 0.0, 0.0)) for p in base]
    if kind == "opp":                                # hold 60 ticks, apart at 1 m/s for 60 ticks, stop
        d = min(max(t - 1.0, 0.0), 1.0)
        out = [add(p, mul(KT3_DIRS[i], d)) for i, p in enumerate(base)]
        out[1] = add(out[1], (0.0, 0.0, 0.001))      # 1 mm off, so exact symmetry cannot hide a swing
        return out
    if kind == "tug":                                # part B, opposing case: the two targets jump apart at tick 60
        return [add(p, mul(KT3_DIRS[i], 3.0)) if t >= 1.0 - 1e-9 else p for i, p in enumerate(base)]
    return [add(p, (3.0, 1.0, 0.0)) if t >= 1.0 - 1e-9 else p for p in base]    # "jump": part B


def kt3_ke(v, w): return 0.5 * KT3_M * dot(v, v) + 0.5 * KT3_I * dot(w, w)


def kt3_run_continuous(kind, anchors, last_tick, nrk=8, limit="size", release=None):
    """Spring-damper along the error, force clamped in size; RK4 at 60 * nrk Hz. Returns (KE, v) per tick.
    limit "none", "axis" and "high" are WRONG grabbers on purpose (no limit; each axis limited on its own; a limit
    10% too high): section P and part B's opposing case.
    release = (grabber index, tick): that grabber is removed from that tick on."""
    dt = (1.0 / 60) / nrk

    def deriv(s, t):
        x, v, q, w = s
        force, torque = (0.0, -KT3_M * KT3_G, 0.0), (0.0, 0.0, 0.0)
        for i, (a, tg) in enumerate(zip(anchors, kt3_targets(kind, anchors, t))):
            if release and i == release[0] and t >= release[1] / 60.0 - 1e-9:
                continue
            r = qrot(q, a)
            f = add(mul(sub(add(x, r), tg), -KT3_KS), mul(add(v, cross(w, r)), -KT3_CS))
            n = norm(f)
            cap = KT3_FMAX * (1.1 if limit == "high" else 1.0)
            if limit in ("size", "high") and n > cap:
                f = mul(f, cap / n)
            elif limit == "axis":
                f = tuple(max(-KT3_FMAX, min(KT3_FMAX, c)) for c in f)
            force, torque = add(force, f), add(torque, cross(r, f))
        qd = qmul((w[0], w[1], w[2], 0.0), q)
        return (v, mul(force, 1 / KT3_M), tuple(0.5 * c for c in qd), mul(torque, 1 / KT3_I))

    def axpy(s, d, k):
        return tuple(tuple(s[j][i] + d[j][i] * k for i in range(len(s[j]))) for j in range(4))
    s, t, out = ((0.0, 5.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0)), 0.0, []
    for _ in range(last_tick + 1):
        out.append((kt3_ke(s[1], s[3]), s[1]))
        for _ in range(nrk):
            k1 = deriv(s, t)
            k2 = deriv(axpy(s, k1, dt / 2), t + dt / 2)
            k3 = deriv(axpy(s, k2, dt / 2), t + dt / 2)
            k4 = deriv(axpy(s, k3, dt), t + dt)
            comb = tuple(tuple(k1[j][i] + 2 * k2[j][i] + 2 * k3[j][i] + k4[j][i] for i in range(len(k1[j]))) for j in range(4))
            s = axpy(s, comb, dt / 6)
            s = (s[0], s[1], qnorm(s[2]), s[3])
            t += dt
    return out


def kt3_run_discrete(kind, anchors, last_tick, rule, nsub=4, release=None):
    """60 Hz ticks, nsub substeps. rule 'spring': MATH 11.5 as fixed in the fix run (an implicit spring-damper
    impulse along the error, once per substep, clamped in size). rule 'matrix': the reading the review found
    possible in the first text (a soft point row solved with the 3x3 matrix, accumulated, clamped as a vector).
    rule 'spring-scaled': as 'spring', but an impulse over the limit keeps its direction and is scaled down."""
    x, v, q, w = (0.0, 5.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0)
    h = (1.0 / 60) / nsub
    bias_rate, mass_scale, impulse_scale = soft(5.0, 1.0, h)
    lam = [(0.0, 0.0, 0.0)] * len(anchors)
    gam = h * (h * KT3_KS + KT3_CS)
    out = []
    for tick in range(last_tick + 1):
        out.append((kt3_ke(v, w), v))
        tgs = kt3_targets(kind, anchors, (tick + 1) / 60.0)
        for _ in range(nsub):
            v = add(v, (0.0, -KT3_G * h, 0.0))
            if rule == "matrix":
                rs = [qrot(q, a) for a in anchors]
                for i, r in enumerate(rs):                                   # warm start
                    v, w = add(v, mul(lam[i], 1 / KT3_M)), add(w, mul(cross(r, lam[i]), 1 / KT3_I))
                for i, r in enumerate(rs):
                    u = add(add(v, cross(w, r)), mul(sub(add(x, r), tgs[i]), bias_rate))
                    a_, b_ = 1 / KT3_M + dot(r, r) / KT3_I, 1 / KT3_I        # K = a E - b r r^T
                    y = mul(add(u, mul(r, b_ / (a_ - b_ * dot(r, r)) * dot(r, u))), 1 / a_)
                    new = add(lam[i], sub(mul(y, -mass_scale), mul(lam[i], impulse_scale)))
                    n = norm(new)
                    if n > KT3_FMAX * h:
                        new = mul(new, KT3_FMAX * h / n)
                    d, lam[i] = sub(new, lam[i]), new
                    v, w = add(v, mul(d, 1 / KT3_M)), add(w, mul(cross(r, d), 1 / KT3_I))
            else:
                for i, (a, tg) in enumerate(zip(anchors, tgs)):
                    if release and i == release[0] and tick >= release[1]:
                        continue
                    r = qrot(q, a)
                    c, va = sub(add(x, r), tg), add(v, cross(w, r))
                    rhs = mul(add(mul(c, KT3_KS), mul(va, h * KT3_KS + KT3_CS)), -h)
                    al, be = 1 + gam * (1 / KT3_M + dot(r, r) / KT3_I), gam / KT3_I   # (E + gam K) j = rhs
                    j = mul(add(rhs, mul(r, be * dot(r, rhs) / (al - be * dot(r, r)))), 1 / al)
                    if norm(j) > KT3_FMAX * h:
                        if rule == "spring-scaled":                        # first try of the fix run: keep j's direction
                            j = mul(j, KT3_FMAX * h / norm(j))
                        else:                                              # the rule: full force along the error
                            j = mul(rhs, KT3_FMAX * h / norm(rhs))
                    v, w = add(v, mul(j, 1 / KT3_M)), add(w, mul(cross(r, j), 1 / KT3_I))
            x = add(x, mul(v, h))
            q = qnorm(qmul(qexp(w, h), q))
    return out


def kt3_window(samples, stop_tick):
    """Part C's rule: largest KE from T+120 to T+720, and the largest speed anywhere."""
    return max(k for k, _ in samples[stop_tick + 120:stop_tick + 721]), max(norm(v) for _, v in samples)


def kt3_part_b(samples, n, first=0, last=None):
    """Largest outside-measured grab force, m |dv/tick - g|, over the ticks first..last, as a share of n * 400 N."""
    f = [KT3_M * norm(sub(mul(sub(samples[i + 1][1], samples[i][1]), 60.0), (0.0, -KT3_G, 0.0))) for i in range(len(samples) - 1)]
    return max(f[first:last]) / (n * KT3_FMAX)


def section_o():
    print("\nO. Kill test KT-3 parts B and C: can a correct model of the scene pass? (ACCEPTANCE 2; MATH 11.5)")
    print("  [independent] the scene as a rigid cube with force-limited spring-damper grabbers, RK4 at 480 Hz")
    print("  First text (review finding R1): every grabber on a top corner, in mid-air. Cooperating case:")
    old = {}
    for n in (1, 2):
        old[n], _ = kt3_window(kt3_run_continuous("coop", KT3_TOP[:n], 900), 180)
        print(f"    n={n}: largest kinetic energy from T+120 to T+720 = {old[n]:.2f} J (limit 0.1 J)")
    check("with top-corner anchors, n=1 and n=2 keep swinging: the first text could not be passed by correct physics",
          old[1] > 1.0 and old[2] > 1.0, "a point grabber does not damp a swing about itself, or about the line through two of them")
    print("  Fixed text: n=1 at the centre; n=2 on a line through the centre; n=3 and n=4 on top corners.")
    worst_c, worst_d, top_speed = 0.0, 0.0, 0.0
    for kind, stop, ns in (("coop", 180, (1, 2, 3, 4)), ("opp", 120, (2, 4))):
        for n in ns:
            kc, sc = kt3_window(kt3_run_continuous(kind, KT3_CARRY[n], stop + 720), stop)
            kd, sd = kt3_window(kt3_run_discrete(kind, KT3_CARRY[n], stop + 720, "spring"), stop)
            worst_c, worst_d, top_speed = max(worst_c, kc), max(worst_d, kd), max(top_speed, sc, sd)
            print(f"    {'cooperating' if kind == 'coop' else 'opposing   '} n={n}: window KE {kc:.2e} J (continuous), {kd:.2e} J (60 Hz x 4, MATH 11.5 rule); "
                  f"top speed {max(sc, sd):.2f} m/s")
    check("with the fixed anchors every part C case settles below 0.1 J in the continuous model", worst_c < 0.1, f"largest {worst_c:.2e} J")
    check("and with the discrete rule of MATH 11.5 at 60 Hz with 4 substeps", worst_d < 0.1, f"largest {worst_d:.2e} J")
    check("no case comes near the 25 m/s guard", top_speed < 12.5, f"top speed {top_speed:.2f} m/s")
    print("  Part B (the force limit), fixed anchors, target jump of (3, 1, 0) m at tick 60, measured as m |dv/tick - g|:")
    lo, hi = 9.0, 0.0
    for n in (1, 2, 3, 4):
        rc = kt3_part_b(kt3_run_continuous("jump", KT3_CARRY[n], 180), n)
        rd = kt3_part_b(kt3_run_discrete("jump", KT3_CARRY[n], 180, "spring"), n)
        lo, hi = min(lo, rc, rd), max(hi, rc, rd)
        print(f"    n={n}: largest measured force / (n * 400 N) = {rc:.4f} (continuous), {rd:.4f} (discrete rule)")
    check("part B: the measured force reaches 90% of n * 400 N (the run is valid) and never passes 101%", lo >= 0.90 and hi <= 1.01,
          f"smallest {lo:.4f}, largest {hi:.4f}")
    print("  Part B, opposing case (review finding R11): two grabbers pull apart with 3 m jumps; at tick 180 grabber 2 is removed.")
    print("  While both pull, their forces cancel and cannot be seen from outside. The tick after one lets go shows the other's force.")
    tug_c = kt3_run_continuous("tug", KT3_CARRY[2], 240, release=(1, 180))
    tug_d = kt3_run_discrete("tug", KT3_CARRY[2], 240, "spring", release=(1, 180))
    tug_n = kt3_run_continuous("tug", KT3_CARRY[2], 240, limit="high", release=(1, 180))
    for name, run in (("limit on the size, continuous", tug_c), ("limit on the size, discrete rule", tug_d), ("limit 10% too high (wrong on purpose)", tug_n)):
        print(f"    {name}: largest net force while both pull (ticks 61 to 179) {kt3_part_b(run, 1, 61, 180) * KT3_FMAX:.0f} N; "
              f"after the release (ticks 180 to 239) {kt3_part_b(run, 1, 180, 240):.4f} of 400 N")
    check("opposing case: a correct grab shows 90% to 101% of 400 N after the release",
          all(0.90 <= kt3_part_b(run, 1, 180, 240) <= 1.01 for run in (tug_c, tug_d)))
    check("a grab whose limit is 10% too high passes the total-force rule while both pull (under 1.01 * 2 * 400 N) and is caught after the release",
          kt3_part_b(tug_n, 2, 61, 180) <= 1.01 and kt3_part_b(tug_n, 1, 180, 240) > 1.01,
          f"while both pull {kt3_part_b(tug_n, 2, 61, 180):.3f} of 800 N; after the release {kt3_part_b(tug_n, 1, 180, 240):.3f} of 400 N")
    print("  Varied runs of this engine's tests AT-13-02 (side 0.3 to 0.8 m, mass 5 to 40 kg, limit 20 N per kg), discrete rule:")
    worst_share, lo, hi = 0.0, 9.0, 0.0
    for side, mass in ((0.3, 5.0), (0.3, 40.0), (0.8, 5.0), (0.8, 40.0)):
        kt3_scene(side, mass)
        share = 0.0
        for kind, stop, ns in (("coop", 180, (1, 2, 3, 4)), ("opp", 120, (2, 4))):
            for n in ns:
                kd, _ = kt3_window(kt3_run_discrete(kind, KT3_CARRY[n], stop + 720, "spring"), stop)
                share = max(share, kd / (0.01 * 0.5 * mass))
        ratios = [kt3_part_b(kt3_run_discrete("jump", KT3_CARRY[n], 180, "spring"), n) for n in (1, 2, 3, 4)]
        worst_share, lo, hi = max(worst_share, share), min([lo] + ratios), max([hi] + ratios)
        print(f"    side {side} m, {mass:.0f} kg: part C window KE at most {share:.3f} of its limit (1% of m (1 m/s)^2 / 2); "
              f"part B force {min(ratios):.4f} to {max(ratios):.4f} of n * limit")
    kt3_scene(0.5, 20.0)
    check("the varied carry scenes can be passed too: part C under its limit, part B between 90% and 101%",
          worst_share < 1.0 and lo >= 0.90 and hi <= 1.01, f"part C at most {worst_share:.3f} of the limit")
    print("  Review finding R2: what the first text of MATH 11.5 allowed. Two opposing grabbers on top corners, 60 Hz x 4:")
    km, _ = kt3_window(kt3_run_discrete("opp", KT3_TOP[:2], 840, "matrix"), 120)
    kx, _ = kt3_window(kt3_run_discrete("opp", KT3_TOP[:2], 840, "spring-scaled"), 120)
    ks, _ = kt3_window(kt3_run_discrete("opp", KT3_TOP[:2], 840, "spring"), 120)
    kc, _ = kt3_window(kt3_run_continuous("opp", KT3_TOP[:2], 840), 120)
    print(f"    (a) soft row solved with the 3x3 matrix, accumulated impulse clamped as a vector: window KE {km:.1f} J")
    print(f"    (b) implicit spring-damper impulse, scaled down to the limit (my first fix; withdrawn): {kx:.2f} J")
    print(f"    (c) implicit spring-damper; when over the limit, the full force along the error (the rule): {ks:.4f} J")
    print(f"    the continuous model of the same scene: {kc:.4f} J")
    check("(a) pumps energy when two grabbers oppose, (b) feeds a swing, (c) does neither",
          km > 10.0 and kx > 1.0 and ks < 0.1 and kc < 0.1,
          "in (a) and (b) the limited force does not point at the target, so it is not a force that conserves energy")


# ================================================================= P. the kill tests' pass rules on made-up traces
# Added in the fix run of 2026-12-02 (review finding R8: KT-2 and KT-3 had no negative check).
# The rules below are ACCEPTANCE 2 written out. A rule that cannot reject a bad trace proves nothing.
def kt2_rule(ref, run, speed):
    """KT-2's pass rule for one run. ref, run: centres [tick 1..600][cube]; speed: [tick][cube]. Returns the rules broken."""
    flat = [c for tick in run for p in tick for c in p] + [s for tick in speed for s in tick]
    if any(math.isnan(c) or math.isinf(c) for c in flat):
        return [4]
    dist = [max(norm(sub(a, b)) for a, b in zip(r, c)) for r, c in zip(ref, run)]
    broken = []
    if max(dist) > 2.0e-3:
        broken.append(1)
    if max(dist[500:600]) > max(dist[0:100]) + 0.1e-3:
        broken.append(2)
    if max(max(tick) for tick in speed) > 0.05:
        broken.append(3)
    return broken


def section_p():
    print("\nP. The kill tests' pass rules, tried on made-up traces (ACCEPTANCE 2, 'Negative check')")
    print("  [independent] KT-2: a made-up reference (10 cubes at rest, each centre off its place by up to 0.5 mm per axis)")
    rng = random.Random(1602)
    n, ticks = 10, 600
    rest = [(rng.uniform(-5e-4, 5e-4), 0.25 + 0.5 * i + rng.uniform(-5e-4, 5e-4), rng.uniform(-5e-4, 5e-4)) for i in range(n)]
    ref = [list(rest) for _ in range(ticks)]
    still = [[0.0] * n for _ in range(ticks)]
    rounded = [[tuple(rnd(c, 1e-3) for c in p) for p in tick] for tick in ref]
    pop = [list(tick) for tick in ref]
    for t in range(49, 59):
        pop[t][5] = add(pop[t][5], (3.0e-3, 0.0, 0.0))
    creep = [list(tick) for tick in ref]
    for t in range(ticks):
        creep[t][3] = add(creep[t][3], (2.0e-6 * (t + 1), 0.0, 0.0))
    fast = [list(row) for row in still]
    fast[200][7] = 0.06
    nan = [list(tick) for tick in ref]
    nan[300][2] = (float("nan"), 1.25, 0.0)
    got = {"every centre rounded to 1 mm, nothing else": kt2_rule(ref, rounded, still),
           "one cube 3 mm to the side for ten ticks": kt2_rule(ref, pop, still),
           "one cube drifting 0.002 mm per tick": kt2_rule(ref, creep, still),
           "one cube at 0.06 m/s for one tick": kt2_rule(ref, rounded, fast),
           "one NaN": kt2_rule(ref, nan, still)}
    for name, broken in got.items():
        print(f"    {name}: {'passes' if not broken else 'rejected by rule ' + ', '.join(str(b) for b in broken)}")
    check("KT-2's rule accepts rounding alone and rejects a pop, a creep, a fast cube and a NaN, each by its own rule",
          list(got.values()) == [[], [1], [2], [3], [4]])
    print("  [independent] KT-3 part B: the scene model of section O with two WRONG grabbers, one grabber at the centre")
    none = kt3_part_b(kt3_run_continuous("jump", KT3_CARRY[1], 180, limit="none"), 1)
    axis = kt3_part_b(kt3_run_continuous("jump", KT3_CARRY[1], 180, limit="axis"), 1)
    good = kt3_part_b(kt3_run_continuous("jump", KT3_CARRY[1], 180), 1)
    print(f"    largest measured force / 400 N: no limit {none:.1f}; limit per axis {axis:.3f}; limit on the size {good:.4f}")
    check("part B's rule (at most 1.01) rejects a grab with no limit and a limit per axis, and accepts a limit on the size",
          none > 1.01 and axis > 1.01 and 0.90 <= good <= 1.01)
    # Until fix run 6 a line here printed "42.94 J and 10.24 J (first anchors), 459 J (force not along the error)": three
    # numbers copied from an earlier run of section O (review 4, finding m5). They are computed here now, with the calls
    # section O makes, and part C's rule is tried on them with the limit read from KT-3's text.
    first = [kt3_window(kt3_run_continuous("coop", KT3_TOP[:n], 900), 180)[0] for n in (1, 2)]
    matrix = kt3_window(kt3_run_discrete("opp", KT3_TOP[:2], 840, "matrix"), 120)[0]
    limit = quoted(ACC, "Pass: `KE < {} J` at every tick from `T + 120` to `T + 720`")
    said = quoted(ACC, "Part C: the model with the first text's anchors ({} J and {} J) and the model whose limited force does not "
                       "point at the target ({} J; section O)")
    print("  [independent] KT-3 part C: the scene model of section O in three WRONG set-ups, computed in this run")
    print(f"    largest kinetic energy in the window: the first text's anchors {first[0]:.2f} J (n = 1) and {first[1]:.2f} J (n = 2); "
          f"a limited force that does not point at the target {matrix:.0f} J; the rule's limit is {limit[0]} J")
    check("part C's rule (the 0.1 J that KT-3 prints) rejects all three, and the three energies are the ones KT-3's negative check prints",
          all(k >= number(limit[0]) for k in first + [matrix]) and agrees(first[0], said[0]) and agrees(first[1], said[1]) and agrees(matrix, said[2]),
          f"ACCEPTANCE.md prints {said[0]} J, {said[1]} J and {said[2]} J")

# ================================================================= Q. oracles for the narrow-phase tests
def box_shape(hx, q, x):
    """A box as a convex polytope: 8 vertices, 6 faces (loops of vertex indices), 12 edges."""
    v = [add(x, qrot(q, (sx * hx[0], sy * hx[1], sz * hx[2]))) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    edges = [(a, b) for a in range(8) for b in range(a + 1, 8) if bin(a ^ b).count("1") == 1]
    return v, faces, edges


def pt_seg(p, a, b):
    d = sub(b, a)
    t = min(1.0, max(0.0, dot(sub(p, a), d) / dot(d, d)))
    c = add(a, mul(d, t))
    return norm(sub(p, c)), c


def seg_seg(p1, q1, p2, q2):
    """Closest points of two closed segments. The clamping scheme is the well-known one of Ericson, Real-Time Collision
    Detection (2005), 5.1.9 (UNVERIFIED: written from memory, the book was not opened; section Q tests it another way).
    Returns (distance, point on the first, point on the second)."""
    d1, d2, r = sub(q1, p1), sub(q2, p2), sub(p1, p2)
    a, e, f = dot(d1, d1), dot(d2, d2), dot(d2, r)
    c, b = dot(d1, r), dot(d1, d2)
    den = a * e - b * b
    s = min(1.0, max(0.0, (b * f - c * e) / den)) if den > 1e-14 * a * e else 0.0
    t = (b * s + f) / e
    if t < 0.0:
        t, s = 0.0, min(1.0, max(0.0, -c / a))
    elif t > 1.0:
        t, s = 1.0, min(1.0, max(0.0, (b - c) / a))
    c1, c2 = add(p1, mul(d1, s)), add(p2, mul(d2, t))
    return norm(sub(c1, c2)), c1, c2


def pt_poly(p, poly):
    """Distance from a point to a closed convex flat polygon. Returns (distance, closest point)."""
    n = unit(cross(sub(poly[1], poly[0]), sub(poly[2], poly[0])))
    for i in range(len(poly)):
        a, b = poly[i], poly[(i + 1) % len(poly)]
        if dot(cross(sub(b, a), sub(p, a)), n) < 0.0:
            return min((pt_seg(p, poly[k], poly[(k + 1) % len(poly)]) for k in range(len(poly))), key=lambda r: r[0])
    dist = dot(sub(p, poly[0]), n)
    return abs(dist), sub(p, mul(n, dist))


def seg_poly(a, b, poly):
    """Distance from a closed segment to a closed convex flat polygon: 0 if it crosses the polygon, else the least of its
    two ends to the polygon and the segment to each side. Returns (distance, point on the segment, point on the polygon)."""
    n = unit(cross(sub(poly[1], poly[0]), sub(poly[2], poly[0])))
    da, db = dot(sub(a, poly[0]), n), dot(sub(b, poly[0]), n)
    if da * db < 0.0:
        x = add(a, mul(sub(b, a), da / (da - db)))
        if pt_poly(x, poly)[0] < 1e-12:
            return 0.0, x, x
    best = None
    for p in (a, b):
        d, c = pt_poly(p, poly)
        if best is None or d < best[0]:
            best = (d, p, c)
    for i in range(len(poly)):
        d, c1, c2 = seg_seg(a, b, poly[i], poly[(i + 1) % len(poly)])
        if d < best[0]:
            best = (d, c1, c2)
    return best


def poly_dist(sa, sb):
    """THE DISTANCE ORACLE of ACCEPTANCE section 1 for two polytopes that are apart: the least of every vertex of one to
    every face of the other, and every edge of one to every edge of the other. Returns (distance, point on A, point on B)."""
    va, fa, ea = sa
    vb, fb, eb = sb
    best = (float("inf"), None, None)
    for p in va:
        for f in fb:
            d, c = pt_poly(p, [vb[i] for i in f])
            if d < best[0]:
                best = (d, p, c)
    for p in vb:
        for f in fa:
            d, c = pt_poly(p, [va[i] for i in f])
            if d < best[0]:
                best = (d, c, p)
    for i, j in ea:
        for k, l in eb:
            d, c1, c2 = seg_seg(va[i], va[j], vb[k], vb[l])
            if d < best[0]:
                best = (d, c1, c2)
    return best


def sat_separation(sa, sb):
    """The overlap checker of ACCEPTANCE section 1: every face normal and every edge pair. Returns the largest separation
    over those axes. Negative: the shapes overlap and its size is the depth."""
    va, fa, ea = sa
    vb, fb, eb = sb
    axes = []
    for v, fs in ((va, fa), (vb, fb)):
        for f in fs:
            axes.append(unit(cross(sub(v[f[1]], v[f[0]]), sub(v[f[2]], v[f[0]]))))
    for i, j in ea:
        for k, l in eb:
            c = cross(sub(va[j], va[i]), sub(vb[l], vb[k]))
            if dot(c, c) > 1e-18:
                axes.append(unit(c))
    best = -float("inf")
    for n in axes:
        pa = [dot(n, p) for p in va]
        pb = [dot(n, p) for p in vb]
        best = max(best, min(pb) - max(pa), min(pa) - max(pb))
    return best


def box_project(hx, q, x, p):
    """Closest point of a box to p: clamp in the box's own frame."""
    local = qrot(qconj(q), sub(p, x))
    return add(x, qrot(q, tuple(min(hx[i], max(-hx[i], local[i])) for i in range(3))))


def alternating(proj_a, proj_b, start, iters=20000):
    """[independent] closest points of two convex sets by projecting back and forth between them (alternating
    projections; for two closed convex sets that are apart the two points converge to a closest pair)."""
    p = proj_a(start)
    for _ in range(iters):
        nxt = proj_a(proj_b(p))
        done = norm(sub(nxt, p)) < 1e-15
        p = nxt
        if done:
            break
    other = proj_b(p)
    return norm(sub(p, other)), p, other


def feature_kind(hx, q, x, p):
    """Which feature of the box the point p lies on: 3 faces meet = vertex, 2 = edge, 1 = face."""
    local = qrot(qconj(q), sub(p, x))
    return {3: "vertex", 2: "edge", 1: "face"}.get(sum(1 for i in range(3) if abs(abs(local[i]) - hx[i]) < 1e-7), "inside")


def section_q():
    print("\nQ. Oracles for the narrow-phase tests (ACCEPTANCE section 1, AT-06-01, AT-06-05; review finding R17)")
    rng = random.Random(1717)
    kinds = {}
    worst_oracle = 0.0
    made = 0
    while made < 1500:
        ha = tuple(rng.uniform(0.05, 1.0) for _ in range(3))
        hb = tuple(rng.uniform(0.05, 1.0) for _ in range(3))
        qa, qb = rand_quat(rng), rand_quat(rng)
        xb = mul(rand_unit(rng), rng.uniform(0.2, 3.0))
        sa, sb = box_shape(ha, qa, (0.0, 0.0, 0.0)), box_shape(hb, qb, xb)
        sep = sat_separation(sa, sb)
        if sep < 1e-3:
            continue
        made += 1
        d, pa, pb = poly_dist(sa, sb)
        d_alt = alternating(lambda p: box_project(ha, qa, (0.0, 0.0, 0.0), p), lambda p: box_project(hb, qb, xb, p), xb)[0]
        worst_oracle = max(worst_oracle, abs(d - d_alt))
        kind = " - ".join(sorted((feature_kind(ha, qa, (0.0, 0.0, 0.0), pa), feature_kind(hb, qb, xb, pb))))
        tol = 1e-4 * d + 2e-5                                   # AT-06-01's tolerance
        n, bad, ratio = kinds.get(kind, (0, 0, 1.0))
        kinds[kind] = (n + 1, bad + (1 if d - sep > tol else 0), min(ratio, sep / d))
    print(f"  [independent] {made} pairs of boxes that are apart (sides 0.1 to 2 m, any rotation)")
    check("the distance oracle (vertex-face and edge-edge pairs) agrees with alternating projections", worst_oracle < 1e-7,
          f"worst difference {worst_oracle:.1e} m")
    print("    the overlap checker's largest separation over its axes, against the distance, by closest features:")
    for kind in sorted(kinds):
        n, bad, ratio = kinds[kind]
        print(f"      {kind:<16} {n:5d} cases; separation below the distance by more than AT-06-01's tolerance in {bad:5d}; "
              f"smallest separation / distance {ratio:.3f}")
    exact = sum(kinds.get(k, (0, 0, 1.0))[1] for k in ("face - vertex", "edge - edge"))
    loose = sum(kinds.get(k, (0, 0, 1.0))[1] for k in ("vertex - vertex", "edge - vertex"))
    total = sum(v[1] for v in kinds.values())
    # "and the sample holds pairs of each kind" is new in fix run 6 (review 4, finding m5): a kind with no pair, or a
    # kind's name misspelt here, counted 0 failures and passed.
    seen = all(kinds.get(k, (0, 0, 1.0))[0] > 0 for k in ("face - vertex", "edge - edge", "vertex - vertex", "edge - vertex"))
    check("the separating-axis value is the distance when the closest features are vertex-face or edge-edge "
          "(and the sample holds pairs of each of the four kinds)", exact == 0 and seen)
    check("it is NOT the distance when they are vertex-vertex or vertex-edge (the finding)", loose > 0,
          f"{total} of {made} pairs fail AT-06-01's tolerance if the checker's separation is used as the expected distance")

    # a point (sphere centre) and a segment (capsule axis) against a box
    worst_pt = worst_seg = 0.0
    n_pt = n_seg = crossing = crossing_zero = 0
    for _ in range(1500):
        hb = tuple(rng.uniform(0.05, 1.0) for _ in range(3))
        qb = rand_quat(rng)
        sb = box_shape(hb, qb, (0.0, 0.0, 0.0))
        faces = [[sb[0][i] for i in f] for f in sb[1]]
        p = mul(rand_unit(rng), rng.uniform(0.1, 3.0))
        closed = norm(sub(p, box_project(hb, qb, (0.0, 0.0, 0.0), p)))
        if closed > 1e-6:
            n_pt += 1
            worst_pt = max(worst_pt, abs(min(pt_poly(p, f)[0] for f in faces) - closed))
        a = mul(rand_unit(rng), rng.uniform(0.1, 3.0))
        b = add(a, mul(rand_unit(rng), rng.uniform(0.05, 2.0)))
        brute = min(seg_poly(a, b, f)[0] for f in faces)
        ab = sub(b, a)
        d_alt = alternating(lambda x: add(a, mul(ab, min(1.0, max(0.0, dot(sub(x, a), ab) / dot(ab, ab))))),
                            lambda x: box_project(hb, qb, (0.0, 0.0, 0.0), x), a)[0]
        if d_alt > 1e-6:
            n_seg += 1
            worst_seg = max(worst_seg, abs(brute - d_alt))
        else:
            crossing += 1
            crossing_zero += 1 if brute < 1e-9 else 0
    print(f"  [independent] sphere and capsule against a hull: the centre ({n_pt} points) and the axis ({n_seg} segments) against a box")
    check("point to every face polygon = the box's own clamp formula", worst_pt < 1e-12, f"worst difference {worst_pt:.1e} m")
    check("segment to every face polygon = alternating projections", worst_seg < 1e-7, f"worst difference {worst_seg:.1e} m")
    print(f"    {crossing} segments touch or cut the box; the face-polygon distance is 0 for {crossing_zero} of them. The others lie")
    print("    wholly inside, where no face is crossed: the overlap checker decides 'apart' first, the distance oracle is used only then")

    # first touch of a cast
    r, half, far, length = 0.05, 0.01, 37.0, 100.0
    plate = box_shape((half, 1.0, 1.0), (0.0, 0.0, 0.0, 1.0), (far, 0.0, 0.0))
    faces = [[plate[0][i] for i in f] for f in plate[1]]

    def cast_distance(t):
        c = (length * t, 0.3, -0.2)
        if abs(c[0] - far) <= half:
            return 0.0
        return max(0.0, min(pt_poly(c, f)[0] for f in faces) - r)
    lo, hi = 0.0, 1.0
    inv = (math.sqrt(5.0) - 1.0) / 2.0
    for _ in range(200):                                        # golden-section search for the least distance
        m1, m2 = hi - inv * (hi - lo), lo + inv * (hi - lo)
        if cast_distance(m1) <= cast_distance(m2):
            hi = m2
        else:
            lo = m1
    t_min = 0.5 * (lo + hi)
    lo, hi = 0.0, t_min
    for _ in range(200):                                        # bisection for the first time the distance is 0
        mid = 0.5 * (lo + hi)
        if cast_distance(mid) > 0.0:
            lo = mid
        else:
            hi = mid
    exact = (far - half - r) / length
    print(f"  [independent] first touch: a 5 cm ball cast 100 m past a plate 2 cm thick at 37 m")
    # Until fix run 6 this check only said that both ends of the cast are apart, which is true by the way the scene is
    # built (review 4, finding m5). Now the first text's oracle is run: bisection on 'do they overlap' between the ends.
    lo_b, hi_b = 0.0, 1.0
    for _ in range(200):
        mid = 0.5 * (lo_b + hi_b)
        if cast_distance(mid) > 0.0:
            lo_b = mid
        else:
            hi_b = mid
    check("the first text's oracle, bisection on 'do they overlap' between the two ends of the cast, misses this touch: both ends "
          "are apart, so it has nothing to start from and stops at the far end",
          cast_distance(0.0) > 0.0 and cast_distance(1.0) > 0.0 and abs(hi_b - exact) > 0.5, f"it stops at t = {hi_b:.6f}; the touch is at {exact:.6f}")
    check("least distance by golden-section search, then bisection up to it, finds the touch", abs(hi - exact) < 1e-12,
          f"t = {hi:.9f}, exact {exact:.9f}")
    worst_convex = -1.0
    for _ in range(300):
        ha = tuple(rng.uniform(0.05, 1.0) for _ in range(3))
        hb = tuple(rng.uniform(0.05, 1.0) for _ in range(3))
        qa, qb = rand_quat(rng), rand_quat(rng)
        x0, v = mul(rand_unit(rng), rng.uniform(1.0, 4.0)), mul(rand_unit(rng), rng.uniform(1.0, 8.0))
        sb = box_shape(hb, qb, (0.0, 0.0, 0.0))

        def dist_at(t):
            sa = box_shape(ha, qa, add(x0, mul(v, t)))
            return poly_dist(sa, sb)[0] if sat_separation(sa, sb) > 0.0 else 0.0
        t1, t2 = sorted((rng.uniform(0.0, 1.0), rng.uniform(0.0, 1.0)))
        worst_convex = max(worst_convex, dist_at(0.5 * (t1 + t2)) - 0.5 * (dist_at(t1) + dist_at(t2)))
    check("the distance along a straight cast is a convex function of time (what that search relies on): midpoint test, 300 casts",
          worst_convex < 1e-9, f"largest d(mid) - (d(t1) + d(t2)) / 2 = {worst_convex:.1e} m")


# ================================================================= R. friction at the limit (review 2, finding N1)
STATIC_FRICTION_SPEED, R_SLOP, R_HERTZ, R_ZETA, R_PUSH = 0.01, 0.002, 30.0, 10.0, 3.0   # MATH section 1


FRICTION_NEWTON_STEPS = 5      # MATH 9.1 from fix run 5 on: the number of Newton steps at the limit. Fixed; no test ends it early.
LAW_PROBE = None               # section U puts a LawProbe here to see every solve of rule 'spec' that ends at the limit


def friction_law(jt, s, k11, k12, k22, lim, steps=FRICTION_NEWTON_STEPS, trace=None):
    """MATH 9.1 from fix run 5 on (D-022), written as the text writes it. One friction update for one contact point, in
    a tangent basis. jt: the accumulated tangent impulse; s: the slip the row reads; K_t = [[k11, k12], [k12, k22]];
    lim = L = mu j_n >= 0. Returns (new jt, 'stick' or 'limit').
    Inside the limit the 2x2 solve j* = j_t - K_t^-1 s is taken as it is. Over it the result is the impulse of size L
    that opposes the slip it leaves (the exact Coulomb law for one point): (K_t + a I) j = K_t j* with a >= 0 such
    that |j| = L. With u = j* / |j*|, ell = L / |j*| < 1, e = K_t u and c = a ell, j = L w(c), where
    w(c) = (ell K_t + c I)^-1 e, and c is the root of |w(c)| = 1. 1 / |w(c)| is increasing and concave in c, so Newton's
    method on 1 / |w| = 1 from c = 0 never passes the root. The first step is written out, c = (1 - ell) / (u . K_t^-1 u),
    and `steps` - 1 more follow. There is no early exit and no test on the data: the same operations for every point.
    Only + - * / and sqrt are used. At L = 0 the result is (0, 0) with no special case, and nothing divides by L.
    trace: a list that receives c after each step (for the checks of section U)."""
    det = k11 * k22 - k12 * k12
    i11, i12, i22 = k22 / det, -k12 / det, k11 / det                              # K_t^-1, from the prepare step
    n0, n1 = jt[0] - (i11 * s[0] + i12 * s[1]), jt[1] - (i12 * s[0] + i22 * s[1])   # j* = j_t - K_t^-1 s
    size2 = n0 * n0 + n1 * n1
    if size2 <= lim * lim:
        return (n0, n1), "stick"
    inv = 1.0 / math.sqrt(size2)                                                  # size2 > lim^2 >= 0: no division by zero
    u0, u1, ell = n0 * inv, n1 * inv, lim * inv                                   # ell = L / |j*|, in [0, 1)
    e0, e1 = k11 * u0 + k12 * u1, k12 * u0 + k22 * u1                             # e = K_t u
    c = (1.0 - ell) / (u0 * (i11 * u0 + i12 * u1) + u1 * (i12 * u0 + i22 * u1))   # Newton step 1, from c = 0
    a11, a12, a22 = ell * k11, ell * k12, ell * k22
    if trace is not None:
        trace.append(c)
    for _ in range(steps - 1):
        m11, m22 = a11 + c, a22 + c
        r = 1.0 / (m11 * m22 - a12 * a12)
        w0, w1 = (m22 * e0 - a12 * e1) * r, (m11 * e1 - a12 * e0) * r             # w = (ell K_t + c I)^-1 e
        p00, p01, p11 = w0 * w0, w0 * w1, w1 * w1
        nw2 = p00 + p11
        c = c + (math.sqrt(nw2) - 1.0) * nw2 / ((m22 * p00 - 2.0 * a12 * p01 + m11 * p11) * r)
        if trace is not None:
            trace.append(c)
    m11, m22 = a11 + c, a22 + c
    r = 1.0 / (m11 * m22 - a12 * a12)
    w0, w1 = (m22 * e0 - a12 * e1) * r, (m11 * e1 - a12 * e0) * r
    g = lim / math.sqrt(w0 * w0 + w1 * w1)                                        # the size is L exactly, whatever the error left
    return (g * w0, g * w1), "limit"


REAL_SQRT = math.sqrt          # friction_law_ops puts Counted in the place of `math` for one call; Counted.sqrt still needs the real one


class Counted:
    """A number that counts the arithmetic done on it. Section U runs friction_law on such numbers to count the
    operations of MATH 9.1's rule, so that the cost the documents state is counted by a machine and not by hand
    (fix run 5; D-022, point 1: "state the cost per sliding point"). A count, not a measurement of time."""
    ops = {"mul": 0, "add": 0, "div": 0, "sqrt": 0, "neg": 0, "cmp": 0}

    def __init__(self, v):
        self.v = float(v)

    @staticmethod
    def of(x):
        return x.v if isinstance(x, Counted) else float(x)

    def _op(self, kind, value):
        Counted.ops[kind] += 1
        return Counted(value)

    def __mul__(self, o):
        return self._op("mul", self.v * Counted.of(o))
    __rmul__ = __mul__

    def __add__(self, o):
        return self._op("add", self.v + Counted.of(o))
    __radd__ = __add__

    def __sub__(self, o):
        return self._op("add", self.v - Counted.of(o))          # a subtraction is counted with the additions

    def __rsub__(self, o):
        return self._op("add", Counted.of(o) - self.v)

    def __truediv__(self, o):
        return self._op("div", self.v / Counted.of(o))

    def __rtruediv__(self, o):
        return self._op("div", Counted.of(o) / self.v)

    def __neg__(self):
        return self._op("neg", -self.v)

    def __le__(self, o):
        Counted.ops["cmp"] += 1
        return self.v <= Counted.of(o)

    @staticmethod
    def sqrt(x):
        Counted.ops["sqrt"] += 1
        return Counted(REAL_SQRT(Counted.of(x)))


def friction_law_ops(lim):
    """The operations of one call of friction_law (rule 'spec') with the limit `lim`, counted by Counted: (branch, counts).
    K_t^-1 comes from the prepare step (MATH 9.1), so the 2 multiplications, 1 subtraction, 3 divisions and 1 change of
    sign that friction_law spends on it at its top are taken off: what is left is one pass for one point."""
    global math
    real = math
    for kind in Counted.ops:
        Counted.ops[kind] = 0
    math = Counted                                              # friction_law calls math.sqrt and nothing else of math
    try:
        _, branch = friction_law((Counted(0.3), Counted(-0.2)), (Counted(1.0), Counted(0.7)), Counted(4.0), Counted(-1.5), Counted(4.0), Counted(lim))
    finally:
        math = real
    prepare = {"mul": 2, "add": 1, "div": 3, "neg": 1}
    return branch, {kind: n - prepare.get(kind, 0) for kind, n in Counted.ops.items()}


def friction_limit(rule, jt, s, k11, k12, k22, lim, kinetic):
    """One friction update for one contact point, in a tangent basis, by one of several rules. jt: the accumulated
    tangent impulse; s: the slip the row reads; K_t = [[k11, k12], [k12, k22]]; lim = mu j_n; kinetic: MATH 9.3's sorting
    of the point for this tick (its slip speed at the start of the tick was above STATIC_FRICTION_SPEED).
    Returns (new jt, branch). 'stick': the 2x2 solve is inside the limit and is taken as it is. Over the limit:
      'spec'    MATH 9.1 from fix run 5 on (D-022): the exact law for one point by a fixed number of Newton steps
                (friction_law above; 'limit'). It does not read `kinetic`: 9.3 only chooses the coefficient;
      'run4'    MATH 9.1 as fix runs 2 to 4 had it (this was 'spec' until fix run 5), kept so that N1, O-1, M1 and M2 stay
                reproducible: against the slip if the point slides (kinetic, and |s| above STATIC_FRICTION_SPEED:
                'slide'), otherwise the solved vector scaled to the limit ('edge');
      'bisect'  the exact law for one point by bisection (exact_limit below, 200 halvings): the reference that 'spec' is
                compared with. Not a rule for an engine: far too slow ('limit');
      'first'   D-018 as first written: always the solved vector scaled to the limit;
      'control' the control rule of review 2: against the slip whatever its size (below 1e-12 m/s as 'first');
      'speed'   a variant: 'slide' whenever |s| is above STATIC_FRICTION_SPEED, whatever the sorting of 9.3;
      'exact'   the review's option (b) as fix runs 2 to 4 modelled it when it was not taken: the exact law for one point
                by 8 Newton steps on the unscaled equation, with an early exit. Kept for the lines of those runs;
      'rest'    not taken, modelled in fix run 3: branches 1 and 2 as 'run4'; a point over the limit that is NOT sliding
                gets the exact law for one point in place of branch 3 (option (b) for the resting points only);
      'axis'    forbidden, for comparison: each tangent clamped on its own (it has no 'stick' test)."""
    if rule == "spec":
        out = friction_law(jt, s, k11, k12, k22, lim)
        if LAW_PROBE is not None and out[1] == "limit":
            LAW_PROBE(jt, s, k11, k12, k22, lim, out[0])        # section U only looks; the result is not touched
        return out
    det = k11 * k22 - k12 * k12
    d0, d1 = -(k22 * s[0] - k12 * s[1]) / det, -(k11 * s[1] - k12 * s[0]) / det
    n0, n1 = jt[0] + d0, jt[1] + d1                       # j* = j_t - K_t^-1 s
    if rule == "axis":
        return (max(-lim, min(lim, n0)), max(-lim, min(lim, n1))), "axis"
    size2 = n0 * n0 + n1 * n1
    if size2 <= lim * lim:
        return (n0, n1), "stick"
    if rule == "exact":
        return (exact_limit(k11, k12, k22, (n0, n1), lim, newton=8) if lim > 0.0 else (0.0, 0.0)), "slide"
    if rule == "bisect":
        return (exact_limit(k11, k12, k22, (n0, n1), lim) if lim > 0.0 else (0.0, 0.0)), "limit"
    slip = math.hypot(s[0], s[1])
    if rule in ("run4", "rest"):
        slides = kinetic and slip > STATIC_FRICTION_SPEED
    elif rule == "speed":
        slides = slip > STATIC_FRICTION_SPEED
    elif rule == "control":
        slides = slip >= 1e-12
    else:
        slides = False
    if slides:
        return (-s[0] * lim / slip, -s[1] * lim / slip), "slide"
    if rule == "rest":
        return (exact_limit(k11, k12, k22, (n0, n1), lim, newton=8) if lim > 0.0 else (0.0, 0.0)), "edge"
    size = math.sqrt(size2)                               # size > lim >= 0, so no division by zero
    return (n0 * lim / size, n1 * lim / size), "edge"


def exact_limit(k11, k12, k22, jstar, lim, newton=0):
    """The exact Coulomb law for ONE point at the limit: an impulse j of size `lim` that opposes the slip it leaves.
    The slip left is K_t (j - j*), so (K_t + a I) j = K_t j* with a = |slip left| / lim >= 0. |j(a)| falls as a grows
    (K_t is symmetric positive definite), from |j*| at a = 0, so there is one a with |j(a)| = lim; found by bisection.
    Needs |j*| > lim > 0. Returns j. newton=n: n Newton steps on 1/|j(a)| = 1/lim from a = 0 instead (1/|j| is close to a
    straight line in a, and exactly one when K_t is a multiple of the identity), then the result scaled to the limit.
    Fast enough for the box model; compared with the bisection in section R."""
    b0, b1 = k11 * jstar[0] + k12 * jstar[1], k12 * jstar[0] + k22 * jstar[1]

    def at(a):
        det = (k11 + a) * (k22 + a) - k12 * k12
        return ((k22 + a) * b0 - k12 * b1) / det, ((k11 + a) * b1 - k12 * b0) / det
    if newton:
        a = 0.0
        for _ in range(newton):
            det = (k11 + a) * (k22 + a) - k12 * k12
            j0, j1 = at(a)
            d0, d1 = -((k22 + a) * j0 - k12 * j1) / det, -((k11 + a) * j1 - k12 * j0) / det     # dj/da = -(K_t + a I)^-1 j
            size = math.hypot(j0, j1)
            slope = -(j0 * d0 + j1 * d1) / size ** 3                                              # d(1/|j|)/da
            if slope == 0.0:
                break
            a = max(a - (1.0 / size - 1.0 / lim) / slope, 0.0)
        j0, j1 = at(a)
        size = math.hypot(j0, j1)
        return j0 * lim / size, j1 * lim / size
    lo, hi = 0.0, max(k11, k22)
    while math.hypot(*at(hi)) > lim:
        hi *= 2.0
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if math.hypot(*at(mid)) > lim:
            lo = mid
        else:
            hi = mid
    return at(0.5 * (lo + hi))


def cube_limit_force(rule, deg, m=20.0, a=0.25):
    """Four bottom corners of a cube (mass m, half side a) on the ground, all sliding at `deg` degrees to a face axis, far
    above the limit, nothing stored. Returns (friction force along the motion in units of mu N, angle in degrees between
    the total force and the direction against the motion)."""
    inertia = (m * (2 * a) ** 2 / 6,) * 3
    n = (0.0, 1.0, 0.0)
    t1, t2 = tangent_basis(n)
    u = add(mul(t1, math.cos(math.radians(deg))), mul(t2, math.sin(math.radians(deg))))       # direction of the motion
    total = (0.0, 0.0, 0.0)
    for sx in (-1, 1):
        for sz in (-1, 1):
            k = point_k(m, inertia, (0.0, 0.0, 0.0, 1.0), (sx * a, -a, sz * a))
            jt, _ = friction_limit(rule, (0.0, 0.0), (1000.0 * dot(u, t1), 1000.0 * dot(u, t2)),
                                   dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2)), 0.25, True)
            total = add(total, add(mul(t1, jt[0]), mul(t2, jt[1])))
    along = -dot(total, u)
    return along, math.degrees(math.atan2(norm(cross(total, u)), along))


def contact_run(half, mu_s, mu_k, v0, grav, rule, ticks, hz=60, nsub=4, stop_speed=None, radius=None, trace=None, branches=None,
                start_depth=R_SLOP, sorting="two", kin_trace=None, grav_first=None, row="shifted", sep="tick"):
    """A rigid body on the static plane y = 0, in double precision. A box with half extents `half`, its four bottom corners
    as the manifold (what face clipping gives, MATH 6.5); or, with `radius`, a sphere with one point under its centre (the
    round-shape anchor of MATH 8.4). Density 1000. Per tick (MATH 8.5): prepare K per point; sort each point as static or
    kinetic from its slip speed at the tick start (9.3); project the stored world tangent vector on the tangents (9.2).
    Per substep: gravity; warm start; solve with bias (per point: the soft normal row of 8.2 and 8.4, then friction by
    `friction_limit`); move; relax (the same without bias). `grav` may be tilted: that is an incline seen from the plane.
    The body starts `start_depth` deep in the plane: LINEAR_SLOP by default, where the normal row starts to push; 0 is
    "touching", and the body then falls through the slop first.
    The scene follows the model friction_at0804.py of review 2 (its appendix); the code is this script's own.
    sorting: how MATH 9.3 sorts a point as static or kinetic, once per tick, from its slip speed at the tick start.
      'tick'  9.3 as review 2 read it: kinetic whenever that slip is above STATIC_FRICTION_SPEED;
      'two'   9.3 from fix run 3 on: kinetic only if it is above now AND was above at the start of the tick before
              (one flag kept with the point); a point that is new in this tick is sorted by its slip alone;
      an integer N: kinetic only after N tick starts in a row above the speed (1 is 'tick', 2 is 'two'; larger N would
              need a counter and a new number, and is here only to show where such rules end);
      'never' no point is ever kinetic: the end of that row of rules.
    kin_trace: a list that receives, per tick, how many points were sorted kinetic.
    grav_first: (gravity vector, ticks): gravity for the first ticks of the run, `grav` after them.
    row: how the normal row treats a point whose separation s is between -LINEAR_SLOP and 0 (found in fix run 3):
      'shifted' as this model has been since fix run 2, following review 2's script: the row is the rigid speculative one
                while s + LINEAR_SLOP > 0, so a body may close freely down to LINEAR_SLOP deep, and soft below that;
      'math84'  MATH 8.4 word for word: rigid and speculative only while s > 0 (the gap may close to touching and no
                more); for s <= 0 the soft row with bias_rate (s + LINEAR_SLOP), which is a positive (approach) speed
                inside the band; the relax pass takes out all approach speed of a point with s <= 0.
      The two are the same for s <= -LINEAR_SLOP.
    sep: from which rotation the separation s of a box corner is read (review 4, finding m1; fix run 6):
      'current' MATH 8.4 as it is written: "each substep the separation is recomputed from the current poses". The
                anchor is turned by the body's rotation as it is when the pass starts (before the solve pass: at the
                start of the substep; before the relax pass: after the move);
      'tick'    as this model had it up to fix run 5: the anchor turned by the rotation at the START OF THE TICK, so a
                corner of a box that tips inside a tick is read up to three substeps late. A departure from 8.4. It is
                kept, and it is the default of this function, only so that the lines of sections R and U that
                reproduce earlier findings give the numbers that were reported then. Everything that is counted for
                the documents from fix run 6 on passes sep='current' and row='math84' (READ_84 below).
      The lever arm of the impulses and the matrices K and K_t are from the tick start in both: MATH 8.5 prepares
      them once per tick. A sphere has no such choice (its anchor is its centre, MATH 8.4).
    Returns (displacement of the centre, velocity, angular velocity, ticks run)."""
    def cr(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    def dt(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    if radius is None:
        m = 8 * half[0] * half[1] * half[2] * 1000.0
        ib = (m / 3 * (half[1] ** 2 + half[2] ** 2), m / 3 * (half[0] ** 2 + half[2] ** 2), m / 3 * (half[0] ** 2 + half[1] ** 2))
        anchors = [(sx * half[0], -half[1], sz * half[2]) for sx in (-1, 1) for sz in (-1, 1)]
        x = [0.0, half[1] - start_depth, 0.0]
    else:
        m = 4.0 / 3.0 * math.pi * radius ** 3 * 1000.0
        ib = (0.4 * m * radius * radius,) * 3
        anchors = [None]
        x = [0.0, radius - start_depth, 0.0]
    count = len(anchors)
    h = 1.0 / hz / nsub
    bias_rate, mass_scale, impulse_scale = soft(R_HERTZ, R_ZETA, h)
    q = (0.0, 0.0, 0.0, 1.0)
    v, w = list(v0), [0.0, 0.0, 0.0]
    jn, stored = [0.0] * count, [(0.0, 0.0, 0.0)] * count
    need = {"tick": 1, "two": 2, "never": None}.get(sorting, sorting)
    above_run = [None] * count                             # tick starts in a row above the speed; None: the point is new
    n = (0.0, 1.0, 0.0)
    t1, t2 = tangent_basis(n)
    x0 = list(x)
    done = 0
    for done in range(1, ticks + 1):
        rot = qmat(q)
        rot_t = mat_t(rot)

        def inv_inertia(a):
            loc = mat_vec(rot_t, a)
            return mat_vec(rot, (loc[0] / ib[0], loc[1] / ib[1], loc[2] / ib[2]))

        def arm(c):
            return (0.0, -radius, 0.0) if c is None else mat_vec(rot, c)

        def kk(r, a, b): return dt(a, b) / m + dt(cr(r, a), inv_inertia(cr(r, b)))
        pre, mus, kin = [], [], []
        for i, c in enumerate(anchors):
            r = arm(c)
            pre.append((kk(r, n, n), kk(r, t1, t1), kk(r, t1, t2), kk(r, t2, t2)))
            vp = (v[0] + w[1] * r[2] - w[2] * r[1], v[1] + w[2] * r[0] - w[0] * r[2], v[2] + w[0] * r[1] - w[1] * r[0])
            above = math.hypot(dt(vp, t1), dt(vp, t2)) > STATIC_FRICTION_SPEED         # MATH 9.3: once per tick, from state
            if above_run[i] is None:                                                   # a new point: sorted by its slip alone
                above_run[i] = (need or 0) if above else 0
            else:
                above_run[i] = above_run[i] + 1 if above else 0
            kin.append(need is not None and above and above_run[i] >= need)
            mus.append(mu_k if kin[-1] else mu_s)
        if kin_trace is not None:
            kin_trace.append(sum(kin))
        jt = [(dt(j, t1), dt(j, t2)) for j in stored]                                  # MATH 9.2

        def apply(r, p):
            v[0] += p[0] / m; v[1] += p[1] / m; v[2] += p[2] / m
            dw = inv_inertia(cr(r, p))
            w[0] += dw[0]; w[1] += dw[1]; w[2] += dw[2]

        def solve(bias):
            now_y = qmat(q)[1] if sep == "current" and radius is None else None     # MATH 8.4: the current pose
            for i, c in enumerate(anchors):
                kn, k11, k12, k22 = pre[i]
                r = arm(c)
                vn = v[1] + w[2] * r[0] - w[0] * r[2]
                s = x[1] + (r[1] if now_y is None else dt(now_y, c)) + R_SLOP
                if row == "math84" and s > R_SLOP:
                    dj = -(vn + (s - R_SLOP) / h) / kn
                elif row != "math84" and s > 0.0:
                    dj = -(vn + s / h) / kn
                elif bias:
                    dj = -mass_scale / kn * (vn + max(bias_rate * s, -R_PUSH)) - impulse_scale * jn[i]
                else:
                    dj = -vn / kn
                new = max(jn[i] + dj, 0.0)
                apply(r, (0.0, new - jn[i], 0.0))
                jn[i] = new
                vp = (v[0] + w[1] * r[2] - w[2] * r[1], v[1] + w[2] * r[0] - w[0] * r[2], v[2] + w[0] * r[1] - w[1] * r[0])
                nj, branch = friction_limit(rule, jt[i], (dt(vp, t1), dt(vp, t2)), k11, k12, k22, mus[i] * jn[i], kin[i])
                if branches is not None:
                    branches[branch] = branches.get(branch, 0) + 1
                apply(r, tuple(t1[k] * (nj[0] - jt[i][0]) + t2[k] * (nj[1] - jt[i][1]) for k in range(3)))
                jt[i] = nj
        gv = grav_first[0] if grav_first is not None and done <= grav_first[1] else grav
        for _ in range(nsub):
            v[0] += gv[0] * h; v[1] += gv[1] * h; v[2] += gv[2] * h
            for i, c in enumerate(anchors):
                apply(arm(c), tuple(n[k] * jn[i] + t1[k] * jt[i][0] + t2[k] * jt[i][1] for k in range(3)))
            solve(True)
            x[0] += v[0] * h; x[1] += v[1] * h; x[2] += v[2] * h
            q = qnorm(qmul(qexp(w, h), q))
            solve(False)
        stored = [tuple(jt[i][0] * t1[k] + jt[i][1] * t2[k] for k in range(3)) for i in range(count)]
        if trace is not None:
            trace.append((tuple(x), tuple(v), tuple(w)))
        if stop_speed is not None and math.hypot(v[0], v[2]) < stop_speed:
            break
    return (x[0] - x0[0], x[1] - x0[1], x[2] - x0[2]), tuple(v), tuple(w), done


# MATH 8.4 as it is written (review 4, finding m1; D-023, point 2; fix run 6): the soft row word for word, and the separation
# read from the current poses. Everything section U counts for the documents from fix run 6 on is run with this.
READ_84 = dict(row="math84", sep="current")

FULL = False            # set by main() from the flag --full
NOT_RUN = []            # what a run without --full left out: (section, what, how many checks)


def not_run(section, what, checks):
    """A slow block was left out because the script runs without --full. It is said where the block stands and again in
    the list at the end of the run. The saved output docs/phases/phase-01/check_spec_math.out.txt is a run with --full."""
    NOT_RUN.append((section, what, checks))
    print(f"    NOT RUN without --full ({checks} check{'s' if checks != 1 else ''}): {what}")


def at0804_runs(rule, rows=None, sorting="two", row="shifted", sep="tick"):
    """The 63 runs of review 2 (three boxes that cannot tip, three pairs of speed and friction, 0 to 90 degrees in steps of
    15). Returns (runs, failures with the tolerance as AT-08-04 writes it: h is the SUBSTEP; failures with v0 times the
    tick, as the review's script took it; largest distance error over each tolerance; largest drift over 0.5% of d).
    rows: a dict that receives (distance, expected distance, sideways travel) per (half extents, v0, degrees)."""
    g = 9.81
    runs = fail_h = fail_tick = 0
    worst_h = worst_tick = worst_drift = 0.0
    for half in ((0.25, 0.25, 0.25), (0.5, 0.1, 0.25), (1.0, 0.1, 0.2)):
        for v0, mu in ((1.0, 0.9), (5.0, 0.5), (10.0, 0.1)):
            ref = v0 * v0 / (2 * mu * g)
            for deg in range(0, 91, 15):
                ux, uz = math.cos(math.radians(deg)), math.sin(math.radians(deg))
                d, _, _, _ = contact_run(half, mu, mu, (v0 * ux, 0.0, v0 * uz), (0.0, -g, 0.0), rule, 20000, stop_speed=1e-3, sorting=sorting, row=row, sep=sep)
                along, side = d[0] * ux + d[2] * uz, -d[0] * uz + d[2] * ux
                e_h, e_tick = abs(along - ref) / (0.01 * ref + v0 / 240), abs(along - ref) / (0.01 * ref + v0 / 60)
                e_side = abs(side) / (0.005 * abs(along))
                if rows is not None:
                    rows[(half, v0, deg)] = (along, ref, side)
                runs += 1
                fail_h += e_h > 1 or e_side > 1
                fail_tick += e_tick > 1 or e_side > 1
                worst_h, worst_tick, worst_drift = max(worst_h, e_h), max(worst_tick, e_tick), max(worst_drift, e_side)
    return runs, fail_h, fail_tick, worst_h, worst_tick, worst_drift


def incline_cases(rng, count, edge=False):
    """Cases in AT-08-03's ranges for 'stays' and 'slides' (no tipping case): slope 5 to 50 degrees; both base sides 0.2
    to 2 m; height so that the smaller base over the height is at least 1.5 times tan(theta) and mu_k; mu_k 0.5 to 1
    times mu_s; stay: tan <= 0.9 mu_s (AT-08-03 from fix run 5 on, finding m1; this function draws tan / mu_s from 0.2 to 0.9, and
    the value 0.9 itself is run in section U's rows C, E1, E2 and K); slide: tan > 1.1 mu_s. The downhill direction has any angle
    to the box's sides.
    edge=True: only stay cases, on the corner of the ranges that leaves the least room: tan = 0.9 mu_s, mu_k = 0.5 mu_s,
    base over height exactly 1.5 times tan."""
    out = []
    while len(out) < count:
        th = math.radians(rng.uniform(5, 50))
        tan = math.tan(th)
        kind = "stay" if edge else rng.choice(("stay", "slide"))
        if edge:
            mu_s, mu_k = tan / 0.9, 0.5 * tan / 0.9
        elif kind == "stay":
            mu_s = tan / rng.uniform(0.2, 0.9)
            mu_k = mu_s * rng.uniform(0.5, 1.0)
        else:
            mu_s = tan / rng.uniform(1.1, 3.0)
            mu_k = mu_s * rng.uniform(0.5, 1.0)
        b1, b2 = rng.uniform(0.2, 2.0), rng.uniform(0.2, 2.0)
        height = min(b1, b2) / (1.5 * max(tan, mu_k) * (1.0 if edge else rng.uniform(1.0, 4.0)))
        out.append((kind, th, mu_s, mu_k, (b1 / 2, height / 2, b2 / 2), rng.uniform(0, 2 * math.pi)))
    return out


def incline_run(case, rule, hz=60, start_depth=R_SLOP, sorting="two", settle=0.5, loaded=False, kin_trace=None, row="shifted",
                along=False, both=False, sep="tick"):
    """Returns for a stay case: (the largest distance between the centre of mass and the place it had at the end of the
    settling, over the 5 s that follow; the largest distance from where it was placed, during the settling). Distances
    are in all three directions, so sinking into the soft contact counts. That is AT-08-03 from fix run 3 on: the first
    `settle` seconds are settling time. settle=0 is the test as review 2 read it: the 5 s start when the box is placed
    (the second value is then 0). along=True: distances along the incline only, as this script measured them before fix
    run 3; used for the lines that reproduce what fix run 2 printed.
    For a slide case: (relative error of the acceleration down the slope, measured from 0.5 s to 2 s as AT-08-02 does,
    sideways travel over travel down the slope).
    loaded=True (stay cases; a start that AT-08-03 does NOT use, modelled to see what the cold start costs): before the
    run the box rests for 0.5 s under gravity along the incline's normal, so its contact is loaded and stored when the
    slope starts to pull. kin_trace: as in contact_run, for the ticks from the placing on.
    both=True (stay cases; fix run 5, review 3 finding m4): two more values, the same two distances measured along the
    incline only, from the same run. With them a box that only sinks can be told from one that slides."""
    g = 9.81
    kind, th, mu_s, mu_k, half, yaw = case
    ux, uz = math.cos(yaw), math.sin(yaw)
    grav = (g * math.sin(th) * ux, -g * math.cos(th), g * math.sin(th) * uz)
    if kind == "stay":
        pre, n = (hz // 2 if loaded else 0), int(round(settle * hz))
        trace, kins = [], []
        contact_run(half, mu_s, mu_k, (0.0, 0.0, 0.0), grav, rule, pre + n + 5 * hz, hz=hz, start_depth=start_depth, sorting=sorting,
                    trace=trace, kin_trace=kins, grav_first=((0.0, -g, 0.0), pre) if loaded else None, row=row, sep=sep)
        if kin_trace is not None:
            kin_trace.extend(kins[pre:])
        place = [(0.0, half[1] - start_depth, 0.0)] + [x for x, _, _ in trace]          # index k: after k ticks
        p0, p1 = place[pre], place[pre + n]
        def far(a, b, flat=along):
            return math.hypot(a[0] - b[0], a[2] - b[2]) if flat else norm(sub(a, b))
        out = (max(far(q_, p1) for q_ in place[pre + n:]), max(far(q_, p0) for q_ in place[pre:pre + n + 1]))
        if both:
            out += (max(far(q_, p1, True) for q_ in place[pre + n:]), max(far(q_, p0, True) for q_ in place[pre:pre + n + 1]))
        return out
    trace = []
    contact_run(half, mu_s, mu_k, (0.0, 0.0, 0.0), grav, rule, 2 * hz, hz=hz, trace=trace, sorting=sorting, row=row, sep=sep)
    va, vb, xb = trace[hz // 2 - 1][1], trace[2 * hz - 1][1], trace[2 * hz - 1][0]
    acc = ((vb[0] - va[0]) * ux + (vb[2] - va[2]) * uz) / 1.5
    return acc / (g * (math.sin(th) - mu_k * math.cos(th))) - 1.0, abs(-xb[0] * uz + xb[2] * ux) / (xb[0] * ux + xb[2] * uz)


def stay_count(cases, rule, sorting, hz=60, settle=0.5, loaded=False, row="shifted", start_depth=R_SLOP, along_out=None, sep="tick"):
    """Stay cases of AT-08-03 run with one rule at the limit and one sorting rule. Returns (boxes that move 1 mm or more
    in the 5 s after the settling, the largest such move, boxes that move 1 mm or more during the settling, the largest
    such move, boxes in which a point was sorted kinetic in any tick, boxes that fail the stay rule as AT-08-03 reads
    from fix run 3 on: 1 mm or more in the settling OR in the 5 s after it). All of these are distances in three
    dimensions, so sinking counts. along_out (fix run 5, review 3 finding m4): a list that gets, for each box, its largest
    move ALONG the incline, in the settling or in the 5 s after it."""
    after, during, kinetic = [], [], 0
    for c in cases:
        kins = []
        res = incline_run(c, rule, hz=hz, sorting=sorting, settle=settle, loaded=loaded, kin_trace=kins, row=row, start_depth=start_depth,
                          both=along_out is not None, sep=sep)
        a, d = res[0], res[1]
        if along_out is not None:
            along_out.append(max(res[2], res[3]))
        after.append(a)
        during.append(d)
        kinetic += any(kins)
    return (sum(a >= 1e-3 for a in after), max(after), sum(d >= 1e-3 for d in during), max(during), kinetic,
            sum(a >= 1e-3 or d >= 1e-3 for a, d in zip(after, during)))


def depth_scan(stay_cases, rule):
    """AT-08-03's stay cases placed at four start depths, with the normal row as this model has it and with MATH 8.4 word
    for word. Returns (the depths with their names, {(depth, row): stay_count's tuple}, {(depth, row): how many boxes move
    1 mm or more ALONG the incline, in the settling or in the 5 s after it}). The last count is new in fix run 5 (review 3,
    finding m4): stay_count measures in three dimensions, so a box that only sinks counts there."""
    depths = ((R_SLOP, "LINEAR_SLOP deep (AT-08-03)"), (0.5 * R_SLOP, "1 mm deep"), (0.0, "touching"), (-0.5 * R_SLOP, "1 mm above the surface"))
    scan, slides = {}, {}
    for depth, _ in depths:
        for row in ("shifted", "math84"):
            flat = []
            scan[(depth, row)] = stay_count(stay_cases, rule, "two", row=row, start_depth=depth, along_out=flat)
            slides[(depth, row)] = sum(d >= 1e-3 for d in flat)
    return depths, scan, slides


def incline_band(rng, count, lo, hi, kinetic=(0.5, 1.0), room=(1.0, 4.0)):
    """Stay cases of AT-08-03 drawn as incline_cases draws them, with tan(theta) / mu_s limited to [lo, hi] (review 3,
    finding M1: its probe `probe_edge_band.py`; the same draws in the same order, so its seeds give its cases).
    kinetic: the range of mu_k / mu_s; room: the range of (base over height) / (1.5 max(tan, mu_k)), 1 is the limit at
    which the test still says the box does not tip. A range (x, x) pins that value."""
    out = []
    for _ in range(count):
        th = math.radians(rng.uniform(5, 50))
        tan = math.tan(th)
        mu_s = tan / rng.uniform(lo, hi)
        mu_k = mu_s * rng.uniform(*kinetic)
        b1, b2 = rng.uniform(0.2, 2.0), rng.uniform(0.2, 2.0)
        height = min(b1, b2) / (1.5 * max(tan, mu_k) * rng.uniform(*room))
        out.append(("stay", th, mu_s, mu_k, (b1 / 2, height / 2, b2 / 2), rng.uniform(0, 2 * math.pi)))
    return out


def section_r():
    print("\nR. Friction at the limit as fix runs 2 to 4 had it (review 2, finding N1; review 3, findings M1 and M2; AT-08-01)")
    print("   HISTORY, kept so that every finding stays reproducible. Up to the lines on M1 and M2 this section runs the rule at")
    print("   the limit that MATH 9.1 had from fix run 2 to fix run 4 (rule 'run4': against the slip for a sliding point, the solved")
    print("   vector scaled for the others), and where it says so the rule before that. The user replaced that rule on 2026-12-04")
    print("   (D-022). The rule of MATH 9.1 as it is now is rule 'spec'; it is checked in section U, with AT-08-03, AT-08-04, scene 5")
    print("   and the dense sweep. MATH 9.3's sorting (kinetic only after two tick starts in a row above STATIC_FRICTION_SPEED) and")
    print("   AT-08-03's start (LINEAR_SLOP deep, 0.5 s of settling) are unchanged by fix run 5 and are what this section runs,")
    print("   except where a line says it is about the text before fix run 3.")
    g = 9.81
    # the review's rederivation: where the first rule points
    m, a = 20.0, 0.25
    k = point_k(m, (m * (2 * a) ** 2 / 6,) * 3, (0.0, 0.0, 0.0, 1.0), (a, -a, a))
    ex, ez = (1.0, 0.0, 0.0), (0.0, 0.0, 1.0)
    kt = ((dot(ex, mat_vec(k, ex)), dot(ex, mat_vec(k, ez))), (dot(ez, mat_vec(k, ex)), dot(ez, mat_vec(k, ez))))
    jt, _ = friction_limit("first", (0.0, 0.0), (1.0, 0.0), kt[0][0], kt[0][1], kt[1][1], 1e-6, True)
    skew = abs(math.degrees(math.atan2(jt[1], -jt[0])))
    print(f"  [arithmetic] cube corner (a, -a, a) on the ground: K_t m = [[{kt[0][0] * m:.3f}, {kt[0][1] * m:.3f}], [{kt[1][0] * m:.3f}, {kt[1][1] * m:.3f}]]")
    check("the review's numbers: a slip along +x gives a solved vector 20.56 degrees off -x; four corners give 0.9363 of mu N",
          abs(skew - 20.56) < 0.01 and abs(math.cos(math.radians(skew)) - 0.9363) < 1e-4,
          f"{skew:.2f} degrees, cos {math.cos(math.radians(skew)):.4f}, stops {100 * (1 / math.cos(math.radians(skew)) - 1):.2f}% late")

    # ---- the exact law for one point, against the two branches at the limit
    rng = random.Random(91)
    near, fixed, newton_off = 0.0, 0.0, 0.0
    cold = {2.0: [], 10.0: [], 100.0: []}
    for _ in range(1000):
        mass = rng.uniform(1.0, 10.0)
        hx = [rng.uniform(0.05, 1.0) for _ in range(3)]
        inertia = (mass / 3 * (hx[1] ** 2 + hx[2] ** 2), mass / 3 * (hx[0] ** 2 + hx[2] ** 2), mass / 3 * (hx[0] ** 2 + hx[1] ** 2))
        kp = point_k(mass, inertia, rand_quat(rng), mul(rand_unit(rng), rng.uniform(0.05, 1.0)))
        t1, t2 = tangent_basis(rand_unit(rng))
        k11, k12, k22 = dot(t1, mat_vec(kp, t1)), dot(t1, mat_vec(kp, t2)), dot(t2, mat_vec(kp, t2))
        ang = rng.uniform(0.0, 2 * math.pi)
        lim = rng.uniform(0.1, 10.0)

        def angle(p_, q_):
            return math.degrees(math.atan2(abs(p_[0] * q_[1] - p_[1] * q_[0]), p_[0] * q_[0] + p_[1] * q_[1]))
        # (a) just over the limit: the exact impulse points along j*
        js = ((1 + 1e-9) * lim * math.cos(ang), (1 + 1e-9) * lim * math.sin(ang))
        near = max(near, angle(exact_limit(k11, k12, k22, js, lim), js))
        for ratio in cold:
            js = (ratio * lim * math.cos(ang), ratio * lim * math.sin(ang))
            ex = exact_limit(k11, k12, k22, js, lim)
            newton_off = max(newton_off, angle(exact_limit(k11, k12, k22, js, lim, newton=8), ex))
            # (b) the stored impulse is the exact one: branch 2 returns it again
            left = (k11 * (ex[0] - js[0]) + k12 * (ex[1] - js[1]), k12 * (ex[0] - js[0]) + k22 * (ex[1] - js[1]))
            size = math.hypot(*left)
            fixed = max(fixed, math.hypot(-lim * left[0] / size - ex[0], -lim * left[1] / size - ex[1]) / lim)
            # (c) nothing stored: branch 2 applied 1, 2, 4 times
            j = (0.0, 0.0)
            off = []
            for n_ in range(1, 5):
                left = (k11 * (j[0] - js[0]) + k12 * (j[1] - js[1]), k12 * (j[0] - js[0]) + k22 * (j[1] - js[1]))
                size = math.hypot(*left)
                j = (-lim * left[0] / size, -lim * left[1] / size)
                if n_ in (1, 2, 4):
                    off.append(angle(j, ex))
            cold[ratio].append(off)
    print("  [model] the exact Coulomb law for one point at the limit (the impulse opposes the slip it leaves; bisection), 1000 random")
    print("          contact points of a box, against the two branches at the limit of MATH 9.1 of fix run 4:")
    check("just over the limit (|j*| = L (1 + 1e-9)) the exact impulse points along j*: branch 3 is where branch 2 ends",
          near < 1e-3, f"largest angle {near:.1e} degrees")
    check("with the exact impulse stored, branch 2 gives the exact impulse again (|j*| = 2, 10 and 100 times L)",
          fixed < 1e-9, f"largest change {fixed:.1e} of L")
    print("    nothing stored, then branch 2 applied to the same point 1, 2 and 4 times with nothing else changing. Angle to the exact")
    print("    direction, degrees: median / 9 cases in 10 below / worst of the 1000:")
    stats = {}
    for ratio, offs in cold.items():
        cols = []
        for i in range(3):
            col = sorted(o[i] for o in offs)
            cols.append((col[len(col) // 2], col[int(0.9 * len(col))], col[-1]))
        stats[ratio] = cols
        print(f"      |j*| = {ratio:>3g} L: after 1: {cols[0][0]:.3f} / {cols[0][1]:.2f} / {cols[0][2]:.1f};  after 2: {cols[1][0]:.4f} / {cols[1][1]:.3f} / {cols[1][2]:.1f};  "
              f"after 4: {cols[2][0]:.1e} / {cols[2][1]:.1e} / {cols[2][2]:.1f}")
    check("far over the limit (|j*| = 100 L) branch 2 closes on the exact direction: under 1 degree after 2 applications in every case",
          stats[100.0][1][2] < 1.0 and stats[100.0][2][2] < 0.1, f"worst {stats[100.0][1][2]:.2f} after 2, {stats[100.0][2][2]:.3f} after 4")
    check("KNOWN LIMIT of branch 2: a few times over the limit (|j*| = 2 L and 10 L) with a very uneven K_t it does not close",
          stats[2.0][2][2] > 10.0 and stats[10.0][2][2] > 10.0,
          f"worst case still {stats[2.0][2][2]:.0f} and {stats[10.0][2][2]:.0f} degrees off after 4; 9 cases in 10 below {stats[2.0][2][1]:.1e} and {stats[10.0][2][1]:.1e}")
    check("8 Newton steps give the exact direction (used for the option 'exact' below)", newton_off < 1e-6, f"largest angle to the bisection {newton_off:.1e} degrees")

    if FULL:
        section_r_boxes()
    else:
        not_run("R", "the history of the box runs with the rules of fix runs 2 to 4: N1 on AT-08-04 and on an incline, scene 5, O-1 at the corner "
                     "with every sorting rule, the start depth, the two readings of the normal row, and M1 (about 10 minutes)", 26)
    section_r_rest()


def section_r_boxes():
    """Section R, the slow part: boxes on the plane with the rules that MATH 9.1 had up to fix run 4. History. Run with --full."""
    g = 9.81
    # ---- AT-08-04
    print("  [model] AT-08-04: a box slides on flat ground until it stops. 3D box, four corner points, soft normal rows, the")
    print("          order of MATH 8.5, 60 Hz, 4 substeps; the 63 runs of review 2 (3 boxes, v0/mu (1, 0.9) (5, 0.5) (10, 0.1),")
    print("          0 to 90 degrees). Limits as AT-08-04 writes them: d within 1% + v0 h, drift under 0.5% of d.")
    rows = {"first": {}, "run4": {}, "exact": {}}
    res = {rule: at0804_runs(rule, rows[rule]) for rule in ("first", "run4", "exact")}
    for rule, label in (("first", "D-018 as first written (the solved vector scaled)"), ("run4", "MATH 9.1 of fix run 4 (against the slip)")):
        r = res[rule]
        print(f"    {label}:")
        for key in (((0.25, 0.25, 0.25), 5.0, 0), ((0.5, 0.1, 0.25), 5.0, 30), ((0.5, 0.1, 0.25), 5.0, 90)):
            along, ref, side = rows[rule][key]
            print(f"      half extents {key[0]}, 5 m/s, mu 0.5, {key[2]:2d} deg: d {along:.4f} m ({100 * (along / ref - 1):+.2f}%), "
                  f"sideways {1000 * side:+.1f} mm ({100 * abs(side) / along:.2f}% of d)")
        print(f"      fail in {r[1]} of {r[0]} with h = the substep (how ACCEPTANCE section 1 defines h); in {r[2]} of {r[0]} with v0 times the")
        print(f"      tick (how the review's script took it); largest distance error / tolerance {r[3]:.2f} and {r[4]:.2f}; "
              f"largest drift / (0.5% of d) {r[5]:.2f}")
    print("      (the review's own script, run unchanged in this run, prints 53 of 63, 16.58 and 59.41 for the first rule. This model")
    print("       is a second implementation. The run that differs is the cube at 1 m/s, mu 0.9, 90 degrees: it slides along a face")
    print("       axis, where the first rule's sideways push cancels by symmetry and what is left depends on rounding.)")
    check("N1 reproduced in this script's own model: the first rule fails AT-08-04 in most of the 63 runs, by the review's amounts",
          res["first"][0] == 63 and res["first"][2] >= 50 and abs(res["first"][4] - 16.58) < 0.02 and abs(res["first"][5] - 59.41) < 0.05,
          f"{res['first'][2]} of 63 (review: 53); largest error / tolerance {res['first'][4]:.2f} (review: 16.58); drift {res['first'][5]:.2f} (review: 59.41)")
    check("the rule of MATH 9.1 of fix run 4 passes all 63 with AT-08-04's limits unchanged, under either reading of h",
          res["run4"][1] == 0 and res["run4"][2] == 0,
          f"{63 - res['run4'][1]} of 63; largest error / tolerance {res['run4'][3]:.2f} (h = substep), {res['run4'][4]:.2f} (tick); drift {res['run4'][5]:.2f}")
    before93 = at0804_runs("run4", sorting="tick")
    check("AT-08-04 checked again after fix run 3: the 63 runs pass with MATH 9.3 as changed, as they did with 9.3 as review 2 read it",
          res["run4"][1] == 0 and before93[1] == 0 and before93[2] == 0,
          f"largest error / tolerance {res['run4'][3]:.2f} with 9.3 of fix run 3 and {before93[3]:.2f} before it; largest drift / (0.5% of d) {res['run4'][5]:.2f} and {before93[5]:.2f}")
    r = res["exact"]
    print(f"    the review's option (b) as fix runs 2 to 4 modelled it, when it was not taken (the exact one-point law at every point over the limit; 8 Newton steps with an early exit):")
    print(f"      fail in {r[1]} of 63; largest distance error / tolerance {r[3]:.2f}; largest drift / (0.5% of d) {r[5]:.2f}")
    check("the review's option (b), as modelled then, passes the same 63 runs (it was not taken then for another reason: D-018 before fix run 5)", r[1] == 0 and r[2] == 0)

    # ---- AT-08-03
    cases = incline_cases(random.Random(803), 80)
    n_stay, n_slide = sum(c[0] == "stay" for c in cases), sum(c[0] == "slide" for c in cases)
    print(f"  [model] AT-08-03: the same box at rest on an incline, {len(cases)} random cases in the test's ranges ({n_stay} must stay,")
    print("          {0} must slide; 60 Hz; the box starts LINEAR_SLOP deep, where the normal rows begin to push; the first 0.5 s".format(n_slide))
    print("          are settling). Stay: moves less than 1 mm in the settling and less than 1 mm in the 5 s after it. Slide: a within")
    print("          2%, from 0.5 s to 2 s.")
    out = {}
    for rule in ("first", "control", "run4", "speed", "exact"):
        runs = [incline_run(c, rule) for c in cases if c[0] == "stay"]
        stay, settling = [r[0] for r in runs], [r[1] for r in runs]
        slide = [incline_run(c, rule) for c in cases if c[0] == "slide"]
        out[rule] = (stay, slide, settling)
        label = {"first": "D-018 as first written", "control": "against any slip, however small", "run4": "MATH 9.1 of fix run 4",
                 "speed": "variant: slides whenever |s| > STATIC_FRICTION_SPEED", "exact": "the review's option (b), not taken then"}[rule]
        print(f"    {label}: stay: {sum(a >= 1e-3 or d >= 1e-3 for a, d in zip(stay, settling))} of {n_stay} move 1 mm or more (largest {max(settling) * 1000:.3f} mm in the settling, "
              f"{max(stay) * 1000:.3f} mm in the 5 s after it); "
              f"slide: {sum(abs(e) > 0.02 for e, _ in slide)} of {n_slide} outside 2% (largest {100 * max(abs(e) for e, _ in slide):.3f}%), "
              f"sideways up to {100 * max(sd for _, sd in slide):.2f}% of the path")
    check("N1 on an incline: the first rule gives the wrong sliding acceleration (the review inferred this; here it is modelled)",
          sum(abs(e) > 0.02 for e, _ in out["first"][1]) > n_slide // 4,
          f"{sum(abs(e) > 0.02 for e, _ in out['first'][1])} of {n_slide} slide cases outside AT-08-03's 2%")
    check("a rule that opposes ANY slip, however small, loses static friction: boxes that must stay slide away",
          sum(d >= 1e-3 for d in out["control"][0]) > n_stay // 4,
          f"{sum(d >= 1e-3 for d in out['control'][0])} of {n_stay} stay cases still move after the settling (the review ran its control rule on flat ground only)")
    check("MATH 9.1 of fix run 4: every one of these stay cases stays and every slide case has the right acceleration",
          all(d < 1e-3 for d in out["run4"][0] + out["run4"][2]) and all(abs(e) <= 0.02 for e, _ in out["run4"][1]))
    check("a point that does not slide gets the same impulse as before: these stay cases move exactly as with the first rule",
          max(abs(p - q_) for p, q_ in zip(out["run4"][0] + out["run4"][2], out["first"][0] + out["first"][2])) < 1e-12)
    old_stay = [incline_run(c, "run4", sorting="tick", settle=0.0, along=True)[0] for c in cases if c[0] == "stay"]
    old_slide = [incline_run(c, "run4", sorting="tick") for c in cases if c[0] == "slide"]
    check("AT-08-03 checked again after fix run 3: these 80 cases passed with 9.3 and the test as review 2 read them, and pass with both as fix run 3 left them",
          all(d < 1e-3 for d in old_stay) and all(abs(e) <= 0.02 for e, _ in old_slide),
          f"stay: largest move {max(old_stay) * 1000:.3f} mm along the incline in 5 s from the placing then; {max(out['run4'][2]) * 1000:.3f} mm in the settling and "
          f"{max(out['run4'][0]) * 1000:.3f} mm in the 5 s after it after fix run 3. Slide: largest error {100 * max(abs(e) for e, _ in old_slide):.4f}% then, "
          f"{100 * max(abs(e) for e, _ in out['run4'][1]):.4f}% after fix run 3")

    # ---- MATH 8.7 scene 5
    scene5 = incline_cases(random.Random(5), 50)
    s5 = {}
    for rule in ("first", "run4", "speed", "exact"):
        s5[rule] = ([i for i, c in enumerate(scene5) if c[0] == "stay" and max(incline_run(c, rule)) >= 1e-3],
                    [i for i, c in enumerate(scene5) if c[0] == "slide" and abs(incline_run(c, rule)[0]) >= 0.02])
    n5 = sum(c[0] == "stay" for c in scene5)
    print(f"  [model] MATH 8.7 scene 5 (50 cases in AT-08-03's ranges: {n5} stay, {50 - n5} slide; the start and the settling of AT-08-03).")
    print("          Hurdle: creep under 1 mm and acceleration error under 2% in every case.")
    for rule, label in (("first", "D-018 as first written"), ("run4", "MATH 9.1 of fix run 4"), ("speed", "variant: slides whenever |s| > STATIC_FRICTION_SPEED"),
                        ("exact", "the review's option (b), not taken then")):
        print(f"    {label}: outside the hurdle in {len(s5[rule][1])} slide cases and {len(s5[rule][0])} stay cases")
    check("scene 5, sliding half of the hurdle: failed with the first rule, cleared with MATH 9.1 of fix run 4",
          len(s5["first"][1]) > 0 and len(s5["run4"][1]) == 0, f"{len(s5['first'][1])} slide cases outside before, 0 with the rule of fix run 4")
    s5_old = [i for i, c in enumerate(scene5) if c[0] == "stay" and incline_run(c, "run4", sorting="tick", settle=0.0, along=True)[0] >= 1e-3]
    check("scene 5, resting half of the hurdle: NOT cleared in this model with MATH 9.1 of fix run 4; the same case fails with the first rule (O-1 below)",
          s5["run4"][0] == s5["first"][0] and len(s5["run4"][0]) > 0,
          f"{len(s5['run4'][0])} of {n5} stay cases slides away; the variant and option (b) hold it")
    check("scene 5 checked again after fix run 3: the change to 9.3 and the settling do not clear the resting half (the same case as before them)",
          s5["run4"][0] == s5_old and len(s5["exact"][0]) == 0, f"case {s5_old} before, {s5['run4'][0]} after fix run 3; with option (b): {len(s5['exact'][0])} of {n5}")

    # ---- O-1: the box that should stay, on the corner of the stay range
    print("  [model] O-1 (found in fix run 2). Fix run 3 changed AT-08-03 and MATH 9.3 for it. It is NOT closed: see the checks.")
    for i in s5["run4"][0]:
        _, th, mu_s, mu_k, half, yaw = scene5[i]
        print(f"    the scene 5 case above: slope {math.degrees(th):.1f} deg, tan = {math.tan(th) / mu_s:.2f} mu_s, mu_k = {mu_k / mu_s:.2f} mu_s "
              f"= {mu_k / math.tan(th):.2f} tan, half extents ({half[0]:.3f}, {half[1]:.3f}, {half[2]:.3f})")
    edge = incline_cases(random.Random(7), 60, edge=True)
    moved = {rule: [incline_run(c, rule, sorting="tick", settle=0.0, along=True)[0] for c in edge] for rule in ("first", "run4", "speed", "exact")}
    slid = {rule: [i for i, d in enumerate(moved[rule]) if d >= 1e-3] for rule in moved}
    first_tick = []
    for c in edge:
        _, th, mu_s, mu_k, half, yaw = c
        trace = []
        contact_run(half, mu_s, mu_k, (0.0, 0.0, 0.0), (g * math.sin(th) * math.cos(yaw), -g * math.cos(th), g * math.sin(th) * math.sin(yaw)),
                    "run4", 1, trace=trace)
        _, v1, w1 = trace[0]
        first_tick.append(max(math.hypot(v1[0] + w1[1] * rz - w1[2] * (-half[1]), v1[2] + w1[0] * (-half[1]) - w1[1] * rx)
                              for rx in (-half[0], half[0]) for rz in (-half[2], half[2])))
    print("    the corner of the stay range, tan = 0.9 mu_s with mu_k = 0.5 mu_s and base/height = 1.5 tan; 60 boxes, 60 Hz.")
    print("    BEFORE fix run 3 (MATH 9.3 sorts a point by its slip at the start of this tick alone; the 5 s start at the placing):")
    print(f"      {len(slid['run4'])} of 60 slide away with MATH 9.1 of fix run 4, {len(slid['first'])} of 60 with the first rule"
          f"{' (the same boxes)' if slid['run4'] == slid['first'] else ' (NOT the same boxes)'}")
    print(f"      {len(slid['speed'])} of 60 with the variant that looks at |s| only, {len(slid['exact'])} of 60 with the review's option (b).")
    print(f"      after the FIRST tick, with nothing stored yet, a corner slips at up to {1000 * max(first_tick):.1f} mm/s; above "
          f"{1000 * STATIC_FRICTION_SPEED:.0f} mm/s (STATIC_FRICTION_SPEED) in {sum(sp > STATIC_FRICTION_SPEED for sp in first_tick)} of 60.")
    check("O-1 reproduced: at the corner of AT-08-03's stay range the modelled box slides away, the same boxes with either rule",
          len(slid["run4"]) > 0 and slid["run4"] == slid["first"], f"{len(slid['run4'])} of 60")
    labels = {"run4": "MATH 9.1 of fix run 4", "first": "the first rule", "speed": "the variant that looks at |s| only",
              "exact": "the review's option (b), not adopted then", "rest": "option (b) for the points that are not sliding only, not adopted then"}
    now = {rule: stay_count(edge, rule, "two") for rule in labels}
    print("    AFTER fix run 3 (MATH 9.3: kinetic only after two tick starts in a row above the speed; AT-08-03: the first 0.5 s are settling).")
    print("    Boxes that fail the stay rule (1 mm or more in the settling, or in the 5 s after it):")
    for rule, label in labels.items():
        r = now[rule]
        print(f"      {label}: {r[5]} of 60. In the settling: {r[2]} (largest {1000 * r[3]:.3f} mm); in the 5 s after it: {r[0]} "
              f"(largest {1000 * r[1]:.3f} mm); a point was sorted kinetic in {r[4]} boxes")
    check("O-1 after fix run 3: the change to 9.3 lowers the count and does NOT reach 0 with MATH 9.1 of fix run 4",
          0 < now["run4"][5] < len(slid["run4"]) and now["run4"][0] > 0,
          f"{now['run4'][5]} of 60 fail, and {now['run4'][0]} of them slide away for good; {len(slid['run4'])} before")
    sweep = {n_: stay_count(edge, "run4", n_) for n_ in (3, 4, 10, "never")}
    print("    waiting for more than two tick starts in a row (a counter and a new number; NOT in MATH 9.3), with MATH 9.1 of fix run 4 unchanged:")
    print("      boxes that fail (of them: still moving after the settling): "
          + "; ".join(f"{n_} in a row: {sweep[n_][5]} ({sweep[n_][0]})" for n_ in (3, 4, 10))
          + f"; no point ever kinetic: {sweep['never'][5]} ({sweep['never'][0]}), of 60")
    check("no sorting rule can reach 0 with MATH 9.1 of fix run 4: with NO point ever sorted kinetic, boxes still slide away on static friction alone",
          sweep["never"][0] > 0 and sweep["never"][4] == 0,
          f"{sweep['never'][0]} of 60, the farthest {sweep['never'][1]:.2f} m in 5 s: branch 3 of MATH 9.1 of fix run 4 does not hold them")
    seeds = {7: edge}
    for sd in (11, 12, 13):
        seeds[sd] = incline_cases(random.Random(sd), 60, edge=True)
    tot = {}
    for rule, srt, hz in (("run4", "two", 60), ("run4", "two", 120), ("exact", "two", 60), ("exact", "two", 120), ("exact", 3, 60)):
        per = [now[rule] if (sd, srt, hz) == (7, "two", 60) else stay_count(cs, rule, srt, hz=hz) for sd, cs in seeds.items()]
        tot[(rule, srt, hz)] = (sum(r[0] for r in per), [r[5] for r in per], max(r[1] for r in per), sum(r[2] for r in per), max(r[3] for r in per),
                                sum(r[5] for r in per))
    print("    four sets of 60 corner boxes (seeds 7, 11, 12, 13), 9.3 and AT-08-03 as fix run 3 left them. Boxes that fail the stay rule, per set and")
    print("    in all; of them, boxes that still move 1 mm or more in the 5 s after the settling (they slide away); the largest move in the settling:")
    for key, label in ((("run4", "two", 60), "MATH 9.1 of fix run 4, 60 Hz"), (("run4", "two", 120), "MATH 9.1 of fix run 4, 120 Hz"), (("exact", "two", 60), "option (b), 60 Hz"),
                       (("exact", "two", 120), "option (b), 120 Hz"), (("exact", 3, 60), "option (b), 60 Hz, three tick starts in a row (not in 9.3)")):
        t = tot[key]
        print(f"      {label}: {' + '.join(str(x) for x in t[1])} = {t[5]} of 240; {t[0]} slide away; {1000 * t[4]:.3f} mm")
    check("O-1 with MATH 9.1 of fix run 4 on four sets of corner boxes: not 0 at 60 Hz and not 0 at 120 Hz",
          tot[("run4", "two", 60)][0] > 0 and tot[("run4", "two", 120)][0] > 0,
          f"{tot[('run4', 'two', 60)][5]} of 240 fail at 60 Hz ({tot[('run4', 'two', 60)][0]} slide away), {tot[('run4', 'two', 120)][5]} of 240 at 120 Hz ({tot[('run4', 'two', 120)][0]})")
    check("option (b), not adopted then, with the same 9.3 and the same settling: fewer boxes fail, and at 60 Hz it does not reach 0 either",
          0 < tot[("exact", "two", 60)][0] and tot[("exact", "two", 60)][5] < tot[("run4", "two", 60)][5],
          f"{tot[('exact', 'two', 60)][5]} of 240 fail at 60 Hz ({tot[('exact', 'two', 60)][0]} slide away), against {tot[('run4', 'two', 60)][5]} of 240")
    check("option (b) reaches 0 of 240 at 120 Hz; at 60 Hz, if a point had to be above the speed at three tick starts in a row, no box slides away",
          tot[("exact", "two", 120)][5] == 0 and tot[("exact", 3, 60)][0] == 0,
          f"with three in a row {tot[('exact', 3, 60)][5]} of 240 still fail: they move up to {1000 * tot[('exact', 3, 60)][4]:.3f} mm in the settling, "
          f"then at most {1000 * tot[('exact', 3, 60)][2]:.3f} mm in 5 s")
    load = {rule: [stay_count(cs, rule, "two", loaded=True) for cs in seeds.values()] for rule in ("run4", "exact")}
    print("    a start that AT-08-03 does NOT use: the box first rests 0.5 s under gravity along the incline's normal, so its contact is loaded and")
    print("    stored when the slope starts to pull (the settling and the 5 s are counted from that moment). Boxes that fail the stay rule:")
    for rule, label in (("run4", "MATH 9.1 of fix run 4"), ("exact", "option (b)")):
        print(f"      {label}: {sum(r[5] for r in load[rule])} of 240; {sum(r[0] for r in load[rule])} slide away; largest move in the settling "
              f"{1000 * max(r[3] for r in load[rule]):.3f} mm")
    check("with the contact loaded first, option (b) holds all 240 from the moment the slope pulls, and MATH 9.1 of fix run 4 still loses boxes",
          sum(r[5] for r in load["exact"]) == 0 and sum(r[0] for r in load["run4"]) > 0,
          f"{sum(r[5] for r in load['run4'])} of 240 fail with MATH 9.1 of fix run 4: the cold start is not the whole cause")
    # ---- why the start depth has to be stated
    stay_cases = [c for c in cases if c[0] == "stay"]
    low = [c for c in stay_cases if c[3] < math.tan(c[1])]
    touch_old = [incline_run(c, "run4", start_depth=0.0, sorting="tick", settle=0.0, along=True)[0] for c in stay_cases]
    print(f"    why AT-08-03 must say how deep the box starts. The {n_stay} stay cases above again. Before fix run 3, placed TOUCHING (gap 0):")
    print(f"      {sum(d >= 1e-3 for d in touch_old)} of {n_stay} move 1 mm or more along the incline in 5 s, among them "
          f"{sum(d >= 1e-3 for c, d in zip(stay_cases, touch_old) if c[3] < math.tan(c[1]))} of the {len(low)} that have mu_k < tan(theta).")
    print("    Now (9.3 as changed; the settling), for four start depths: boxes that fail the stay rule / boxes that slide away for good / the")
    print("    largest move in the settling / boxes that move 1 mm or more ALONG the incline (this last count is new in fix run 5: the others are")
    print("    in three dimensions, so sinking counts). First with the normal row as this model has it, then with MATH 8.4 word for word (see below):")
    depths, scan, slides = depth_scan(stay_cases, "run4")
    for depth, name in depths:
        a_, b_ = scan[(depth, "shifted")], scan[(depth, "math84")]
        print(f"      {name}: {a_[5]} of {n_stay} / {a_[0]} / {1000 * a_[3]:.2f} mm / {slides[(depth, 'shifted')]};   "
              f"word for word: {b_[5]} of {n_stay} / {b_[0]} / {1000 * b_[3]:.2f} mm / {slides[(depth, 'math84')]}")
    off_depth = [(depth, row) for depth, _ in depths[1:] for row in ("shifted", "math84")]
    check("O-1, second part: a box placed LINEAR_SLOP deep stays; placed touching, 1 mm deep or 1 mm above, every stay case moves 1 mm or more, counted in three dimensions",
          all(scan[(R_SLOP, row)][5] == 0 for row in ("shifted", "math84")) and all(scan[key][5] == n_stay for key in off_depth),
          f"it sinks to its rest depth, which alone is 1 mm or more; the largest move in the settling is {1000 * max(scan[key][3] for key in off_depth):.0f} mm; "
          f"up to {max(scan[key][0] for key in off_depth)} of {n_stay} never stop")
    # Review 3, finding m4 (fix run 5). The detail of the check above read "it sinks to its rest depth and slides while it does", and
    # ACCEPTANCE.md said the same of every box. Nothing tested the sliding: the count is in three dimensions. Measured along the
    # incline, some boxes slide and some only sink. The claim is corrected here and in AT-08-03's Setup.
    check("O-1, second part, corrected in fix run 5: NOT every such box slides. Along the incline some of them move 1 mm or more, never all of them; "
          "placed LINEAR_SLOP deep none does",
          all(slides[(R_SLOP, row)] == 0 for row in ("shifted", "math84")) and 0 < max(slides[key] for key in off_depth) < n_stay,
          "1 mm or more along the incline: " + "; ".join(f"{name}: {slides[(depth, 'shifted')]} and {slides[(depth, 'math84')]} of {n_stay}" for depth, name in depths[1:]))

    # ---- cross-check: the normal row inside the slop band (found in fix run 3)
    print("  [model] cross-check, found in fix run 3. This box model, like review 2's script, uses the rigid speculative row while")
    print("          s + LINEAR_SLOP > 0: a point may close freely until it is LINEAR_SLOP deep. MATH 8.4 says: rigid while s > 0, and the soft row")
    print("          for s <= 0. The two differ only for a point between touching and LINEAR_SLOP deep. The main results again, word for word:")
    lit_flat, lit_first = at0804_runs("run4", row="math84"), at0804_runs("first", row="math84")
    lit_slide = [incline_run(c, "run4", row="math84") for c in cases if c[0] == "slide"]
    lit_s5 = stay_count([c for c in scene5 if c[0] == "stay"], "run4", "two", row="math84")
    lit_before = sum(incline_run(c, "run4", sorting="tick", settle=0.0, row="math84", along=True)[0] >= 1e-3 for c in edge)
    lit_now, lit_never, lit_exact = (stay_count(edge, rule, srt, row="math84") for rule, srt in (("run4", "two"), ("run4", "never"), ("exact", "two")))
    print(f"    AT-08-04: fail in {lit_flat[1]} of 63 with MATH 9.1 of fix run 4 (largest error / tolerance {lit_flat[3]:.2f}, drift {lit_flat[5]:.2f}); in {lit_first[1]} of 63 with the first rule")
    print(f"    AT-08-03 in range: {scan[(R_SLOP, 'math84')][5]} of {n_stay} stay cases fail; {sum(abs(e) > 0.02 for e, _ in lit_slide)} of {n_slide} slide cases outside 2%; "
          f"scene 5: {lit_s5[5]} of {n5} stay cases fail")
    print(f"    the 60 corner boxes: {lit_before} slide away before fix run 3; after it {lit_now[5]} fail ({lit_now[0]} slide away); with no point ever kinetic "
          f"{lit_never[5]} fail ({lit_never[0]} slide away); with option (b) {lit_exact[5]} fail ({lit_exact[0]} slide away)")
    check("the results of this section do not depend on that reading: AT-08-04, the stay and slide cases in range, and scene 5 come out the same",
          lit_flat[1] == 0 and lit_flat[2] == 0 and lit_first[1] > 50 and scan[(R_SLOP, "math84")][5] == 0
          and all(abs(e) <= 0.02 for e, _ in lit_slide) and lit_s5[5] == len(s5["run4"][0]))
    check("O-1 does not depend on it either: corner boxes slide away before fix run 3, fewer after it, some with no point ever kinetic",
          lit_before > 0 and 0 < lit_now[0] <= lit_now[5] < lit_before and lit_never[0] > 0 and lit_never[4] == 0 and lit_exact[5] < lit_now[5],
          f"{lit_before} of 60, then {lit_now[5]}; never kinetic: {lit_never[0]} slide away (this model: {len(slid['run4'])}, {now['run4'][5]}, {sweep['never'][0]})")

    # ---- review 3, findings M1 and M2 (fix run 5): reproduced first, on the rule as fix run 4 left it
    print("  [model] review 3, finding M1, reproduced on MATH 9.1 to 9.3 as fix run 4 left them (rule 'run4'), before any change:")
    c44 = scene5[44]
    tan44 = math.tan(c44[1])
    room44 = 2 * min(c44[4][0], c44[4][2]) / (2 * c44[4][1]) / (1.5 * max(tan44, c44[3]))
    run44 = {hz: incline_run(c44, "run4", hz=hz) for hz in (60, 120)}
    print(f"    scene 5, case [44]: slope {math.degrees(c44[1]):.4f} deg; tan / mu_s = {tan44 / c44[2]:.6f} (stay range: up to 0.9); mu_k / mu_s = {c44[3] / c44[2]:.6f} "
          f"(range 0.5 to 1); base over height = {room44:.4f} times 1.5 max(tan, mu_k) (range: at least 1)")
    for hz in (60, 120):
        print(f"      {hz:3d} Hz: moves {1000 * run44[hz][1]:.3f} mm in the settling and {1000 * run44[hz][0]:.3f} mm in the 5 s after it")
    check("M1 reproduced: scene 5's case [44] is a stay case inside every range of AT-08-03, not at the corner, and it slides away at 60 and at 120 Hz",
          c44[0] == "stay" and 0.85 < tan44 / c44[2] < 0.9 and 0.5 < c44[3] / c44[2] < 1.0 and room44 > 1.0
          and all(abs(1000 * run44[hz][1] - d_) < 0.001 and abs(1000 * run44[hz][0] - a_) < 0.001 for hz, d_, a_ in ((60, 15.479, 4864.203), (120, 27.847, 5045.323))),
          "the review's numbers: 15.479 mm and 4864.203 mm at 60 Hz, 27.847 mm and 5045.323 mm at 120 Hz")
    bands = {(lo, hi): incline_band(random.Random(int(lo * 1000)), 40, lo, hi) for lo, hi in ((0.85, 0.9), (0.8, 0.85), (0.2, 0.8))}
    m1 = {(key, hz): [incline_run(c, "run4", hz=hz) for c in bands[key]] for key, hz in (((0.85, 0.9), 60), ((0.85, 0.9), 120), ((0.8, 0.85), 60), ((0.2, 0.8), 60))}
    fail = {k: [i for i, r_ in enumerate(v_) if max(r_) >= 1e-3] for k, v_ in m1.items()}
    for (key, hz), idx in fail.items():
        print(f"    tan / mu_s in [{key[0]}, {key[1]}), {hz} Hz: {len(idx)} of 40 stay cases fail the stay rule"
              + ("".join(f"; tan/mu_s {math.tan(bands[key][i][1]) / bands[key][i][2]:.3f} mu_k/mu_s {bands[key][i][3] / bands[key][i][2]:.2f} moved {1000 * max(m1[(key, hz)][i]):.1f} mm"
                         for i in idx) if hz == 60 else ""))
    kin_of = [bands[(0.85, 0.9)][i][3] / bands[(0.85, 0.9)][i][2] for i in fail[((0.85, 0.9), 60)]]
    check("M1 reproduced: 6 of 40 stay cases with tan / mu_s in [0.85, 0.9) fail at 60 Hz and 6 of 40 at 120 Hz; none fails in the two bands below",
          [len(fail[k]) for k in (((0.85, 0.9), 60), ((0.85, 0.9), 120), ((0.8, 0.85), 60), ((0.2, 0.8), 60))] == [6, 6, 0, 0]
          and abs(1000 * max(m1[((0.85, 0.9), 60)][fail[((0.85, 0.9), 60)][0]]) - 12452.5) < 0.1,
          f"the failing cases have mu_k from {min(kin_of):.2f} to {max(kin_of):.2f} of mu_s: none is near the corner value 0.5")
    in_band = [sum(math.tan(c[1]) / c[2] >= 0.85 for c in cs if c[0] == "stay") for cs in (cases, scene5)]
    check("M1, why '0 of 43' said little: of the 43 random stay cases only 1 has tan / mu_s at or above 0.85, and of scene 5's 23 only 3",
          in_band == [1, 3], f"{in_band[0]} of {n_stay} and {in_band[1]} of {n5}; the largest tan / mu_s among the 43 is {max(math.tan(c[1]) / c[2] for c in cases if c[0] == 'stay'):.4f}")


def section_r_rest():
    """Section R, the end: M2 on the rule of fix run 4, and AT-08-01's sphere with the rule as it is. Always run."""
    g = 9.81
    # M2: branch 3 (the limit along the solved vector) against the exact one-point law. The review's sample, drawn as its
    # script draws it (appendix B of the review: Random(3); 2,000 box points; the limit between 1.0001 and 100 times under |j*|).
    rng = random.Random(3)
    bins = {(1.1, 2.0): [], (2.0, 10.0): [], (10.0, 100.0): []}
    for _ in range(2000):
        mass = rng.uniform(0.1, 100.0)
        ext = [rng.uniform(0.05, 2.0) for _ in range(3)]
        inertia = (mass / 12 * (ext[1] ** 2 + ext[2] ** 2), mass / 12 * (ext[0] ** 2 + ext[2] ** 2), mass / 12 * (ext[0] ** 2 + ext[1] ** 2))
        arm_ = tuple(rng.uniform(-0.5, 0.5) * e for e in ext)
        nrm = unit(tuple(rng.gauss(0, 1) for _ in range(3)))
        kp = point_k(mass, inertia, (0.0, 0.0, 0.0, 1.0), arm_)
        t1, t2 = tangent_basis(nrm)
        k11, k12, k22 = dot(t1, mat_vec(kp, t1)), dot(t1, mat_vec(kp, t2)), dot(t2, mat_vec(kp, t2))
        js = (rng.gauss(0, 1), rng.gauss(0, 1))
        size = math.hypot(*js)
        lim = size / rng.uniform(1.0001, 100.0)
        ex = exact_limit(k11, k12, k22, js, lim)
        off = math.degrees(math.atan2(abs(js[0] * ex[1] - js[1] * ex[0]), js[0] * ex[0] + js[1] * ex[1]))
        for (lo, hi), rows_ in bins.items():
            if lo < size / lim <= hi:
                rows_.append(off)
    print("  [model] review 3, finding M2: branch 3 of MATH 9.1 as fix run 4 left it (the limit along the solved vector j*) against the exact")
    print("          law for one point (bisection); the review's 2,000 random box points, by how far |j*| is over the limit L:")
    for (lo, hi), rows_ in bins.items():
        rows_.sort()
        print(f"    |j*| / L in ({lo}, {hi}]: {len(rows_)} points, median {rows_[len(rows_) // 2]:.2f} degrees off, largest {rows_[-1]:.2f}")
    check("M2 reproduced: branch 3 is NOT where the exact law ends. For a box point it is off by up to 11 degrees at |j*| under 2 L and by up to 38 further over",
          [len(bins[k]) for k in bins] == [30, 167, 1801] and abs(bins[(1.1, 2.0)][-1] - 10.98) < 0.01 and abs(bins[(2.0, 10.0)][-1] - 31.69) < 0.01
          and abs(bins[(10.0, 100.0)][-1] - 37.69) < 0.01,
          "the review's numbers: 30 points up to 10.98 degrees, 167 up to 31.69, 1801 up to 37.69. MATH 9.1 said 'branch 3 is where branch 2 ends'; "
          "that holds only at |j*| = L or where K_t is a multiple of the identity")

    # ---- AT-08-01: one point that slides, then sticks
    print("    From here to the end of R the rule is 'spec', MATH 9.1 AS IT IS NOW (fix run 5): AT-08-01's sphere has one contact point")
    print("    whose K_t is a multiple of the identity, where the two rules give the same impulse (section U, kappa 1).")

    def sphere_roll(v0, mu, rad, ang, hz=60):
        """Returns (analytic time and distance at which rolling starts, the time and the distance from the start at the end
        of the first tick in which the slip is gone, the speed at the end of the run)."""
        t_ref, d_ref = 2 * v0 / (7 * mu * g), 12 * v0 * v0 / (49 * mu * g)
        trace = []
        contact_run(None, mu, mu, (v0 * math.cos(ang), 0.0, v0 * math.sin(ang)), (0.0, -g, 0.0), "spec", int(hz * t_ref * 1.5) + 30, hz=hz, radius=rad, trace=trace)
        t_roll = d_roll = None
        for i, (xx, vv, ww) in enumerate(trace):
            if t_roll is None and math.hypot(vv[0] + ww[2] * rad, vv[2] - ww[0] * rad) <= 1e-6 * v0:      # slip = v + w x (0, -r, 0)
                t_roll, d_roll = (i + 1) / hz, math.hypot(xx[0], xx[2])
        return t_ref, d_ref, t_roll, d_roll, math.hypot(trace[-1][1][0], trace[-1][1][2])

    worst_v = worst_t = worst_path = 0.0
    worst_d, worst_d_case = 0.0, None
    rng = random.Random(801)
    for _ in range(12):
        v0, mu, rad, ang = rng.uniform(1, 10), rng.uniform(0.1, 0.9), rng.uniform(0.05, 0.5), rng.uniform(0, 2 * math.pi)
        t_ref, d_ref, t_roll, d_roll, speed = sphere_roll(v0, mu, rad, ang)
        worst_v = max(worst_v, abs(speed - 5 * v0 / 7) / (0.01 * 5 * v0 / 7 + mu * g / 240))
        worst_t = max(worst_t, abs(t_roll - t_ref) * 60)
        # the place, compared with the analytic path at the tick where the model saw the slip end
        worst_path = max(worst_path, abs(d_roll - (d_ref + (5 * v0 / 7) * (t_roll - t_ref))) / d_ref)
        if abs(d_roll - d_ref) / d_ref > worst_d:
            worst_d, worst_d_case = abs(d_roll - d_ref) / d_ref, (v0, mu)
    print("  [model] AT-08-01: a sliding sphere starts to roll (one point: at the limit, then inside it), 12 random cases, MATH 9.1 now")
    check("the sphere ends at 5 v0/7 within AT-08-01's 1% + mu g h, the slip ends within its 2 ticks, and the place fits the analytic path within 2%",
          worst_v <= 1.0 and worst_t <= 2.0 and worst_path <= 0.02,
          f"speed error / tolerance {worst_v:.2f}; time off by at most {worst_t:.2f} ticks; place against the path at that tick {100 * worst_path:.2f}%")
    one_tick = lambda v0_, mu_: (5 * v0_ / 7 / 60) / (12 * v0_ * v0_ / (49 * mu_ * g))
    print("    O-2 (found in fix run 2; fixed in fix run 3). Before: AT-08-01 asked for `d` within 2% with no term for the tick. The slip ends at a")
    print(f"      tick boundary, up to one tick after the analytic time, and the sphere rolls on meanwhile: here d is off by up to "
          f"{100 * worst_d:.1f}% (v0 {worst_d_case[0]:.2f}, mu {worst_d_case[1]:.2f}).")
    print(f"      One tick of rolling is {100 * one_tick(1.0, 0.9):.0f}% of d at v0 1, mu 0.9, and {100 * one_tick(10.0, 0.1):.2f}% at v0 10, mu 0.1; "
          f"it is under 2% only where mu / v0 is under {0.02 / one_tick(1.0, 1.0):.3f} s/m.")
    check("O-2 reproduced: a correct sphere misses AT-08-01's 2% on d in part of the test's range", worst_d > 0.02, f"{100 * worst_d:.1f}%")
    rng = random.Random(802)
    spheres = [(v0, mu, rad, 0.3) for v0 in (1.0, 10.0) for mu in (0.1, 0.9) for rad in (0.05, 0.5)]              # the corners of the ranges
    spheres += [(rng.uniform(1, 10), rng.uniform(0.1, 0.9), rng.uniform(0.05, 0.5), rng.uniform(0, 2 * math.pi)) for _ in range(300)]
    outside, worst_plain, late, far, near, lag = {}, {}, [], 0.0, 0.0, 0.0
    lag_lo = float("inf")  # review 3, finding m4 (fix run 5): the smallest lag too, so that 'not ahead of it' is tested
    near4 = 0.0             # fix run 4: the near side against d - 2% - v0 h / 7
    for hz in (60, 120):
        outside[hz], worst_plain[hz] = 0, 0.0
        for v0, mu, rad, ang in spheres:
            t_ref, d_ref, t_roll, d_roll, _ = sphere_roll(v0, mu, rad, ang, hz)
            err = d_roll - d_ref
            outside[hz] += abs(err) > 0.02 * d_ref
            worst_plain[hz] = max(worst_plain[hz], abs(err) / d_ref)
            late.append((t_roll - t_ref) * hz)
            far = max(far, err / (0.02 * d_ref + 5 * v0 / 7 / hz))
            near = max(near, -err / (0.02 * d_ref))
            near4 = max(near4, -err / (0.02 * d_ref + v0 / (4 * hz) / 7))
            behind = (d_ref + (5 * v0 / 7) * (t_roll - t_ref) - d_roll) / (v0 / (4 * hz) / 7)
            lag, lag_lo = max(lag, behind), min(lag_lo, behind)    # behind the analytic path, in units of v0 h / 7
    print(f"    the 8 corners of AT-08-01's ranges and 300 random cases, at 60 and 120 Hz ({2 * len(spheres)} runs):")
    check("O-2 reproduced on the whole range: with no term for the tick a correct sphere is outside the 2% in a large part of it",
          outside[60] > len(spheres) // 4 and outside[120] > len(spheres) // 8,
          f"{outside[60]} of {len(spheres)} at 60 Hz (worst {100 * worst_plain[60]:.1f}%), {outside[120]} of {len(spheres)} at 120 Hz (worst {100 * worst_plain[120]:.1f}%)")
    check("the derivation's first step: the slip is seen to end less than one tick after 2 v0 / (7 mu g), and never before it",
          min(late) >= 0.0 and max(late) < 1.0, f"{min(late):.3f} to {max(late):.3f} ticks late")
    check("the derivation's second step: at that tick every sphere is behind the analytic path, by at most v0 h / 7 (h the substep), and none is ahead of it",
          0.0 < lag_lo and lag <= 1.0 + 1e-9, f"from {lag_lo:.3f} to {lag:.3f} of v0 h / 7")
    check("O-2 fixed: every sphere is between d - 2% and d + 2% + 5 v0 h_tick / 7 (one tick of rolling, on the far side only)",
          far <= 1.0 and near <= 1.0, f"far side: at most {far:.2f} of the tolerance; near side: at most {near:.2f} of the 2%")
    # The near side at its worst. The slip ends just before a tick end, so nothing is added on the far side, and the sphere is
    # behind the analytic path by up to v0 h / 7, which is (7 mu g h / (12 v0)) of d. In AT-08-01's ranges the slip can end at a
    # tick end with mu / v0 = 120 / (7 g k) at 60 Hz for k ticks: 0.874 s/m for k = 2 (v0 1.03, mu 0.9); k = 1 is outside the ranges.
    v_edge = 0.9999 * (7 * 0.9 * g / 2) * 2 / 60
    t_ref, d_ref, t_roll, d_roll, _ = sphere_roll(v_edge, 0.9, 0.1, 0.3)
    short, bound = (d_ref - d_roll) / d_ref, (v_edge / 240 / 7) / d_ref
    check("the near side at its worst (the slip ends just before a tick end, at the largest mu / v0 where that can happen in the ranges): still inside the 2%",
          abs(t_roll * 60 - 2) < 1e-9 and t_ref * 60 > 1.999 and 0.015 < short < 0.02 < bound,
          f"v0 {v_edge:.4f}, mu 0.9: {100 * short:.2f}% short of d. The bound v0 h / 7 is {100 * bound:.2f}% of d there, so the 2% holds in this model by a small margin only")

    # ---- fix run 4 (the user's decision of 2026-12-04, D-021 point 3): the near side of d gets the step term v0 h / 7.
    # Until fix run 4 the near side was d - 2% with no term. The checks above are that text's and are left as they were.
    print("    AT-08-01's near side (fix run 4; the user's decision D-021, point 3). Before: `d - 2%` with no term. The step scheme leaves the sphere up")
    print("      to v0 h / 7 behind the analytic path (h the substep), and at one place in the ranges that is more than the 2%.")
    # Review 3, finding m4 (fix run 5): the next line was a check, `bound > 0.02 > short`. Both conditions are in the check
    # above ("the near side at its worst"), so it could not fail on its own. It is a line of output now.
    print(f"      (not a check; both conditions are in the check above) The near side on fix run 3's rule: at its worst place the derived lag v0 h / 7 is {100 * bound:.2f}% of d")
    print(f"      against a limit of 2%, so a sphere that shows all of it is outside `d - 2%` by {100 * (bound - 0.02):.2f}% of d. This model: {100 * short:.2f}% short.")
    # The derivation. One step takes mu g h off the speed and then moves the sphere with the new speed (MATH 8.5: the solve
    # comes before "integrate positions"). n such steps cover sum_{k=1..n} (v0 - k mu g h) h. With t = n h that is
    # v0 t - mu g t^2 / 2 - mu g h t / 2: behind the analytic path by mu g h t / 2. At t* = 2 v0 / (7 mu g): v0 h / 7.
    rng = random.Random(803)
    worst_sum = worst_star = 0.0
    for _ in range(300):
        v0, mu, n, h_ = rng.uniform(1, 10), rng.uniform(0.1, 0.9), rng.randint(1, 400), 1.0 / (rng.choice((1, 2, 4, 8)) * rng.choice((60, 120)))
        t = n * h_
        stepped = sum((v0 - k * mu * g * h_) * h_ for k in range(1, n + 1))
        worst_sum = max(worst_sum, abs(stepped - (v0 * t - mu * g * t * t / 2 - mu * g * h_ * t / 2)) / (v0 * t))
        worst_star = max(worst_star, abs(mu * g * h_ * (2 * v0 / (7 * mu * g)) / 2 - v0 * h_ / 7) / (v0 * h_ / 7))
    check("the derivation of the near-side term: n steps that each take mu g h off the speed and then move the sphere end mu g h t / 2 behind v0 t - mu g t^2 / 2, "
          "and at t* = 2 v0 / (7 mu g) that is v0 h / 7", worst_sum < 1e-12 and worst_star < 1e-12,
          f"300 random (v0, mu, n, h): the sum and the closed form differ by at most {worst_sum:.1e} of v0 t")
    check("AT-08-01 with the near-side term: every sphere is between d - 2% - v0 h / 7 and d + 2% + 5 v0 h_tick / 7",
          far <= 1.0 and 0.0 < near4 <= 1.0, f"near side: at most {near4:.2f} of its limit ({near:.2f} of the 2% alone); far side: at most {far:.2f}, as before")
    share4 = lambda v0_, mu_, sub_: (v0_ / (sub_ * 60) / 7) / (12 * v0_ * v0_ / (49 * mu_ * g))
    # Review 3, finding m4 (fix run 5): two lines here were checks. "The modelled sphere at the 1.86% place passes with the
    # near-side term" was `short < 0.02 + bound`, which follows from `short < 0.02` in the check "the near side at its worst".
    # "One tick of rolling short of d is still outside the limit" compared two formulas at one fixed place. Both are lines of
    # output now. The check that the term is enough is the one above, over the corners and 300 random spheres at two rates.
    tick_short = one_tick(v_edge, 0.9)
    print(f"      (not checks) The modelled sphere at the 1.86% place: {100 * short:.2f}% short of d against a limit of {100 * (0.02 + bound):.2f}% of d there, "
          f"{short / (0.02 + bound):.2f} of the limit;")
    print(f"      a sphere that shows the whole lag: {bound / (0.02 + bound):.2f} of it. At that place one tick of rolling is {100 * tick_short:.1f}% of d, so the near side")
    print(f"      is not opened as far as the far side there. (Where mu / v0 is under {0.02 / (one_tick(1.0, 1.0) - share4(1.0, 1.0, 4)):.3f} s/m, one tick of rolling is within the 2% and the term together, so there it does not hold.)")
    print(f"      The term at 60 Hz and 4 substeps is {share4(1.0, 1.0, 4):.4f} mu / v0 of d: {100 * share4(1.0, 0.9, 4):.2f}% at v0 1, mu 0.9, and "
          f"{100 * share4(10.0, 0.1, 4):.3f}% at v0 10, mu 0.1. With 1 substep: {100 * share4(1.0, 0.9, 1):.1f}% at v0 1, mu 0.9.")


# ================================================================= S. small rules of review 2 (N3, N4, N5)
def carry_walk(last, bodies, touching, joints_off, joint_rule):
    """Stage 2 of one tick for bodies with one shape each (MATH 5.3 and 12; ARCHITECTURE 5). `last`: the keys of last
    tick's manifolds. bodies: id -> True if awake. touching: the set of pairs whose shapes touch. joints_off: pairs
    joined by a joint that disables their collision. Returns (next buffer, keys dropped with an end event).
    A pair is in the pair set (5.3) if it touches, a body is awake, and no joint disables it. A manifold that is not in
    the pair set is carried over if neither body is awake (12) and, with joint_rule=True, no joint disables the pair."""
    pair_set = {k for k in touching if (bodies[k[0]] or bodies[k[1]]) and k not in joints_off}
    nxt = set(pair_set)
    for k in last:
        if k in pair_set:
            continue
        if not (bodies[k[0]] or bodies[k[1]]) and not (joint_rule and k in joints_off):
            nxt.add(k)
    return nxt, {k for k in last if k not in nxt}


def sphere_points(rng, count, radius, min_angle=0.0, max_tries=2000000):
    """Random points on a sphere; with min_angle, a point is drawn again when it is nearer than that (seen from the centre)
    to one already kept. Returns (points, number of draws)."""
    pts, cos_min, tries = [], math.cos(min_angle), 0
    while len(pts) < count:
        tries += 1
        if tries > max_tries:
            raise RuntimeError("the spacing cannot be reached")
        u = rand_unit(rng)
        if min_angle > 0.0 and any(dot(u, q) > cos_min for q in pts):
            continue
        pts.append(u)
    return [mul(u, radius) for u in pts], tries


def outside_hull_upper(point, others, nearest=12, iters=300):
    """An UPPER bound on the distance from `point` to the convex hull of `others`: the distance to a point that is
    certainly in that hull (Frank-Wolfe steps from the nearest neighbour, over the `nearest` nearest neighbours only)."""
    near = sorted(others, key=lambda q: norm(sub(q, point)))[:nearest]
    y = near[0]
    for _ in range(iters):
        d = sub(point, y)
        best = max(near, key=lambda q: dot(d, q))
        step = sub(best, y)
        den = dot(step, step)
        if den < 1e-30 or dot(d, step) <= 1e-15:
            break
        y = add(y, mul(step, min(1.0, dot(d, step) / den)))
    return norm(sub(point, y))


def section_s():
    print("\nS. Small rules of review 2: carried manifolds and joints (N3), the advancement with no closing speed (N4), spin of a rolling ball (N5),")
    print("   and the scenes of AT-13-09 (N7), AT-10-08 (N8), AT-07-05 (N9) and KT-3's spring (N11)")
    # ---- N3
    print("  [model] N3: a row of 6 sleeping boxes that touch their neighbours; at a random tick a joint with collision off is made")
    print("          between two neighbours. Stage 2's walk for 20 ticks, 300 random worlds. A manifold is 'not allowed' when MATH 5.3")
    print("          would never make its pair, awake or not (here: a joint disables it).")
    rng = random.Random(1203)
    bad = {False: 0, True: 0}
    ticks_bad = {False: 0, True: 0}
    ended = woke_needed = 0
    for _ in range(300):
        touching = {(i, i + 1) for i in range(5)}
        when, where = rng.randrange(1, 10), (lambda i: (i, i + 1))(rng.randrange(5))
        for rule in (False, True):
            bodies = {i: False for i in range(6)}
            buf, joints = set(touching), set()
            worst = 0
            for tick in range(20):
                if tick == when:
                    joints.add(where)
                buf, dropped = carry_walk(buf, bodies, touching, joints, rule)
                if rule and dropped:
                    ended += 1
                    woke_needed += dropped == {where}
                worst += len(buf & joints)
            bad[rule] += worst > 0
            ticks_bad[rule] += worst
    print(f"    copy rule as review 2 read it: a manifold that is not allowed stays in the buffer in {bad[False]} of 300 worlds, for "
          f"{ticks_bad[False] / 300:.1f} ticks on average (to the end of the run: nothing wakes the pair)")
    print(f"    copy rule with the joint condition: in {bad[True]} worlds; the manifold is dropped once, with an end event, in {ended} of 300")
    check("N3 reproduced: without the joint condition a jointed sleeping pair's manifold is carried on for ever", bad[False] == 300)
    check("N3: with the joint condition no such manifold is ever in the buffer, and it ends exactly once", bad[True] == 0 and ended == 300 and woke_needed == 300)
    # ---- N4
    print("  [model] N4: MATH 10.3's loop when the largest closing speed is 0 (the centre sphere of a body that slides along the ground:")
    print("          no rotation term, v . n = 0), and the same loop for every other case")
    try:
        advance_fix_run(lambda t: 0.1, 0.0, 1.0 / 60, guard=False)
        as_written = "returned"
    except ZeroDivisionError:
        as_written = "divides by zero"
    check("N4 reproduced: the loop as MATH 10.3 was written divides by zero for a sliding body (in f32: an infinite t, then NaN)", as_written == "divides by zero")
    rng = random.Random(1204)
    slide_free = 0
    for _ in range(2000):
        rad = rng.uniform(0.0125, 0.25)                                 # the centre sphere, 0.25 r_min, of bodies from 0.05 to 1 m
        height = rng.uniform(4 * rad, 4 * rad + 0.004)                  # its centre is r_min above the ground, less a rest depth
        t, status, steps = advance(lambda t_: height - rad, 0.0, 1.0 / rng.choice([60, 120]))
        slide_free += status == "free" and t == 1.0 / 60 or status == "free" and t == 1.0 / 120
    check("N4: the loop as it is written now reports 'no hit' for 2,000 sliding bodies, with no division", slide_free == 2000)
    worst_t = 0.0
    same = 0
    cases = 3000
    for _ in range(cases):
        hx = [rng.uniform(0.025, 0.5) for _ in range(3)]
        q, w = rand_quat(rng), mul(rand_unit(rng), rng.uniform(0.0, 50.0))
        v = mul(rand_unit(rng), rng.uniform(0.0, 100.0))
        r_max = norm(hx)
        x = (0.0, r_max + rng.uniform(0.0, 1.0), 0.0)
        h_ = 1.0 / rng.choice([60, 120])
        gap = box_gap(hx, q, x, v, w)
        bound = abs(v[1]) + norm(w) * r_max
        a, b = advance(gap, bound, h_), advance_fix_run(gap, bound, h_)
        same += a[1] == b[1] and a[2] == b[2]
        worst_t = max(worst_t, abs(a[0] - b[0]))
    check("N4: for every other case the rewritten loop gives what the loop before gave (3,000 spinning boxes)", same == cases and worst_t < 1e-12,
          f"same outcome and step count in {same} of {cases}; largest difference in t {worst_t:.1e} s")
    # ---- N5
    print("  [arithmetic] N5: spin of a ball that rolls without slipping, w = v / r, against the envelope of MATH 10.4 (50 rad/s)")
    print(f"    AT-10-09 as review 2 read it: up to 30 m/s with bodies from 0.05 m: {30 / 0.05:.0f} rad/s if 0.05 m is the radius, "
          f"{30 / 0.025:.0f} rad/s if it is the diameter; pi per tick is {math.pi * 60:.0f} rad/s at 60 Hz")
    # Review 3, finding m4 (fix run 5): the three N5 lines were checks on numbers written into them, or on a property the
    # draws were made to have (the radius is drawn from v / 50 up). They are lines of output now.
    print(f"    [arithmetic, not a check] so the rolling cases of AT-10-09 were up to {30 / 0.025 / 50:.0f} times outside the envelope's spin")
    rng = random.Random(1205)
    worst_spin, lowest_r, top_v = 0.0, 1.0, 0.0
    for _ in range(2000):
        v_ = rng.uniform(3.0, 25.0)
        r_lo = max(0.025, v_ / 50.0)                                    # radius at least v / (50 rad/s), and at least 0.025 m
        r_ = rng.uniform(r_lo, 0.5)
        worst_spin, lowest_r, top_v = max(worst_spin, v_ / r_), min(lowest_r, r_), max(top_v, v_)
    print(f"    [by construction, not a check] with 'radius at least v / (50 rad/s)' and rolling speeds of 3 to 25 m/s every rolling ball is inside the envelope: 2,000 draws,")
    print(f"      largest spin {worst_spin:.1f} rad/s; smallest radius {lowest_r:.3f} m; the largest ball (radius 0.5 m) allows 25 m/s")
    print(f"    [arithmetic, not a check] every such ball still moves more than the sweep threshold in a tick: 3 m/s is {1000 * 3.0 / 120:.0f} mm at 120 Hz; the threshold is at most 20 mm")
    # ---- N7
    print("  [arithmetic] N7: AT-13-09 as it is written out now: gravity off, a body at rest and not rotated, the grab at the centre")
    print("          of mass, the target on the wall's normal through the centre (MATH 11.5 with r = 0: K = E / m, no torque)")
    w_s, z_s = 2 * math.pi * 5.0, 1.0
    lowest_pull = 1e9
    for hz in (60, 120):
        hs = 1.0 / hz / 4
        soft = 1.0 + hs * (hs * w_s * w_s + 2 * z_s * w_s)             # 1 + gamma K for one body, r = 0
        lowest_pull = min(lowest_pull, w_s * w_s * 0.5 / soft)          # |j| / (m h) in the first substep, C = 0.5 m, v = 0
    # Review 3, finding m4 (fix run 5): the N7 lines were checks on formulas with the scene's numbers written into them. None
    # could fail. They are lines of output now.
    print(f"    [arithmetic, not a check] with the target 0.5 m or more away the first substep already asks for at least {lowest_pull:.0f} N per kg, more than the 300,")
    print("      so the whole range pulls at its limit")
    first = {hz: 300.0 * (1.0 / hz / 4) ** 2 * 10 for hz in (60, 120)}  # semi-implicit Euler, 4 substeps: a h^2 (1 + 2 + 3 + 4)
    print(f"    [arithmetic, not a check] so at 300 N per kg the body moves {1000 * first[60]:.1f} mm and {1000 * first[120]:.1f} mm in its first tick at 60 and 120 Hz, whatever its shape")
    cross_time = math.sqrt(2 * (0.25 + 0.050) / 20.0)
    print(f"    [arithmetic, not a check] the twin run crosses the plane x = 0 after {cross_time:.2f} s at a constant pull of 20 N per kg with the largest body and gap;")
    print("      the run is 1 s at 120 Hz and 2 s at 60 Hz")
    spin_anchor = 3 * 300.0 / 0.1 / 60                                  # cube: torque (s/2) F over I = m s^2 / 6, one 60 Hz tick
    k_cube = 0.1 / math.sqrt(6.0)
    v_hit = math.sqrt(2 * 300.0 * 0.050)
    spin_corner = v_hit / (2 * k_cube)                                  # one inelastic hit at offset r: w = v r / (k^2 + r^2), largest at r = k
    print(f"    not covered, and why: a 0.1 m cube held at the middle of a face under 300 N per kg gains {spin_anchor:.0f} rad/s in one 60 Hz tick;")
    print(f"    a 0.1 m cube turned so that a corner hits first, arriving at {v_hit:.2f} m/s (300 N per kg over 50 mm), can leave one inelastic hit")
    print(f"    at up to v / (2 k) = {spin_corner:.0f} rad/s (k = s / sqrt(6); the offset r = k = {1000 * k_cube:.0f} mm is inside the cube's {1000 * 0.1 * math.sqrt(0.5):.0f} mm)")
    print("    [arithmetic, not a check] both are outside the envelope's 50 rad/s at the corner of the range")
    # ---- N8
    print("  [arithmetic] N8: AT-10-08, how near the pushed body can come to the second body. Every push is along +x and friction is at most")
    print("          mu times the push, so |sideways speed| <= mu (forward speed) and the centre stays in a cone of slope mu ahead of its start.")
    mu_p, r2, half_face, reach = 0.5, 0.1, 3.0, math.sqrt(3.0)
    lowest = 1e9
    for clear_mm in (1, 10, 100, 500):
        lat = half_face + clear_mm / 1000.0 + r2                        # the sphere's centre, sideways from the axis
        for back in (0.0, 0.1, 0.667):                                  # how far behind the pushed body's start the sphere is, along x
            for i in range(0, 40001):
                fwd = i * 0.0005                                        # forward travel of the pushed body's centre, 0 to 20 m
                lowest = min(lowest, math.hypot(fwd + back, lat - mu_p * fwd) - r2)
    bound = (half_face + 0.001 + r2) / math.sqrt(1 + mu_p * mu_p) - r2
    check("N8: the pushed body's centre of mass never comes nearer to the sphere than (3 m + clearance + r) / sqrt(1 + mu^2) - r = 2.67 m",
          abs(lowest - bound) < 1e-6 and bound > 2.67, f"scan {lowest:.4f} m, formula {bound:.4f} m")
    # Review 3, finding m4 (fix run 5): the next two N8 lines were checks on numbers written into them. Lines of output now.
    print(f"    [arithmetic, not a check] no point of a body inside a 1 m cube is farther than the cube's diagonal from its centre of mass: "
          f"{bound:.2f} m - {reach:.2f} m = {bound - reach:.2f} m stay between the bodies; the contact margin is 0.02 m")
    plate_w, body_w = 0.2, 1.0                                          # the first text gave the plate no size; one allowed reading
    overhang = (body_w - plate_w) / 2
    in_path = (min(overhang, 0.5) - 0.001) / (0.5 - 0.001)              # share of the clearances 1 mm to 0.5 m that lie in the body's own path
    print(f"    [arithmetic, not a check] N8 as review 2 read the text: with no plate size, a plate 0.2 m wide and a centred 1 m body: the body reaches {overhang:.1f} m past the")
    print(f"      plate's edge, so {100 * in_path:.0f}% of the clearances from 'the path' (1 mm to 0.5 m) are inside the body's own path")
    # the pushed body's orientation is not stated by AT-10-08 (found in fix run 2; open, O-3): a thin rod, one end first
    vc, wr, inertia = 0.0, 0.0, 1.0 / 12.0                              # mass 1, length 1, plate speed 1; an end is at +-0.5 from the centre
    seq = []
    for arm in (0.5, -0.5, 0.5, -0.5):                                  # inelastic hits by the plate at one end, then the other, and so on
        imp = (1.0 - (vc + wr * arm)) / (1.0 + arm * arm / inertia)
        vc, wr = vc + imp, wr + imp * arm / inertia
        seq.append(vc)
    print("    O-3 (open, not fixed): AT-10-08's speed rule comes from a one-dimensional model. A thin rod hit by the plate at one end, then at the")
    print(f"    other, and so on (each hit inelastic): its centre has {', '.join(f'{x:.3f}' for x in seq)} of the plate's speed after hits 1 to 4.")
    check("O-3: a body hit off its centre is not at 0.98 of the plate's speed after one or two hits (how many ticks the hits take was not modelled)",
          abs(seq[0] - 0.25) < 1e-12 and abs(seq[1] - 0.625) < 1e-12 and seq[1] < 0.98)
    # ---- N9
    print("  [model] N9: AT-07-05's point sets. Points on a sphere of radius 0.5 m; how far the least prominent point is outside the hull of the others")
    worst_free, worst_spaced, tries_most, spaced_upper = 1e9, 1e9, 0, 1e9
    need = 0.5 * (1 - math.cos(0.15))
    for seed in range(3):
        rng = random.Random(7050 + seed)
        pts, _ = sphere_points(rng, 256, 0.5)
        worst_free = min(worst_free, min(outside_hull_upper(pts[i], pts[:i] + pts[i + 1:]) for i in range(256)))
        for count in (64, 65, 128, 256):
            pts, tries = sphere_points(rng, count, 0.5, 0.15)
            tries_most = max(tries_most, tries)
            for i in range(count):                                      # the others all lie beyond the cap of 0.15 rad around point i
                top = max(dot(pts[i], q) for q in pts[:i] + pts[i + 1:]) / 0.5
                worst_spaced = min(worst_spaced, 0.5 - top)
                spaced_upper = min(spaced_upper, outside_hull_upper(pts[i], pts[:i] + pts[i + 1:]))
    print(f"    no spacing rule, 256 points, 3 seeds: one point is at most {1000 * worst_free:.3f} mm outside the hull of the others (an upper bound)")
    print(f"    drawn again when nearer than 0.15 rad: every point is at least {1000 * worst_spaced:.2f} mm outside (the cap bound R (1 - cos 0.15) = {1000 * need:.2f} mm); "
          f"at most {tries_most} draws for a set")
    check("N9 reproduced: random points on a sphere can lie within a millimetre of the hull of the others, so the vertex count depended on an unstated tolerance",
          worst_free < 0.001)
    # Review 3, finding m4 (fix run 5): this check was `worst_spaced >= need`, and the points are drawn again until that holds,
    # so it could not fail. The claim is that the cap bound is a LOWER bound on the distance to the hull of the others. It is
    # now held against an UPPER estimate of that distance made another way (outside_hull_upper): a point whose estimate came
    # out under the bound would show the claim to be false.
    check("N9: with the spacing rule every point of 64, 65, 128 and 256 is at least 5.6 mm outside the hull of the others: no upper estimate "
          "of that distance, made apart from the cap bound, is under the bound", spaced_upper >= need and need > 0.0056,
          f"smallest upper estimate {1000 * spaced_upper:.2f} mm; the bound {1000 * need:.2f} mm; without the rule the same estimate went down to {1000 * worst_free:.3f} mm")
    # ---- N11
    k_conv, c_conv = 20.0 * (2 * math.pi * 5.0) ** 2, 2 * 20.0 * 1.0 * (2 * math.pi * 5.0)
    print(f"  [arithmetic] N11: KT-3's spring as stiffness and damping: k = m (2 pi f)^2 = {k_conv:,.0f} N/m, c = 2 z m (2 pi f) = {c_conv:,.0f} N s/m, m = 20 kg for each grabber")
    # Review 3, finding m4 (fix run 5): this check compared the two formulas with the same two formulas (KT3_KS, KT3_CS).
    # Now the two numbers as ACCEPTANCE.md prints them, rounded, go into one grabber's equation of motion,
    # m x'' = -k x - c x', and the response is held against a critically damped 5 Hz spring, x = (1 + w t) exp(-w t).
    k_doc, c_doc, m_doc, w_doc = 19739.0, 1257.0, 20.0, 2 * math.pi * 5.0
    resp = {}
    for name, (k_, c_) in (("doc", (k_doc, c_doc)), ("4 Hz", (m_doc * (2 * math.pi * 4.0) ** 2, c_doc)), ("z 0.7", (k_doc, 0.7 * c_doc))):
        x_, v_, dt_, worst_ = 1.0, 0.0, 1e-4, 0.0
        acc_ = lambda xx, vv: -(k_ * xx + c_ * vv) / m_doc
        for i in range(1, 3001):                                        # RK4, 0.3 s
            a1 = acc_(x_, v_)
            a2 = acc_(x_ + 0.5 * dt_ * v_, v_ + 0.5 * dt_ * a1)
            a3 = acc_(x_ + 0.5 * dt_ * v_ + 0.25 * dt_ * dt_ * a1, v_ + 0.5 * dt_ * a2)
            a4 = acc_(x_ + dt_ * v_ + 0.5 * dt_ * dt_ * a2, v_ + dt_ * a3)
            x_, v_ = x_ + dt_ * v_ + dt_ * dt_ * (a1 + a2 + a3) / 6, v_ + dt_ * (a1 + 2 * a2 + 2 * a3 + a4) / 6
            worst_ = max(worst_, abs(x_ - (1 + w_doc * i * dt_) * math.exp(-w_doc * i * dt_)))
        resp[name] = worst_
    check("N11: 19,739 N/m and 1,257 N s/m on 20 kg answer as a critically damped 5 Hz spring does (the equation of motion by RK4 over 0.3 s, "
          "against (1 + w t) exp(-w t)); a 4 Hz spring and a damping ratio of 0.7 do not", resp["doc"] < 1e-3 and min(resp["4 Hz"], resp["z 0.7"]) > 0.02,
          f"largest difference {resp['doc']:.1e} of the start offset; 4 Hz: {resp['4 Hz']:.3f}; damping ratio 0.7: {resp['z 0.7']:.3f}")
    print(f"    (not a check: the carry models of sections O and P use the same two formulas, {KT3_KS:,.1f} N/m and {KT3_CS:,.1f} N s/m, against the body's mass, MATH 11.5)")


# ================================================================= T. AT-10-08 in three dimensions (fix run 3, O-3)
def capsule_inertia(mass, rad, length):
    """A solid capsule of uniform density: a cylinder of length `length` and radius `rad` with a half ball on each end, its
    axis along the body's z. Returns the principal moments (x, y, z) through the centre. DERIVED: the cylinder has
    m_c (L^2 / 12 + r^2 / 4) across and m_c r^2 / 2 along; a half ball has 83/320 m r^2 about a cross axis through its
    own centre of mass, which lies 3 r / 8 from its flat face, and 2/5 m r^2 about its axis. Checked against a
    numeric integral in section T."""
    vol_c, vol_h = math.pi * rad * rad * length, 2.0 / 3.0 * math.pi * rad ** 3
    m_c, m_h = mass * vol_c / (vol_c + 2 * vol_h), mass * vol_h / (vol_c + 2 * vol_h)
    across = m_c * (length ** 2 / 12 + rad ** 2 / 4) + 2 * m_h * (83.0 / 320.0 * rad ** 2 + (length / 2 + 3 * rad / 8) ** 2)
    return across, across, m_c * rad ** 2 / 2 + 2 * m_h * 0.4 * rad ** 2


def push_body(kind, rng):
    """One pushed body of AT-10-08, every full extent between 0.05 and 1 m, in its own frame with the centre of mass at
    the origin and the body axes as principal axes. The plate's normal is +y. Returns (contact candidates as a list of
    (point, radius), principal moments for unit mass).
      sphere   one candidate: the centre, with the radius (the round-shape anchor of MATH 8.4)
      box      its 8 corners; not rotated, a face lies against the plate
      capsule  its axis along z, across the push: the two centres of the round ends, with the radius
      hull     a frustum, the hull of two unequal rectangles, mirrored in both planes through the push axis: the face
               against the plate is a rectangle centred on the axis, and the centre of mass is on the axis"""
    if kind == "sphere":
        rad = rng.uniform(0.025, 0.5)
        return [((0.0, 0.0, 0.0), rad)], (0.4 * rad * rad,) * 3
    if kind == "box":
        ex, ey, ez = (rng.uniform(0.05, 1.0) for _ in range(3))
        pts = [((sx * ex / 2, sy * ey / 2, sz * ez / 2), 0.0) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        return pts, ((ey * ey + ez * ez) / 12, (ex * ex + ez * ez) / 12, (ex * ex + ey * ey) / 12)
    if kind == "capsule":
        rad = rng.uniform(0.025, 0.5)
        length = rng.uniform(2 * rad, 1.0) - 2 * rad
        return [((0.0, 0.0, -length / 2), rad), ((0.0, 0.0, length / 2), rad)], capsule_inertia(1.0, rad, length)
    a0, b0, a1, b1 = (rng.uniform(0.025, 0.5) for _ in range(4))
    hy = rng.uniform(0.025, 0.5)
    verts = [(-a0, -hy, -b0), (a0, -hy, -b0), (a0, -hy, b0), (-a0, -hy, b0), (-a1, hy, -b1), (a1, hy, -b1), (a1, hy, b1), (-a1, hy, b1)]
    quads = [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]      # outward
    tris = []
    for f in quads:
        tris += [(f[0], f[1], f[2]), (f[0], f[2], f[3])]
    mass, com, ic = mesh_mass_properties(verts, tris, 1.0)
    assert mass > 0 and abs(com[0]) < 1e-12 and abs(com[2]) < 1e-12 and max(abs(ic[0][1]), abs(ic[0][2]), abs(ic[1][2])) < 1e-12 * mass
    return [(sub(p, com), 0.0) for p in verts], (ic[0][0] / mass, ic[1][1] / mass, ic[2][2] / mass)


def push_run(pts, unit_inertia, mass, quat, v_k, dist, hz, ticks=40, nsub=4, row="math84", mu=0.5, passes=1, rest_pass="96"):
    """AT-10-08 in three dimensions, seen from the plate. The plate moves at a constant velocity and does not turn, so its
    own frame is as good as the world's: there its face is the fixed plane y = 0 and the body, at rest in the world,
    comes at (0, -v_k, 0). No gravity. `dist` is the gap between the face and the body's nearest point at the start.
    The engine as MATH describes it, in double precision:
      - the manifold of a tick is every candidate point closer than the pair margin of MATH 10.1, SPECULATIVE_MARGIN +
        reach_K with reach_K = h_tick v_k, at most the 4 nearest (for a box turned at random that stands in for face
        clipping, MATH 6.5; for a face against the plate it is the face's corners). A point keeps what it stored while
        it stays in the manifold;
      - per tick: K per point from the pose at the tick start; MATH 9.3's sorting (as changed in fix run 3);
      - per substep (MATH 8.5): warm start; normal row of MATH 8.4 with the separation from the CURRENT pose, then
        friction by MATH 9.1, for each point in ascending index; positions; the same again without bias (relax);
      - after the substeps the restitution pass of MATH 9.6 with e = 0.
    row: 'math84' is MATH 8.4 word for word, 'shifted' the reading of section R's box model (see there).
    passes: how often the points of the manifold are gone through in each solve and in each relax. MATH 8.6: once.
    rest_pass: '96' runs the pass of MATH 9.6 as it is written, also for a pair with restitution 0 (this scene's);
      'skip' leaves it out, which is NOT what MATH says and is here to show what that pass does.
    NOT modelled: the sweep of MATH 10.2. The run returns the deepest overlap so that the caller can see that the sweep's
    backstop (step 2: accept the end pose unless it is more than TOI_ALLOWED_OVERLAP deep) would have had nothing to do.
    Returns (per tick: the body's speed along the plate's normal in the WORLD, as a share of v_k; its spin; the overlap
    of its deepest point at the tick end; the height of its centre of mass over the face), the tick of first contact).
    First contact is the first tick at whose end the body's velocity is no longer the one it started with: the body
    starts at rest in the world and there is no gravity, so that is the first tick in which the plate pushed it. (The
    stored normal impulse does not show it: a point that was pushed in one substep and separates in the next ends the
    tick with a stored impulse of 0.)"""
    def cr(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    def dt(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    h_tick = 1.0 / hz
    h = h_tick / nsub
    bias_rate, mass_scale, impulse_scale = soft(R_HERTZ, R_ZETA, h)
    margin = SPEC_MARGIN + h_tick * v_k
    ib = tuple(mass * u for u in unit_inertia)
    q = quat
    rot = qmat(q)
    x = [0.0, dist - min(mat_vec(rot, c)[1] - rad for c, rad in pts), 0.0]
    v, w = [0.0, -v_k, 0.0], [0.0, 0.0, 0.0]
    n = (0.0, 1.0, 0.0)
    t1, t2 = tangent_basis(n)
    kept = {}                                               # point index -> (normal impulse, world tangent impulse, slip flag)
    out, first = [], None
    for tick in range(1, ticks + 1):
        rot = qmat(q)
        rot_t = mat_t(rot)

        def inv_inertia(a):
            loc = mat_vec(rot_t, a)
            return mat_vec(rot, (loc[0] / ib[0], loc[1] / ib[1], loc[2] / ib[2]))

        def kk(r, a, b): return dt(a, b) / mass + dt(cr(r, a), inv_inertia(cr(r, b)))
        arms = [add(mat_vec(rot, c), (0.0, -rad, 0.0)) for c, rad in pts]
        gaps = [x[1] + r[1] for r in arms]
        ids = sorted(i for _, i in sorted((g_, i) for i, g_ in enumerate(gaps) if g_ <= margin)[:4])
        kept = {i: kept.get(i, (0.0, (0.0, 0.0, 0.0), None)) for i in ids}
        pre, kin, approach, jn, jt = {}, {}, {}, {}, {}
        for i in ids:
            r = arms[i]
            pre[i] = (kk(r, n, n), kk(r, t1, t1), kk(r, t1, t2), kk(r, t2, t2))
            vp = (v[0] + w[1] * r[2] - w[2] * r[1], v[1] + w[2] * r[0] - w[0] * r[2], v[2] + w[0] * r[1] - w[1] * r[0])
            above = math.hypot(dt(vp, t1), dt(vp, t2)) > STATIC_FRICTION_SPEED
            kin[i] = above and (kept[i][2] is None or kept[i][2])                      # MATH 9.3
            kept[i] = (kept[i][0], kept[i][1], above)
            approach[i] = -vp[1]
            jn[i], jt[i] = kept[i][0], (dt(kept[i][1], t1), dt(kept[i][1], t2))        # MATH 9.2

        def apply(r, p):
            v[0] += p[0] / mass; v[1] += p[1] / mass; v[2] += p[2] / mass
            dw = inv_inertia(cr(r, p))
            w[0] += dw[0]; w[1] += dw[1]; w[2] += dw[2]

        def solve(bias):
            now = qmat(q)
            for i in [j for _ in range(passes) for j in ids]:
                kn, k11, k12, k22 = pre[i]
                r = arms[i]
                vn = v[1] + w[2] * r[0] - w[0] * r[2]
                s = x[1] + mat_vec(now, pts[i][0])[1] - pts[i][1]                      # MATH 8.4: from the current pose
                if row != "math84":
                    s += R_SLOP
                if s > 0.0:
                    dj = -(vn + s / h) / kn
                elif bias:
                    dj = -mass_scale / kn * (vn + max(bias_rate * (s + (R_SLOP if row == "math84" else 0.0)), -R_PUSH)) - impulse_scale * jn[i]
                else:
                    dj = -vn / kn
                new = max(jn[i] + dj, 0.0)
                apply(r, (0.0, new - jn[i], 0.0))
                jn[i] = new
                vp = (v[0] + w[1] * r[2] - w[2] * r[1], v[1] + w[2] * r[0] - w[0] * r[2], v[2] + w[0] * r[1] - w[1] * r[0])
                nj, _ = friction_limit("spec", jt[i], (dt(vp, t1), dt(vp, t2)), k11, k12, k22, mu * jn[i], kin[i])
                apply(r, tuple(t1[k] * (nj[0] - jt[i][0]) + t2[k] * (nj[1] - jt[i][1]) for k in range(3)))
                jt[i] = nj
        for _ in range(nsub):
            for i in ids:
                apply(arms[i], tuple(n[k] * jn[i] + t1[k] * jt[i][0] + t2[k] * jt[i][1] for k in range(3)))
            solve(True)
            x[0] += v[0] * h; x[1] += v[1] * h; x[2] += v[2] * h
            q = qnorm(qmul(qexp(w, h), q))
            solve(False)
        for i in ids if rest_pass != "skip" else ():        # MATH 9.6 with e = 0: the target normal speed is 0
            if approach[i] > 1.0 and jn[i] > 0.0:
                r = arms[i]
                new = max(jn[i] - (v[1] + w[2] * r[0] - w[0] * r[2]) / pre[i][0], 0.0)
                apply(r, (0.0, new - jn[i], 0.0))
                jn[i] = new
        kept = {i: (jn[i], tuple(jt[i][0] * t1[k] + jt[i][1] * t2[k] for k in range(3)), kept[i][2]) for i in ids}
        if first is None and (v[0] != 0.0 or v[1] != -v_k or v[2] != 0.0 or any(w)):
            first = tick                                    # see the docstring: a stored impulse may be back at 0 by the tick end
        end = qmat(q)
        out.append((1.0 + v[1] / v_k, math.sqrt(dt(w, w)), -min(x[1] + mat_vec(end, c)[1] - rad for c, rad in pts), x[1]))
    return out, first


def section_t():
    print("\nT. AT-10-08 in three dimensions: a kinematic plate pushes a body (fix run 3, open point O-3; MATH 8.4 to 8.6, 9.1 to 9.3, 9.6, 10.1)")
    # the capsule's moments against a numeric integral over slices
    worst = 0.0
    for rad, length in ((0.025, 0.0), (0.1, 0.3), (0.5, 0.0), (0.05, 0.9)):
        slices, vol, iz, ix = 20000, 0.0, 0.0, 0.0
        for k in range(slices):
            z = (k + 0.5) / slices * (length + 2 * rad) - (length / 2 + rad)
            rho2 = rad * rad if abs(z) <= length / 2 else rad * rad - (abs(z) - length / 2) ** 2
            dv = math.pi * rho2
            vol, iz, ix = vol + dv, iz + dv * rho2 / 2, ix + dv * (rho2 / 4 + z * z)
        formula = capsule_inertia(1.0, rad, length)
        worst = max(worst, abs(formula[0] - ix / vol) / (ix / vol), abs(formula[2] - iz / vol) / (iz / vol))
    check("the capsule's moments of inertia (cylinder and two half balls) agree with a numeric integral over slices", worst < 1e-6, f"largest difference {worst:.1e}")

    def cases(kind, count, seed, turned=False, v_max=20.0):
        rng = random.Random(seed)
        for _ in range(count):
            pts, unit = push_body(kind, rng)
            hz = rng.choice((60, 120))
            v_k = rng.uniform(1.0, v_max)
            yield (pts, unit, math.exp(rng.uniform(math.log(0.1), math.log(100.0))), rand_quat(rng) if turned else (0.0, 0.0, 0.0, 1.0),
                   v_k, rng.uniform(0.0, 2.0 * v_k / hz), hz)

    def judge(runs, **how):
        """AT-10-08's speed rule, read 30 ticks after first contact: the body's speed along the plate's normal is at least 0.98
        of the plate's and at most the plate's plus 0.1 m/s. Returns a dict of counts and extremes over the runs."""
        r = dict(n=0, outside=0, low=0, lo=9.0, hi=-9.0, over=-9.0, spin=0.0, deep=-9.0, late=0, behind=0, deep15=0, outside15=0, moved=9.0)
        for pts, unit, mass, quat, v_k, dist, hz in runs:
            out, first = push_run(pts, unit, mass, quat, v_k, dist, hz, **how)
            share, w_, _, height = out[first + 30 - 1]
            bad, deep = not (share >= 0.98 and (share - 1.0) * v_k <= 0.1), max(o[2] for o in out)
            r["n"] += 1
            r["outside"] += bad
            r["low"] += share < 0.98
            r["lo"], r["hi"], r["over"], r["spin"] = min(r["lo"], share), max(r["hi"], share), max(r["over"], (share - 1.0) * v_k), max(r["spin"], w_)
            r["deep"], r["late"], r["behind"] = max(r["deep"], deep), max(r["late"], first), r["behind"] + (height <= 0.0)
            r["deep15"] += deep > TOI_OVERLAP
            r["outside15"] += bad and deep <= TOI_OVERLAP
            if deep > TOI_OVERLAP:
                # How far the body moves in the world, along the plate's normal, in the tick that ends deepest: the plate's
                # travel plus the change of the body's height over the face. In tick 1 the start height is not kept: 0.
                k = max(range(len(out)), key=lambda i: out[i][2])
                r["moved"] = min(r["moved"], v_k / hz + out[k][3] - out[k - 1][3] if k else 0.0)
        return r

    shapes = (("sphere", 1), ("box", 2), ("capsule", 3), ("hull", 4))
    print("  [model] the engine as MATH describes it, seen from the plate (the plate moves at a constant velocity, so its frame is")
    print("          inertial): the normal row of 8.4, friction 0.5 by 9.1 to 9.3, the order of 8.5 with 4 substeps and one solve pass and one")
    print("          relax pass in each (8.6), the pass of 9.6 with restitution 0, the pair margin of 10.1 with reach_K. NOT in the model: the")
    print("          sweep of 10.2. Plate speed 1 to 20 m/s; bodies of 0.05 to 1 m and 0.1 to 100 kg; start gap up to two ticks of travel; 60")
    print("          and 120 Hz. The speed rule of AT-10-08: 30 ticks after first contact the body's speed along the plate's normal is at")
    print("          least 0.98 of the plate's and at most the plate's plus 0.1 m/s. First contact: the first tick that changes the body's velocity.")
    # ---- O-3 reproduced: a box turned at random
    turned = judge(list(cases("box", 400, 1008, turned=True)))
    print(f"    a box TURNED AT RANDOM (400 cases): outside the speed rule in {turned['outside']}; share of the plate's speed from {turned['lo']:.3f} to {turned['hi']:.3f}; "
          f"spin up to {turned['spin']:.1f} rad/s.")
    print(f"      In {turned['deep15']} of them the body is more than TOI_ALLOWED_OVERLAP deep at some tick end; there the sweep, which this model does not")
    print(f"      have, would act. Of the other {turned['n'] - turned['deep15']}, {turned['outside15']} are outside the rule.")
    check("O-3 reproduced in a model of the scene: a box that is hit off its centre of mass does not have the plate's speed 30 ticks later",
          turned["outside15"] > 100, f"{turned['outside15']} of {turned['n'] - turned['deep15']} outside the rule that came from the one-dimensional model")
    # ---- the body square on
    print("    the body SQUARE ON to the plate, as AT-10-08 reads from fix run 3 on; 300 cases of each shape:")
    square = {}
    for kind, seed in shapes:
        square[kind] = r = judge(list(cases(kind, 300, 1080 + seed)))
        print(f"      {kind:8s}: outside the speed rule in {r['outside']} of 300 (below 0.98: {r['low']}); share of the plate's speed from {r['lo']:.6f} to {r['hi']:.6f}; at most "
              f"{max(r['over'], 0.0):.3f} m/s above it; spin at most {r['spin']:.2e} rad/s; deepest overlap {1000 * max(r['deep'], 0.0):.3f} mm")
    sph, rest = square["sphere"], [square[k] for k in ("box", "capsule", "hull")]
    check("square on, the sphere (one contact point): the speed rule holds in the model of the scene, as it did in one dimension",
          sph["outside"] == 0 and abs(sph["lo"] - 1.0) < 1e-9 and abs(sph["hi"] - 1.0) < 1e-9 and sph["spin"] == 0.0 and sph["deep"] < 1e-9,
          f"0 of 300 outside; share {sph['lo']:.6f} to {sph['hi']:.6f}; no spin; no overlap")
    check("square on, every shape: the LOWER bound of the speed rule (0.98 of the plate's speed) holds, and the body is ahead of the plate",
          all(r["low"] == 0 and r["behind"] == 0 for r in square.values()), f"lowest share {min(r['lo'] for r in square.values()):.4f} in 1200 cases; first contact in tick {max(r['late'] for r in square.values())} at the latest")
    n_out = sum(r["outside"] for r in rest)
    check("square on, box, capsule and hull: the UPPER bound (the plate's speed + 0.1 m/s) is NOT met with the solver as MATH 8.5, 8.6 and 9.6 write it. OPEN (O-4)",
          n_out > 0 and all(r["outside"] > 0 for r in rest),
          f"outside in {' + '.join(str(r['outside']) for r in rest)} = {n_out} of 900, by up to {max(r['over'] for r in rest):.2f} m/s (up to {max(r['hi'] for r in rest):.3f} of the plate's speed); "
          f"they spin at up to {max(r['spin'] for r in rest):.1f} rad/s although they are hit square on")
    d15 = sum(r["deep15"] for r in square.values())
    check("in the square-on runs the sweep that this model leaves out would have had almost nothing to do, and the count does not rest on those cases",
          d15 <= 5 and sum(r["outside15"] for r in rest) > 0.9 * n_out,
          f"more than TOI_ALLOWED_OVERLAP ({1000 * TOI_OVERLAP:.0f} mm) deep at some tick end in {d15} of 1200 (deepest: box {1000 * square['box']['deep']:.2f} mm, capsule "
          f"{1000 * square['capsule']['deep']:.2f} mm, hull {1000 * square['hull']['deep']:.2f} mm); of the other cases of the three shapes {sum(r['outside15'] for r in rest)} are outside")
    moved = min(turned["moved"], min(r["moved"] for r in square.values()))
    check("in every case that ends a tick more than TOI_ALLOWED_OVERLAP deep, the body moves more than SPECULATIVE_MARGIN in that tick: it is a swept body there "
          "(MATH 10.2), so the depth is this model's and not the engine's", turned["deep15"] + d15 > 0 and moved > SPEC_MARGIN,
          f"{turned['deep15']} turned boxes and {d15} square-on case: the body's travel along the plate's normal in that tick is {1000 * moved:.0f} mm or more; "
          f"the deepest turned box is {1000 * turned['deep']:.1f} mm inside the plate with no sweep")
    slow = [judge(list(cases(kind, 150, 1080 + seed, v_max=2.0))) for kind, seed in shapes[1:]]
    print(f"    the same three shapes with the plate at 1 to 2 m/s only (150 cases each): outside in {' + '.join(str(r['outside']) for r in slow)}; up to "
          f"{max(r['hi'] for r in slow):.3f} of the plate's speed. The excess is a share of the plate's speed, so fewer cases pass 0.1 m/s.")
    if FULL:
        # ---- why: what the two parts of the solver do (not what MATH says; to find the cause)
        print("    why (the same three shapes; the first 40 cases of each for the first line, the first 100 for the others). The first three")
        print("    lines are NOT the solver MATH describes; they are here to find the cause:")
        sub = {key: [judge(list(cases(kind, n, 1080 + seed)), **how) for kind, seed in shapes[1:]]
               for key, n, how in (("many, no 9.6", 40, dict(passes=64, rest_pass="skip")), ("many", 100, dict(passes=16)),
                                   ("one, no 9.6", 100, dict(rest_pass="skip")), ("math", 100, dict()))}
        for key, label in (("many, no 9.6", "64 solve and relax passes per substep, and no pass of 9.6 for this pair (restitution 0)"),
                           ("many", "16 solve and relax passes per substep, the pass of 9.6 as it is written"),
                           ("one, no 9.6", "one pass per substep (MATH 8.6), and no pass of 9.6 for this pair"),
                           ("math", "one pass per substep and the pass of 9.6: the solver as MATH has it")):
            rs = sub[key]
            print(f"      {label}: outside in {sum(r['outside'] for r in rs)} of {sum(r['n'] for r in rs)}; at most {max(max(r['over'] for r in rs), 0.0):.3f} m/s above the "
                  f"plate's speed; spin at most {max(r['spin'] for r in rs):.1f} rad/s; deepest overlap {1000 * max(r['deep'] for r in rs):.2f} mm")
        count = {key: sum(r["outside"] for r in rs) for key, rs in sub.items()}
        check("the speed rule is right for this scene: with the solve run to the end and no restitution pass at e = 0, every body has the plate's speed",
              count["many, no 9.6"] == 0 and max(r["over"] for r in sub["many, no 9.6"]) < 0.05 and min(r["lo"] for r in sub["many, no 9.6"]) > 0.999,
              f"0 of 120 outside; from {min(r['lo'] for r in sub['many, no 9.6']):.5f} of the plate's speed to {max(r['over'] for r in sub['many, no 9.6']):.3f} m/s above it")
        check("two causes, both in the solver as it is written: one pass per substep (the larger part), and the pass of 9.6 run for a pair with restitution 0",
              count["one, no 9.6"] > 3 * count["many"] > 0 and count["math"] > 3 * count["many"],
              f"one pass and no pass of 9.6: {count['one, no 9.6']} of 300; 16 passes with the pass of 9.6: {count['many']} of 300; both as MATH has them: {count['math']} of 300")
    else:
        not_run("T", "the cause of O-4: the same cases with 64 and with 16 solve and relax passes per substep, and without the pass of MATH 9.6 "
                     "(about 3 minutes)", 2)
    other = {kind: judge(list(cases(kind, 100, 1080 + seed)), row="shifted") for kind, seed in shapes}
    check("the same with the other reading of the normal row inside the slop band (section R): the sphere holds, the three other shapes do not",
          other["sphere"]["outside"] == 0 and all(other[k]["outside"] > 0 for k in ("box", "capsule", "hull")),
          f"outside: sphere {other['sphere']['outside']}, box {other['box']['outside']}, capsule {other['capsule']['outside']}, hull {other['hull']['outside']} of 100 each")
    flat = push_run([((0.0, 0.0, 0.0), 0.5)], (0.1,) * 3, 1.0, (0.0, 0.0, 0.0, 1.0), 20.0, 0.3, 60)
    one_d = plate_push(20.0, 0.3, 1.0, 1.0 / 60, 4, SPEC_MARGIN + 20.0 / 60)
    check("a sphere in this model and the one-dimensional model of section J agree on the speed after the push (20 m/s, 0.3 m, 60 Hz)",
          abs(flat[0][-1][0] - one_d[2] / 20.0) < 1e-9, f"{flat[0][-1][0]:.6f} and {one_d[2] / 20.0:.6f} of the plate's speed")


# ================================================================= U. the friction rule at the limit from fix run 5 on (D-022)
class LawProbe:
    """Sees every solve of rule 'spec' that ends at the limit (friction_limit calls it). Keeps their number, the largest
    condition number of K_t among them and, for every `every`-th one, the angle between the rule's result and the
    bisection's (exact_limit) and how far the size is from L."""

    def __init__(self, every=1):
        self.every, self.calls, self.compared = every, 0, 0
        self.kappa, self.angle, self.size = 1.0, 0.0, 0.0

    def __call__(self, jt, s, k11, k12, k22, lim, got):
        self.calls += 1
        tr, dd = k11 + k22, math.sqrt((k11 - k22) ** 2 + 4.0 * k12 * k12)
        self.kappa = max(self.kappa, (tr + dd) / (tr - dd))
        if self.calls % self.every:
            return
        det = k11 * k22 - k12 * k12
        jstar = (jt[0] - (k22 * s[0] - k12 * s[1]) / det, jt[1] - (k11 * s[1] - k12 * s[0]) / det)
        if lim <= 1e-12 * math.hypot(jstar[0], jstar[1]):      # a limit of (next to) nothing has no direction to compare
            return
        ref = exact_limit(k11, k12, k22, jstar, lim)
        self.compared += 1
        self.angle = max(self.angle, math.degrees(math.atan2(abs(got[0] * ref[1] - got[1] * ref[0]), got[0] * ref[0] + got[1] * ref[1])))
        self.size = max(self.size, abs(math.hypot(got[0], got[1]) / lim - 1.0))


def probed(every, fn):
    """Runs fn() with a LawProbe in place. Returns (fn's result, the probe)."""
    global LAW_PROBE
    probe = LawProbe(every)
    LAW_PROBE = probe
    try:
        out = fn()
    finally:
        LAW_PROBE = None
    return out, probe


def kt_of(kappa, turn, factor=1.0):
    """A K_t with condition number kappa: factor * R diag(1, 1 / kappa) R^T, R a turn by `turn`. Returns (k11, k12, k22)."""
    c, s = math.cos(turn), math.sin(turn)
    return factor * (c * c + s * s / kappa), factor * c * s * (1.0 - 1.0 / kappa), factor * (s * s + c * c / kappa)


def kt_kappa(k11, k12, k22):
    tr, dd = k11 + k22, math.sqrt((k11 - k22) ** 2 + 4.0 * k12 * k12)
    return (tr + dd) / (tr - dd)


def angle2(a, b):
    return math.degrees(math.atan2(abs(a[0] * b[1] - a[1] * b[0]), a[0] * b[0] + a[1] * b[1]))


def law_w_size(k11, k12, k22, jstar, lim, c):
    """|w(c)| of friction_law, computed apart from it: w = (ell K_t + c I)^-1 K_t u."""
    size = math.hypot(jstar[0], jstar[1])
    u0, u1, ell = jstar[0] / size, jstar[1] / size, lim / size
    e0, e1 = k11 * u0 + k12 * u1, k12 * u0 + k22 * u1
    m11, m12, m22 = ell * k11 + c, ell * k12, ell * k22 + c
    det = m11 * m22 - m12 * m12
    return math.hypot((m22 * e0 - m12 * e1) / det, (m11 * e1 - m12 * e0) / det)


def law_table(kappa, rng, count, steps_list):
    """`count` random solves over the limit with a K_t of condition number `kappa`: any turn of its axes, a factor from
    1e-3 to 1e3, L from 1e-3 to 1e3, |j*| / L from 1.001 to 1e6 (even in the logarithm), j* in any direction.
    Returns (per number of steps: the largest angle in degrees between friction_law's result and the bisection's; 0
    steps is the direction of j*, which is branch 3 of fix runs 2 to 4;
    the number of samples in which some step count is further off than the one before it by more than rounding;
    the number of samples in which an iterate has passed the root or c has fallen; the largest | |j_t| / L - 1 |)."""
    worst = {n: 0.0 for n in steps_list}
    not_monotone = passed = 0
    size_err = 0.0
    for _ in range(count):
        k11, k12, k22 = kt_of(kappa, rng.uniform(0.0, math.pi), 10 ** rng.uniform(-3, 3))
        lim = 10 ** rng.uniform(-3, 3)
        ratio, phi = 1.0 + 10 ** rng.uniform(-3, 6), rng.uniform(0.0, 2 * math.pi)
        jstar = (lim * ratio * math.cos(phi), lim * ratio * math.sin(phi))
        ref = exact_limit(k11, k12, k22, jstar, lim)
        last = None
        for n in steps_list:
            if n == 0:
                got = jstar
            else:
                trace = []
                got, _ = friction_law(jstar, (0.0, 0.0), k11, k12, k22, lim, steps=n, trace=trace)
                size_err = max(size_err, abs(math.hypot(got[0], got[1]) / lim - 1.0))
                if n == steps_list[-1]:
                    sizes = [law_w_size(k11, k12, k22, jstar, lim, c) for c in trace]
                    # before the root |w| > 1; an iterate that had passed it would have |w| < 1. c may only rise.
                    passed += any(w < 1.0 - 1e-9 for w in sizes) or any(b < a * (1.0 - 1e-9) for a, b in zip(trace, trace[1:]))
            off = angle2(got, ref)
            worst[n] = max(worst[n], off)
            if last is not None and off > last + 1e-9:
                not_monotone += 1
            last = off
    return worst, not_monotone, passed, size_err


def friction_law_f32(jt, s, k11, k12, k22, lim, steps=FRICTION_NEWTON_STEPS):
    """friction_law with every operation rounded to single precision (f32 of this script: IEEE binary32, round to
    nearest). The operations and their order are friction_law's, one for one. Computing + - * / and sqrt in double and
    rounding the result once gives the correctly rounded single result, so this is what an f32 implementation with the
    same order of operations returns. It is a model of the arithmetic, not engine code."""
    f = f32
    det = f(f(k11 * k22) - f(k12 * k12))
    i11, i12, i22 = f(k22 / det), f(-k12 / det), f(k11 / det)
    n0, n1 = f(jt[0] - f(f(i11 * s[0]) + f(i12 * s[1]))), f(jt[1] - f(f(i12 * s[0]) + f(i22 * s[1])))
    size2 = f(f(n0 * n0) + f(n1 * n1))
    if size2 <= f(lim * lim):
        return (n0, n1), "stick"
    inv = f(1.0 / f(math.sqrt(size2)))
    u0, u1, ell = f(n0 * inv), f(n1 * inv), f(lim * inv)
    e0, e1 = f(f(k11 * u0) + f(k12 * u1)), f(f(k12 * u0) + f(k22 * u1))
    c = f(f(1.0 - ell) / f(f(u0 * f(f(i11 * u0) + f(i12 * u1))) + f(u1 * f(f(i12 * u0) + f(i22 * u1)))))
    a11, a12, a22 = f(ell * k11), f(ell * k12), f(ell * k22)
    for _ in range(steps - 1):
        m11, m22 = f(a11 + c), f(a22 + c)
        r = f(1.0 / f(f(m11 * m22) - f(a12 * a12)))
        w0, w1 = f(f(f(m22 * e0) - f(a12 * e1)) * r), f(f(f(m11 * e1) - f(a12 * e0)) * r)
        p00, p01, p11 = f(w0 * w0), f(w0 * w1), f(w1 * w1)
        nw2 = f(p00 + p11)
        den = f(f(f(f(m22 * p00) - f(f(2.0 * a12) * p01)) + f(m11 * p11)) * r)
        c = f(c + f(f(f(f(math.sqrt(nw2)) - 1.0) * nw2) / den))
    m11, m22 = f(a11 + c), f(a22 + c)
    r = f(1.0 / f(f(m11 * m22) - f(a12 * a12)))
    w0, w1 = f(f(f(m22 * e0) - f(a12 * e1)) * r), f(f(f(m11 * e1) - f(a12 * e0)) * r)
    g = f(lim / f(math.sqrt(f(f(w0 * w0) + f(w1 * w1)))))
    return (f(g * w0), f(g * w1)), "limit"


def law_table_f32(kappa, rng, count, steps_list):
    """As law_table, with the inputs rounded to single precision first and friction_law_f32 in place of friction_law.
    The reference is the bisection in double precision on the same rounded inputs. Returns (per number of steps the
    largest angle in degrees; results that are not finite; the largest | |j_t| / L - 1 |; samples used)."""
    worst = {n: 0.0 for n in steps_list}
    bad = used = 0
    size_err = 0.0
    for _ in range(count):
        k11, k12, k22 = (f32(x) for x in kt_of(kappa, rng.uniform(0.0, math.pi), 10 ** rng.uniform(-3, 3)))
        lim = f32(10 ** rng.uniform(-3, 3))
        ratio, phi = 1.0 + 10 ** rng.uniform(-3, 6), rng.uniform(0.0, 2 * math.pi)
        jstar = (f32(lim * ratio * math.cos(phi)), f32(lim * ratio * math.sin(phi)))
        if math.hypot(jstar[0], jstar[1]) <= lim * (1.0 + 1e-6):       # within rounding of the limit: either branch is right
            continue
        ref = exact_limit(k11, k12, k22, jstar, lim)
        used += 1
        for n in steps_list:
            got, branch = friction_law_f32(jstar, (0.0, 0.0), k11, k12, k22, lim, n)
            if branch != "limit" or not (math.isfinite(got[0]) and math.isfinite(got[1])):
                bad += 1
                continue
            worst[n] = max(worst[n], angle2(got, ref))
            size_err = max(size_err, abs(math.hypot(got[0], got[1]) / lim - 1.0))
    return worst, bad, size_err, used


def stack_run(count, side, mu_s, mu_k, rule, ticks, hz=60, nsub=4, start_depth=0.0, density=1000.0, trace=None, row="shifted",
              hertz=None, branches=None, column=False, speed_trace=None):
    """`count` cubes of side `side` stacked on the static plane y = 0: KT-2's and AT-09-01's scene, in double precision.
    Interface i lies between cube i - 1 (the ground for i = 0) and cube i. Its manifold is four points, the corners of the
    upper cube's bottom face (what face clipping gives while the cubes are aligned, MATH 6.5), each with one anchor fixed
    in each of the two bodies; the normal is +y. The separation is recomputed from the current poses in every substep
    (MATH 8.4). The tick is contact_run's (MATH 8.5), with two bodies per point; points are visited by interface from the
    ground up, then by corner (8.5's fixed order). Gravity 9.81 along -y. Every interface starts `start_depth` deep (0:
    touching, as KT-2 places the cubes). hertz: the contact frequency, CONTACT_HERTZ if None.
    Simplifications, stated: the anchors and the normal are never rebuilt (an engine clips again every tick); the
    normal stays +y when the cubes lean; no sleeping; double precision.
    trace: receives the list of cube centres per tick end. Returns (deepest overlap of any point at a tick end, largest
    linear speed at the end, largest angular speed at the end).
    column=True (fix run 6, section V): THE SINK ALONE. Each interface has ONE contact point, under the centres of the
    cubes, in place of the four corners. A row through the centres has k = 1/m at the ground and 2/m between two cubes
    (MATH 8.1), it carries the whole load, and so it rests F k / w^2 deep: exactly as deep as the four corner rows, which
    have four times the k and a quarter of the load each (MATH 8.3). No impulse has a lever arm, so no cube can turn or
    move sideways. This is not KT-2's scene (a real manifold has the corners): it shows how fast a stack sinks to its
    rest depth when it does not lean. speed_trace: receives (largest linear speed, largest angular speed) per tick end."""
    a = side / 2.0
    mass = density * side ** 3
    inv_m, inv_i = 1.0 / mass, 6.0 / (mass * side * side)        # a cube's inertia tensor is (m s^2 / 6) times the identity
    h = 1.0 / hz / nsub
    bias_rate, mass_scale, impulse_scale = soft(R_HERTZ if hertz is None else hertz, R_ZETA, h)
    n = (0.0, 1.0, 0.0)
    t1, t2 = tangent_basis(n)
    cr, dt = cross, dot
    x = [[0.0, a + side * i - start_depth * (i + 1), 0.0] for i in range(count)]
    q = [(0.0, 0.0, 0.0, 1.0)] * count
    v = [[0.0, 0.0, 0.0] for _ in range(count)]
    w = [[0.0, 0.0, 0.0] for _ in range(count)]
    pts = [(i, cx, cz) for i in range(count) for cx in (-a, a) for cz in (-a, a)]          # (upper body, corner)
    if column:
        pts = [(i, 0.0, 0.0) for i in range(count)]                                         # one point under the centres
    jn = [0.0] * len(pts)
    stored = [(0.0, 0.0, 0.0)] * len(pts)
    was_above = [None] * len(pts)                                 # MATH 9.3's flag; None: the point is new
    deepest = 0.0

    def vel(b, r):
        return (v[b][0] + w[b][1] * r[2] - w[b][2] * r[1], v[b][1] + w[b][2] * r[0] - w[b][0] * r[2], v[b][2] + w[b][0] * r[1] - w[b][1] * r[0])

    def rel_vel(k, arms):
        b = pts[k][0]
        ra, rb = arms[k]
        return vel(b, rb) if ra is None else sub(vel(b, rb), vel(b - 1, ra))

    def push(b, r, p, sign):
        v[b][0] += sign * p[0] * inv_m; v[b][1] += sign * p[1] * inv_m; v[b][2] += sign * p[2] * inv_m
        t = cr(r, p)
        w[b][0] += sign * t[0] * inv_i; w[b][1] += sign * t[1] * inv_i; w[b][2] += sign * t[2] * inv_i

    for _tick in range(ticks):
        rots = [qmat(qq) for qq in q]
        arms, pre, mus, kin = [], [], [], []
        for k, (b, cx, cz) in enumerate(pts):
            rb = mat_vec(rots[b], (cx, -a, cz))
            ra = mat_vec(rots[b - 1], (cx, a, cz)) if b > 0 else None
            arms.append((ra, rb))

            def kk(p_, q_):
                val = dt(p_, q_) * inv_m + dt(cr(rb, p_), cr(rb, q_)) * inv_i
                if ra is not None:
                    val += dt(p_, q_) * inv_m + dt(cr(ra, p_), cr(ra, q_)) * inv_i
                return val
            pre.append((kk(n, n), kk(t1, t1), kk(t1, t2), kk(t2, t2)))
            rel = rel_vel(k, arms)
            above = math.hypot(dt(rel, t1), dt(rel, t2)) > STATIC_FRICTION_SPEED
            kin.append(above and (was_above[k] is None or was_above[k]))      # 9.3: two tick starts in a row; a new point by its slip alone
            was_above[k] = above
            mus.append(mu_k if kin[-1] else mu_s)
        jt = [(dt(j, t1), dt(j, t2)) for j in stored]

        def apply(k, p):
            b = pts[k][0]
            ra, rb = arms[k]
            push(b, rb, p, 1.0)
            if ra is not None:
                push(b - 1, ra, p, -1.0)

        def separations():
            now = [qmat(qq) for qq in q]
            out = []
            for b, cx, cz in pts:
                top = x[b][1] + dt(now[b][1], (cx, -a, cz))
                out.append(top - (x[b - 1][1] + dt(now[b - 1][1], (cx, a, cz))) if b > 0 else top)
            return out

        def solve(bias, seps):
            for k in range(len(pts)):
                kn, k11, k12, k22 = pre[k]
                vn = rel_vel(k, arms)[1]
                s = seps[k] + R_SLOP
                if row == "math84" and s > R_SLOP:
                    dj = -(vn + (s - R_SLOP) / h) / kn
                elif row != "math84" and s > 0.0:
                    dj = -(vn + s / h) / kn
                elif bias:
                    dj = -mass_scale / kn * (vn + max(bias_rate * s, -R_PUSH)) - impulse_scale * jn[k]
                else:
                    dj = -vn / kn
                new = max(jn[k] + dj, 0.0)
                apply(k, (0.0, new - jn[k], 0.0))
                jn[k] = new
                rel = rel_vel(k, arms)
                nj, branch = friction_limit(rule, jt[k], (dt(rel, t1), dt(rel, t2)), k11, k12, k22, mus[k] * jn[k], kin[k])
                if branches is not None:
                    branches[branch] = branches.get(branch, 0) + 1
                apply(k, tuple(t1[c] * (nj[0] - jt[k][0]) + t2[c] * (nj[1] - jt[k][1]) for c in range(3)))
                jt[k] = nj
        for _ in range(nsub):
            for b in range(count):
                v[b][1] -= 9.81 * h
            for k in range(len(pts)):
                apply(k, tuple(n[c] * jn[k] + t1[c] * jt[k][0] + t2[c] * jt[k][1] for c in range(3)))
            solve(True, separations())
            for b in range(count):
                x[b][0] += v[b][0] * h; x[b][1] += v[b][1] * h; x[b][2] += v[b][2] * h
                q[b] = qnorm(qmul(qexp(w[b], h), q[b]))
            solve(False, separations())
        stored = [tuple(jt[k][0] * t1[c] + jt[k][1] * t2[c] for c in range(3)) for k in range(len(pts))]
        deepest = max(deepest, -min(separations()))
        if trace is not None:
            trace.append([tuple(p_) for p_ in x])
        if speed_trace is not None:
            speed_trace.append((max(norm(tuple(vv)) for vv in v), max(norm(tuple(ww)) for ww in w)))
    return deepest, max(norm(tuple(vv)) for vv in v), max(norm(tuple(ww)) for ww in w)


def stack_stable(count, hertz, side=0.5, g=9.81):
    """Statics, apart from stack_run: is a stack of `count` cubes stable against leaning while every corner carries
    load? A soft contact point is a spring of stiffness m_eff w^2 (MATH 8.3), m_eff = m / 4 for a cube's corner on the
    ground and m / 8 between two cubes, so an interface resists a lean by K_0 = m w^2 a^2 (ground) or m w^2 a^2 / 2 per
    radian (a: half the side). With lean angles phi_i the potential is
    1/2 sum K_i (phi_i - phi_{i-1})^2 - (m g s / 2) sum (count - i - 1/2) phi_i^2. Stable where that form is positive
    definite (Cholesky). It ignores friction, the slop and everything dynamic: an estimate of where the edge is."""
    w2, a = (2 * math.pi * hertz) ** 2, side / 2
    k0, k1 = w2 * a * a, w2 * a * a / 2                           # per unit mass
    mat = [[0.0] * count for _ in range(count)]
    for i in range(count):
        ki = k0 if i == 0 else k1
        mat[i][i] += ki
        if i > 0:
            mat[i - 1][i - 1] += ki
            mat[i][i - 1] -= ki
            mat[i - 1][i] -= ki
        mat[i][i] -= g * side * (count - i - 0.5)
    low = [[0.0] * count for _ in range(count)]
    for i in range(count):
        for j in range(i + 1):
            acc = mat[i][j] - sum(low[i][k] * low[j][k] for k in range(j))
            if i == j:
                if acc <= 0.0:
                    return False
                low[i][j] = math.sqrt(acc)
            else:
                low[i][j] = acc / low[j][j]
    return True


def stay_fails(cases, rule, hz, row="shifted", sep="tick"):
    """Stay cases of AT-08-03 run with one rule at one tick rate. Returns (the indices that fail the stay rule: 1 mm or
    more in the settling or in the 5 s after it; of those, the ones that still move 1 mm or more after the settling;
    the runs: (largest move after the settling, largest move in the settling) per case)."""
    runs = [incline_run(c, rule, hz=hz, row=row, sep=sep) for c in cases]
    fail = [i for i, (after, during) in enumerate(runs) if after >= 1e-3 or during >= 1e-3]
    return fail, [i for i in fail if runs[i][0] >= 1e-3], runs


O1_HEIGHT_SHARE = 0.94      # D-023, point 2: "box height within 6% of the tallest allowed"
O1_SLOPE_DEG = 19.0         # "slope under 19 degrees"
O1_TAN_SHARE = 0.86         # "tan/mu_s above 0.86"


def in_o1_group(c):
    """True if a stay case of AT-08-03 is in the group that D-023, point 2, made PROVISIONAL at 60 Hz ticks (ACCEPTANCE.md
    section 1, the table): its height c is at least 0.94 of the tallest height the stay range allows for it, which is
    b / (1.5 max(tan(theta), mu_k)) with b the smaller base side; its slope is under 19 degrees; and tan(theta) / mu_s is
    above 0.86. The three numbers are the user's. This function does not look at any result."""
    tan = math.tan(c[1])
    tallest = 2 * min(c[4][0], c[4][2]) / (1.5 * max(tan, c[3]))
    return 2 * c[4][1] >= O1_HEIGHT_SHARE * tallest and math.degrees(c[1]) < O1_SLOPE_DEG and tan / c[2] > O1_TAN_SHARE


def case_text(c):
    tan = math.tan(c[1])
    room = 2 * min(c[4][0], c[4][2]) / (2 * c[4][1]) / (1.5 * max(tan, c[3]))
    return f"slope {math.degrees(c[1]):.1f} deg, tan/mu_s {tan / c[2]:.4f}, mu_k/mu_s {c[3] / c[2]:.3f}, base/height {room:.2f} of its limit"


def section_u():
    print("\nU. The friction rule at the limit from fix run 5 on (D-022; MATH 9.1 to 9.3; AT-08-03, AT-08-04, AT-09-01; MATH 8.7 scene 5)")
    print("   Rule 'spec' is friction_law: inside the limit the 2x2 solve; over it the exact law for one point, by")
    print(f"   {FRICTION_NEWTON_STEPS} Newton steps from a fixed start, with no early exit. The reference is the same law solved by bisection")
    print("   (exact_limit, 200 halvings), which shares no step with it. Models in double precision; no engine.")
    print("   From fix run 6 on (review 4, finding m1; D-023, point 2) U4, U5 and U6 read the contact as MATH 8.4 writes it: the soft")
    print("   row word for word, and the separation of a box corner from the CURRENT poses (READ_84). Up to fix run 5 this model")
    print("   read the separation with the rotation of the tick start. Lines that still use that older reading say so.")
    g = 9.81

    # ---- U1. the rule against the bisection, by how uneven K_t is
    steps = (0, 1, 2, 3, 4, 5, 6, 8)
    kappas = (1.0, 1.5, 2.2, 4.0, 7.0, 10.0, 16.0, 30.0, 100.0, 1000.0, 1e4, 1e6)
    table = {kappa: law_table(kappa, random.Random(int(kappa * 10)), 4000, steps) for kappa in kappas}
    print("  [model] U1. Largest angle, in degrees, between the rule's impulse and the exact one, after N Newton steps. kappa is the")
    print("          condition number of K_t (1: a point under the centre of mass; 2.2: a cube's corner; 7: the most a box can have).")
    print("          4,000 random solves per row: any direction of j*, |j*| / L from 1.001 to 1e6, L and K_t's size over six decades.")
    print("          EVERY ENTRY IS THE LARGEST VALUE IN THOSE 4,000 SAMPLES. It is a sample maximum and not a bound (review 4, finding m3).")
    print("          N = 0 is the direction of j*: branch 3 of fix runs 2 to 4.")
    print("      kappa      " + "".join(f"N = {n:<8d}" for n in steps))
    for kappa in kappas:
        print(f"      {kappa:<10g} " + "".join(f"{table[kappa][0][n]:<12.2e}" for n in steps))
    low = [k for k in kappas if k <= 1e4]
    check("Newton from the left never passes the root and never moves away from it: no step makes the direction worse, |w| stays at or above 1 "
          "and c only rises (kappa up to 1e4, 44,000 solves, 8 steps each)",
          all(table[k][1] == 0 and table[k][2] == 0 for k in low),
          f"samples with a step that is worse: {sum(table[k][1] for k in low)}; with an iterate past the root: {sum(table[k][2] for k in low)}")
    print(f"    at kappa 1e6 the root is reached to rounding and c then moves by rounding (this model computes in double): {table[1e6][1]} of 4,000")
    print(f"      samples have a later step further off by more than 1e-9 degrees, {table[1e6][2]} have c falling by more than 1e-9 of itself")
    n5 = FRICTION_NEWTON_STEPS
    check(f"{n5} steps: the direction is exact to rounding for every K_t a box can have, within 1e-9 degrees up to kappa 16 and within 1e-5 up to 30",
          all(table[k][0][n5] < 1e-12 for k in (1.0, 1.5, 2.2, 4.0, 7.0)) and table[10.0][0][n5] < 1e-12 and table[16.0][0][n5] < 1e-9
          and table[30.0][0][n5] < 1e-5,
          f"kappa 7: {table[7.0][0][n5]:.1e}; 10: {table[10.0][0][n5]:.1e}; 16: {table[16.0][0][n5]:.1e}; 30: {table[30.0][0][n5]:.1e} degrees")
    check(f"{n5} steps where K_t is more uneven, THE LARGEST IN THIS SAMPLE of 4,000 per row (the numbers of MATH 9.1's table; a sample maximum, "
          "not a bound): under 0.005 degrees at kappa 100, about 1 at 1,000, 4.3 at 1e4, 5.9 at 1e6",
          0.003 < table[100.0][0][n5] < 0.005 and 0.9 < table[1000.0][0][n5] < 1.1 and 4.2 < table[1e4][0][n5] < 4.4 and 5.8 < table[1e6][0][n5] < 6.0,
          f"{table[100.0][0][n5]:.5f}, {table[1000.0][0][n5]:.3f}, {table[1e4][0][n5]:.2f}, {table[1e6][0][n5]:.2f} degrees; with 0 steps (branch 3 of "
          f"fix run 4) {table[100.0][0][0]:.1f}, {table[1000.0][0][0]:.1f}, {table[1e4][0][0]:.1f}, {table[1e6][0][0]:.1f}")
    # Review 4, finding m3 (fix run 6): the maxima above move with the sample. Four more samples of 4,000 per row, with other seeds,
    # and the review's own rerun (its numbers are copied from the review, P01-fresh-context-REVIEW-4.md, finding m3; they are not computed here).
    high = (16.0, 30.0, 100.0, 1000.0, 1e4, 1e6)
    review4 = {16.0: 6.84e-10, 30.0: 1.08e-6, 100.0: 3.84e-3, 1000.0: 1.04, 1e4: 4.04, 1e6: 7.50}
    more = {kappa: [table[kappa][0][n5]] + [law_table(kappa, random.Random(9000 + 97 * seed + int(kappa)), 4000, (n5,))[0][n5] for seed in range(4)] for kappa in high}
    print(f"    review 4, finding m3: the same column ({n5} steps) in five samples of 4,000 solves each (the first is the table's), the largest of the 20,000,")
    print("    and the largest in review 4's own sample of 4,000 (copied from the review):")
    for kappa in high:
        print(f"      kappa {kappa:<9g} " + "  ".join(f"{v:.2e}" for v in more[kappa]) + f"   largest in 20,000: {max(more[kappa]):.2e}   review 4: {review4[kappa]:.2e}")
    spread = {kappa: max(more[kappa]) / min(more[kappa]) for kappa in high}
    check("m3 reproduced: the table's entries are sample maxima. From kappa 1,000 up the largest error moves by more than 5% from one sample of 4,000 "
          "to the next, and review 4's largest at kappa 1e6 (7.5 degrees) is above the table's 5.9",
          all(spread[kappa] > 1.05 for kappa in (1000.0, 1e4, 1e6)) and review4[1e6] > table[1e6][0][n5] + 1.0,
          "largest / smallest of the five samples: " + ", ".join(f"kappa {kappa:g}: {spread[kappa]:.2f}" for kappa in high))
    check("0 steps is branch 3 of fix runs 2 to 4, and it is what M2 found: 22 degrees off at a cube corner's kappa, 48.6 at a box's largest",
          abs(table[2.2][0][0] - 22.0) < 0.1 and abs(table[7.0][0][0] - 48.6) < 0.1, f"{table[2.2][0][0]:.2f} and {table[7.0][0][0]:.2f} degrees")
    size_err = max(table[k][3] for k in kappas)
    check("the size of the impulse is L to rounding whatever error is left in the direction (the last line scales it)", size_err < 1e-15,
          f"largest | |j_t| / L - 1 | over all rows and step counts: {size_err:.1e}")
    # the law itself, apart from the bisection: the impulse returned has size L and is opposite to the slip it leaves
    rng = random.Random(51)
    worst_opp = worst_c1 = worst_wrong = 0.0
    for _ in range(2000):
        k11, k12, k22 = kt_of(rng.uniform(1.0, 7.0), rng.uniform(0.0, math.pi), 10 ** rng.uniform(-3, 3))
        lim = 10 ** rng.uniform(-3, 3)
        ratio, phi = 1.0 + 10 ** rng.uniform(-3, 4), rng.uniform(0.0, 2 * math.pi)
        jt = (lim * rng.uniform(0.0, 3.0) * math.cos(phi + 1.0), lim * rng.uniform(0.0, 3.0) * math.sin(phi + 1.0))
        jstar = (lim * ratio * math.cos(phi), lim * ratio * math.sin(phi))
        d0, d1 = jt[0] - jstar[0], jt[1] - jstar[1]                               # j* = j_t - K_t^-1 s, so s = K_t (j_t - j*)
        slip = (k11 * d0 + k12 * d1, k12 * d0 + k22 * d1)
        trace = []
        got, _ = friction_law(jt, slip, k11, k12, k22, lim, trace=trace)
        left = (slip[0] + k11 * (got[0] - jt[0]) + k12 * (got[1] - jt[1]), slip[1] + k12 * (got[0] - jt[0]) + k22 * (got[1] - jt[1]))
        worst_opp = max(worst_opp, angle2(got, (-left[0], -left[1])))
        # step 1 as the text writes it out, against one Newton step on 1 / |w(c)| = 1 from c = 0 with the slope by a central
        # difference. 1 / |w(c)| bends on the scale ell * (K_t's smaller eigenvalue), and it is defined down to minus that
        # value, so the step of the difference is a small share of it (a share of c itself is far too coarse when ell is small).
        half = (k11 + k22) / 2.0
        lam_min = half - math.sqrt((k11 - k22) ** 2 / 4.0 + k12 * k12)
        hstep = 1e-4 * (lim / (lim * ratio)) * lam_min
        slope = (1.0 / law_w_size(k11, k12, k22, jstar, lim, hstep) - 1.0 / law_w_size(k11, k12, k22, jstar, lim, -hstep)) / (2.0 * hstep)
        worst_c1 = max(worst_c1, abs((1.0 - 1.0 / law_w_size(k11, k12, k22, jstar, lim, 0.0)) / slope / trace[0] - 1.0))
        wrong = (1.0 - 1.0 / ratio) / (math.cos(phi) * (k11 * math.cos(phi) + k12 * math.sin(phi)) + math.sin(phi) * (k12 * math.cos(phi) + k22 * math.sin(phi)))
        worst_wrong = max(worst_wrong, abs((1.0 - 1.0 / law_w_size(k11, k12, k22, jstar, lim, 0.0)) / slope / wrong - 1.0))
    check("the impulse the rule returns opposes the slip it leaves: Coulomb's law for that point, with a stored impulse and a slip "
          "given (2,000 box-like points, kappa 1 to 7)", worst_opp < 1e-8, f"largest angle between j_t and minus the slip left: {worst_opp:.1e} degrees")
    check("step 1 written out, c = (1 - ell) / (u . K_t^-1 u), is Newton's first step from c = 0 (slope by a central difference); "
          "the same line with K_t in place of its inverse is not", worst_c1 < 1e-6 and worst_wrong > 0.1,
          f"largest relative difference {worst_c1:.1e}; with u . K_t u in the line: {worst_wrong:.2f}")
    # The cost of the rule, counted by running it on numbers that count (fix run 5, with finding m4 in mind: the documents'
    # count was made by hand from the lines of 9.1, and nothing held it against the rule).
    (b_in, ops_in), (b_over, ops_over) = friction_law_ops(1e9), friction_law_ops(0.5)
    extra = {kind: ops_over[kind] - ops_in[kind] for kind in ops_over}
    four = lambda c: c["mul"] + c["add"] + c["div"] + c["sqrt"]
    passes = 2 * 4                 # 4 substeps (MATH 8.6); one solve pass and one relax pass in each substep (MATH 8.5, 8.6)
    check("the cost of the rule, counted by running it on numbers that count their operations: inside the limit 12 per pass and one "
          "comparison; over the limit 166 more per pass (96 multiplications, 52 additions and subtractions, 12 divisions, 6 square "
          "roots), which is 1,328 per tick at 8 passes; the count does not depend on the data (no branch but the one comparison)",
          b_in == "stick" and b_over == "limit" and four(ops_in) == 12 and ops_in["cmp"] == ops_over["cmp"] == 1 and ops_in["neg"] == ops_over["neg"] == 0
          and (extra["mul"], extra["add"], extra["div"], extra["sqrt"]) == (96, 52, 12, 6) and four(extra) == 166 and passes == 8 and passes * four(extra) == 1328
          and friction_law_ops(1e-9)[1] == ops_over and friction_law_ops(0.0)[1] == ops_over,
          f"inside: {ops_in['mul']} multiplications and {ops_in['add']} additions and subtractions; over, in addition: {extra['mul']} + {extra['add']} + "
          f"{extra['div']} + {extra['sqrt']} = {four(extra)} per pass, {passes * four(extra):,} per tick at {passes} passes ({passes * extra['div']} divisions, "
          f"{passes * extra['sqrt']} square roots). Counted, not timed")
    k11, k12, k22 = kt_of(2.2, 0.7)
    sizes, factors = (1e-150, 1e-30, 1.0, 1e30, 1e100, 1e150), (1e-6, 1.0, 1e6)
    zero_ok, worst_size, n_zero, n_size = True, 0.0, 0, 0
    for size in sizes:
        for kf in factors:
            got, branch = friction_law((size * 0.6, size * 0.8), (0.0, 0.0), k11 * kf, k12 * kf, k22 * kf, 0.0)
            zero_ok, n_zero = zero_ok and branch == "limit" and got == (0.0, 0.0), n_zero + 1
            for lim in (1e-300, 1e-100, 1e-30, 1.0, 1e30, 1e100):
                if lim < size:
                    got, branch = friction_law((size * 0.6, size * 0.8), (0.0, 0.0), k11 * kf, k12 * kf, k22 * kf, lim)
                    err = abs(math.hypot(got[0], got[1]) / lim - 1.0) if branch == "limit" else float("inf")
                    worst_size, n_size = max(worst_size, err), n_size + 1
    check("L = 0 gives exactly the zero vector with no special case, for |j*| from 1e-150 to 1e150 and K_t over 12 decades",
          zero_ok, f"{n_zero} combinations")
    check("at the far ends of the range the result is finite and has the size L to rounding: L from 1e-300 to 1e100, |j*| from 1e-150 "
          "to 1e150, K_t over 12 decades", worst_size < 1e-14, f"{n_size} combinations with |j*| > L; largest | |j_t| / L - 1 | = {worst_size:.1e}")
    # The two ends where the rule does NOT hold what it says. They are limits of comparing squares, stated in MATH 9.1.
    tiny = (6e-201, 8e-201)                                                   # |j*| = 1e-200: its square rounds to zero in double
    under = [friction_law(tiny, (0.0, 0.0), k11, k12, k22, lim) for lim in (0.0, 1e-300)]
    tiny32 = (f32(6e-26), f32(8e-26))                                         # |j*| = 1e-25: its square rounds to zero in single
    under32 = friction_law_f32(tiny32, (0.0, 0.0), f32(k11), f32(k12), f32(k22), 0.0)
    try:
        over = friction_law((6e154, 8e154), (0.0, 0.0), k11, k12, k22, 1.0)   # |j*| = 1e155: its square is infinite in double
    except ZeroDivisionError:                                                 # Python raises where IEEE arithmetic gives inf or NaN
        over = None
    print("    KNOWN LIMIT, the two ends of the number range (the comparison is made on squares): where |j*|^2 rounds to zero the first")
    print("      line of the rule holds whatever L is, so the rule returns j* itself: an impulse below 1.5e-162 in double and below")
    print("      2.6e-23 in single precision, which is over the limit only if L is smaller still. Where |j*|^2 overflows (|j*| above")
    print("      1.3e154 in double, 1.8e19 in single) 1 / |j*| is zero and the result is not finite. Neither end was changed.")
    check("known limit, pinned as it is: with |j*| = 1e-200 (double) or 1e-25 (single) and L = 0 or 1e-300 the rule returns j* and not an "
          "impulse inside L; with |j*| = 1e155 it has no finite result",
          all(branch == "stick" and got == tiny for got, branch in under) and under32 == (tiny32, "stick") and over is None)

    # ---- U2. the same operations in single precision
    steps32 = (3, 4, 5, 6, 8)
    kappas32 = (1.0, 2.2, 7.0, 16.0, 30.0, 100.0, 1000.0)
    t32 = {kappa: law_table_f32(kappa, random.Random(int(kappa * 10) + 1), 1500, steps32) for kappa in kappas32}
    print("  [model] U2. The same rule with every operation rounded to SINGLE precision (the engine's f32 is proposed, MATH 1), against")
    print("          the bisection in double on the same single-precision inputs; 1,500 random solves per row; degrees:")
    print("      kappa      " + "".join(f"N = {n:<8d}" for n in steps32))
    for kappa in kappas32:
        print(f"      {kappa:<10g} " + "".join(f"{t32[kappa][0][n]:<12.2e}" for n in steps32))
    check("single precision: every result is finite and at the limit, and its size is L to 3e-7",
          all(t32[k][1] == 0 and t32[k][2] < 3e-7 for k in kappas32), f"largest | |j_t| / L - 1 | = {max(t32[k][2] for k in kappas32):.1e}")
    check(f"single precision: up to kappa 30, {n5} steps are at the rounding of single precision itself (8 steps are no closer than half of it), "
          "which is under 2e-4 degrees there",
          all(t32[k][0][n5] < 2e-4 and t32[k][0][n5] < 2.0 * t32[k][0][8] + 1e-5 for k in (1.0, 2.2, 7.0, 16.0, 30.0)),
          "; ".join(f"kappa {k:g}: {t32[k][0][n5]:.1e} with {n5} steps, {t32[k][0][8]:.1e} with 8" for k in (1.0, 7.0, 16.0, 30.0)))
    check("single precision: for a box (kappa up to 7) 4 steps already reach that rounding, so the fifth is a spare",
          all(t32[k][0][4] < 2.0 * t32[k][0][8] + 1e-5 for k in (1.0, 2.2, 7.0)) and t32[7.0][0][3] > 10.0 * t32[7.0][0][8],
          f"kappa 7: 3 steps {t32[7.0][0][3]:.1e}, 4 steps {t32[7.0][0][4]:.1e}, 8 steps {t32[7.0][0][8]:.1e} degrees")

    # ---- U3. how uneven K_t gets
    rng = random.Random(77)
    big_face = big_any = 0.0
    for _ in range(20000):
        half = [10 ** rng.uniform(-2, 0) for _ in range(3)]
        mass = 8 * half[0] * half[1] * half[2] * 1000.0
        inertia = (mass / 3 * (half[1] ** 2 + half[2] ** 2), mass / 3 * (half[0] ** 2 + half[2] ** 2), mass / 3 * (half[0] ** 2 + half[1] ** 2))
        k = point_k(mass, inertia, (0.0, 0.0, 0.0, 1.0), tuple(rng.choice((-1, 1)) * hh for hh in half))
        for n, which in ((rng.choice(((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))), 0), (rand_unit(rng), 1)):
            t1, t2 = tangent_basis(n)
            kap = kt_kappa(dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2)))
            if which:
                big_any = max(big_any, kap)
            else:
                big_face = max(big_face, kap)
    # Review 4, finding m2 (fix run 6): the bound 7 is derived for a point with |r_i| <= h_i. Points inside the box, and corners moved
    # OUT of a face (MATH 6.5 keeps clipped points up to the pair margin above the reference face, so the anchor on the other
    # body can lie up to SPECULATIVE_MARGIN outside it). The sampling of the outside points follows the review's part d.
    rng2 = random.Random(7702)
    big_in = 0.0
    for _ in range(20000):
        half = [10 ** rng2.uniform(-2, 0) for _ in range(3)]
        mass = 8 * half[0] * half[1] * half[2] * 1000.0
        inertia = (mass / 3 * (half[1] ** 2 + half[2] ** 2), mass / 3 * (half[0] ** 2 + half[2] ** 2), mass / 3 * (half[0] ** 2 + half[1] ** 2))
        k = point_k(mass, inertia, (0.0, 0.0, 0.0, 1.0), tuple(rng2.uniform(-1, 1) * hh for hh in half))
        t1, t2 = tangent_basis(rand_unit(rng2))
        big_in = max(big_in, kt_kappa(dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2))))
    outside = {}
    for out in (0.002, 0.010, SPEC_MARGIN):
        for side in (0.05, 0.2, 1.0):
            worst3 = worst_t = 0.0
            for _ in range(3000):
                half = [side / 2 * rng2.uniform(0.2, 1.0) for _ in range(3)]
                mass = 8 * half[0] * half[1] * half[2] * 1000.0
                inertia = (mass / 3 * (half[1] ** 2 + half[2] ** 2), mass / 3 * (half[0] ** 2 + half[2] ** 2), mass / 3 * (half[0] ** 2 + half[1] ** 2))
                axis = rng2.randrange(3)
                r = [rng2.choice((-1, 1)) * hh for hh in half]
                r[axis] += math.copysign(out, r[axis])
                k = point_k(mass, inertia, (0.0, 0.0, 0.0, 1.0), tuple(r))
                vals = jacobi_eigen(k, 12)[0]
                worst3 = max(worst3, max(vals) / min(vals))                   # the most any K_t of this K can have
                t1, t2 = tangent_basis(tuple(1.0 if i == axis else 0.0 for i in range(3)))    # the face's own normal
                worst_t = max(worst_t, kt_kappa(dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2))))
            outside[(out, side)] = (worst3, worst_t)
    at41 = max(law_table(41.55, random.Random(4155 + seed), 4000, (n5,))[0][n5] for seed in range(5))
    big_tet = big_cap = 0.0
    for _ in range(8000):
        sc = [10 ** rng.uniform(-2, 0) for _ in range(3)]
        vs = [tuple(rng.uniform(-1, 1) * sc[i] for i in range(3)) for _ in range(4)]
        tris = [(0, 1, 2), (0, 3, 1), (1, 3, 2), (0, 2, 3)]
        mass, com, ic = mesh_mass_properties(vs, tris, 1000.0)
        if mass < 0:
            tris = [(a_, c_, b_) for a_, b_, c_ in tris]
            mass, com, ic = mesh_mass_properties(vs, tris, 1000.0)
        if mass < 1e-9:
            continue
        cols = [solve3(ic, e) for e in ((1, 0, 0), (0, 1, 0), (0, 0, 1))]
        inv_i = tuple(tuple(cols[j][i] for j in range(3)) for i in range(3))
        for vtx in vs:
            r = sub(vtx, com)
            cols3 = [add(mul(e, 1.0 / mass), cross(mat_vec(inv_i, cross(r, e)), r)) for e in ((1, 0, 0), (0, 1, 0), (0, 0, 1))]
            k = tuple(tuple(cols3[j][i] for j in range(3)) for i in range(3))
            for _n in range(4):
                t1, t2 = tangent_basis(rand_unit(rng))
                big_tet = max(big_tet, kt_kappa(dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2))))
    for _ in range(20000):
        rad, length = 10 ** rng.uniform(-2, 0), 10 ** rng.uniform(-2, 1)
        u = rand_unit(rng)
        z = rng.uniform(-length / 2, length / 2) if rng.random() < 0.5 else rng.choice((-1, 1)) * length / 2
        r = (rad * u[0], rad * u[1], z + (rad * u[2] if abs(z) == length / 2 else 0.0))
        k = point_k(1.0, capsule_inertia(1.0, rad, length), (0.0, 0.0, 0.0, 1.0), r)
        t1, t2 = tangent_basis(rand_unit(rng))
        big_cap = max(big_cap, kt_kappa(dot(t1, mat_vec(k, t1)), dot(t1, mat_vec(k, t2)), dot(t2, mat_vec(k, t2))))
    print("  [model] U3. How uneven K_t gets for one body against a static one (uniform density; the contact point on the surface,")
    print("          any normal): the largest condition number found")
    print(f"      boxes, a corner, sides from 0.01 to 1 m (20,000): {big_face:.3f} with a face normal, {big_any:.3f} with any normal")
    print(f"      tetrahedra, a vertex, extents up to 100 : 1 (8,000): {big_tet:.3f}")
    print(f"      capsules, radius 0.01 to 1 m, length 0.01 to 10 m (20,000): {big_cap:.3f}")
    print(f"      boxes, a point anywhere INSIDE the box, any normal (20,000): {big_in:.3f}")
    print("      boxes, a corner moved OUT of a face (3,000 per entry): the largest condition number of the 3x3 K (the most any K_t of it can have),")
    print("      and in brackets the largest of K_t with that face's normal. Review 4's sample: 8.22, 7.17, 6.90; 18.29, 8.64, 7.15; 41.55, 10.93, 7.48.")
    for out in (0.002, 0.010, SPEC_MARGIN):
        print(f"        {1000 * out:4.0f} mm out: " + ";  ".join(f"sides {side / 5:.2f} to {side:.2f} m: {outside[(out, side)][0]:.2f} ({outside[(out, side)][1]:.2f})"
                                                              for side in (0.05, 0.2, 1.0)) + ("   <- SPECULATIVE_MARGIN" if out == SPEC_MARGIN else ""))
    print(f"      at kappa 41.55 the {n5} steps leave at most {at41:.1e} degrees (the largest in 20,000 samples; review 4: 1.7e-5 in 4,000)")
    check("a box's K_t has a condition number of at most 7 FOR A CONTACT POINT ON OR INSIDE THE BOX (MATH 9.1 derives the bound for |r_i| <= h_i; "
          "the corners come close to it and stay under, and points inside stay under)",
          6.9 < big_any <= 7.0 + 1e-9 and big_face <= big_any and big_in <= 7.0 + 1e-9, f"corners {big_any:.4f}; inside {big_in:.4f}")
    check("m2 reproduced: for a point OUTSIDE the box the bound does not hold. A corner moved SPECULATIVE_MARGIN (20 mm) out of a face reaches a "
          "condition number of about 41 on boxes of 1 to 5 cm (review 4: 41.55), about 11 on 4 to 20 cm and under 8 on 20 cm to 1 m; 2 mm out is already over 7",
          36.0 < outside[(SPEC_MARGIN, 0.05)][0] < 46.0 and 9.5 < outside[(SPEC_MARGIN, 0.2)][0] < 12.5 and 7.0 < outside[(SPEC_MARGIN, 1.0)][0] < 8.0
          and outside[(0.002, 0.05)][0] > 7.0,
          f"{outside[(SPEC_MARGIN, 0.05)][0]:.2f}, {outside[(SPEC_MARGIN, 0.2)][0]:.2f}, {outside[(SPEC_MARGIN, 1.0)][0]:.2f}; 2 mm out: {outside[(0.002, 0.05)][0]:.2f}")
    check(f"at that condition number (41.55) the {n5} steps change the friction direction by under 1e-4 degrees: nothing physical changes",
          at41 < 1e-4, f"largest in 20,000 samples {at41:.1e} degrees")
    check("the other two shapes sampled stay under 16, where the table above still gives 1e-9 degrees",
          15.0 < big_tet < 16.0 + 1e-9 and big_cap < big_tet, f"tetrahedra {big_tet:.3f}, capsules {big_cap:.3f}; a compound or an inertia given by hand has no bound")

    # ---- U4. AT-08-04
    res, probe = probed(5, lambda: at0804_runs("spec", **READ_84))
    print("  [model] U4. AT-08-04: the 63 runs of section R (a box set sliding on flat ground at 0 to 90 degrees to its sides) with the rule:")
    print(f"      fail in {res[1]} of 63 (h = substep, as AT-08-04 writes it) and {res[2]} of 63 (h = tick); largest distance error / tolerance {res[3]:.3f}; "
          f"largest drift / (0.5% of d) {res[5]:.3f}")
    print(f"      {probe.calls} solves ended at the limit; the largest kappa among them {probe.kappa:.3f}; every 5th compared with the bisection "
          f"({probe.compared}): at most {probe.angle:.1e} degrees apart")
    check("AT-08-04: the rule passes all 63 runs with the limits unchanged, under either reading of h", res[0] == 63 and res[1] == 0 and res[2] == 0,
          f"largest error / tolerance {res[3]:.2f}; largest drift / limit {res[5]:.3f} (the rule of fix run 4: 0.44 and 0.29)")
    check("AT-08-04: the worst error the 5 steps leave in these runs is rounding", probe.compared > 50000 and probe.angle < 1e-11 and probe.size < 1e-14,
          f"{probe.angle:.1e} degrees in {probe.compared} solves; kappa at most {probe.kappa:.2f}")

    # ---- U5. AT-08-03, 80 random cases; MATH 8.7 scene 5; the review's cases of M1
    cases = incline_cases(random.Random(803), 80)
    stay_cases = [c for c in cases if c[0] == "stay"]
    (stay, slide), probe = probed(5, lambda: ([incline_run(c, "spec", **READ_84) for c in stay_cases],
                                              [incline_run(c, "spec", **READ_84) for c in cases if c[0] == "slide"]))
    print(f"  [model] U5. AT-08-03, the 80 random cases of section R (seed 803: {len(stay)} stay, {len(slide)} slide), 60 Hz:")
    print(f"      stay: {sum(a >= 1e-3 or d >= 1e-3 for a, d in stay)} of {len(stay)} move 1 mm or more (largest {1000 * max(d for _, d in stay):.3f} mm in the settling, "
          f"{1000 * max(a for a, _ in stay):.3f} mm in the 5 s after it); slide: {sum(abs(e) > 0.02 for e, _ in slide)} of {len(slide)} outside 2% "
          f"(largest {100 * max(abs(e) for e, _ in slide):.4f}%), sideways up to {100 * max(sd for _, sd in slide):.3f}% of the path")
    check("AT-08-03, 80 random cases: every stay case stays and every slide case has the right acceleration",
          all(a < 1e-3 and d < 1e-3 for a, d in stay) and all(abs(e) <= 0.02 for e, _ in slide),
          f"{probe.calls} solves at the limit, kappa at most {probe.kappa:.2f}, at most {probe.angle:.1e} degrees from the bisection")
    scene5 = incline_cases(random.Random(5), 50)
    s5_stay = [i for i, c in enumerate(scene5) if c[0] == "stay" and max(incline_run(c, "spec", **READ_84)) >= 1e-3]
    s5_slide = [i for i, c in enumerate(scene5) if c[0] == "slide" and abs(incline_run(c, "spec", **READ_84)[0]) >= 0.02]
    n5s = sum(c[0] == "stay" for c in scene5)
    run44 = {hz: incline_run(scene5[44], "spec", hz=hz, **READ_84) for hz in (60, 120)}
    print(f"      MATH 8.7 scene 5 (seed 5: {n5s} stay, {50 - n5s} slide): outside the hurdle in {len(s5_slide)} slide cases and {len(s5_stay)} stay cases")
    print(f"      its case [44], which M1 names: moves {1000 * run44[60][1]:.3f} mm in the settling and {1000 * run44[60][0]:.3f} mm after it at 60 Hz; "
          f"{1000 * run44[120][1]:.3f} mm and {1000 * run44[120][0]:.3f} mm at 120 Hz (rule of fix run 4: 15.479 and 4864.203; 27.847 and 5045.323)")
    check("scene 5: both halves of the hurdle are cleared in this model, and case [44] of M1 stays at 60 and at 120 Hz",
          s5_stay == [] and s5_slide == [] and all(max(run44[hz]) < 1e-3 for hz in (60, 120)))
    band = incline_band(random.Random(850), 40, 0.85, 0.9)
    m1_now = {hz: stay_fails(band, "spec", hz, **READ_84) for hz in (60, 120)}
    print(f"      the review's 40 stay cases with tan / mu_s in [0.85, 0.9) (seed 850): {len(m1_now[60][0])} of 40 fail at 60 Hz and {len(m1_now[120][0])} of 40 at 120 Hz "
          f"(rule of fix run 4: 6 and 6); largest move {1000 * max(max(r) for r in m1_now[60][2]):.3f} mm at 60 Hz, {1000 * max(max(r) for r in m1_now[120][2]):.3f} mm at 120 Hz")
    check("M1's own cases: 0 of 40 fail at 60 Hz and 0 of 40 at 120 Hz with the rule", m1_now[60][0] == [] and m1_now[120][0] == [])
    if FULL:
        # Review 3, finding m4 (fix run 5): AT-08-03's Setup said that a box placed at another depth "sinks to its rest depth and slides
        # while it sinks". The numbers behind it were section R's, with the rule of fix run 4. Here is the same scan with the rule as it is.
        depths5, scan5, slides5 = depth_scan(stay_cases, "spec")
        print("      the start depth (AT-08-03's Setup): the stay cases above at four depths. Boxes that fail the stay rule / boxes that slide away for good /")
        print("      the largest move in the settling / boxes that move 1 mm or more ALONG the incline. First the normal row as this model has it, then")
        print("      MATH 8.4 word for word (both with the separation read as up to fix run 5, from the rotation of the tick start):")
        for depth, name in depths5:
            a_, b_ = scan5[(depth, "shifted")], scan5[(depth, "math84")]
            print(f"        {name}: {a_[5]} of {len(stay_cases)} / {a_[0]} / {1000 * a_[3]:.2f} mm / {slides5[(depth, 'shifted')]};   "
                  f"word for word: {b_[5]} of {len(stay_cases)} / {b_[0]} / {1000 * b_[3]:.2f} mm / {slides5[(depth, 'math84')]}")
        off5 = [(depth, row) for depth, _ in depths5[1:] for row in ("shifted", "math84")]
        check("the start depth with the rule: placed LINEAR_SLOP deep every stay case stays. At the three other depths every case moves 1 mm or more by sinking alone, "
              "some slide along the incline as well, never all of them, and some never stop",
              all(scan5[(R_SLOP, row)][5] == 0 and slides5[(R_SLOP, row)] == 0 for row in ("shifted", "math84"))
              and all(scan5[key][5] == len(stay_cases) for key in off5) and 0 < max(slides5[key] for key in off5) < len(stay_cases)
              and max(scan5[key][0] for key in off5) > 0,
              f"1 mm or more along the incline in {min(slides5[key] for key in off5)} to {max(slides5[key] for key in off5)} of {len(stay_cases)}; "
              f"up to {max(scan5[key][0] for key in off5)} never stop; largest move in the settling {1000 * max(scan5[key][3] for key in off5):.0f} mm")
    else:
        not_run("U", "the start depth of AT-08-03's Setup: the 43 stay cases placed at four depths (about 1 minute)", 1)

    # ---- U6. the dense sweep of AT-08-03's stay range (D-022, point 2), read as MATH 8.4 writes it (review 4, m1; D-023, point 2)
    strata = (
        ("A", "the whole stay range, tan / mu_s from 0.2 to 0.9", incline_band(random.Random(2201), 150, 0.2, 0.9)),
        ("B", "the band, tan / mu_s from 0.85 to 0.9", incline_band(random.Random(2202), 200, 0.85, 0.9)),
        ("C", "the face tan = 0.9 mu_s", incline_band(random.Random(2203), 100, 0.9, 0.9)),
        ("D1", "the face mu_k = 0.5 mu_s, inside the band", incline_band(random.Random(2204), 40, 0.85, 0.9, kinetic=(0.5, 0.5))),
        ("D2", "the face base / height at its limit, inside the band", incline_band(random.Random(2205), 40, 0.85, 0.9, room=(1.0, 1.0))),
        ("E1", "the edge tan = 0.9 mu_s and mu_k = 0.5 mu_s", incline_band(random.Random(2206), 40, 0.9, 0.9, kinetic=(0.5, 0.5))),
        ("E2", "the edge tan = 0.9 mu_s and base / height at its limit", incline_band(random.Random(2207), 40, 0.9, 0.9, room=(1.0, 1.0))),
        ("E3", "the edge mu_k = 0.5 mu_s and base / height at its limit, inside the band",
         incline_band(random.Random(2208), 40, 0.85, 0.9, kinetic=(0.5, 0.5), room=(1.0, 1.0))),
        ("F", "the face base / height at its limit, below the band (tan / mu_s from 0.2 to 0.85)",
         incline_band(random.Random(2209), 60, 0.2, 0.85, room=(1.0, 1.0))),
    )
    corner = [("K%d" % seed, "the corner (all three at their limits), seed %d" % seed, incline_cases(random.Random(seed), 60, edge=True)) for seed in (7, 11, 12, 13)]
    every = strata + tuple(corner)
    n_off, n_corner = sum(len(c) for _, _, c in strata), sum(len(c) for _, _, c in corner)
    group = {key: [i for i, c in enumerate(cs) if in_o1_group(c)] for key, _, cs in every}
    n_group = sum(len(v) for v in group.values())
    print(f"  [model] U6. THE DENSE SWEEP of AT-08-03's stay range (D-022, point 2): {n_off + n_corner} stay cases, every one run at 60 Hz and at 120 Hz.")
    print("          In every case: slope 5 to 50 degrees, both base sides 0.2 to 2 m, any angle between the slope and the box's sides, mu_k")
    print("          from 0.5 to 1.0 of mu_s, base / height from 1 to 4 times its limit 1.5 max(tan, mu_k), unless the row pins a value. A case")
    print("          fails if its centre of mass moves 1 mm or more in the 0.5 s of settling or in the 5 s after it. Nothing was widened")
    print("          and no case was left out. (The test gives tan / mu_s no lower end; this model draws down to 0.2, as it always has.)")
    print("          The cases are the 950 of fix run 5. From fix run 6 on they are run with the contact read as MATH 8.4 writes it (READ_84).")
    print(f"          THE GROUP of D-023, point 2 (PROVISIONAL at 60 Hz): height at least {O1_HEIGHT_SHARE} of the tallest the stay range allows, slope under")
    print(f"          {O1_SLOPE_DEG:.0f} degrees, tan / mu_s above {O1_TAN_SHARE}. {n_group} of the {n_off + n_corner} cases are in it: "
          + ", ".join(f"{key} {len(group[key])}" for key, _, _ in every if group[key]) + "; none in the other rows.")
    sweep, failing = {}, []                 # failing: (row, tick rate, index in the row, the case, its run)
    if FULL:
        for key, name, cs in every:
            for hz in (60, 120):
                fail, away, runs = stay_fails(cs, "spec", hz, **READ_84)
                sweep[(key, hz)] = (len(fail), len(away))
                print(f"      {key:<3} {name}: {hz:3d} Hz: {len(fail)} of {len(cs)} fail ({len(away)} still move after the settling); largest move "
                      f"{1000 * max(d for _, d in runs):.3f} mm in the settling, {1000 * max(a for a, _ in runs):.3f} mm after it")
                for i in fail:
                    failing.append((key, hz, i, cs[i], runs[i]))
                    print(f"            fails: [{i}] {case_text(cs[i])}: {1000 * runs[i][1]:.3f} mm in the settling, {1000 * runs[i][0]:.3f} mm after it")
        group_fail = [(key, i, run) for key, hz, i, c, run in failing if hz == 60 and in_o1_group(c)]
    else:
        not_run("U", "the dense sweep itself: the 950 cases at 60 Hz and at 120 Hz with MATH 8.4's reading; the same cases at 60 Hz with the three other "
                     "readings (review 4's table); the comparisons with the rule of fix run 4 and with two other sortings (about 20 minutes)", 8)
        print("      Without --full only the cases of the group are run, at 60 Hz:")
        group_fail = []
        for key, name, cs in every:
            if group[key]:
                fail, away, runs = stay_fails([cs[i] for i in group[key]], "spec", 60, **READ_84)
                group_fail += [(key, group[key][j], runs[j]) for j in fail]
                for j in fail:
                    print(f"            fails: {key}[{group[key][j]}] {case_text(cs[group[key][j]])}: {1000 * runs[j][1]:.3f} mm in the settling, {1000 * runs[j][0]:.3f} mm after it")
    group_away = sum(run[0] >= 1e-3 for _, _, run in group_fail)
    print(f"      the group at 60 Hz: {len(group_fail)} of {n_group} fail ({group_away} still move after the settling: they slide away): "
          + ", ".join(f"{key}[{i}]" for key, i, _ in group_fail))
    check("the group of D-023, point 2, counted with MATH 8.4's reading: 121 of the 950 cases are in it, and at 60 Hz 5 of the 121 fail, the five cases "
          "that review 4 names (C[94], D2[15], K11[32], K12[24], K13[28]); 2 of the 5 slide away, 3 move 1.0 to 1.2 mm in the settling and then hold",
          n_group == 121 and n_off + n_corner == 950 and [(key, i) for key, i, _ in group_fail] == [("C", 94), ("D2", 15), ("K11", 32), ("K12", 24), ("K13", 28)]
          and group_away == 2 and all(1.0e-3 <= run[1] < 1.2e-3 for _, _, run in group_fail if run[0] < 1e-3),
          f"{len(group_fail)} of {n_group}; {group_away} slide away")
    if FULL:
        off = {hz: sum(sweep[(key, hz)][0] for key, _, _ in strata) for hz in (60, 120)}
        cor = {hz: sum(sweep[(key, hz)][0] for key, _, _ in corner) for hz in (60, 120)}
        away_all = {hz: sum(sweep[(key, hz)][1] for key, _, _ in every) for hz in (60, 120)}
        print(f"      TOTAL: {off[60] + cor[60]} of {n_off + n_corner} fail at 60 Hz ({away_all[60]} of them still move after the settling: they slide away); "
              f"{off[120] + cor[120]} of {n_off + n_corner} fail at 120 Hz.")
        print("      THE DENSE SWEEP DOES NOT SHOW 0 FAILURES AT 60 Hz. The user's decision of 2026-12-04 (D-023, point 2): the failing group is")
        print("      PROVISIONAL at 60 Hz until Phase 8 has settled it. No range was changed and no limit widened.")
        print(f"      (the sweep's size is set by this script and is not a check: {n_off} cases off the corner and {n_corner} at it, "
              f"{n_off + n_corner} in all; the user ordered at least 500)")
        check("dense sweep, 120 Hz: no case fails, at the corner or off it", off[120] == 0 and cor[120] == 0, f"0 of {n_off + n_corner}")
        check("dense sweep, 60 Hz, random cases over the whole range and over the band (rows A and B): no case fails",
              sweep[("A", 60)][0] == 0 and sweep[("B", 60)][0] == 0, "0 of 350; the rule of fix run 4 failed 6 of the review's 40 in the band")
        check("dense sweep, 60 Hz, MATH 8.4's reading: NOT 0 FAILURES. 5 of 950: 2 of 710 off the corner (1 of 100 on the face tan = 0.9 mu_s, 1 of 40 on the "
              "face base / height at its limit, 0 of 570 in the other rows) and 3 of 240 at the corner; 2 of the 5 slide away for good",
              n_off == 710 and n_corner == 240 and off[60] == 2 and sweep[("C", 60)] == (1, 0) and sweep[("D2", 60)] == (1, 0) and cor[60] == 3
              and away_all[60] == 2,
              f"off the corner {off[60]} of {n_off}, at the corner {cor[60]} of {n_corner}, sliding away {away_all[60]}")
        outside = [(key, i) for key, hz, i, c, _ in failing if not (hz == 60 and in_o1_group(c))]
        tall = min(2 * c[4][1] / (2 * min(c[4][0], c[4][2]) / (1.5 * max(math.tan(c[1]), c[3]))) for _, _, _, c, _ in failing)
        shallow, lowest = max(math.degrees(c[1]) for _, _, _, c, _ in failing), min(math.tan(c[1]) / c[2] for _, _, _, c, _ in failing)
        check("every case that fails is in the group of D-023, point 2 (60 Hz; height within 6% of the tallest allowed; slope under 19 degrees; tan / mu_s "
              "above 0.86): outside the group 0 of 829 fail at 60 Hz, and 0 of 950 at 120 Hz",
              outside == [] and n_off + n_corner - n_group == 829,
              f"the five: height at least {tall:.3f} of the tallest allowed; slope at most {shallow:.1f} degrees; tan / mu_s at least {lowest:.4f}; "
              f"mu_k / mu_s from {min(c[3] / c[2] for _, _, _, c, _ in failing):.3f} to {max(c[3] / c[2] for _, _, _, c, _ in failing):.3f}")
        check("the tallest boxes alone do not fail: with base / height at its limit and tan / mu_s below 0.85, 0 of 60 at 60 Hz (row F)", sweep[("F", 60)][0] == 0)
        # review 4, finding m1, reproduced: the same 950 cases at 60 Hz under the three other readings of the contact
        print("      review 4, finding m1: the same 950 cases at 60 Hz under each reading of the contact. 'tick': the separation of a corner read with")
        print("      the rotation of the tick start (this model up to fix run 5; not what MATH 8.4 says). 'shifted': the normal row as this model had it.")
        table, rows_old = {("current", "math84"): (off[60] + cor[60], away_all[60])}, {}
        for sep, row in (("tick", "shifted"), ("tick", "math84"), ("current", "shifted")):
            n_fail = n_away = 0
            for key, _, cs in every:
                fail, away, _ = stay_fails(cs, "spec", 60, row=row, sep=sep)
                n_fail, n_away = n_fail + len(fail), n_away + len(away)
                if (sep, row) == ("tick", "shifted"):
                    rows_old[key] = (len(fail), len(away))
            table[(sep, row)] = (n_fail, n_away)
        for sep, row in (("tick", "shifted"), ("tick", "math84"), ("current", "math84"), ("current", "shifted")):
            print(f"        separation '{sep}', row '{row}': {table[(sep, row)][0]} of 950 fail ({table[(sep, row)][1]} slide away)"
                  + ("   <- fix run 5's count" if (sep, row) == ("tick", "shifted") else "   <- MATH 8.4 as written" if (sep, row) == ("current", "math84") else ""))
        cor_old = sum(rows_old[key][0] for key, _, _ in corner)
        check("m1 reproduced: fix run 5's 11 of 950 (6 sliding away) came from reading the separation with the rotation of the tick start and the row as "
              "the model had it; with MATH 8.4 as written it is 5 (2); the two mixed readings give 5 (3) and 1 (1): review 4's table",
              table == {("tick", "shifted"): (11, 6), ("tick", "math84"): (5, 3), ("current", "math84"): (5, 2), ("current", "shifted"): (1, 1)}
              and cor_old == 8 and rows_old["C"] == (1, 0) and rows_old["D2"] == (2, 1),
              # the rows of fix run 5's count, printed so that the documents' sentences about that count can be checked against this output
              f"fix run 5's count by row: {table[('tick', 'shifted')][0] - cor_old} of {n_off} off the corner ({rows_old['C'][0]} of 100 on the face tan = 0.9 mu_s, "
              f"{rows_old['D2'][0]} of 40 on the face base / height at its limit, "
              f"{table[('tick', 'shifted')][0] - cor_old - rows_old['C'][0] - rows_old['D2'][0]} of {n_off - 140} in the other rows) and {cor_old} of {n_corner} at the corner; "
              f"{table[('tick', 'shifted')][1]} of the {table[('tick', 'shifted')][0]} slide away for good")
        # what the same rows did with the rule of fix run 4, and two sortings that MATH 9.3 does NOT have (looked at, not adopted).
        # These lines keep the reading of fix run 5 (separation 'tick', row 'shifted'), so that the numbers the documents quote from then stay
        all_corner = [c for _, _, cs in corner for c in cs]
        old = {key: stay_fails(cs, "run4", 60) for key, _, cs in strata if key in ("B", "C", "D2")}
        never, three = stay_count(all_corner, "spec", "never"), stay_count(all_corner, "spec", 3)
        never84 = stay_count(all_corner, "spec", "never", **READ_84)
        print("      for comparison, 60 Hz, WITH THE READING OF FIX RUN 5, the rule of fix run 4 on three of the rows: "
              + "; ".join(f"{key}: {len(old[key][0])} of {len(old[key][2])} fail ({len(old[key][1])} slide away)" for key in ("B", "C", "D2"))
              + "; at the corner 33 of 240 (section R)")
        print(f"      looked at, NOT in MATH 9.3 and not adopted, with the reading of fix run 5: the 240 corner boxes at 60 Hz with no point ever sorted kinetic: "
              f"{never[5]} fail, {never[0]} slide away; with three tick starts in a row: {three[5]} fail, {three[0]} slide away")
        print(f"      the same with MATH 8.4's reading, no point ever sorted kinetic: {never84[5]} of 240 fail, {never84[0]} slide away")
        check("the rule of fix run 4 fails more of the same cases on each of these rows (reading of fix run 5)",
              len(old["B"][0]) > 0 and len(old["C"][0]) > rows_old["C"][0] and len(old["D2"][0]) > rows_old["D2"][0],
              f"B {len(old['B'][0])} against 0, C {len(old['C'][0])} against 1, D2 {len(old['D2'][0])} against 2")
        check("where the corner's rest comes from: with no point ever sorted kinetic no corner box slides away, with either reading, so what is left is "
              "the first ticks and the sorting of 9.3, not the direction at the limit",
              never[0] == 0 and never84[0] == 0 and cor_old > 0 and cor[60] > 0,
              f"{never[5]} of 240 still move 1 mm or more in the settling with the reading of fix run 5, {never84[5]} with MATH 8.4's")

    # ---- U7. a resting stack (D-022, point 2): AT-09-01's scene
    print("  [model] U7. A RESTING STACK: n cubes of 0.5 m, friction 0.6, placed touching as KT-2 places them (AT-09-01: 'as KT-2 with")
    print("          n = 15'; its varied runs go from n = 8 to 15). 600 ticks of settling, then 1,000 ticks. AT-09-01's limits: no centre")
    print("          moves more than 2 mm in the 1,000 ticks; no overlap above 10 mm. stack_run's docstring lists what this model leaves out.")
    stack = {}
    # Without --full: the four stacks with the rule that carry the result. With it: n = 8, the rule of fix run 4 beside the rule, and
    # two stiffer contacts.
    stack_runs = ((8, ("spec",)), (10, ("run4", "spec")), (12, ("spec",)), (13, ("spec",)), (15, ("run4", "spec"))) if FULL else \
                 ((10, ("spec",)), (12, ("spec",)), (13, ("spec",)), (15, ("spec",)))
    for n, rules in stack_runs:
        for rule in rules:
            branches, trace = {}, []
            (deep, vmax, _), probe = probed(1, lambda: stack_run(n, 0.5, 0.6, 0.6, rule, 1600, trace=trace, branches=branches))
            move = max(norm(sub(trace[k][b], trace[599][b])) for k in range(600, 1600) for b in range(n))
            lean = max(math.hypot(trace[599][b][0], trace[599][b][2]) for b in range(n))
            at_limit = sum(v for key, v in branches.items() if key != "stick")
            stack[(n, rule)] = (move, deep, lean, at_limit, probe.angle, probe.kappa)
            label = "the rule (5 steps)   " if rule == "spec" else "the rule of fix run 4"
            print(f"      n = {n:2d}, {label}: largest move in the 1,000 ticks {1000 * move:10.4f} mm; deepest overlap {1000 * deep:6.3f} mm; the top leans "
                  f"{1000 * lean:8.3f} mm at tick 600; {at_limit} of {sum(branches.values())} friction solves at the limit")
    tallest = {hz: max(n for n in range(1, 60) if stack_stable(n, hz)) for hz in (20, 30, 45, 60)}
    print(f"      statics, apart from the model (stack_stable): with contact points as springs of MATH 8.3 a stack of 0.5 m cubes is stable against")
    print(f"      leaning up to n = {tallest[20]}, {tallest[30]}, {tallest[45]} and {tallest[60]} at a contact frequency of 20, 30, 45 and 60 Hz (CONTACT_HERTZ is 30;")
    print(f"      the four are the values of MATH 8.7's candidate S). A taller stack buckles: each interface is a soft hinge.")
    print("      THE STACK OF AT-09-01 (n = 15) DOES NOT REST IN THIS MODEL. It is open point O-5, found in fix run 5 and not caused by the friction")
    print("      rule. By the user's decision of 2026-12-04 (D-023, point 3) it is a KNOWN LIMIT FOR PHASE 9. Nothing was changed for it.")
    check("a resting stack inside AT-09-01's limits, n = 10: it rests with the rule, and friction is at the limit in fewer than 1 solve in 1,000",
          stack[(10, "spec")][0] < 2e-3 and stack[(10, "spec")][1] < 10e-3 and stack[(10, "spec")][3] < 600,
          f"n = 10: moves {1000 * stack[(10, 'spec')][0]:.4f} mm in the 1,000 ticks, {1000 * stack[(10, 'spec')][1]:.3f} mm deep")
    check("NOT met in this model: AT-09-01's own scene, n = 15, falls over with the rule (more than 1 m in the 1,000 ticks, more than 40 mm deep). "
          "O-5, a known limit for Phase 9",
          stack[(15, "spec")][0] > 1.0 and stack[(15, "spec")][1] > 0.040,
          f"{1000 * stack[(15, 'spec')][0]:.0f} mm and {1000 * stack[(15, 'spec')][1]:.1f} mm")
    check("where the edge is: n = 12 creeps (over the 2 mm, under 10 mm deep) and n = 13 falls; the statics estimate puts the last stable stack at 12",
          2e-3 < stack[(12, "spec")][0] < 0.1 and stack[(12, "spec")][1] < 10e-3 and stack[(13, "spec")][0] > 1.0 and tallest[30] == 12 and tallest[60] == 19,
          f"n = 12 moves {1000 * stack[(12, 'spec')][0]:.2f} mm; n = 13 moves {1000 * stack[(13, 'spec')][0]:.0f} mm")
    check("the worst error the 5 steps leave in the stack runs is rounding, the falling stacks included",
          max(v[4] for key, v in stack.items() if key[1] == "spec") < 1e-11,
          f"{max(v[4] for key, v in stack.items() if key[1] == 'spec'):.1e} degrees; kappa at most {max(v[5] for key, v in stack.items() if key[1] == 'spec'):.2f}")
    if FULL:
        softer = {}
        for hertz in (45.0, 60.0):                                    # looked at for O-5; CONTACT_HERTZ itself is not changed
            trace = []
            deep, _, _ = stack_run(15, 0.5, 0.6, 0.6, "spec", 1600, trace=trace, hertz=hertz)
            softer[hertz] = (max(norm(sub(trace[k][b], trace[599][b])) for k in range(600, 1600) for b in range(15)), deep)
            print(f"      n = 15 with the contact frequency at {hertz:.0f} Hz in place of 30 (looked at, NOT in MATH and not adopted), the rule (5 steps): "
                  f"largest move in the 1,000 ticks {1000 * softer[hertz][0]:.4f} mm; deepest overlap {1000 * softer[hertz][1]:.3f} mm")
        check("the friction rule is not the cause: n = 8 rests as well; the rule of fix run 4 gives the same stack of 10 to 0.01 mm; and n = 15 falls "
              "over with the rule of fix run 4 too",
              stack[(8, "spec")][0] < 2e-3 and stack[(8, "spec")][1] < 10e-3 and stack[(8, "spec")][3] < 600
              and abs(stack[(10, "spec")][0] - stack[(10, "run4")][0]) < 1e-5 and stack[(10, "run4")][0] < 2e-3
              and stack[(15, "run4")][0] > 1.0 and stack[(15, "run4")][1] > 0.040,
              f"n = 10 moves {1000 * stack[(10, 'run4')][0]:.4f} mm with the rule of fix run 4; n = 15: {1000 * stack[(15, 'run4')][0]:.0f} mm and "
              f"{1000 * stack[(15, 'run4')][1]:.1f} mm with it")
        check("a higher contact frequency alone does not make the 15 cubes rest in this model: at 45 and at 60 Hz they do not fall and stay "
              "under 10 mm deep, and they still move more than AT-09-01's 2 mm in the 1,000 ticks (the statics estimate explains the falls, not this)",
              all(2e-3 < softer[hertz][0] < 0.1 and softer[hertz][1] < 10e-3 for hertz in (45.0, 60.0)) and tallest[45] == 15 and tallest[20] == 9,
              f"{1000 * softer[45.0][0]:.2f} mm at 45 Hz and {1000 * softer[60.0][0]:.2f} mm at 60 Hz")
    else:
        not_run("U", "the stacks with the rule of fix run 4 (n = 10 and 15), n = 8, and 15 cubes with the contact at 45 and 60 Hz (about 1 minute)", 2)


# ================================================================= V. KT-2's settle rule (review 4, finding M1; D-023; fix run 6)
KT2_SETTLED_TICK = 60          # ACCEPTANCE.md, KT-2, "Settle": a cube's settled pose is its centre at the end of this tick
KT2_SETTLE_LIMIT = 0.05        # KT-2: the centre within 0.05 m. Not changed by D-023
KT2_SETTLE_SPEED = 0.01        # KT-2: linear speed below 0.01 m/s, angular speed below 0.01 rad/s. Not changed


def kt2_stack(count, hertz, ticks, column=False):
    """KT-2's stack in stack_run (cubes of 0.5 m, friction 0.6, placed touching, 60 Hz ticks), with the normal row and
    the separation read as MATH 8.4 writes them. hertz: the contact frequency. column: stack_run's sink-alone variant.
    Returns (centres per tick end, (linear, angular) speed per tick end, the start centres)."""
    trace, speeds = [], []
    stack_run(count, 0.5, 0.6, 0.6, "spec", ticks, trace=trace, row="math84", hertz=hertz, column=column, speed_trace=speeds)
    return trace, speeds, [(0.0, 0.25 + 0.5 * i, 0.0) for i in range(count)]


def kt2_settle(run, at_tick, ref_tick):
    """KT-2's settle rule read at the end of tick `at_tick` (300, or 600 for the one retry) on a run of kt2_stack.
    ref_tick = 0: the rule as it stood up to fix run 5, every centre within 0.05 m of where the cube STARTED.
    ref_tick > 0: the rule from fix run 6 on (D-023), every centre within 0.05 m of where it was at the end of that
    tick, the settled pose. The two speed limits are the same in both.
    Returns (settled or not, the largest distance, the largest linear speed, the largest angular speed)."""
    trace, speeds, start = run
    ref = start if ref_tick == 0 else trace[ref_tick - 1]
    far = max(norm(sub(c, r)) for c, r in zip(trace[at_tick - 1], ref))
    lin, ang = speeds[at_tick - 1]
    return (far <= KT2_SETTLE_LIMIT and lin < KT2_SETTLE_SPEED and ang < KT2_SETTLE_SPEED), far, lin, ang


def kt2_static_sink(count, hertz, g=9.81):
    """Statics, apart from every model run: how far the top cube of `count` cubes sinks by MATH 8.3 and 8.4. The ground
    contact carries count cubes and rests count g / w^2 deep; the contact under cube i carries count - i cubes and rests
    2 (count - i) g / w^2 deep; summed that is count^2 g / w^2. Each of the count interfaces also rests LINEAR_SLOP deep."""
    w2 = (2 * math.pi * hertz) ** 2
    return (count * g + sum(2 * (count - i) * g for i in range(1, count))) / w2 + count * R_SLOP


def section_v():
    print("\nV. KT-2's settle rule (review 4, finding M1; the user's decision D-023, point 1; ACCEPTANCE.md section 2, KT-2)")
    print("   KT-2's stack is run in stack_run of section U with MATH 8.4 read word for word. Two variants: the stack as KT-2 builds")
    print("   it (four corner points per interface), and the SINK ALONE (one point under the centres per interface: the same rest")
    print("   depth, and no cube can lean). Models in double precision; no engine. CONTACT_HERTZ is 30 (MATH 1); 60 Hz is the top")
    print("   value of Soft Step's list in MATH 8.7 and is not a default.")
    ts = KT2_SETTLED_TICK
    marks = (15, 30, 60, 90, 120, 300)

    # ---- V1. the static sink, and how fast a stack reaches it when it does not lean
    column = {(n, hz): kt2_stack(n, hz, 300, column=True) for n in (10, 20) for hz in (30.0, 60.0)}
    print("  [model] V1. THE STATIC SINK: how far the top cube sinks before anything else happens. Statics (MATH 8.3: depth = F k / w^2 for")
    print("          each row, plus LINEAR_SLOP per interface, MATH 8.4), and the sink-alone model at the end of ticks " + ", ".join(str(t) for t in marks) + ":")
    worst_static = worst_left = worst_speed = 0.0
    for (n, hz), (trace, speeds, start) in sorted(column.items()):
        static = kt2_static_sink(n, hz)
        sinks = {t: start[-1][1] - trace[t - 1][-1][1] for t in marks}
        left = max(norm(sub(a_, b_)) for a_, b_ in zip(trace[ts - 1], trace[299]))
        worst_static = max(worst_static, abs(sinks[300] - static))
        if n == 20:
            worst_left, worst_speed = max(worst_left, left), max(worst_speed, speeds[ts - 1][0])
        print(f"      n = {n:2d}, contact at {hz:.0f} Hz: statics {1000 * static:7.2f} mm; model " + ", ".join(f"{1000 * sinks[t]:.2f}" for t in marks)
              + f" mm; after tick {ts} the stack sinks {1000 * left:.3f} mm more, and at tick {ts} it moves at {speeds[ts - 1][0]:.4f} m/s")
    check("the sink-alone model comes to rest at the statics of MATH 8.3 and 8.4: the top cube of n cubes sinks n^2 g / w^2 + n LINEAR_SLOP "
          "(47.6 mm for 10 cubes and 150.4 mm for 20 at 30 Hz; 26.9 mm and 67.6 mm at 60 Hz)",
          worst_static < 1e-5 and abs(kt2_static_sink(10, 30.0) - 0.04761) < 5e-6 and abs(kt2_static_sink(20, 30.0) - 0.15044) < 5e-6
          and abs(kt2_static_sink(10, 60.0) - 0.02690) < 5e-6 and abs(kt2_static_sink(20, 60.0) - 0.06761) < 5e-6,
          f"largest difference between the model at tick 300 and the statics: {1000 * worst_static:.4f} mm")
    check(f"tick {ts} is long enough for the sink of a stack of 20: at the end of tick {ts} it has less than 1 mm of its sink left (2% of the "
          f"0.05 m) and moves slower than KT-2's own 0.01 m/s, at 30 Hz and at 60 Hz",
          worst_left < 1e-3 and worst_speed < KT2_SETTLE_SPEED,
          f"left after tick {ts}: at most {1000 * worst_left:.3f} mm; speed at tick {ts}: at most {worst_speed:.4f} m/s")
    trace30, _, start30 = column[(20, 30.0)]
    left30 = {t: kt2_static_sink(20, 30.0) - (start30[-1][1] - trace30[t - 1][-1][1]) for t in (30, 40, 50, 60, 80)}
    fall = (left30[60] / left30[30]) ** (1.0 / 3.0)
    left30[120] = kt2_static_sink(20, 30.0) - (start30[-1][1] - trace30[119][-1][1])
    print(f"      how fast: 20 cubes at 30 Hz have " + ", ".join(f"{1000 * left30[t]:.3f} mm left at tick {t}" for t in (30, 40, 50, 60, 80, 120))
          + f": what is left falls to about {fall:.2f} of itself every 10 ticks")
    soft = {}
    for hz in (20.0, 45.0):                    # the other two contact frequencies of Soft Step's list (MATH 8.7); not defaults
        trace, speeds, start = kt2_stack(20, hz, 300, column=True)
        soft[hz] = (kt2_static_sink(20, hz), max(norm(sub(a_, b_)) for a_, b_ in zip(trace[ts - 1], trace[299])), kt2_settle((trace, speeds, start), 300, ts))
        late = max(norm(sub(a_, b_)) for a_, b_ in zip(trace[119], trace[299]))
        print(f"      the other values of the list in MATH 8.7, n = 20, contact at {hz:.0f} Hz: statics {1000 * soft[hz][0]:.2f} mm; after tick {ts} the stack sinks "
              f"{1000 * soft[hz][1]:.2f} mm more (after tick 120: {1000 * late:.3f} mm); by the rule of D-023 it is {'settled' if soft[hz][2][0] else 'NOT settled'}")
    check(f"a softer contact sinks more slowly, and tick {ts} still leaves most of the 0.05 m: with the softest contact of the list in MATH 8.7 (20 Hz) "
          f"a stack of 20 sinks 288 mm and has about 11 mm of that left after tick {ts}",
          abs(soft[20.0][0] - 0.28849) < 5e-6 and 0.009 < soft[20.0][1] < 0.012 and soft[20.0][2][0] and soft[45.0][1] < 1e-3 and 0.40 < fall < 0.44,
          f"{1000 * soft[20.0][1]:.2f} mm at 20 Hz, {1000 * soft[45.0][1]:.3f} mm at 45 Hz")

    # ---- V2. the rule as it was and the rule as it is, on a stack that sinks and does nothing else
    print("  [model] V2. THE TWO RULES ON THE SINK ALONE (a stack that never leans). Largest distance of a centre at tick 300, limit 50 mm:")
    old, new = {}, {}
    for key, run in sorted(column.items()):
        old[key], new[key] = kt2_settle(run, 300, 0), kt2_settle(run, 300, ts)
        print(f"      n = {key[0]:2d}, {key[1]:.0f} Hz: from where it started {1000 * old[key][1]:7.2f} mm ({'settled' if old[key][0] else 'DID NOT SETTLE'} by the rule up to fix "
              f"run 5); from its pose at tick {ts} {1000 * new[key][1]:.3f} mm ({'settled' if new[key][0] else 'DID NOT SETTLE'} by the rule of D-023)")
    check("the rule up to fix run 5 counted the static sink: a stack of 20 that only sinks and then lies still 'did not settle' (150 mm at 30 Hz "
          "and 68 mm at 60 Hz against 50 mm), and a stack of 10 at 30 Hz used all but 2.4 mm of the 50 mm",
          all(not old[(20, hz)][0] and old[(20, hz)][1] > KT2_SETTLE_LIMIT and old[(20, hz)][2] < 1e-6 for hz in (30.0, 60.0))
          and old[(10, 30.0)][0] and 0.047 < old[(10, 30.0)][1] < 0.048)
    check(f"measured from the pose at tick {ts} the static sink is no longer counted: the same stacks are settled, each centre within 1 mm",
          all(new[key][0] and new[key][1] < 1e-3 for key in new),
          "largest distance " + ", ".join(f"{1000 * new[key][1]:.3f}" for key in sorted(new)) + " mm")

    # ---- V3. KT-2's own scene with the engine as MATH specifies it
    free = {(n, hz): kt2_stack(n, hz, 600) for n in (10, 20) for hz in (30.0, 60.0)}
    tallest = {hz: max(n for n in range(1, 60) if stack_stable(n, hz)) for hz in (30.0, 60.0)}
    print("  [model] V3. KT-2'S SCENE (four corner points per interface; the stack can lean), the rule of D-023, first try (300 ticks) and retry (600):")
    res = {}
    for key, run in sorted(free.items()):
        res[key] = (kt2_settle(run, 300, ts), kt2_settle(run, 600, ts), kt2_settle(run, 300, 0))
        side = max(math.hypot(c[0], c[2]) for c in run[0][299])
        print(f"      n = {key[0]:2d}, {key[1]:.0f} Hz: at tick 300 {1000 * res[key][0][1]:9.1f} mm from the pose at tick {ts}, {res[key][0][2]:.4f} m/s, {res[key][0][3]:.4f} rad/s: "
              f"{'settled' if res[key][0][0] else 'did not settle'}; at tick 600 {1000 * res[key][1][1]:9.1f} mm, {res[key][1][2]:.4f} m/s: "
              f"{'settled' if res[key][1][0] else 'did not settle'}; farthest sideways at tick 300: {1000 * side:.1f} mm; from the start at tick 300: {1000 * res[key][2][1]:.1f} mm")
    print(f"      statics (stack_stable, section U): a stack of 0.5 m cubes stands up to {tallest[30.0]} cubes at 30 Hz and up to {tallest[60.0]} at 60 Hz")
    print("      Once a stack has fallen in this model its numbers are not physical (the contact points are never rebuilt): what counts is that it fell.")
    check("KT-2 with 10 cubes at CONTACT_HERTZ 30: the stack settles by the rule of D-023 at the first try; by the rule up to fix run 5 it was "
          "within 2 mm of failing on the sink alone",
          res[(10, 30.0)][0][0] and res[(10, 30.0)][2][0] and 0.048 < res[(10, 30.0)][2][1] < KT2_SETTLE_LIMIT,
          f"{1000 * res[(10, 30.0)][0][1]:.1f} mm from the pose at tick {ts}; {1000 * res[(10, 30.0)][2][1]:.2f} mm from the start")
    check("EXPECTED TO FAIL, a known limit for Phase 9: KT-2 with 20 cubes at CONTACT_HERTZ 30 'did not settle' at the first try and at the retry, "
          "by TIPPING and not by sinking: the stack moves metres sideways, and the statics put the tallest standing stack at 12 cubes",
          not res[(20, 30.0)][0][0] and not res[(20, 30.0)][1][0] and res[(20, 30.0)][0][1] > 1.0
          and max(math.hypot(c[0], c[2]) for c in free[(20, 30.0)][0][299]) > 1.0 and tallest[30.0] == 12 and not stack_stable(20, 30.0),
          f"{1000 * res[(20, 30.0)][0][1]:.0f} mm from the pose at tick {ts} at tick 300; the sink alone would leave {1000 * new[(20, 30.0)][1]:.3f} mm")
    check("at 60 Hz, the stiffest contact of Soft Step's list and not a default, 20 cubes tip as well (the statics: up to 19), more slowly",
          not res[(20, 60.0)][0][0] and not res[(20, 60.0)][1][0] and KT2_SETTLE_LIMIT < res[(20, 60.0)][0][1] < res[(20, 30.0)][0][1]
          and tallest[60.0] == 19,
          f"{1000 * res[(20, 60.0)][0][1]:.0f} mm from the pose at tick {ts} at tick 300, {1000 * res[(20, 60.0)][1][1]:.0f} mm at tick 600")
    print(f"      (10 cubes at 60 Hz, reported and not a check: at tick 300 {res[(10, 60.0)][0][2]:.4f} m/s and {res[(10, 60.0)][0][3]:.4f} rad/s against the 0.01; review 4's own")
    print("       model had 0.0110 m/s there. The motion at 60 Hz does not die away in either model; the speed limit, not the distance, decides that run.)")


def main():
    """python -I docs/spec/check_spec_math.py [--full] [section letters]
    Without --full the slow sweeps are left out (each says NOT RUN where it stands and in a list at the end); the run then
    takes a few minutes. With --full every check runs (about half an hour). The saved output is a run with --full."""
    global FULL
    args = [a.lower() for a in sys.argv[1:]]
    FULL = "--full" in args
    wanted = [a for a in args if a != "--full"]          # for example "o" runs section O only
    sections = (section_a, section_b, section_c, section_d, section_e, section_f, section_g, section_h,
                section_i, section_j, section_k, section_l, section_m, section_n, section_o, section_p, section_q,
                section_r, section_s, section_t, section_u, section_v)
    letters = [section.__name__[-1] for section in sections]
    unknown = [a for a in wanted if a not in letters]
    if unknown:
        print(f"unknown argument(s): {' '.join(unknown)}. Use --full and section letters {letters[0]} to {letters[-1]}.")
        sys.exit(2)
    print("check_spec_math.py: numeric checks for the Phase 1 specifications")
    print(f"Python {sys.version.split()[0]}")
    print("Run with --full: every check is run." if FULL else
          "Run WITHOUT --full: the slow sweeps are left out. Each says NOT RUN where it stands, and the end of this output lists them.")
    for section in sections:
        if not wanted or section.__name__[-1] in wanted:
            section()
    print()
    left_out = sum(n for _, _, n in NOT_RUN)
    if NOT_RUN:
        print(f"NOT RUN without --full: {left_out} checks in {len(NOT_RUN)} blocks. Run `python -I docs/spec/check_spec_math.py --full` for them:")
        for section, what, n in NOT_RUN:
            print(f"  - section {section}, {n} check{'s' if n != 1 else ''}: {what}")
    if FAILS:
        print(f"{len(FAILS)} CHECK(S) FAILED:")
        for name in FAILS:
            print("  - " + name)
        sys.exit(1)
    scope = "ALL CHECKS" if not wanted else f"CHECKS OF SECTION(S) {' '.join(wanted).upper()}"
    print(f"{scope} PASSED" if not NOT_RUN else f"{scope} THAT RUN WITHOUT --full PASSED ({left_out} checks NOT RUN)")


if __name__ == "__main__":
    main()
