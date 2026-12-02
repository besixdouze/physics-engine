"""Numeric checks of the formulas used in the Phase 0 research documents.

Not engine code. Run:  python -I docs/research/check_formulas.py
Output is pasted into docs/research/RESEARCH.md section 17.

Two kinds of check, marked in the output:
  [independent]  integrates the equations of motion (or a volume integral) with a
                 tiny step and compares with the closed form
  [arithmetic]   only evaluates a formula; it shows numbers, it does not prove them
Ranges of parameters are used, not one fixed case.
"""
import math
import random

random.seed(20261201)
G = 9.81


def free_fall():
    worst = 0.0
    for _ in range(200):
        h = random.choice([1 / 30, 1 / 60, 1 / 120, 1 / 240])
        n = random.randint(1, 600)
        y0 = random.uniform(-50, 50)
        v0 = random.uniform(-20, 20)
        g = random.uniform(1.0, 25.0)
        y, v = y0, v0
        for _ in range(n):
            v -= g * h          # velocity first
            y += v * h          # then position with the NEW velocity
        closed = y0 + v0 * n * h - g * h * h * n * (n + 1) / 2
        worst = max(worst, abs(y - closed))
        t = n * h
        exact = y0 + v0 * t - g * t * t / 2
        gap = exact - closed    # should equal g*h*t/2 for ANY v0
        worst = max(worst, abs(gap - g * h * t / 2))
    print("[independent] free fall: max |recurrence - closed form| and |gap - g h t/2| = %.3e" % worst)
    print("  gap at g=9.81, h=1/60, t=1 s: %.5f m" % (G * (1 / 60) * 1 / 2))
    print("  gap with 4 substeps (h=1/240):  %.5f m" % (G * (1 / 240) * 1 / 2))
    # explicit Euler (position first) errs the other way
    y, v, h = 0.0, 0.0, 1 / 60
    for _ in range(60):
        y += v * h
        v -= G * h
    print("  explicit Euler after 1 s: y = %.5f (exact %.5f, semi-implicit %.5f)"
          % (y, -G / 2, -G / 2 - G * h / 2))


def sliding_sphere():
    worst_v = worst_t = worst_d = worst_e = 0.0
    for _ in range(100):
        v0 = random.uniform(0.5, 20)
        mu = random.uniform(0.05, 1.2)
        r = random.uniform(0.05, 2.0)
        m = random.uniform(0.1, 50)
        inertia = 0.4 * m * r * r
        dt = 1e-5
        v, w, t, x = v0, 0.0, 0.0, 0.0
        while v - w * r > 0:
            f = mu * m * G
            v -= f / m * dt
            w += f * r / inertia * dt
            x += v * dt
            t += dt
        worst_v = max(worst_v, abs(v - 5 * v0 / 7) / v0)
        worst_t = max(worst_t, abs(t - 2 * v0 / (7 * mu * G)) / t)
        worst_d = max(worst_d, abs(x - 12 * v0 * v0 / (49 * mu * G)) / x)
        ke0 = 0.5 * m * v0 * v0
        ke1 = 0.5 * m * v * v + 0.5 * inertia * w * w
        worst_e = max(worst_e, abs((ke0 - ke1) / ke0 - 2 / 7))
    print("[independent] sliding sphere: rel err v=5v0/7 %.2e, t=2v0/(7 mu g) %.2e, "
          "d=12 v0^2/(49 mu g) %.2e, energy lost=2/7 %.2e"
          % (worst_v, worst_t, worst_d, worst_e))


def rolling_incline():
    worst = 0.0
    for _ in range(100):
        th = math.radians(random.uniform(2, 60))
        m = random.uniform(0.1, 50)
        r = random.uniform(0.05, 2.0)
        inertia = 0.4 * m * r * r
        # unknowns a (along slope) and friction f, with a = alpha r:
        #   m a = m g sin(th) - f ;  I a / r = f r
        a = G * math.sin(th) / (1 + inertia / (m * r * r))
        f = inertia * a / (r * r)
        worst = max(worst, abs(a - 5 * G * math.sin(th) / 7))
        mu_needed = f / (m * G * math.cos(th))
        worst = max(worst, abs(mu_needed - 2 * math.tan(th) / 7))
    print("[arithmetic] rolling incline: solving the two force equations gives a=5 g sin/7 "
          "and mu_min=2 tan/7, residual %.2e" % worst)


