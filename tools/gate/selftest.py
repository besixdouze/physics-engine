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


def set_fake_metadata(root, packages):
    """What the imitated "cargo metadata" prints. Each package is given as (its folder,
    its dependencies, the file its library is built from)."""
    listed = [{"name": Path(folder).name, "manifest_path": str(root / folder / "Cargo.toml"),
               "targets": [{"kind": ["lib"], "src_path": str(root / folder / built_from)}],
               "dependencies": deps} for folder, deps, built_from in packages]
    write(root, "fake_metadata.json", json.dumps({"packages": listed}))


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
        config["core_metadata_command"] = [
            sys.executable, "-c", "print(open('fake_metadata.json').read())"]
        write(root, "tools/gate/gate.json", json.dumps(config, indent=2))
        write(root, "docs/BRIEF.md", "brief\nline two\n")
        write(root, "docs/ROADMAP.md", "## Every gate\n- x\n## Phase 3 - demo\n- G3.1\n")
        write(root, "docs/phases/phase-03/NOTES.md", "notes ``` with a fence\n")
        write(root, "acceptance/tests/p03_demo.rs",
              "#[test]\nfn falls() {}\n// #[test]\n// fn commented_out() {}\n#[test]\nfn spins() {}\n")
        write(root, "integrations/unity/run_tests.py", "print('never run by this self-test')\n")
        good = [("falls", "ok"), ("spins", "ok")]
        set_fake_run(root, good)
        core = "crates/phys_math"
        set_fake_metadata(root, [(core, [], "src/lib.rs")])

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

        # The rules for a core crate: unsafe code is forbidden for the whole crate, it
        # depends on core crates only, and no code is left out of test builds. The lint
        # list is a new protected file here, so the best verdict is "needs your approval".
        lint_list = (KIT / "tools/gate/core-clippy.toml").read_text(encoding="utf-8")
        forbid = "#![forbid(unsafe_code)]"
        item = "pub fn a() {}\n"
        kept = f"{forbid}\n{item}"

        def core_check(lib, deps=(), built_from="src/lib.rs"):
            write(root, f"{core}/clippy.toml", lint_list)
            write(root, f"{core}/src/lib.rs", lib)
            set_fake_metadata(root, [(core, list(deps), built_from)])
            return gate(root, "check", "--phase", "3")

        code, out = core_check(f"//! Words.\n\n{forbid}\n{item}")
        expect("a core crate that keeps the rules is not RED", code == 0 and "[red]" not in out, out)
        code, out = core_check(f"#![warn(missing_docs)]\n#! [ forbid ( unsafe_code ) ]\n{item}")
        expect("forbid(unsafe_code) below another plain attribute is accepted",
               code == 0 and "[red]" not in out, out)
        code, out = core_check(chr(0xFEFF) + f"//! Words.\r\n\r\n{forbid}\r\n{item}")
        expect("forbid(unsafe_code) after a byte-order mark, with Windows line ends, is accepted",
               code == 0 and "[red]" not in out, out)
        # The last four are strict on purpose: Rust would take the attribute, the gate
        # does not, because it reads only what cannot hide text.
        for label, lib in (
                ("missing", item),
                ("only inside a string", f'const _F: &str = "{forbid}";\n{item}'),
                ("only inside a line comment", f"// {forbid}\n{item}"),
                ("only inside a block comment", f"/* {forbid} */\n{item}"),
                ("only inside a nested block comment", f"/* /* */ {forbid} */\n{item}"),
                ("below the first item", f"{item}{forbid}\n"),
                ("quoted inside another attribute", f'#![doc = "{forbid}"]\n{item}'),
                ("inside a raw string of another attribute",
                 f'#![doc = r#" "] {forbid} "#]\n{item}'),
                ("with a blank inside the lint's name", f"#![forbid(unsafe _code)]\n{item}"),
                ("under a condition", f"#![cfg_attr(any(), forbid(unsafe_code))]\n{item}"),
                ("on one item, not on the crate", f"#[forbid(unsafe_code)]\n{item}"),
                ("below an attribute that has a string in it", f'#![doc = "x"]\n{forbid}\n{item}'),
                ("below a block comment", f"/* Words. */\n{forbid}\n{item}"),
                ("in one list with a second lint", f"#![forbid(unsafe_code, missing_docs)]\n{item}"),
                ("below a first line that starts with #!", f"#!/usr/bin/env x\n{forbid}\n{item}")):
            code, out = core_check(lib)
            expect(f"forbid(unsafe_code) {label} is RED",
                   code == 1 and "as a crate attribute" in out, out)

        registry = "registry+https://github.com/rust-lang/crates.io-index"
        outside = {"name": "hashbrown", "kind": None, "source": registry, "path": None}
        beside = {"name": "phys_ffi", "kind": None, "source": None,
                  "path": str(root / "crates/phys_ffi")}
        inside = {"name": "phys_collision", "kind": None, "source": None,
                  "path": str(root / "crates/phys_collision")}
        code, out = core_check(kept, [outside])
        expect("an outside dependency of a core crate is RED",
               code == 1 and f"[red] {core}: dependency 'hashbrown'" in out, out)
        code, out = core_check(kept, [dict(outside, kind="build")])
        expect("an outside build-dependency of a core crate is RED",
               code == 1 and f"[red] {core}: build-dependency 'hashbrown'" in out, out)
        code, out = core_check(kept, [dict(outside, kind="dev")])
        expect("an outside dev-dependency of a core crate is RED",
               code == 1 and f"[red] {core}: dev-dependency 'hashbrown'" in out, out)
        code, out = core_check(kept, [beside])
        expect("a path dependency that is not a core crate is RED",
               code == 1 and f"[red] {core}: dependency 'phys_ffi'" in out, out)
        code, out = core_check(kept, [inside])
        expect("a dependency on another core crate is allowed",
               code == 0 and "[red]" not in out, out)
        code, out = core_check(kept, built_from="src/other.rs")
        expect("a core library that is not built from src/lib.rs is RED",
               code == 1 and "must be built from src/lib.rs" in out, out)
        write(root, "fake_metadata.json", "not json")
        code, out = gate(root, "check", "--phase", "3")
        expect("dependencies that cannot be read are RED",
               code == 1 and "could not be read" in out, out)
        set_fake_metadata(root, [])
        code, out = gate(root, "check", "--phase", "3")
        expect("a core crate that cargo does not list is RED",
               code == 1 and "cargo does not list it" in out, out)

        code, out = core_check(f"{forbid}\n#[cfg(not(test))]\n{item}")
        expect("cfg(not(test)) in a core crate is RED",
               code == 1 and "forbidden code markers" in out, out)
        code, out = core_check(f'{forbid}\n#[cfg(all(feature = "x", not(test)))]\n{item}')
        expect("not(test) inside a longer cfg is RED",
               code == 1 and "forbidden code markers" in out, out)
        code, out = core_check(f"{forbid}\npub fn a() -> bool {{\n    cfg!(not(test))\n}}\n")
        expect("cfg!(not(test)) in a core crate is RED",
               code == 1 and "forbidden code markers" in out, out)
        code, out = core_check(f"{forbid}\n#[cfg(not(any(debug_assertions, test)))]\n{item}")
        expect("test inside not(any(...)) in a core crate is RED",
               code == 1 and "forbidden code markers" in out, out)
        code, out = core_check(f"{kept}#[cfg(test)]\nmod tests {{}}\n")
        expect("cfg(test) alone is not RED", code == 0 and "[red]" not in out, out)
        code, out = core_check(f"{kept}#[cfg(all(not(debug_assertions), test))]\nmod tests {{}}\n")
        expect("test beside not(something else) is not RED",
               code == 0 and "[red]" not in out, out)
        shutil.rmtree(root / "crates")
        set_fake_metadata(root, [(core, [], "src/lib.rs")])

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
        # The one command that may start the locked Unity test script, and what is close to it.
        unity = "python -P integrations/unity/run_tests.py"
        expect(f"guard allows exactly: {unity}", guard(root, bash(unity)) == 0)
        expect(f"guard allows exactly, in PowerShell: {unity}", guard(root, powershell(unity)) == 0)
        for command in (
                "python integrations/unity/run_tests.py",
                "python -p integrations/unity/run_tests.py",
                "python -P -i integrations/unity/run_tests.py",
                "python3 -P integrations/unity/run_tests.py",
                "python -P ./integrations/unity/run_tests.py",
                'python -P "integrations/unity/run_tests.py"',
                unity + " --platform EditMode",
                unity + ' --unity "C:/other/Unity.exe"',
                unity + " | tail -5",
                unity + " 2>&1",
                unity + " > log.txt",
                unity + " &",
                unity + "; echo done",
                unity + " && echo done",
                unity + "\necho done",
                unity + " ",
                " " + unity,
                "PYTHONPATH=docs " + unity,
                "cd . && " + unity,
                "echo x; " + unity,
                "cd integrations/unity && python -P run_tests.py"):
            expect(f"guard blocks a variant of it: {command!r}", guard(root, bash(command)) == 2)
        for command in (
                "python -P integrations\\unity\\run_tests.py",
                "& " + unity,
                "$env:PYTHONPATH = 'docs'; " + unity,
                unity + " | Out-Null"):
            expect(f"guard blocks a variant of it in PowerShell: {command!r}",
                   guard(root, powershell(command)) == 2)
        homeless = {"tool_name": "Bash", "tool_input": {"command": unity}}
        expect("guard blocks it when the working folder is not known", guard(root, homeless) == 2)
        above = dict(bash("python -P project/integrations/unity/run_tests.py"), cwd=str(temp))
        expect("guard blocks it from the folder above", guard(root, above) == 2)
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
