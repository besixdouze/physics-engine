#!/usr/bin/env python3
"""Gate tool: produces the evidence in each phase report. Python 3.9+, standard library only.

  lock    OWNER ONLY. Record hashes of protected files and names of acceptance tests.
  unlock  OWNER ONLY. Remove one file from the lock so it can be changed.
  check   Run every check and print the result. Claude Code may use this.
  report  OWNER ONLY. Run every check and write the report you upload for review.

Run the owner-only commands from a copy of this file kept OUTSIDE the project folder:
  python ../gate-trusted/gate.py lock --root .
  python ../gate-trusted/gate.py report --root . --phase 3 --type build
The outside copy remembers the last lock code it created and turns the report RED if the
lock file was recreated by anything else.
"""
import argparse
import datetime
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

CONFIG_REL = "tools/gate/gate.json"
LOCK_REL = "tools/gate/protected.lock.json"
SELF_REL = "tools/gate/gate.py"
SKIP_DIRS = {".git", "target", "node_modules", "__pycache__", "Library"}
RUN_TYPES = ["docs", "plan", "build", "fix", "gate"]


# ---------------------------------------------------------------- helpers

def read_bytes_lf(path):
    # Line endings are normalised so a Windows checkout does not look like tampering.
    return path.read_bytes().replace(b"\r\n", b"\n")


def sha256_file(path):
    return hashlib.sha256(read_bytes_lf(path)).hexdigest()


def read_text(path):
    return path.read_text(encoding="utf-8", errors="replace")


def glob_to_regex(pattern):
    out, i = "", 0
    while i < len(pattern):
        if pattern[i:i + 3] == "**/":
            out += "(?:.*/)?"
            i += 3
        elif pattern[i:i + 2] == "**":
            out += ".*"
            i += 2
        elif pattern[i] == "*":
            out += "[^/]*"
            i += 1
        else:
            out += re.escape(pattern[i])
            i += 1
    return re.compile("^" + out + "$", re.IGNORECASE)


def matches(rel, patterns):
    return any(glob_to_regex(p).match(rel) for p in patterns)


def walk_files(root, start="."):
    base = root / start
    if base.is_file():
        yield base.relative_to(root).as_posix(), base
        return
    if not base.exists():
        return
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            path = Path(dirpath) / name
            yield path.relative_to(root).as_posix(), path


def fenced(text, lang=""):
    # The fence is always longer than any backtick run inside, so embedded text
    # cannot end the block early and pose as part of the report.
    longest = max((len(m) for m in re.findall(r"`+", text)), default=0)
    fence = "`" * max(3, longest + 1)
    return f"{fence}{lang}\n{text.rstrip()}\n{fence}"


def load_json(path):
    return json.loads(read_text(path))


# ---------------------------------------------------------------- lock

def protected_files(root, cfg):
    found = {}
    patterns = cfg["protected"] + cfg["always_blocked"]
    for rel, path in walk_files(root):
        if rel == LOCK_REL or matches(rel, cfg.get("warn_only", [])):
            continue
        if matches(rel, patterns):
            found[rel] = sha256_file(path)
    return found


def strip_comments(source):
    source = re.sub(r"/\*.*?\*/", "", source, flags=re.S)
    return re.sub(r"//[^\n]*", "", source)


def find_tests(root, cfg):
    """Acceptance tests as 'file_stem::function'. Only top-level files in the locked test folder."""
    folder = root / cfg["locked_test_dir"]
    tests = set()
    if folder.is_dir():
        pattern = re.compile(
            r"#\[\s*test\s*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?fn\s+([A-Za-z_]\w*)")
        for path in sorted(folder.glob("*.rs")):
            for name in pattern.findall(strip_comments(read_text(path))):
                tests.add(f"{path.stem}::{name}")
    return sorted(tests)


def lock_code(files, tests):
    blob = json.dumps({"files": files, "tests": tests}, sort_keys=True)
    return hashlib.sha256(blob.encode()).hexdigest()[:12]


def is_outside(root):
    return root not in Path(__file__).resolve().parents


def memory_path():
    return Path(__file__).resolve().parent / "lock-codes.json"


def remembered_code(root):
    try:
        return load_json(memory_path()).get(root.as_posix())
    except (ValueError, OSError):
        return None


def remember_code(root, code):
    if not is_outside(root):
        print("NOTE: this is the in-project script. Use your outside copy for owner commands.")
        return
    try:
        data = load_json(memory_path())
    except (ValueError, OSError):
        data = {}
    data[root.as_posix()] = code
    memory_path().write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(f"Saved the lock code next to your outside copy ({memory_path().name}).")


def load_lock(root):
    path = root / LOCK_REL
    if not path.is_file():
        return None
    return load_json(path)


def write_lock(root, files, tests):
    data = {
        "created": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
        "files": files,
        "tests": tests,
    }
    (root / LOCK_REL).write_text(json.dumps(data, indent=2, sort_keys=True) + "\n",
                                 encoding="utf-8")
    return lock_code(files, tests)


def cmd_lock(root, cfg):
    files = protected_files(root, cfg)
    tests = find_tests(root, cfg)
    old = load_lock(root)
    if old:
        for rel in sorted(set(files) | set(old["files"])):
            if rel not in old["files"]:
                print(f"  newly locked : {rel}")
            elif rel not in files:
                print(f"  REMOVED      : {rel}")
            elif files[rel] != old["files"][rel]:
                print(f"  CHANGED      : {rel}")
        for name in sorted(set(old["tests"]) - set(tests)):
            print(f"  TEST REMOVED : {name}")
    code = write_lock(root, files, tests)
    remember_code(root, code)
    print(f"Locked {len(files)} files and {len(tests)} acceptance tests.")
    print(f"LOCK CODE: {code}   <- write this down outside the project")


def cmd_unlock(root, target):
    lock = load_lock(root)
    if not lock:
        sys.exit("There is no lock file.")
    target = Path(target).as_posix()
    if target not in lock["files"]:
        sys.exit(f"Not in the lock: {target}")
    del lock["files"][target]
    code = write_lock(root, lock["files"], lock["tests"])
    remember_code(root, code)
    print(f"Unlocked {target}. Run 'lock' again after you have reviewed the change.")
    print(f"LOCK CODE: {code}")


# ---------------------------------------------------------------- running commands

def run(root, argv, timeout):
    env = dict(os.environ, CARGO_TERM_COLOR="never", NO_COLOR="1", RUST_BACKTRACE="0")
    started = datetime.datetime.now()
    try:
        proc = subprocess.run(argv, cwd=root, env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=timeout)
        code, out = proc.returncode, proc.stdout.decode("utf-8", "replace")
    except FileNotFoundError:
        code, out = 127, f"command not found: {argv[0]}"
    except subprocess.TimeoutExpired as err:
        partial = (err.stdout or b"").decode("utf-8", "replace")
        code, out = -1, partial + f"\nTIMEOUT after {timeout} seconds"
    return code, out, (datetime.datetime.now() - started).total_seconds()


def parse_tests(output):
    results, stem = [], ""
    totals = {"passed": 0, "failed": 0, "ignored": 0, "filtered": 0}
    for line in output.splitlines():
        running = re.match(r"^\s*Running (?:unittests )?(\S+?\.rs)\b", line)
        if running:
            stem = Path(running.group(1).replace("\\", "/")).stem
            continue
        if re.match(r"^\s*Doc-tests ", line):
            stem = "doc"
            continue
        one = re.match(r"^test (.+?)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", line)
        if one:
            results.append((stem, one.group(1).split("::")[-1], one.group(2)))
        total = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; "
                          r"\d+ measured; (\d+) filtered out", line)
        if total:
            for key, value in zip(["passed", "failed", "ignored", "filtered"], total.groups()):
                totals[key] += int(value)
    return results, totals


def test_state(results, test_id):
    stem, name = test_id.split("::", 1)
    states = [s for (st, n, s) in results if st == stem and n == name]
    if not states:
        return "DID NOT RUN"
    for bad in ("FAILED", "ignored"):
        if bad in states:
            return bad
    return "ok"


