"""The blocks of docs/phases/phase-06/PLAN.md section 6, as files that every engine reads.

NOT engine code. One block is 10 x 10 x 10 bodies of about 0.5 m that stand 0.4985 m apart, and the
pairs whose bounding boxes, with 0.1 m to spare on each side, overlap. The numbers come from the same
seeded generator (SplitMix64) and in the same order as in the timing program of the plan run, so the
bodies and the pairs are the same ones: PAIRS below holds the numbers of pairs that program printed,
and this one stops if its own differ.

    python -I tools/comparison/contacts/blocks.py <folder for the files>

File, little endian: b"BLK1", then u32 shapes, bodies, pairs, frames. A shape: u32 kind (0 sphere,
1 box, 2 capsule along y, 3 hull), three f32 (radius; half sides; half height and radius), u32 points,
the points as f32. A body: u32 shape. A pair: u32 a, u32 b with a < b. A frame: for every body three
f32 of position and four of rotation (x, y, z, w). Frame 0 is the block as the plan timed it.

The frames of a "slow" and of a "fast" file let every body swing about its place, in a direction, about
an axis and with a phase of its own: at most 0.1 m/s and 0.1 rad/s, or 1 m/s and 1 rad/s. The swing is
at most 2 cm and 0.02 rad to each side of its middle, so that the block stays the same block.
"""

import math
import struct
import sys
from pathlib import Path

M64 = (1 << 64) - 1
TICK = 1.0 / 60.0
FRAMES = 61
SWING = 0.02  # metres, and radians

# name, kinds, points per hull, largest tilt (rad), pairs the plan run printed
BLOCKS = [
    ("boxes", [1], 0, 0.0087, 10476),
    ("boxes-turned", [1], 0, 3.0, 13363),
    ("spheres", [0], 0, 3.0, 10476),
    ("capsules", [2], 0, 3.0, 8011),
    ("hulls-16", [3], 16, 3.0, 10451),
    ("hulls-32", [3], 32, 3.0, 10475),
    ("hulls-64", [3], 64, 3.0, 10476),
    ("mixed", [0, 1, 2, 3], 16, 3.0, 10628),
]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


class Rng:
    """SplitMix64: Steele, Lea and Flood, OOPSLA 2014."""

    def __init__(self, seed, stream):
        self.state = seed ^ (stream * 0xD6E8FEB86659FD93 & M64)
        self.next()

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & M64
        z = self.state
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9 & M64
        z = (z ^ (z >> 27)) * 0x94D049BB133111EB & M64
        return z ^ (z >> 31)

    def range(self, lo, hi):
        return lo + (hi - lo) * ((self.next() >> 11) / float(1 << 53))

    def unit_vec(self):
        while True:
            v = [self.range(-1.0, 1.0) for _ in range(3)]
            n2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
            if 1e-4 < n2 <= 1.0:
                n = math.sqrt(n2)
                return [c / n for c in v]


def qexp(axis, angle):
    s = math.sin(0.5 * angle)
    return [axis[0] * s, axis[1] * s, axis[2] * s, math.cos(0.5 * angle)]


def qmul(a, b):
    return [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]


def rows(q):
    n = math.sqrt(sum(c * c for c in q))
    x, y, z, w = [c / n for c in q]
    return [
        [1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
        [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
        [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)],
    ]


def core(shape):
    """The points of the shape and the radius around them."""
    kind, size, points = shape
    if kind == 0:
        return [(0.0, 0.0, 0.0)], size[0]
    if kind == 2:
        return [(0.0, -size[0], 0.0), (0.0, size[0], 0.0)], size[1]
    if kind == 1:
        return [(sx * size[0], sy * size[1], sz * size[2])
                for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)], 0.0
    return points, 0.0


def bounds(shape, pos, rot):
    points, radius = core(shape)
    r = rows(rot)
    lo, hi = [], []
    for k in range(3):
        d = [r[k][0] * p[0] + r[k][1] * p[1] + r[k][2] * p[2] for p in points]
        lo.append(pos[k] + min(d) - radius - 0.1)
        hi.append(pos[k] + max(d) + radius + 0.1)
    return lo, hi


def make(kinds, corners, tilt):
    rng = Rng(7, 0x7171)
    shapes = []
    for _ in range(20):
        for kind in kinds:
            if kind == 0:
                shapes.append((0, [0.25, 0.0, 0.0], []))
            elif kind == 1:
                shapes.append((1, [0.25, 0.25, 0.25], []))
            elif kind == 2:
                shapes.append((2, [0.125, 0.125, 0.0], []))
            else:
                points = []
                for _ in range(corners):
                    d = rng.unit_vec()
                    points.append((f32(0.28 * d[0]), f32(0.26 * d[1]), f32(0.25 * d[2])))
                shapes.append((3, [0.0, 0.0, 0.0], points))
    bodies = []
    for i in range(1000):
        at = [0.4985 * k for k in (i % 10, i // 10 % 10, i // 100)]
        axis = rng.unit_vec()
        q = qexp(axis, rng.range(0.0, tilt))
        off = rng.unit_vec()
        by = rng.range(0.0, 0.001)
        pos = [f32(at[k] + off[k] * by) for k in range(3)]
        bodies.append(((i * 7) % len(shapes), pos, [f32(c) for c in q]))
    boxes = [bounds(shapes[s], p, q) for s, p, q in bodies]
    pairs = []
    for i in range(1000):
        lo, hi = boxes[i]
        for j in range(i + 1, 1000):
            lo2, hi2 = boxes[j]
            if (lo[0] <= hi2[0] and lo2[0] <= hi[0] and lo[1] <= hi2[1] and lo2[1] <= hi[1]
                    and lo[2] <= hi2[2] and lo2[2] <= hi[2]):
                pairs.append((i, j))
    return shapes, bodies, pairs


def frames(bodies, speed):
    """Frame 0 is the block itself, whatever the speed."""
    rng = Rng(11, 0x5111)
    swings = [(rng.unit_vec(), rng.unit_vec(), rng.range(0.0, 2.0 * math.pi)) for _ in bodies]
    omega = speed / SWING
    out = []
    for n in range(FRAMES):
        frame = []
        for (_, pos, rot), (way, axis, phase) in zip(bodies, swings):
            if n == 0:
                frame.append(pos + rot)
                continue
            s = SWING * (math.sin(omega * TICK * n + phase) - math.sin(phase))
            q = qmul(qexp(axis, s), rot)
            size = math.sqrt(sum(c * c for c in q))
            frame.append([pos[k] + way[k] * s for k in range(3)] + [c / size for c in q])
        out.append(frame)
    return out


def write(path, shapes, bodies, pairs, moving):
    out = bytearray(b"BLK1")
    out += struct.pack("<4I", len(shapes), len(bodies), len(pairs), len(moving))
    for kind, size, points in shapes:
        out += struct.pack("<I3fI", kind, *size, len(points))
        for p in points:
            out += struct.pack("<3f", *p)
    for shape, _, _ in bodies:
        out += struct.pack("<I", shape)
    for pair in pairs:
        out += struct.pack("<2I", *pair)
    for frame in moving:
        for body in frame:
            out += struct.pack("<7f", *body)
    path.write_bytes(out)


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: blocks.py <folder for the files>")
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    for name, kinds, corners, tilt, expected in BLOCKS:
        shapes, bodies, pairs = make(kinds, corners, tilt)
        if len(pairs) != expected:
            sys.exit(f"{name}: {len(pairs)} pairs, the plan run had {expected}: not the same block")
        for speed_name, speed in (("slow", 0.1), ("fast", 1.0)):
            write(folder / f"{name}.{speed_name}.blk", shapes, bodies, pairs, frames(bodies, speed))
        print(f"{name}: {len(shapes)} shapes, {len(bodies)} bodies, {len(pairs)} pairs, as in the plan run")


if __name__ == "__main__":
    main()
