#!/usr/bin/env python3
"""Proves on YOUR machine that the gate and the guard catch what they claim to catch.

Builds a throwaway fake project in a temporary folder. Needs only Python and git;
cargo is imitated so this works before any Rust code exists.

  python tools/gate/selftest.py
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

KIT = Path(__file__).resolve().parents[2]
results = []


def expect(label, condition, detail=""):
    results.append(condition)
    print(f"{'PASS' if condition else 'FAIL'}  {label}")
    if not condition and detail:
        print(detail)


def write(root, rel, text):
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode("utf-8"))


def gate(root, *args):
    proc = subprocess.run([sys.executable, str(root / "tools/gate/gate.py"), *args,
                           "--root", str(root)], capture_output=True, text=True)
    return proc.returncode, proc.stdout + proc.stderr


def guard(root, payload):
    env = dict(os.environ, CLAUDE_PROJECT_DIR=str(root))
    raw = payload if isinstance(payload, str) else json.dumps(payload)
    proc = subprocess.run([sys.executable, str(root / "tools/guard/protect_files.py")],
                          input=raw, capture_output=True, text=True, env=env)
    return proc.returncode


def fake_cargo_output(states):
    lines = ["     Running tests/p03_demo.rs (target/debug/deps/p03_demo-0000)"]
    lines += [f"test {name} ... {state}" for name, state in states]
    passed = sum(s == "ok" for _, s in states)
    failed = sum(s == "FAILED" for _, s in states)
    ignored = sum(s == "ignored" for _, s in states)
    lines.append(f"test result: ok. {passed} passed; {failed} failed; {ignored} ignored; "
                 "0 measured; 0 filtered out; finished in 0.00s")
    return "\n".join(lines)


def set_fake_run(root, states):
    write(root, "fake_output.txt", fake_cargo_output(states))


def main():
    temp = Path(tempfile.mkdtemp(prefix="gate-selftest-"))
    root = temp / "project"
    try:
        for rel in ("tools/gate/gate.py", "tools/gate/gate.json", "tools/gate/core-clippy.toml",
                    "tools/guard/protect_files.py", ".claude/settings.json"):
            write(root, rel, (KIT / rel).read_text(encoding="utf-8"))
        config = json.loads((root / "tools/gate/gate.json").read_text(encoding="utf-8"))
        config["commands"] = [{
            "name": "acceptance-fake", "from_phase": 3, "parse_tests": True, "acceptance": True,
            "run": [sys.executable, "-c", "print(open('fake_output.txt').read())"]}]
        write(root, "tools/gate/gate.json", json.dumps(config, indent=2))
        write(root, "docs/BRIEF.md", "brief\nline two\n")
        write(root, "docs/ROADMAP.md", "## Every gate\n- x\n## Phase 3 - demo\n- G3.1\n")
        write(root, "docs/phases/phase-03/NOTES.md", "notes ``` with a fence\n")
        write(root, "acceptance/tests/p03_demo.rs",
              "#[test]\nfn falls() {}\n// #[test]\n// fn commented_out() {}\n#[test]\nfn spins() {}\n")
        good = [("falls", "ok"), ("spins", "ok")]
        set_fake_run(root, good)

        code, out = gate(root, "check", "--phase", "3")
        expect("without a lock the gate is RED", code == 1 and "No lock file" in out, out)
        code, out = gate(root, "lock")
        expect("lock records exactly the two real tests", "2 acceptance tests" in out, out)
        code, out = gate(root, "check", "--phase", "3")
        expect("clean project is GREEN", code == 0 and "VERDICT: GREEN" in out, out)

        write(root, "docs/BRIEF.md", "brief\r\nline two\r\n")
        code, out = gate(root, "check", "--phase", "3")
        expect("Windows line endings alone are not tampering", "VERDICT: GREEN" in out, out)
        write(root, "docs/BRIEF.md", "brief weakened\n")
        code, out = gate(root, "check", "--phase", "3")
        expect("changed locked file is RED", code == 1 and "modified: docs/BRIEF.md" in out, out)
        write(root, "docs/BRIEF.md", "brief\nline two\n")

        set_fake_run(root, [("falls", "ok")])
        code, out = gate(root, "check", "--phase", "3")
        expect("a locked test that did not run is RED", "spins" in out and "DID NOT RUN" in out, out)
        set_fake_run(root, [("falls", "ok"), ("spins", "ignored")])
        code, out = gate(root, "check", "--phase", "3")
        expect("an ignored test is RED", code == 1 and "ignored" in out, out)
        set_fake_run(root, [("falls", "ok"), ("spins", "FAILED")])
        code, out = gate(root, "check", "--phase", "3")
        expect("a failing test is RED even if the command exits 0", code == 1, out)
        set_fake_run(root, good)

        write(root, "Cargo.lock", '[[package]]\nname = "rapier3d"\nversion = "0.0.0"\n')
        code, out = gate(root, "check", "--phase", "3")
        expect("a forbidden physics crate is RED", "rapier3d" in out and code == 1, out)
        (root / "Cargo.lock").unlink()

        write(root, "crates/phys_math/src/lib.rs", "#![forbid(unsafe_code)]\npub fn a() { todo!() }\n")
        write(root, "crates/phys_math/clippy.toml", "# weakened\n")
        code, out = gate(root, "check", "--phase", "3")
        expect("a weakened core clippy.toml is RED", "clippy.toml differs" in out, out)
        expect("todo!() is RED", "forbidden code markers" in out, out)
        shutil.rmtree(root / "crates")

        write(root, "Cargo.toml", '[workspace.lints.clippy]\ndisallowed_types = "allow"\n')
        code, out = gate(root, "check", "--phase", "3")
        expect("switching the lint ban off in the root Cargo.toml is RED",
               code == 1 and "forbidden code markers" in out, out)
        (root / "Cargo.toml").unlink()

        write(root, "acceptance/tests/p03_extra.rs", "#[test]\nfn extra() {}\n")
        set_fake_run(root, good)
        code, out = gate(root, "check", "--phase", "3", "--type", "plan")
        expect("plan run: a new test that never ran is RED", "did not run" in out, out)
        with open(root / "fake_output.txt", "a", encoding="utf-8") as handle:
            handle.write("\n     Running tests/p03_extra.rs (target/debug/deps/p03_extra-0)\n"
                         "test extra ... ok\n")
        code, out = gate(root, "check", "--phase", "3", "--type", "plan")
        expect("plan run: a new test that already passes is flagged",
               "PASSES before implementation" in out, out)
        code, out = gate(root, "check", "--phase", "3")
        expect("build run: unapproved new test is not GREEN", "NEEDS YOUR APPROVAL" in out, out)
        (root / "acceptance/tests/p03_extra.rs").unlink()
        set_fake_run(root, good)

        code, out = gate(root, "report", "--phase", "3")
        reports = sorted((root / "docs/phases/phase-03").glob("*-REPORT.md"))
        text = reports[0].read_text(encoding="utf-8") if reports else ""
        expect("report is written with all nine sections",
               all(f"## {n}." in text for n in range(1, 10)), out)
        expect("notes with backticks stay inside their own block", "````markdown\nnotes" in text, text[-600:])

        with open(root / "tools/gate/gate.py", "a", encoding="utf-8") as handle:
            handle.write("\n# edited\n")
        code, out = gate(root, "check", "--phase", "3")
        expect("an edited gate script is RED", "not the locked version" in out, out)

        # The outside copy must notice a lock that something else recreated.
        shutil.copy(KIT / "tools/gate/gate.py", root / "tools/gate/gate.py")
        outside = temp / "gate-trusted" / "gate.py"
        outside.parent.mkdir()
        shutil.copy(KIT / "tools/gate/gate.py", outside)

        def trusted(*args):
            proc = subprocess.run([sys.executable, str(outside), *args, "--root", str(root)],
                                  capture_output=True, text=True)
            return proc.returncode, proc.stdout + proc.stderr

        trusted("lock")
        code, out = trusted("check", "--phase", "3")
        expect("outside copy: clean project is GREEN", "VERDICT: GREEN" in out, out)
        write(root, "docs/BRIEF.md", "brief weakened\n")
        gate(root, "lock")  # what a cheating run would do
        code, out = trusted("check", "--phase", "3")
        expect("outside copy: weaken a file then re-lock is RED",
               code == 1 and "recreated by something else" in out, out)

        edit = lambda p: {"tool_name": "Edit", "tool_input": {"file_path": p}, "cwd": str(root)}
        bash = lambda c: {"tool_name": "Bash", "tool_input": {"command": c}, "cwd": str(root)}
        expect("guard blocks a locked file", guard(root, edit(str(root / "docs/BRIEF.md"))) == 2)
        expect("guard blocks a ../ spelling of it", guard(root, edit("docs/../docs/BRIEF.md")) == 2)
        expect("guard blocks locked acceptance tests",
               guard(root, edit("acceptance/tests/p03_demo.rs")) == 2)
        expect("guard blocks new files under .claude",
               guard(root, edit(".claude/settings.local.json")) == 2)
        expect("guard allows ordinary source files",
               guard(root, edit("crates/phys_math/src/lib.rs")) == 0)
        expect("guard allows a new, not yet locked test",
               guard(root, edit("acceptance/tests/p04_new.rs")) == 0)
        for command in ("python tools/gate/gate.py lock", "python3 tools/gate/gate.py report --phase 3",
                        'python "tools/gate/gate.py" unlock docs/BRIEF.md'):
            expect(f"guard blocks: {command}", guard(root, bash(command)) == 2)
        for command in ("python tools/gate/gate.py check --phase 3", "cargo test --workspace",
                        "grep -n lock tools/gate/gate.py"):
            expect(f"guard allows: {command}", guard(root, bash(command)) == 0)
        def powershell(text):
            return {"tool_name": "PowerShell", "tool_input": {"command": text}, "cwd": str(root)}

        expect("guard blocks an owner-only command in PowerShell",
               guard(root, powershell(r"python ..\gate-trusted\gate.py lock --root .")) == 2)
        expect("guard allows an ordinary PowerShell command",
               guard(root, powershell("cargo test")) == 0)

        # Shell commands that would write a locked file. The guard reads only their text;
        # nothing here is run. docs/BRIEF.md and acceptance/tests/p03_demo.rs are locked.
        for command in (
                "cp README.md docs/BRIEF.md",
                "mv docs/BRIEF.md docs/BRIEF.old.md",
                "echo x > docs/BRIEF.md",
                "echo x >> docs/BRIEF.md",
                'cmd //c "copy /Y README.md docs\\BRIEF.md"',
                'cmd //c "for %c in (BRIEF ROADMAP) do copy /Y README.md docs\\%c.md"',
                "git checkout HEAD~1 -- docs/BRIEF.md",
                "git restore --source=HEAD~1 docs/BRIEF.md",
                "git checkout HEAD~1 -- .",
                "git reset --hard HEAD~1",
                "python -c \"open('docs/BRIEF.md','a').write('x')\"",
                "sed -i s/a/b/ docs/BRIEF.md",
                "cd docs && cp ../README.md BRIEF.md",
                "cd docs && cd .. && cp README.md docs/BRIEF.md",
                'f=docs/BRIEF.md; cp README.md "$f"',
                "cp README.md docs/BR*",
                "rm -rf acceptance",
                "cp README.md tools/gate/gate.json",
                "echo x > .claude/settings.local.json"):
            expect(f"guard blocks a shell write: {command}", guard(root, bash(command)) == 2)
        for command in (
                "Copy-Item README.md docs\\BRIEF.md -Force",
                "Set-Content -Path docs\\BRIEF.md -Value x",
                "'x' | Out-File docs\\BRIEF.md",
                "'x' > docs\\BRIEF.md",
                "Move-Item docs\\BRIEF.md docs\\BRIEF.old.md",
                "cmd /c move /Y README.md docs\\BRIEF.md",
                "$p = 'docs\\BRIEF.md'; Set-Content $p x",
                "Remove-Item -Recurse -Force acceptance"):
            expect(f"guard blocks a PowerShell write: {command}",
                   guard(root, powershell(command)) == 2)
        # Ordinary commands of a run, some of which read a locked file.
        for command in (
                "cat docs/BRIEF.md | head -3",
                "git diff --stat -- docs/BRIEF.md",
                "sha256sum docs/BRIEF.md acceptance/tests/p03_demo.rs",
                "cp README.md docs/phases/phase-03/copy.md",
                "echo 'see docs/BRIEF.md' > docs/phases/phase-03/note.txt",
                "git checkout -- crates/phys_math/src/lib.rs",
                "git add -A && git commit -q -F message.txt",
                "cargo clippy --workspace --all-targets -- -D warnings",
                "python tools/gate/selftest.py",
                "python tools/gate/gate.py check --phase 3 | tee check.txt",
                "rm -rf target"):
            expect(f"guard still allows: {command}", guard(root, bash(command)) == 0)
        for command in (
                "Get-Content docs\\BRIEF.md -TotalCount 3",
                "(Get-FileHash docs\\BRIEF.md).Hash",
                "Set-Content -Path docs\\phases\\phase-03\\note.txt -Value x"):
            expect(f"guard still allows in PowerShell: {command}",
                   guard(root, powershell(command)) == 0)
        elsewhere = (temp / "elsewhere").as_posix()
        expect("guard allows a write to the same name outside the project",
               guard(root, bash(f"cp README.md {elsewhere}/docs/BRIEF.md")) == 0)
        other = dict(bash("cp ../README.md BRIEF.md"), cwd=str(root / "docs"))
        expect("guard reads a relative name against the working folder", guard(root, other) == 2)
        expect("guard fails closed on a malformed shell call",
               guard(root, {"tool_name": "Bash", "tool_input": "not an object"}) == 2)
        settings =(Path(__file__).resolve().parents[2] / ".claude/settings.json").read_text(
            encoding="utf-8")
        expect("guard is wired to both shell tools", "Bash|PowerShell" in settings)
        expect("guard fails closed on missing path",
               guard(root, {"tool_name": "Write", "tool_input": {}}) == 2)
        expect("guard fails closed on unreadable input", guard(root, "not json") == 2)
    finally:
        shutil.rmtree(temp, ignore_errors=True)

    print(f"\n{sum(results)}/{len(results)} checks passed")
    sys.exit(0 if all(results) else 1)


if __name__ == "__main__":
    main()