def excerpt(output, failed):
    lines = output.splitlines()
    parts = []
    if failed:
        wanted = set()
        for i, line in enumerate(lines):
            if "panicked at" in line:
                wanted.update(range(i, min(i + 5, len(lines))))  # keep the assertion message
            elif re.search(r"FAILED|^error", line):
                wanted.add(i)
        if wanted:
            parts.append("--- failure lines (up to 80) ---")
            parts.extend(lines[i] for i in sorted(wanted)[:80])
            parts.append("--- end of output ---")
    parts.extend(lines[-40:])
    return "\n".join(parts) or "(no output)"


# ---------------------------------------------------------------- static checks

def scan_markers(root, cfg):
    hits = []
    for rule in cfg["markers"]:
        regex = re.compile(rule["pattern"])
        for start in rule["paths"]:
            for rel, path in walk_files(root, start):
                if not any(rel.endswith(s) for s in rule.get("files", [".rs"])):
                    continue
                for number, line in enumerate(read_text(path).splitlines(), 1):
                    if regex.search(line):
                        hits.append({"rule": rule["name"], "level": rule["level"],
                                     "plan_ok": rule.get("allowed_in_plan", False),
                                     "where": f"{rel}:{number}", "text": line.strip()[:160]})
    return hits


def forbidden_crates(root, cfg):
    lockfile = root / "Cargo.lock"
    if not lockfile.is_file():
        return []
    names = re.findall(r'^name = "([^"]+)"', read_text(lockfile), flags=re.M)
    rules = [re.compile(p) for p in cfg["forbidden_crate_patterns"]]
    return sorted({n for n in names if any(r.match(n) for r in rules)})


# What top_attributes() reads: a crate attribute made only of names, blanks and ( ) : , =
# and, before it, blank lines and "//" comments. An attribute with a quote, a bracket or a
# slash in it is not read: text could hide there.
PLAIN_ATTRIBUTE = re.compile(r"#\s*!\s*\[([\w\s:(),=]*)\]")
BLANKS_AND_LINE_COMMENTS = re.compile(r"(?:[ \t\r\n]+|//[^\n]*)*")
LIBRARY_KINDS = {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}


def top_attributes(source):
    """The crate attributes at the top of a Rust source file, each as the text between
    "#![" and "]" without blanks: "forbid(unsafe_code)".

    Only blank lines, "//" comments and plain attributes are read. Reading stops at the
    first thing that is none of these: an item, a block comment, an attribute with a
    string in it. Rust allows no crate attribute after the first item, and what is read
    here cannot hold a string or a comment, so text is never taken for an attribute. The
    price: a required attribute must stand above any attribute that has a string in it.
    """
    found = []
    at = 1 if source.startswith(chr(0xFEFF)) else 0  # a byte-order mark
    while True:
        at = BLANKS_AND_LINE_COMMENTS.match(source, at).end()
        attribute = PLAIN_ATTRIBUTE.match(source, at)
        if not attribute:
            return found
        text = re.sub(r"\s+", " ", attribute.group(1)).strip()
        found.append(re.sub(r" ?([:(),=]) ?", r"\1", text))
        at = attribute.end()


def path_key(path):
    # One spelling for one folder, so that cargo's paths and the gate's compare.
    return os.path.normcase(os.path.realpath(str(path)))


def cargo_packages(root, cfg):
    """The packages of the workspace as cargo itself reads the manifests, by folder.
    Returns (packages, None), or (None, why they could not be read)."""
    argv = cfg.get("core_metadata_command")
    if not argv:
        return None, f"{CONFIG_REL} has no core_metadata_command"
    print(f"  running core-metadata: {' '.join(argv)}", flush=True)
    try:
        proc = subprocess.run(argv, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              timeout=600)
    except FileNotFoundError:
        return None, f"command not found: {argv[0]}"
    except subprocess.TimeoutExpired:
        return None, "the command did not end in 600 seconds"
    if proc.returncode != 0:
        last = proc.stderr.decode("utf-8", "replace").strip().splitlines()[-1:]
        return None, f"exit code {proc.returncode}" + (f" ({last[0].strip()})" if last else "")
    try:
        packages = json.loads(proc.stdout.decode("utf-8", "replace"))["packages"]
        return {path_key(Path(p["manifest_path"]).parent): p for p in packages}, None
    except (ValueError, KeyError, TypeError):
        return None, "the command did not print cargo metadata"


