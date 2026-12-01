# Guardrails: what stops faked physics, and what does not

Instructions in CLAUDE.md are requests. Claude Code's guide separates them from hooks and
permission rules, which are enforced: https://code.claude.com/docs/en/best-practices

No layer below is complete. They work together.

| Layer | Catches | How it can be beaten |
|---|---|---|
| 1. CLAUDE.md rules | Most honest mistakes | It is only advice |
| 2. Guard hook (`tools/guard`) | File-tool edits of locked files; the agent running `lock`, `unlock` or `report` | A shell command can still write files; an unusual spelling of a command; the hook not running |
| 3. Gate hash check | A locked file changed by any route | Re-running `lock` (see 4); editing the in-project gate script (see 4) |
| 4. Your outside copy + written lock code | Re-locking and an edited gate | Code running as you can reach any file you can. A sandbox narrows this |
| 5. Tests approved before code | Tests weakened later | A weak test that you approved. Review tests hard in the plan run |
| 6. Locked test names must run | Deleted, ignored, filtered or unregistered tests | A test body that was weak from the start |
| 7. Clippy bans per core crate | HashMap, the clock, platform math functions | Things the list does not name |
| 8. Gate review in a new session | Special cases, shortcuts, hard-coded results | A reviewer can miss things |
| 9. cargo-mutants at gate reviews | Tests that do not notice injected bugs | It is not a hard-coding detector |
| 10. CI | "Works on this machine" and platform differences | CI files being changed (they are locked) |
| 11. Your report review and your eyes | Bad claims; behavior that looks wrong | A report cannot show what it does not contain |

## What was tested, and what was not

Tested on 2026-11-30 (Linux, Python 3.13, cargo 1.97.0, Clippy 0.1.97):

- `selftest.py`: all checks passed. It imitates cargo and feeds the guard made-up hook input.
- A small real Rust workspace:

| Cheat tried | Result |
|---|---|
| Loosened a tolerance | RED |
| Added `#[ignore]` | RED |
| Removed the acceptance crate from the workspace | RED |
| Used HashMap in a core crate | RED (Clippy) |
| Switched that Clippy ban off with `allow` | RED (code marker) |
| Weakened a test, then re-ran `lock` with the in-project script | At first GREEN with a different lock code. After adding lock-code memory to the outside copy: RED |
| Used the wrong integrator | RED, with expected and actual values in the report |
| **Replaced the function with one hard-coded number that satisfies the single test input** | **GREEN. Not caught** |

The last row is the most important. The defenses are tests over ranges of inputs (BRIEF section 9),
a gate review that uses values no locked test contains, and reading the diff.

**Not tested:** the guard inside a real Claude Code session or its PowerShell tool (only imitated with made-up input); Windows; macOS; CI; cargo-mutants.
Phase 2 tests the first one on your machine.

## Setup rules
- Claude Code's docs also say CLAUDE.md is context, not enforced configuration, and recommend
  keeping it under 200 lines: https://code.claude.com/docs/en/memory
- `.claude/settings.json` turns off Claude Code's auto memory for this project, so the agent does
  not keep its own notes outside the repo, where your reviews would not see them. To turn it back
  on, remove the `autoMemoryEnabled` line before you lock. NOT TESTED inside Claude Code.
- The hook format follows https://code.claude.com/docs/en/hooks as read on 2026-11-30. Check it
  again in Phase 2.
- `onFailure: "block"` needs Claude Code 2.1.295 or later. With it, a hook that cannot run blocks
  the action. On older versions, a broken hook may let everything through.
- The hook calls `python3`. If your system only has `python`, edit `.claude/settings.json`
  **before** your first lock.
- Keep `gate-trusted` outside the project. Run `lock`, `unlock` and `report` from that copy.
- If `gate.py` ever changes for a good reason, read the difference, then copy it there again.
- Claude Code's `/sandbox` (macOS, Linux, WSL2) can limit what shell commands may touch. Use it if
  your system supports it.
- Claude Code must not install or loosen its own hooks or permissions.

## Left out on purpose: a hook that forces "keep going until tests pass"
Forcing a green result creates pressure to get green by any route, which is exactly when
shortcuts happen. Here a RED result or a BLOCKED report is a normal, acceptable end of a run.

## Tools used at gate reviews
- cargo-mutants changes your code on purpose and checks whether tests fail:
  https://docs.rs/cargo-mutants/  Install: `cargo install --locked cargo-mutants`. It is slow,
  because every change needs a build, so run it on the files that changed.

## Ideas this design borrows
Anthropic's article on long-running agents describes agents that try too much at once or declare
success early, and recommends an explicit checklist that starts as failing, progress notes, git
history and end-to-end testing:
https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents
