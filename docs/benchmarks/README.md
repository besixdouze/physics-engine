# Benchmarks

BENCHMARKS.md (the plan) is created in phase 1. Every result records the date, commit, command,
CPU, operating system, build flags, thread count, scene, body counts (awake and asleep), median and
worst-percentile tick time, and the raw output. No estimated numbers.

Since Phase 3: the runner is `tools/bench` (`cargo run --release -p phys_bench -- <mode>`), the
raw output of every recorded run is under `raw/`, and the results are in BENCHMARKS.md: section 7
for Phase 3, section 8 for Phase 4, section 9 for Phase 5, sections 10 and 11 for Phase 6. Section
11 has times of two other engines; they come from `tools/comparison`.