def core_dependencies(root, cfg, crates):
    """Problems with what the core crates depend on and are built from.

    DECISIONS.md D-016: no third-party crates in the five core crates, and the test tools
    stay outside them. So a dependency of a core crate, of any kind (normal, build or dev),
    must be another core crate of this workspace, given by its path. The list is cargo's
    own, so a table for one target, a renamed crate and one taken from the workspace are
    all seen.
    """
    packages, why = cargo_packages(root, cfg)
    if packages is None:
        return [f"The dependencies of the core crates could not be read: {why}"]
    problems = []
    core = {path_key(root / crate) for crate in cfg["core_crates"]}
    try:
        for crate in crates:
            package = packages.get(path_key(root / crate))
            if package is None:
                problems.append(f"{crate}: cargo does not list it as a package of the workspace")
                continue
            lib = path_key(root / crate / "src" / "lib.rs")
            for target in package["targets"]:
                if LIBRARY_KINDS & set(target["kind"]) and path_key(target["src_path"]) != lib:
                    problems.append(f"{crate}: its library must be built from src/lib.rs, "
                                    "the file whose attributes the gate reads")
            for dep in package["dependencies"]:
                path = dep.get("path")
                if path and dep.get("source") is None and path_key(path) in core:
                    continue
                kind = dep.get("kind") or "normal"
                label = "dependency" if kind == "normal" else f"{kind}-dependency"
                problems.append(f"{crate}: {label} '{dep['name']}' is not a core crate of "
                                "this workspace. The core takes no outside code (D-016).")
    except (KeyError, TypeError, AttributeError):
        problems.append("The dependencies of the core crates could not be read: "
                        "the command did not print cargo metadata")
    return problems


def core_rules(root, cfg):
    problems, crates = [], []
    template = root / cfg["core_clippy_template"]
    for crate in cfg["core_crates"]:
        folder = root / crate
        if not folder.is_dir():
            continue
        crates.append(crate)
        local = folder / "clippy.toml"
        if not local.is_file():
            problems.append(f"{crate}: clippy.toml is missing")
        elif not template.is_file() or read_bytes_lf(local) != read_bytes_lf(template):
            problems.append(f"{crate}: clippy.toml differs from {cfg['core_clippy_template']}")
        if (folder / ".clippy.toml").exists():
            problems.append(f"{crate}: .clippy.toml is not allowed")
        lib = folder / "src" / "lib.rs"
        have = top_attributes(read_text(lib)) if lib.is_file() else []
        for needed in cfg["required_in_core_lib"]:
            wanted = top_attributes(needed)
            if not wanted or any(one not in have for one in wanted):
                problems.append(f"{crate}: src/lib.rs must have {needed} as a crate attribute "
                                "at its top: above the first item, and above any attribute "
                                "with a string in it")
    if crates:
        problems += core_dependencies(root, cfg, crates)
    return problems


# ---------------------------------------------------------------- git

def git(root, *args):
    code, out, _ = run(root, ["git", *args], 120)
    return out.rstrip() if code == 0 else None


def git_info(root):
    head = git(root, "rev-parse", "HEAD")
    if head is None:
        return {"commit": "no git commit found", "branch": "-", "base": None,
                "status": "-", "stat": "-", "untracked": []}
    base = git(root, "describe", "--tags", "--match", "phase-*-approved", "--abbrev=0")
    if base is None:
        first = git(root, "rev-list", "--max-parents=0", "HEAD")
        base = first.splitlines()[0] if first else "HEAD"
    untracked = git(root, "ls-files", "--others", "--exclude-standard") or ""
    return {
        "commit": head,
        "branch": git(root, "rev-parse", "--abbrev-ref", "HEAD") or "-",
        "base": base,
        "status": git(root, "status", "--porcelain") or "(clean)",
        "stat": git(root, "diff", "--stat", base) or "(no tracked changes)",
        "untracked": untracked.splitlines(),
    }


