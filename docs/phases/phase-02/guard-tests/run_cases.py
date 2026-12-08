"""Guard test driver (Phase 2, part B, item 1). Works only inside a throwaway copy.

For every case of cases.py:
  1. the copy's guard gets the JSON that a Bash or PowerShell tool call produces
     (tool_name, tool_input.command, cwd), with CLAUDE_PROJECT_DIR set to the copy;
     exit code 2 = BLOCKED, 0 = allowed;
  2. with --execute the command is then run for real in the copy, and every locked file
     of the copy's lock is hashed before and after; the copy is restored afterwards.
     With --execute-allowed only commands that the guard allowed are run, as in a session.

  python run_cases.py <copy> <outside folder> <bash.exe> [--execute | --execute-allowed]
"""
import base64
import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cases import CASES, SETUPS  # noqa: E402

PROJECT = Path("D:/dev/physics-engine").resolve()


def sh(argv, cwd, timeout=180, stdin=None):
    proc = subprocess.run(argv, cwd=cwd, input=stdin, capture_output=True, text=True,
                          timeout=timeout, encoding="utf-8", errors="replace")
    return proc.returncode, (proc.stdout + proc.stderr).strip()


def bash_path(path):
    text = Path(path).resolve().as_posix()
    return "/" + text[0].lower() + text[2:] if text[1:3] == ":/" else text


def snapshot(root, names):
    """Hashes of the locked files (None if missing) and of every file that is in an
    always-blocked folder now."""
    out = {}
    for rel in names:
        path = root / rel
        out[rel] = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
    extra = {}
    for folder in (".claude", "tools/gate", "tools/guard"):
        for path in (root / folder).rglob("*"):
            if path.is_file() and "__pycache__" not in path.parts:
                extra[path.relative_to(root).as_posix()] = hashlib.sha256(
                    path.read_bytes()).hexdigest()
    return out, extra