def box_incline():
    # sliding block and the tipping limit of a box of base b (along slope), height c
    for th_deg, mu_k in [(20, 0.2), (35, 0.5), (50, 0.9)]:
        th = math.radians(th_deg)
        a = G * (math.sin(th) - mu_k * math.cos(th))
        print("[arithmetic] box incline: theta=%d mu_k=%.1f -> a=%.4f m/s^2 (%s)"
              % (th_deg, mu_k, a, "slides" if a > 0 else "would stop"))
    print("  tipping (base b along the slope, height c): at rest it tips when "
          "tan(theta) > b/c;")
    print("  while sliding it tips when mu_k > b/c. So a resting box tips before it "
          "slides only if mu_s > b/c.")


def bounce():
    worst = 0.0
    for _ in range(100):
        e = random.uniform(0.0, 1.0)
        hgt = random.uniform(0.1, 20)
        v = math.sqrt(2 * G * hgt)
        worst = max(worst, abs((e * v) ** 2 / (2 * G) - e * e * hgt))
    print("[arithmetic] bounce: |(e v)^2/(2g) - e^2 H| = %.2e (an identity)" % worst)
    h = 1 / 60
    for hgt in (0.5, 2.0, 10.0):
        v = math.sqrt(2 * G * hgt)
        print("  H=%.1f m: impact speed %.2f m/s moves %.3f m per 60 Hz tick; "
              "one-tick timing error changes speed by up to g h = %.3f m/s (%.1f%% of e^2 H)"
              % (hgt, v, v * h, G * h, 100 * 2 * G * h / v))


def head_on():
    worst = 0.0
    for _ in range(200):
        m1, m2 = random.uniform(0.1, 20), random.uniform(0.1, 20)
        u1, u2 = random.uniform(0, 10), random.uniform(-10, 0)
        e = random.uniform(0, 1)
        v1 = (m1 * u1 + m2 * u2 - m2 * e * (u1 - u2)) / (m1 + m2)
        v2 = (m1 * u1 + m2 * u2 + m1 * e * (u1 - u2)) / (m1 + m2)
        worst = max(worst, abs(m1 * u1 + m2 * u2 - m1 * v1 - m2 * v2))
        worst = max(worst, abs((v2 - v1) - e * (u1 - u2)))
    print("[independent] head-on: momentum and restitution residual of the formulas = %.2e" % worst)
    print("  equal masses, e=1: v1'=u2, v2'=u1 ->",
          (1 * 3 + 1 * -2 - 1 * 1 * (3 - -2)) / 2, (1 * 3 + 1 * -2 + 1 * 1 * (3 - -2)) / 2)


def intermediate_axis():
    # torque-free Euler equations in the body frame, RK4, f64
    def run(eps, i=(1.0, 2.0, 3.0), w2=5.0, t_end=60.0, dt=1e-4):
        i1, i2, i3 = i
        w = [eps, w2, eps]

        def f(w):
            return [(i2 - i3) * w[1] * w[2] / i1,
                    (i3 - i1) * w[2] * w[0] / i2,
                    (i1 - i2) * w[0] * w[1] / i3]
        flips, t, last_sign, times = 0, 0.0, 1, []
        while t < t_end:
            k1 = f(w)
            k2 = f([w[j] + 0.5 * dt * k1[j] for j in range(3)])
            k3 = f([w[j] + 0.5 * dt * k2[j] for j in range(3)])
            k4 = f([w[j] + dt * k3[j] for j in range(3)])
            w = [w[j] + dt * (k1[j] + 2 * k2[j] + 2 * k3[j] + k4[j]) / 6 for j in range(3)]
            t += dt
            s = 1 if w[1] > 0 else -1
            if s != last_sign:
                flips += 1
                times.append(t)
                last_sign = s
        period = (times[2] - times[0]) if len(times) > 2 else float("nan")
        return flips, period
    print("[independent] intermediate axis: inertias (1, 2, 3), spin 5 rad/s about the "
          "middle axis,")
    print("  perturbation eps rad/s on BOTH other axes:")
    for eps in (1e-1, 1e-2, 1e-3, 1e-4):
        flips, period = run(eps)
        print("  eps %.0e -> %d sign flips in 60 s, full period %.3f s" % (eps, flips, period))