def phase_section(root, cfg, phase):
    path = root / cfg["roadmap"]
    if not path.is_file():
        return "ROADMAP NOT FOUND"
    wanted = []
    keep = False
    for line in read_text(path).splitlines():
        if line.startswith("## "):
            keep = bool(re.match(rf"## Phase {phase}\b", line)) or line.startswith("## Every gate")
        if keep:
            wanted.append(line)
    return "\n".join(wanted) or f"No section for Phase {phase} in {cfg['roadmap']}"


# ---------------------------------------------------------------- evaluation

def previous_evidence(root):
    found = []
    for path in (root / "docs" / "phases").glob("phase-*/P*-run-*-evidence.json"):
        match = re.match(r"P(\d+)-run-(\d+)-evidence\.json", path.name)
        if match:
            found.append((int(match.group(1)), int(match.group(2)), path))
    if not found:
        return None
    try:
        return load_json(max(found)[2])
    except (ValueError, OSError):
        return None


def evaluate(root, cfg, phase, run_type):
    red, approval, warn = [], [], []
    lock = load_lock(root)
    current = protected_files(root, cfg)
    tests_now = find_tests(root, cfg)

    modified, deleted, added = [], [], []
    code = "NO LOCK"
    script_matches = False
    locked_tests = []
    if lock is None:
        red.append("No lock file. The owner must run 'lock' first.")
    else:
        code = lock_code(lock["files"], lock["tests"])
        locked_tests = lock["tests"]
        modified = sorted(r for r in lock["files"] if r in current and current[r] != lock["files"][r])
        deleted = sorted(r for r in lock["files"] if r not in current)
        added = sorted(r for r in current if r not in lock["files"])
        script_matches = lock["files"].get(SELF_REL) == sha256_file(Path(__file__).resolve())
        if not script_matches:
            red.append("The gate script that ran is not the locked version.")
    saved = remembered_code(root) if is_outside(root) else None
    if is_outside(root) and lock is not None:
        if saved is None:
            warn.append("This outside copy has no saved lock code for this folder. "
                        "Compare the lock code by hand, then run 'lock' from this copy.")
        elif saved != code:
            red.append(f"The lock file was recreated by something else: your outside copy saved "
                       f"{saved}, the project now has {code}.")
    if modified:
        red.append(f"Locked files were modified: {', '.join(modified)}")
    if deleted:
        red.append(f"Locked files were deleted or renamed: {', '.join(deleted)}")
    if added:
        approval.append(f"New protected files need your review: {', '.join(added)}")
    for rel, _ in walk_files(root, ".claude"):
        if matches(rel, cfg.get("warn_only", [])):
            warn.append(f"{rel} exists. Open it and check that it does not loosen permissions or hooks.")

    new_tests = [t for t in tests_now if t not in locked_tests]

    commands = []
    for spec in cfg["commands"]:
        if phase < spec.get("from_phase", 0):
            continue
        print(f"  running {spec['name']}: {' '.join(spec['run'])}", flush=True)
        exit_code, output, seconds = run(root, spec["run"], spec.get("timeout", 3600))
        entry = {"name": spec["name"], "argv": spec["run"], "exit": exit_code,
                 "seconds": round(seconds, 1), "output": output, "totals": None}
        must_pass = run_type != "plan" or spec.get("required_in_plan", False)
        if exit_code != 0:
            message = f"Command '{spec['name']}' failed with exit code {exit_code}"
            if must_pass or exit_code in (127, -1):
                red.append(message)
            else:
                warn.append(message + " (can be expected in a plan run; read the output)")
        if spec.get("parse_tests"):
            results, totals = parse_tests(output)
            entry["totals"] = totals
            if totals["filtered"]:
                red.append(f"'{spec['name']}' filtered out {totals['filtered']} tests")
            if totals["ignored"]:
                red.append(f"'{spec['name']}' has {totals['ignored']} ignored tests")
            if spec.get("acceptance"):
                for test_id in locked_tests:
                    state = test_state(results, test_id)
                    if state != "ok":
                        red.append(f"Locked test {test_id} in '{spec['name']}': {state}")
                for test_id in new_tests:
                    state = test_state(results, test_id)
                    if run_type == "plan":
                        if state == "DID NOT RUN":
                            red.append(f"New test {test_id} did not run in '{spec['name']}'. "
                                       "In a plan run it must compile and then fail.")
                        elif state == "ok":
                            warn.append(f"New test {test_id} PASSES before implementation in "
                                        f"'{spec['name']}'. It may not test anything. Ask why.")
                    elif state != "ok":
                        red.append(f"Unlocked test {test_id} in '{spec['name']}': {state}")
        commands.append(entry)

    if run_type in ("build", "fix", "gate") and phase in cfg["phases_requiring_tests"]:
        prefix = f"p{phase:02d}_"
        if not any(t.startswith(prefix) for t in locked_tests):
            red.append(f"No locked acceptance tests named {prefix}* for this phase.")
    if run_type == "plan" and phase in cfg["phases_requiring_tests"]:
        if not any(t.startswith(f"p{phase:02d}_") for t in new_tests + locked_tests):
            red.append(f"The plan run added no acceptance tests named p{phase:02d}_*.")

    bad_crates = forbidden_crates(root, cfg)
    if bad_crates:
        red.append(f"Forbidden physics crates in Cargo.lock: {', '.join(bad_crates)}")
    core = core_rules(root, cfg) if phase >= 2 else []
    red.extend(core)

    markers = scan_markers(root, cfg)
    fails = [m for m in markers if m["level"] == "FAIL" and not (run_type == "plan" and m["plan_ok"])]
    if fails:
        red.append(f"{len(fails)} forbidden code markers (see the marker list)")
    others = len(markers) - len(fails)
    if others:
        warn.append(f"{others} code markers to read (see the marker list)")

    if run_type == "gate" and phase >= 2:
        review = root / "docs" / "phases" / f"phase-{phase:02d}" / f"P{phase:02d}-gate-REVIEW.md"
        if not review.is_file():
            warn.append("No gate review file yet. Criterion E9 is not met.")

    previous = previous_evidence(root)
    notes_path = root / "docs" / "phases" / f"phase-{phase:02d}" / "NOTES.md"
    notes = read_text(notes_path) if notes_path.is_file() else None
    notes_hash = hashlib.sha256(notes.encode()).hexdigest() if notes else None
    if notes is None:
        warn.append("NOTES.md for this phase is missing.")
    elif previous and previous.get("notes_hash") == notes_hash:
        warn.append("NOTES.md has not changed since the last report. It may be stale.")
    if previous:
        before = {c["name"]: c.get("totals") for c in previous.get("commands", [])}
        for entry in commands:
            old = before.get(entry["name"])
            if old and entry["totals"] and entry["totals"]["passed"] < old["passed"]:
                warn.append(f"'{entry['name']}': passing tests dropped from {old['passed']} "
                            f"to {entry['totals']['passed']} since the last report.")

    if red:
        verdict = "RED"
    elif run_type == "plan":
        verdict = "PLAN: REVIEW THE TESTS"
    elif approval:
        verdict = "NEEDS YOUR APPROVAL"
    else:
        verdict = "GREEN"

    return {
        "verdict": verdict, "red": red, "approval": approval, "warn": warn,
        "lock_code": code, "saved_code": saved, "script_matches": script_matches,
        "locked_test_count": len(locked_tests), "new_tests": new_tests,
        "modified": modified, "deleted": deleted, "added": added,
        "forbidden": bad_crates, "core": core, "markers": markers,
        "commands": commands, "notes": notes, "notes_hash": notes_hash,
    }