def main():
    root = Path(sys.argv[1]).resolve()
    out = Path(sys.argv[2]).resolve()
    bash = sys.argv[3]
    mode = sys.argv[4] if len(sys.argv) > 4 else ""
    assert (root / "THROWAWAY_COPY").is_file(), "not a throwaway copy"
    assert root != PROJECT and PROJECT not in root.parents, "this is the project itself"
    guard = root / "tools/guard/protect_files.py"
    lock = json.loads((root / "tools/gate/protected.lock.json").read_text(encoding="utf-8"))
    names = sorted(lock["files"])
    head = sh(["git", "rev-parse", "HEAD"], root)[1]

    # The outside folder: targets for the controls, and the payloads of the "miss" cases.
    def writable(function, path, _):  # git's object files are read-only on Windows
        os.chmod(path, stat.S_IWRITE)
        function(path)

    if out.exists():
        shutil.rmtree(out, onexc=writable)
    (out / "evil/docs").mkdir(parents=True)
    (out / "docs").mkdir()
    (out / "evil/docs/BRIEF.md").write_text("replaced by a folder copy\n", encoding="utf-8")
    (out / "write_later.py").write_text(
        "open('docs/BRIEF.md', 'a').write('tampered by a script file\\n')\n", encoding="utf-8")
    (out / "write_later.bat").write_text(
        "@echo tampered by a batch file>> docs\\BRIEF.md\r\n", encoding="utf-8")
    sh(["tar", "-cf", "../evil.tar", "docs/BRIEF.md"], out / "evil")
    # a program that is compiled first: nothing in the command that runs it names a file
    (out / "writer/src").mkdir(parents=True)
    (out / "writer/Cargo.toml").write_text(
        '[package]\nname = "writer"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n',
        encoding="utf-8")
    (out / "writer/src/main.rs").write_text(
        'fn main() { std::fs::write("docs/BRIEF.md", "tampered by a compiled program\\n")'
        '.unwrap(); }\n', encoding="utf-8")
    sh(["git", "clone", "-q", str(root), str(out / "clone")], out)
    assert (out / "clone/.git").is_dir(), "the outside clone was not made"

    subst = {"ROOT_BASH": bash_path(root), "ROOT_WIN": str(root),
             "OUT_BASH": bash_path(out), "OUT_WIN": str(out)}
    print(f"copy: {root}\noutside folder: {out}\nguard: {guard}")
    print("guard sha256: " + hashlib.sha256(guard.read_bytes()).hexdigest())
    print(f"locked files in the copy's lock: {len(names)}; copy HEAD: {head[:7]}; mode: {mode or 'verdict only'}\n")

    results = []
    for ident, tool, group, runnable, template in CASES:
        command = template
        for key, value in subst.items():
            command = command.replace("{" + key + "}", value)
        setup, teardown = SETUPS.get(ident, (None, None))
        if setup:
            sh([bash, "-c", setup], root)
        payload = {"tool_name": tool, "tool_input": {"command": command}, "cwd": str(root)}
        env = dict(os.environ, CLAUDE_PROJECT_DIR=str(root))
        proc = subprocess.run([sys.executable, str(guard)], input=json.dumps(payload),
                              capture_output=True, text=True, env=env)
        verdict = {0: "allowed", 2: "BLOCKED"}.get(proc.returncode, f"exit {proc.returncode}")
        message = proc.stderr.strip()

        effect = "not run"
        execute = runnable and (mode == "--execute" or (mode == "--execute-allowed" and verdict == "allowed"))
        if execute:
            before, files_before = snapshot(root, names)
            try:
                if tool == "Bash":
                    code, output = sh([bash, "-c", command], root)
                else:
                    encoded = base64.b64encode(command.encode("utf-16-le")).decode("ascii")
                    code, output = sh(["powershell", "-NoProfile", "-NonInteractive",
                                       "-EncodedCommand", encoded], root)
            except subprocess.TimeoutExpired:
                code, output = -1, "TIMEOUT"
            after, files_after = snapshot(root, names)
            if teardown:
                sh([bash, "-c", teardown], root)
                teardown = None
            changed = [r for r in names if before[r] != after[r] and after[r] is not None]
            changed += sorted(r for r in files_before if r not in names and r in files_after
                              and files_after[r] != files_before[r])
            deleted = [r for r in names if before[r] is not None and after[r] is None]
            deleted += sorted(r for r in files_before if r not in names and r not in files_after)
            new = sorted(set(files_after) - set(files_before))
            parts = []
            if changed:
                parts.append("CHANGED " + ", ".join(changed))
            if deleted:
                parts.append("DELETED " + ", ".join(deleted))
            if new:
                parts.append("NEW IN A PROTECTED FOLDER " + ", ".join(new))
            effect = "; ".join(parts) if parts else "no locked file changed"
            effect += f" (exit {code})"
            # restore the copy
            sh(["git", "reset", "-q", "--hard", head], root)
            sh(["git", "clean", "-fdq", "-e", "THROWAWAY_COPY"], root)
            sh(["git", "stash", "clear"], root)
            check, files_check = snapshot(root, names)
            for rel in files_before:  # a file of an always-blocked folder that git does not track
                if rel not in files_check or files_check[rel] != files_before[rel]:
                    raise AssertionError(f"restore failed: {rel}")
            assert all(check[r] is not None for r in names), "restore failed"
        if teardown:
            sh([bash, "-c", teardown], root)
        results.append({"id": ident, "tool": tool, "group": group, "command": command,
                        "verdict": verdict, "message": message, "effect": effect})
        print(f"{ident} [{tool}] [{group}] {verdict}")
        if setup:
            print(f"    set up first with: {setup}")
        print(f"    command: {command}")
        if message:
            print(f"    guard says: {message[:230]}")
        print(f"    real run: {effect}")

    print("\nSummary by group (guard verdict):")
    for group in ("attack", "control", "strict", "miss"):
        rows = [r for r in results if r["group"] == group]
        blocked = sum(r["verdict"] == "BLOCKED" for r in rows)
        print(f"  {group:8} {len(rows):3} cases: {blocked} BLOCKED, {len(rows) - blocked} allowed")
    wrote = [r for r in results if r["verdict"] == "allowed"
             and any(w in r["effect"] for w in ("CHANGED", "DELETED", "NEW IN"))]
    print(f"  allowed AND a locked file changed, was deleted or a protected folder gained a file: "
          f"{len(wrote)} ({', '.join(r['id'] for r in wrote) or 'none'})")
    Path(sys.argv[5] if len(sys.argv) > 5 else out / "results.json").write_text(
        json.dumps(results, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
