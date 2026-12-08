"""Replays the shell commands of a session transcript through a guard (verdict only).
python replay.py <guard.py> <project root> <transcript.jsonl>"""
import json, os, subprocess, sys
guard, root, transcript = sys.argv[1:4]
seen, rows = set(), []
for line in open(transcript, encoding="utf-8", errors="replace"):
    try:
        entry = json.loads(line)
    except ValueError:
        continue
    content = (entry.get("message") or {}).get("content")
    if not isinstance(content, list):
        continue
    for part in content:
        if isinstance(part, dict) and part.get("type") == "tool_use" and part.get("name") in ("Bash", "PowerShell"):
            command = (part.get("input") or {}).get("command") or ""
            if command and (part["name"], command) not in seen:
                seen.add((part["name"], command))
                rows.append((part["name"], command))
blocked = 0
for tool, command in rows:
    payload = {"tool_name": tool, "tool_input": {"command": command}, "cwd": root}
    proc = subprocess.run([sys.executable, guard], input=json.dumps(payload), capture_output=True,
                          text=True, env=dict(os.environ, CLAUDE_PROJECT_DIR=root))
    if proc.returncode != 0:
        blocked += 1
        print(f"--- {tool} exit {proc.returncode}: {command[:300]!r}\n    {proc.stderr.strip()[:260]}")
print(f"\n{len(rows)} distinct shell commands replayed, {blocked} blocked")