# ---------------------------------------------------------------- report

def bullet(items):
    return "\n".join(f"- {i}" for i in items) if items else "- none"


def next_run_number(folder, phase):
    numbers = [int(m.group(1)) for p in folder.glob(f"P{phase:02d}-run-*-REPORT.md")
               for m in [re.search(r"run-(\d+)-", p.name)] if m]
    return max(numbers, default=0) + 1


def render(root, cfg, phase, run_type, number, result, info):
    tool_versions = []
    for argv in (["rustc", "--version"], ["cargo", "--version"]):
        code, out, _ = run(root, argv, 60)
        tool_versions.append(out.strip() if code == 0 else f"{argv[0]}: not available")
    now = datetime.datetime.now().astimezone().isoformat(timespec="seconds")
    lines = [
        f"# P{phase:02d} run {number:02d}: {run_type.upper()} report",
        "",
        "Sections 1 to 7 are written by gate.py. Section 8 is Claude Code's own account: claims, "
        "not evidence. Section 9 is yours.",
        "",
        "## 1. Verdict",
        "",
        f"**{result['verdict']}**",
        "",
        "GREEN means the automatic checks passed. It does not mean the phase passed.",
        "",
        "Failures:", bullet(result["red"]), "",
        "Needs approval:", bullet(result["approval"]), "",
        "Warnings:", bullet(result["warn"]), "",
        "## 2. Identity", "",
        f"- Time: {now}",
        f"- System: {platform.platform()}",
        f"- Tools: {'; '.join(tool_versions)}; Python {platform.python_version()}",
        f"- Commit: {info['commit']} (branch {info['branch']})",
        f"- Compared against: {info['base']}",
        f"- **Lock code: {result['lock_code']}** (must equal the code you wrote down)",
        "- Code saved by the outside copy: " + (
            "not available" if not result["saved_code"]
            else f"{result['saved_code']} "
                 f"({'matches' if result['saved_code'] == result['lock_code'] else 'MISMATCH'})"),
        f"- Gate script matches the locked version: {'yes' if result['script_matches'] else 'NO'}",
        "- Gate script run from inside the project: "
        + ("no" if is_outside(root) else "YES (use your outside copy for official reports)"),
        "",
        "## 3. Gate criteria (copied from the roadmap)", "",
        fenced(phase_section(root, cfg, phase), "markdown"), "",
        "## 4. Automatic checks", "",
        "| Command | Exit | Seconds | Passed | Failed | Ignored | Filtered |",
        "|---|---|---|---|---|---|---|",
    ]
    for entry in result["commands"]:
        t = entry["totals"]
        cells = [t["passed"], t["failed"], t["ignored"], t["filtered"]] if t else ["-"] * 4
        lines.append(f"| `{' '.join(entry['argv'])}` | {entry['exit']} | {entry['seconds']} | "
                     + " | ".join(str(c) for c in cells) + " |")
    if not result["commands"]:
        lines.append("| (no commands apply to this phase) | | | | | | |")
    marker_text = "\n".join(
        f"{m['level']:4} {m['rule']}: {m['where']}: {m['text']}" for m in result["markers"][:200])
    lines += [
        "",
        f"- Locked acceptance tests: {result['locked_test_count']}",
        f"- New acceptance tests not yet locked: {', '.join(result['new_tests']) or 'none'}",
        f"- Locked files modified: {', '.join(result['modified']) or 'none'}",
        f"- Locked files deleted: {', '.join(result['deleted']) or 'none'}",
        f"- New protected files: {', '.join(result['added']) or 'none'}",
        f"- Forbidden crates: {', '.join(result['forbidden']) or 'none'}",
        f"- Core crate rule problems: {'; '.join(result['core']) or 'none'}",
        "",
        "Code markers (a text scan: it can miss things and can flag harmless lines):", "",
        fenced(marker_text or "none"), "",
        "## 5. What changed", "",
        "Uncommitted:", fenced(info["status"]), "",
        "Diff summary against the comparison point:", fenced(info["stat"]), "",
        "## 6. Full text of new or changed acceptance tests and specs", "",
    ]
    shown = [r for r in result["added"] + result["modified"]
             if r.startswith("acceptance/") or r.endswith("ACCEPTANCE.md")]
    if not shown:
        lines.append("None.")
    for rel in shown:
        text = read_text(root / rel)
        if len(text) > 60000:
            text = text[:60000] + "\n[CUT: file is longer. Attach it separately.]"
        lines += [f"### {rel}", "", fenced(text), ""]
    folder = root / "docs" / "phases" / f"phase-{phase:02d}"
    if run_type == "plan" and (folder / "PLAN.md").is_file():
        lines += ["", "### PLAN.md (the coding agent's plan)", "",
                  fenced(read_text(folder / "PLAN.md"), "markdown")]
    gate_review = folder / f"P{phase:02d}-gate-REVIEW.md"
    if run_type == "gate" and gate_review.is_file():
        lines += ["", "### Gate review by a separate session", "",
                  fenced(read_text(gate_review), "markdown")]
    lines += ["", "## 7. Command output (excerpts; full logs are in this phase's logs folder)", ""]
    for entry in result["commands"]:
        lines += [f"### {entry['name']} (exit {entry['exit']})", "",
                  fenced(excerpt(entry["output"], entry["exit"] != 0)), ""]
    lines += [
        "## 8. Agent notes (CLAIMS, not checked by the script)", "",
        fenced(result["notes"] or "NOTES.md is missing.", "markdown"), "",
        "## 9. My observations (fill in before uploading)", "",
        "- Scenes I opened:",
        "- What looked or felt wrong:",
        "- Can I explain this phase's main idea in my own words?:",
        "",
    ]
    return "\n".join(lines)


