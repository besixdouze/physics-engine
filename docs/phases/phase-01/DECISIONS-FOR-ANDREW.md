# Decisions D-009 to D-022 in plain language

Claude Code, 2026-12-04. **This page is unreviewed (fix run 5).** It sums up
`docs/DECISIONS.md`; where they differ, that file is right. D-009 to D-018 wait for your yes or no. D-019 to
D-022 are yours; open there is what I chose inside them. All numbers
are from Python models. No engine exists. A *step* is one tick (1/60 s). A *save* is a
copy of the whole physics state. Players *drift apart* when their results differ.

**D-009:** the co-op helpers are a separate package that remembers
nothing between steps. **If no:** they keep their own memory, and a save that misses it
makes players drift apart. **I recommend yes:** it costs nothing now.

**D-010:** when the memory for touching pairs is full, the step refuses to run and says
how much it needs. **If no:** contacts are dropped in a fixed order, and players with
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
format, slow or unchecked, or larger saves. **I recommend yes.**

**D-014:** the rules of Phase 8's contest between three solvers (the solver works out
the forces between touching bodies) are fixed now. **If no:** give me other values
before Phase 8. **I recommend yes, with a
warning:** in my new model a stack of 15 boxes does not come to rest with the favourite
(O-5).

**D-015:** the exact numbers of the two kill tests (run on other engines, they decide
whether we build our own), with twenty differences from your wording. **If no:** say
which to change; until then the test file cannot be locked. **I recommend that you read
the twenty yourself first.**

**D-016:** small choices: test tools, no outside code in the core, 32-bit numbers, a
4 km working range. **If no:** name the item; each stands alone. **I recommend yes.**
One tool's licence, MPL-2.0, covers the tool and not its output as I read it; not legal
advice.

**D-017:** fast bodies are kept from passing through things by checking the whole path
of every body that moves more than a small margin in a step. **If no:** a cheaper rule
with a weaker promise, and the Phase 10 tests are reworked. **I recommend yes for now:**
its cost is not measured before Phase 10.

**D-018:** friction is worked out for both sliding directions together. At its limit
(the most grip there is) it follows the exact friction law for one contact point; that
law is your order (D-022). Waiting for your yes: how I wrote it out, with five fixed
refinement steps. **If no:** name another count or method. **I recommend yes.** It
costs 166 arithmetic operations per sliding point and pass; the old rule used under a
dozen (counted, not measured).

**D-019** (yours, 2026-12-03): a wider, derived bound on the reported impact speed (its
friction rule is replaced by D-022). **Open inside it:** I did not take the fix you
preferred, as it adds data to every save. **If no** to that, the save format changes.
**I recommend leaving it:** the reported speed is at most 0.14 m/s too high.

**D-020** (yours, 2026-12-03): your orders on open points O-1 to O-3. **Open inside
it:** a contact point counts as sliding only after two steps of fast slip, which adds
one bit per saved contact point. **If no:** one step is enough again; with the old
friction rule 16 of 60 modelled boxes slid away, not 10. **I recommend yes.**

**D-021** (yours, 2026-12-04): the plate test's upper speed limit is judged for the
ball only. For the other shapes, and for the slope test's corner cases, it is
PROVISIONAL: run and reported, not pass or fail, until Phase 8 settles it. **Open
inside it:** my readings of what PROVISIONAL means and that only cases exactly at the
corner have it. **If no** to one, tell me the other reading. **I recommend that you
confirm them.**

**D-022** (yours, 2026-12-04): the exact friction law at the limit, tested on 950
slope cases. Not clean: 0 of 950 fail at 120 steps a second, 11 of 950 at 60, so the
corner cases stay PROVISIONAL as you ordered. **Open inside it:** I read your STOP as
covering PROVISIONAL only and still fixed the five small findings; I also found O-5,
the stack that does not rest, and did not act on it. **If no** to that, each fix is
its own commit. **I recommend that you decide the 11 cases and O-5 first.**

A yes becomes "Approved by user: yes" with the date in `docs/DECISIONS.md`. A no starts
a fix run on the text built on it.
