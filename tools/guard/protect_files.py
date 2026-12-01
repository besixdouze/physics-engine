#!/usr/bin/env python3
"""Claude Code PreToolUse hook.

Blocks file-tool edits to locked files, and blocks the agent from running the gate's
owner-only commands. Exit 0 = allow, exit 2 = block (the message goes back to Claude).

This is a speed bump with a clear message, not a wall: a shell command can still write
files. The gate's hash check is what catches changes made by any route.
"""
import json
import os
import re
import sys
from pathlib import Path

FALLBACK_BLOCKED = [".claude/**", "tools/gate/**", "tools/guard/**"]
OWNER_ONLY = re.compile(r"gate\.py[\"']?(?=\s)[^\n;&|]*\s(lock|unlock|report)\b")
TRUSTED_FOLDER = "gate-trusted"


def glob_to_regex(pattern):
    out, i = "", 0
    while i < len(pattern):
        if pattern[i:i + 3] == "**/":
            out, i = out + "(?:.*/)?", i + 3
        elif pattern[i:i + 2] == "**":
            out, i = out + ".*", i + 2
        elif pattern[i] == "*":
            out, i = out + "[^/]*", i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.compile("^" + out + "$", re.IGNORECASE)


def block(message):
    print(message, file=sys.stderr)
    return 2


def read_json(path, default):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default


def main():
    try:
        data = json.load(sys.stdin)
        tool = data.get("tool_name", "")
        tool_input = data.get("tool_input") or {}
    except (ValueError, AttributeError):
        return block("guard: could not read the hook input, so the action is blocked.")

    if tool in ("Bash", "PowerShell"):
        command = tool_input.get("command", "")
        if OWNER_ONLY.search(command):
            return block("BLOCKED by guard: 'lock', 'unlock' and 'report' are run only by the user. "
                         "Use 'gate.py check'.")
        if TRUSTED_FOLDER in command:
            return block("BLOCKED by guard: the user's trusted gate folder is off limits.")
        return 0

    target = tool_input.get("file_path") or tool_input.get("notebook_path")
    if not target:
        return block("guard: no file path found in the hook input, so the edit is blocked. "
                     "Tell the user; the guard may need updating.")

    cwd = data.get("cwd") or "."
    root = Path(os.environ.get("CLAUDE_PROJECT_DIR") or cwd).resolve()
    path = Path(target)
    if not path.is_absolute():
        path = Path(cwd) / path
    path = path.resolve()

    if TRUSTED_FOLDER in path.as_posix():
        return block("BLOCKED by guard: the user's trusted gate folder is off limits.")
    try:
        rel = path.relative_to(root).as_posix()
    except ValueError:
        return 0  # outside the project: governed by Claude Code's own permissions

    config = read_json(root / "tools" / "gate" / "gate.json", {})
    always = config.get("always_blocked") or FALLBACK_BLOCKED
    lock = read_json(root / "tools" / "gate" / "protected.lock.json", {})
    locked = {name.casefold() for name in lock.get("files", {})}

    if rel.casefold() in locked or any(glob_to_regex(p).match(rel) for p in always):
        return block(f"BLOCKED by guard: {rel} is locked. Do not work around this with shell "
                     "commands, copies or config changes. If the file is wrong, stop and report "
                     "BLOCKED with your evidence. Only the user can unlock it.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