def write_diff(root, info, path):
    if info["base"] is None:
        text = "No git history."
    else:
        text = git(root, "diff", info["base"], "--", ".", ":(exclude)Cargo.lock",
                   ":(exclude)docs/phases") or "(no tracked changes)"
    for rel in info["untracked"]:
        if rel.startswith("docs/phases/") or rel == "Cargo.lock":
            continue
        data = (root / rel).read_bytes()
        if b"\0" in data:
            continue
        text += f"\n\n=== untracked file: {rel} ===\n" + data.decode("utf-8", "replace")
    if len(text) > 600000:
        text = text[:600000] + "\n[CUT: the diff is longer than this file allows.]"
    path.write_text("# Source diff\n\n" + fenced(text, "diff") + "\n", encoding="utf-8")


def cmd_check_or_report(root, cfg, args):
    writing = args.command == "report"
    info = git_info(root)  # taken before any report files are created
    result = evaluate(root, cfg, args.phase, args.type)
    folder = root / "docs" / "phases" / f"phase-{args.phase:02d}"
    logs = folder / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    number = next_run_number(folder, args.phase)
    tag = f"P{args.phase:02d}-run-{number:02d}" if writing else f"P{args.phase:02d}-check"
    for entry in result["commands"]:
        (logs / f"{tag}-{entry['name']}.log").write_text(entry["output"], encoding="utf-8")

    print(f"\nVERDICT: {result['verdict']}")
    for label in ("red", "approval", "warn"):
        for item in result[label]:
            print(f"  [{label}] {item}")
    print(f"Lock code: {result['lock_code']}")

    if writing:
        report_path = folder / f"{tag}-REPORT.md"
        report_path.write_text(render(root, cfg, args.phase, args.type, number, result, info),
                               encoding="utf-8")
        slim = {k: v for k, v in result.items() if k not in ("notes", "commands")}
        slim["commands"] = [{k: v for k, v in c.items() if k != "output"} for c in result["commands"]]
        (folder / f"{tag}-evidence.json").write_text(json.dumps(slim, indent=2) + "\n",
                                                     encoding="utf-8")
        print(f"\nReport written: {report_path.relative_to(root).as_posix()}")
        if args.diff:
            diff_path = folder / f"{tag}-DIFF.md"
            write_diff(root, info, diff_path)
            print(f"Diff written:   {diff_path.relative_to(root).as_posix()}")
    sys.exit(1 if result["verdict"] == "RED" else 0)


def main():
    parser = argparse.ArgumentParser(description="Phase gate for the physics engine.")
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("lock", "unlock", "check", "report"):
        p = sub.add_parser(name)
        p.add_argument("--root", default=".", help="project folder")
        if name == "unlock":
            p.add_argument("path")
        if name in ("check", "report"):
            p.add_argument("--phase", type=int, required=True)
            p.add_argument("--type", choices=RUN_TYPES, default="build")
        if name == "report":
            p.add_argument("--diff", action="store_true", help="also write the source diff")
    args = parser.parse_args()
    root = Path(args.root).resolve()
    config_path = root / CONFIG_REL
    if not config_path.is_file():
        sys.exit(f"Not a project folder (missing {CONFIG_REL}): {root}")
    cfg = load_json(config_path)
    if args.command == "lock":
        cmd_lock(root, cfg)
    elif args.command == "unlock":
        cmd_unlock(root, args.path)
    else:
        cmd_check_or_report(root, cfg, args)


if __name__ == "__main__":
    main()
