# Decisions D-009 to D-023 in plain language

Claude Code, 2026-12-04. **Answered 2026-12-05: yes to all.** **This page is unreviewed (fix run 6).** It sums up
`docs/DECISIONS.md`; where they differ, that file is right. D-009 to D-018 wait for your yes or no. D-019 to
D-023 are yours; open there is what I chose inside them. All numbers
are from Python models. No engine exists. A *step* is one tick (1/60 s). A *save* is a
copy of the whole physics state. Players *drift apart* when their results differ.

**D-009:** the co-op helpers are a separate package that remembers
nothing between steps. **If no:** they keep their own memory; a save that misses it
makes players drift apart. **I recommend yes:** it costs nothing.

**D-010:** when the memory for touching pairs is full, the step refuses to run.
**If no:** contacts are dropped in a fixed order; players with
different memory sizes drift apart. **I recommend yes;** a game that ignores the error
freezes.

**D-011:** a spinning body is turned by five small exact turns, not by the method
Phase 0 preferred. **If no:** that method returns; in my model it lost 30% of the spin
energy in 10 s. **I recommend yes, with a caution:** I did not open the literature.

**D-012:** collision between convex shapes (no dents) is built without EPA, a standard
way to measure how deep two shapes overlap. **If no:** EPA is built too: a second
method to get right. **I recommend yes:** the chosen methods are
exact for our shapes.

**D-013:** two save formats, a fast one for going back a few steps (rollback) and a
checked one for late joiners; what can be recomputed is not saved. **If no:** one
format, slow or unchecked. **I recommend yes.**

**D-014:** the rules of Phase 8's contest between three solvers (the solver works out
the forces between touching bodies) are fixed now. **If no:** give me other values
before Phase 8. **I recommend yes, with a warning:** in my model a stack of 15 boxes
does not come to rest with the favourite (O-5).

**D-015:** the exact numbers of the two kill tests (run on other engines, they decide
whether we build our own), with twenty-one differences from your wording. **If no:** say
which to change; until then the test file cannot be locked. **I recommend that you read
them first;** the last one changes a rule.

**D-016:** small choices: test tools (one under the MPL-2.0 licence), no outside code
in the core, 32-bit numbers, a 4 km working range. **If no:** name the item; each stands
alone. **I recommend yes.**

**D-017:** fast bodies are kept from passing through things by checking the whole path
of every body that moves more than a small margin per step. **If no:** a cheaper rule
with a weaker promise. **I recommend yes for now:** its cost is not measured before
Phase 10.

**D-018:** friction is worked out for both sliding directions together. At its limit
(the most grip there is) it follows the exact friction law for one contact point, by
your order (D-022). Waiting for your yes: how I wrote it out, with five fixed
refinement steps. **If no:** name another count or method. **I recommend yes.** It
costs 166 arithmetic operations per sliding point and pass; the old rule used under a
dozen.

**D-019** (yours, 2026-12-03): a wider, derived bound on the reported impact speed.
**Open inside it:** I did not take the fix you
preferred, as it adds data to every save. **If no,** the save format changes.
**I recommend leaving it:** the reported speed is at most 0.14 m/s too high.

**D-020** (yours, 2026-12-03): your orders on open points O-1 to O-3. **Open inside
it:** a contact point counts as sliding only after two steps of fast slip (one more
bit per saved contact point). **If no:** one step is enough again; with the old
friction rule 16 of 60 modelled boxes slid away, not 10. **I recommend yes.**

**D-021** (yours, 2026-12-04): the plate test's upper speed limit is judged for the
ball only. For the other shapes, and for the slope test's corner cases, it is
PROVISIONAL: run and reported, not pass or fail, until Phase 8 settles it. **Open
inside it:** my readings of what PROVISIONAL means and of which cases are at the
corner. **If no,** tell me the other reading. **I recommend that you confirm them.**

**D-022** (yours, 2026-12-04): the exact friction law at the limit, tested on 950
slope cases: 0 of 950 fail at 120 steps a second, 11 of 950 at 60, so the
corner cases stay PROVISIONAL. **Open inside it:** I read your STOP as covering
PROVISIONAL only and fixed five small findings. **If no,** each fix is its own
commit. **I recommend yes.**

**D-023** (yours, 2026-12-04): the stack kill test measures each cube from where
it lies after settling; our own design is still expected to fail
its 20-cube run, by tipping. Counted as the spec reads contact depth, 5 of 950 slope
cases fail at 60 steps a second, none at 120; their group is PROVISIONAL at 60. The
15-box stack is a known limit for Phase 9. **Open inside it:** "settled" is step 60;
"within 6%" is my reading. **If no:** step 120 is the other choice. **I recommend that
you confirm both.**

Yes to all, 2026-12-05; `docs/DECISIONS.md` has each line.
