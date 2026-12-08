"""Feeds the patched guard's shell check random command text, to see that it never raises
(an exception blocks the command, so it is safe, but it must not happen on ordinary text).
python fuzz.py <copy>"""
import importlib.util, json, random, sys
from pathlib import Path
root = Path(sys.argv[1]).resolve()
spec = importlib.util.spec_from_file_location("guard", root / "tools/guard/protect_files.py")
guard = importlib.util.module_from_spec(spec); spec.loader.exec_module(guard)
lock = json.loads((root / "tools/gate/protected.lock.json").read_text(encoding="utf-8"))
locked = {n.casefold() for n in lock["files"]}
always = [".claude/**", "tools/gate/**", "tools/guard/**"]
tokens = ["cp", "rm", "git", "checkout", "--", "docs/BRIEF.md", "docs\\BRIEF.md", ">", ">>", "<", "<<", "<<'EOF'\n", "EOF", "\n",
          "|", "||", "&", "&&", ";", "(", ")", "{", "}", "$", "$(", "`", "'", '"', "\\", "*", "?", "[", "]", "=", "%c", "%", "!",
          "cd", "..", ".", "/", "~", "-C", "@'\n", "'@", "2>&1", "&>", ">|", "$f", "${x}", "{}", "{a,b}", "python", "-c", "cmd", "/c",
          "tools/gate/", "README.md", "\t", " ", "  ", "é", "\x00", "\r\n", "for", "in", "do", "done", "Set-Content", "-Path:x", "^"]
random.seed(20261208)
raised = 0
verdicts = {True: 0, False: 0}
for i in range(20000):
    text = "".join(random.choice(tokens) + random.choice(["", " "]) for _ in range(random.randint(0, 14)))
    for tool in ("Bash", "PowerShell"):
        for cwd in (str(root), str(root / "docs"), None):
            try:
                verdicts[guard.shell_write(tool, text, cwd, root, locked, always) is None] += 1
            except Exception as error:
                raised += 1
                if raised <= 5:
                    print("RAISED", type(error).__name__, error, repr(text), tool, cwd)
print(f"120000 calls: {raised} raised an exception; allowed {verdicts[True]}, refused {verdicts[False]}")