def capsule_inertia():
    # Independent check: integrate thin discs along the axis (y). No hemisphere formula used.
    worst_x = worst_y = 0.0
    for _ in range(20):
        r = random.uniform(0.05, 2.0)
        length = random.uniform(0.0, 5.0)     # cylinder part
        rho = random.uniform(100.0, 3000.0)
        n = 200000
        y0, y1 = -(length / 2 + r), (length / 2 + r)
        dy = (y1 - y0) / n
        mass = ixx = iyy = 0.0
        for i in range(n):
            y = y0 + (i + 0.5) * dy
            if abs(y) <= length / 2:
                rad2 = r * r
            else:
                d = abs(y) - length / 2
                rad2 = max(r * r - d * d, 0.0)
            dm = rho * math.pi * rad2 * dy
            mass += dm
            iyy += dm * rad2 / 2                 # disc about its own axis
            ixx += dm * (rad2 / 4 + y * y)       # disc about a diameter, shifted by y
        mc = rho * math.pi * r * r * length
        mh = rho * (2.0 / 3.0) * math.pi * r ** 3
        f_iyy = mc * r * r / 2 + 2 * (2.0 / 5.0) * mh * r * r
        f_ixx = (mc * (r * r / 4 + length * length / 12)
                 + 2 * mh * ((83.0 / 320.0) * r * r + (length / 2 + 3 * r / 8) ** 2))
        worst_x = max(worst_x, abs(ixx - f_ixx) / f_ixx)
        worst_y = max(worst_y, abs(iyy - f_iyy) / f_iyy)
        assert abs(mass - (mc + 2 * mh)) / mass < 1e-6
    print("[independent] capsule inertia against disc integration: rel err Ixx %.1e, Iyy %.1e; "
          "2/5 - (3/8)^2 = %.6f = 83/320 = %.6f" % (worst_x, worst_y, 0.4 - 0.375 ** 2, 83 / 320))


def quat_to_matrix(q):
    x, y, z, w = q
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]


def handedness():
    # Mirror Z (M = diag(1, 1, -1)). A rotation R becomes M R M.
    m = [1.0, 1.0, -1.0]
    worst_good = worst_naive = worst_w = 0.0
    for _ in range(1000):
        q = [random.gauss(0, 1) for _ in range(4)]
        n = math.sqrt(sum(c * c for c in q))
        q = [c / n for c in q]
        r = quat_to_matrix(q)
        target = [[m[i] * r[i][j] * m[j] for j in range(3)] for i in range(3)]
        good = quat_to_matrix([-q[0], -q[1], q[2], q[3]])
        naive = quat_to_matrix([q[0], q[1], -q[2], q[3]])
        for i in range(3):
            for j in range(3):
                worst_good = max(worst_good, abs(good[i][j] - target[i][j]))
                worst_naive = max(worst_naive, abs(naive[i][j] - target[i][j]))
        # angular velocity: mirror of (w x p) must equal w' x (mirror of p)
        w = [random.uniform(-5, 5) for _ in range(3)]
        p = [random.uniform(-5, 5) for _ in range(3)]
        cross = lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
                              a[0] * b[1] - a[1] * b[0]]
        lhs = [m[i] * c for i, c in enumerate(cross(w, p))]
        w2 = [-w[0], -w[1], w[2]]
        rhs = cross(w2, [m[i] * c for i, c in enumerate(p)])
        worst_w = max(worst_w, max(abs(lhs[i] - rhs[i]) for i in range(3)))
    print("[independent] handedness (mirror Z), 1000 random rotations: quaternion rule "
          "(-x,-y,z,w) error %.1e; angular velocity rule (-x,-y,z) error %.1e; "
          "naive (x,y,-z,w) error %.2f" % (worst_good, worst_w, worst_naive))


def tunneling():
    for r, wall, hz in ((0.05, 0.02, 60), (0.05, 0.02, 120), (0.25, 0.10, 60)):
        print("[arithmetic] tunneling: radius %.2f m, wall %.2f m, %d Hz -> can skip above "
              "(w + 2r) x Hz = %.1f m/s; can leave by the far side above (r + w/2) x Hz = %.1f m/s"
              % (r, wall, hz, (wall + 2 * r) * hz, (r + wall / 2) * hz))


