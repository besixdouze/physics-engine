# Map of docs/

| Path | What it is | Who writes it | Locked |
|---|---|---|---|
| BRIEF.md | What to build | You | yes |
| ROADMAP.md | Phases and gates | You | yes |
| STATUS.md | Current phase, run type, what is waiting | Claude Code | |
| DECISIONS.md | Each design choice and why | Claude Code; you approve | |
| CHAT_HANDOFF.md | Attach it to a new Claude chat about the project | Starter; you | |
| research/PROBLEMS.md | Developer problems with sources | Starter list, then Claude Code | |
| research/PREWORK.md | Research from before Phase 0, to be re-checked | Starter | |
| research/ (others) | RESEARCH, COMPARISON, BRIEF_CHANGES | Claude Code, phase 0 on | |
| spec/ | Architecture, math, determinism, netcode, FFI, acceptance | Claude Code, phase 1 on | ACCEPTANCE.md |
| benchmarks/ | Plan and measured results | Claude Code | |
| guardrails/GUARDRAILS.md | What protects what, and its limits | Starter | |
| prompts/PROMPTS.md | Setup, routine, models, prompts | Starter | |
| references/ | Your image and the video transcript | You | |
| phases/phase-NN/ | Everything about one phase | See below | |

## In each phase folder
| File | Who creates it | Upload it? |
|---|---|---|
| PLAN.md | Claude Code, plan run | Already inside the plan report |
| NOTES.md | Claude Code, every run | Already inside every report |
| PNN-run-MM-REPORT.md | You, with the gate script | **Yes** |
| PNN-run-MM-DIFF.md | The same command, with --diff | **Yes** |
| PNN-run-MM-REVIEW.md | You: paste the chat review | Claude Code reads it in the fix run |
| PNN-gate-REVIEW.md | Claude Code, gate review run | Already inside the gate report |
| PNN-run-MM-evidence.json, logs/ | Gate script | Only if the reviewer asks |
