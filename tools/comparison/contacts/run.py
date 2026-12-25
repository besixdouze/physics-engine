"""Times the contact stage of Rapier and Box3D on the blocks of blocks.py, one thread.

    python -I tools/comparison/contacts/blocks.py tools/comparison/target/blocks
    python -I tools/comparison/contacts/run.py <raw file.csv> [--rounds N] [--also PROGRAM]...

NOT engine code. Every round runs every program once on every block, one after the other and in another
order each time, so that whatever else the computer does disturbs all of them alike. `--also` adds a
program with the same usage and the same lines (this project's own narrow-phase, while it is not part
of the engine yet). Such a program gets the "slow" files only: it keeps nothing between ticks, so the
motion does not matter to it. The last column of a line says how many of the computer's processors
other programs used while that program ran.

The raw file has every line of every round. The table on stdout has, for each program, block and way:
the median of the rounds' medians, and the least time of all rounds.
"""

import argparse
import ctypes
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
BLOCKS = HERE / "target" / "blocks"
NAMES = ["boxes", "boxes-turned", "spheres", "capsules", "hulls-16", "hulls-32", "hulls-64", "mixed"]
COLUMNS = ("program,block,way,pairs,touching,points,not_tested_again,passes,"
           "ms_median,ms_least,ms_most,us_per_pair,round,others_used_processors")


class FileTime(ctypes.Structure):
    _fields_ = [("low", ctypes.c_uint32), ("high", ctypes.c_uint32)]

    def seconds(self):
        return ((self.high << 32) | self.low) * 1e-7


def busy_seconds():
    """Busy time of all processors together since the start of the system (Windows)."""
    idle, kernel, user = FileTime(), FileTime(), FileTime()
    ctypes.windll.kernel32.GetSystemTimes(ctypes.byref(idle), ctypes.byref(kernel), ctypes.byref(user))
    return kernel.seconds() + user.seconds() - idle.seconds()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("raw", type=Path)
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--also", type=Path, action="append", default=[])
    args = parser.parse_args()
    programs = [
        (HERE / "rapier" / "target" / "release" / "contacts_rapier.exe", True),
        (HERE / "target" / "build" / "box3d" / "contacts_box3d.exe", True),
    ] + [(p.resolve(), False) for p in args.also]
    for program, _ in programs:
        if not program.is_file():
            sys.exit(f"not built: {program}")

    head = [
        f"# contact stage, {time.strftime('%Y-%m-%d %H:%M')}, one thread, release builds",
        f"# {platform.processor()}, {platform.platform()}",
        "# command: python -I tools/comparison/contacts/run.py " + " ".join(sys.argv[1:]).replace("\\", "/"),
        "# rapier3d 0.36.1 (parry3d 0.31.1), default features and \"profiler\" (its timers); rustc 1.100.1",
        "# box3d v0.1.0 (8441b4a06d6d09dcfb0b0f704df4d847d1437b92), its own Release options, MSVC",
        COLUMNS,
    ]
    rows, lines = [], []
    for round_ in range(args.rounds):
        turn = programs[round_ % len(programs):] + programs[:round_ % len(programs)]
        for name in NAMES:
            for program, moving in turn:
                files = [str(BLOCKS / f"{name}.{s}.blk") for s in (("slow", "fast") if moving else ("slow",))]
                before, start = busy_seconds(), time.perf_counter()
                done = subprocess.run([str(program), *files], capture_output=True, text=True, check=False)
                wall = time.perf_counter() - start
                others = (busy_seconds() - before) / wall - 1.0
                if done.returncode != 0:
                    sys.exit(f"{program.name} on {name} failed: {done.stderr[-400:]}")
                for line in done.stdout.splitlines():
                    if not line.startswith(("rapier-", "box3d-", "time_")):
                        continue  # Box3D's own log goes to stdout too
                    if "REFUSED" in line:
                        lines.append(line)
                        continue
                    lines.append(f"{line},{round_ + 1},{others:.1f}")
                    rows.append(lines[-1].split(","))
        print(f"round {round_ + 1} of {args.rounds}", file=sys.stderr, flush=True)
    args.raw.write_text("\n".join(head + lines) + "\n", encoding="utf-8", newline="\n")

    groups = {}
    for row in rows:
        groups.setdefault((row[1], row[2], row[0]), []).append(row)
    print("block | way | program | pairs | touching | points | not tested again | ms median | ms least | us a pair, median")
    for (block, way, program), found in groups.items():
        median = statistics.median(float(r[8]) for r in found)
        least = min(float(r[9]) for r in found)
        print(f"{block} | {way} | {program} | {found[0][3]} | {found[0][4]} | {found[0][5]} | {found[0][6]} | "
              f"{median:.2f} | {least:.2f} | {median * 1e3 / int(found[0][3]):.3f}")
    for line in sorted({text for text in lines if "REFUSED" in text}):
        print(line)
    used = [float(r[13]) for r in rows]
    print(f"other programs used {min(used):.1f} to {max(used):.1f} processors, median {statistics.median(used):.1f}")


if __name__ == "__main__":
    main()