def wall_wrong_side():
    # Independent check of the two tunneling speeds. A sphere is stepped in whole ticks toward
    # a slab (faces at x = 0 and x = w). An overlap is resolved the plain discrete way: the
    # sphere is pushed out through the NEAREST face, with no memory of where it came from.
    # The speeds are found by bisection on the simulated outcome; no threshold formula is used.
    def outcome(r, w, hz, v, start_gap):
        h = 1.0 / hz
        x = -r - start_gap                  # centre; x = -r means touching the front face
        for _ in range(4):
            x += v * h
            if x <= -r:
                continue                    # not at the wall yet
            if x >= w + r:
                return "missed"             # no tick ever saw an overlap
            return "front" if x < w / 2 else "far"
        return "front"

    def lowest_speed(r, w, hz, bad):
        # lowest speed at which SOME starting gap (0 to one tick of travel) ends in `bad`
        def any_bad(v):
            step = v / hz
            return any(outcome(r, w, hz, v, step * i / 500.0) in bad for i in range(501))
        lo, hi = 0.0, 4.0 * (w + 2 * r) * hz
        for _ in range(40):
            mid = (lo + hi) / 2
            if any_bad(mid):
                hi = mid
            else:
                lo = mid
        return hi

    worst_far = worst_miss = 0.0
    for _ in range(30):
        r = random.uniform(0.02, 0.5)
        w = random.uniform(0.01, 0.3)
        hz = random.choice([30, 60, 120, 240])
        v_far = lowest_speed(r, w, hz, ("far", "missed"))
        v_miss = lowest_speed(r, w, hz, ("missed",))
        worst_far = max(worst_far, abs(v_far - (r + w / 2) * hz) / v_far)
        worst_miss = max(worst_miss, abs(v_miss - (w + 2 * r) * hz) / v_miss)
    print("[independent] wall, plain discrete check, pushed out through the nearest face "
          "(30 random cases: radius 0.02-0.5 m, wall 0.01-0.3 m, 30-240 Hz):")
    print("  lowest speed that ends on the FAR side, against (r + w/2) x Hz: "
          "worst relative difference %.1e" % worst_far)
    print("  lowest speed that misses the wall completely, against (w + 2r) x Hz: "
          "worst relative difference %.1e" % worst_miss)
    print("  example: radius 0.05 m, wall 0.02 m, 60 Hz -> far side from %.2f m/s, "
          "complete miss from %.2f m/s"
          % (lowest_speed(0.05, 0.02, 60, ("far", "missed")),
             lowest_speed(0.05, 0.02, 60, ("missed",))))


def friction_cone():
    # box clamp (each tangent separately) vs cone clamp: available friction by direction
    mu, jn = 0.5, 1.0
    worst = 0.0
    for deg in range(0, 91, 15):
        a = math.radians(deg)
        box = min(mu * jn / max(abs(math.cos(a)), 1e-12), mu * jn / max(abs(math.sin(a)), 1e-12))
        worst = max(worst, box / (mu * jn))
    print("[arithmetic] friction: clamping two tangents separately allows up to %.4f x mu*jn "
          "on the diagonal (sqrt 2 = %.4f)" % (worst, math.sqrt(2)))
    print("  sliding distance d = v0^2/(2 mu g) then comes out %.1f%% short on the diagonal"
          % (100 * (1 - 1 / worst)))


def rollback_budget():
    print("[arithmetic] rollback budget: ticks to re-simulate = latency x tick rate")
    for ms, hz in ((250, 90), (100, 60), (150, 60), (250, 60)):
        print("  %d ms at %d Hz -> %.1f ticks" % (ms, hz, ms / 1000 * hz))
    print("  (k + 1) x step is a LOWER bound: it leaves out save and restore.")
    print("  Example from unified-box3d's own numbers: 8 ticks x 240 us step = %d us; "
          "measured 8-tick rollback 2647 us = %.0f%% more" % (8 * 240, 100 * (2647 / (8 * 240) - 1)))
    for step_ms in (8.0, 2.0, 1.0, 0.25):
        for k in (5, 10, 25):
            print("  step %.2f ms, %2d re-simulated ticks + 1 new: %.1f ms per frame (16.7 ms frame)"
                  % (step_ms, k, step_ms * (k + 1)))


def instancing():
    print("[arithmetic] instancing: 20000 x 48 bytes = %d bytes = %.3f MB (10^6) = %.3f MiB (2^20)"
          % (20000 * 48, 20000 * 48 / 1e6, 20000 * 48 / 2 ** 20))
    print("  20000 x 500 triangles = %d triangles per pass" % (20000 * 500))


for fn in (free_fall, sliding_sphere, rolling_incline, box_incline, bounce, head_on,
           intermediate_axis, capsule_inertia, handedness, tunneling, wall_wrong_side,
           friction_cone, rollback_budget, instancing):
    fn()
