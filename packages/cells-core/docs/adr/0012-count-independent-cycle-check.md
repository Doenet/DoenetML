# Cycles are rejected for every iteration count, not the count at load

Status: accepted 2026-10-16. Amended 2026-11-05 by ADR 0035: the abstract
build stops at define and runs no emit, and the prefill rule is define's;
see the last section. Amended 2026-12-23 (twice): a count reading a number it decides is a cycle, see the amendment at the end; and a math input's prefill is
followed until a value is written to it, not seeded; see "A prefill is
followed".

The cycle check runs on the template graph with every indexed reference
assumed to land on a real iteration, so a document that is acyclic at the
count the author tested but cyclic at a count a student can reach is
rejected at load. A count that reads a cell inside its own iterations is
rejected at load for the same reason, instead of failing after eight
rebuild passes. Today the only check is the topological sort of the stamped
graph (ADR 0004), and an indexed reference past the current count has no
edge at all because it resolves to the missing referent; the three documents
under Outcome load cleanly and then wedge on a student's second interaction.

We chose this because a rebuild happens inside a tick, where there is no
author to read the error (ADR 0004). A failed rebuild leaves the old
structure in place but the essential write has landed, so the input shows
the new count while the old iterations remain and every later structural
tick fails the same way. The author cannot be asked to test every count.
The template graph has one node per template slot rather than per
iteration, so the check costs a small fraction of one build pass and runs
once, since rebuilds change counts but never templates.

## The check

- It runs once per load, before the first build pass, on documents with
  a repeat; without one the structure never changes and the schedule's
  own check is complete. `LoadOptions::check_cycles` switches it off, for
  measuring. (Since 2026-10-18 the abstract build also runs for a document
  with a select, a document with neither runs the same loop check on its one
  build, so the compile finds every cycle and the schedule's check only
  guards against core bugs; `check_cycles` exists only with the crate's
  `testing` feature.)
- It is a *abstract build* expansion of the compiled templates
  (`build/abstract_build.rs`): every repeat gets exactly one iteration, so
  each template slot exists once, and an index past that iteration lands in
  it instead of on the missing referent. The abstract-build builder is
  discarded after the check.
- Every reference edge is labelled with how it moves through the
  iterations: one coordinate per level of nesting of its target, each
  either *kept* with a shift or *reset*. `$r[$i-2].x` written inside `r`
  keeps the position with a shift of minus two; a bare `$x` keeps it with
  no shift; `$r[2].x`, an index with another level's iteration index, a
  pick of a select, and a copy a collect gathers reset it. A reference from
  inside a repeat out to a document-level slot has no coordinate to keep.
  Edges that are not references (a section's credit reading an answer in an
  iteration, a gate) keep the position they share with their target and
  reset the rest.
- A `functionIterates` body carries both its first-iteration and its
  later-iteration sources in the abstract build, so the recurrence edge is
  seen.
- A strongly connected component of the abstract-build graph is a cycle
  when, in every coordinate shared by all its nodes that no edge of it
  resets, a closed walk of zero total shift exists. In one coordinate that
  is exactly when the component has a loop of non-positive and a loop of
  non-negative total shift (two loops of opposite sign combine to zero),
  decided by Bellman-Ford with the shifts scaled; a component whose shifts
  are all zero is a cycle outright. A coordinate some edge resets is taken
  as free. Across several nested coordinates the test is made per
  coordinate, which can report a loop that no single count realizes, never
  miss one. A loop whose total is nonzero is a recurrence marching through
  the iterations and remains legal, so the lagged recurrence tests in
  `tests/repeat.rs` keep passing.
- A count whose inputs reach a slot inside a repeat's iterations is an
  edge between the two repeats, and a loop on that graph, a count reading
  its own iterations included, is a cycle, `Error::Cycle` naming a repeat
  on it; the abstract build's one iteration makes the read visible whatever
  the count at load. A repeat nested inside the one it reads adds no edge:
  an inner count may read its outer iteration.
- So the abstract build can see those reads: a collect's count (a polyline's
  `numVertices`) reads the counts of the repeats it gathers from, instead
  of being the constant the build makes it; and a select inside a repeat
  body expands every option, since each iteration draws its own, with one
  stand-in per interface name whose edges into the options reset the pick.
  A select outside any repeat builds only its real pick in the abstract
  build.
- The prefill rule (a seed must name a value that is not computed), which
  the build applies at emit, is applied in the abstract build from the
  resolved sources, so a referent past the count at load is checked as the
  iteration it would name. (Since ADR 0035 the rule is define's, in every
  build, stated on the definitions: a prefill must name a cell whose
  definition is not an operator, unless it is a counted value.)
- Caps are ignored: a loop is reported at any count that would close it.

## Considered options

- Keep the stamped-graph check and report a failed rebuild as a tick error.
  This is what exists. Rejected: the student, not the author, sees the
  error, and the document is left with an input value its structure does
  not match.
- Check the stamped graph at every count up to the cap at load. Rejected:
  a cap of ten thousand means ten thousand builds, and a document with two
  repeats needs their product.
- Roll back the essential write when a rebuild fails, so the document stays
  consistent. Not enough on its own: the student still cannot reach the
  count, with no explanation. Worth doing as well; it is the subject of a
  separate change.
- Let a missing referent break a loop, as it does now, but warn when an
  index could ever be in range. Rejected: a warning at load is read by the
  same author who did not test that count.

## Consequences

- A document that is acyclic only because an index is always out of range
  is rejected. No fixture or golden document relies on this.
- The lagged recurrence `x[i] = f(x[i-1])` stays legal; the two-sided
  neighbor form `x[i] = x[i-1] + x[i+1]` becomes a load error at any count,
  where today it loads at count one.
- Reactive choices are unaffected: every branch is built and a flip is an
  ordinary tick (ADR 0009). A load-time choice outside a repeat fixes the
  graph per seed, so a cycle inside one option is caught at load for the
  students who draw it, and the rest are not told; inside a repeat every
  option is checked, since a later iteration may draw it. (Since ADR 0014's
  amendment every option of every select is checked at load.)
- Dynamic indices (`$r[$k]`) remain rejected at compile time. Admitting
  them would make every loop through such an edge a cycle, since its
  offset is unknown; that is a decision for when they are wanted.
- `GLOSSARY.md`: a cycle is rejected at load time for every iteration
  count, never only the count at load.

## Outcome

AbstractFindings against the core on 2026-10-16, before the change. Each
loads and then fails on the first structural tick:

```xml
<numberInput name="n" value="1"/>
<repeatForSequence name="r" length="$n"><number name="x">$y</number></repeatForSequence>
<number name="y">$r[2].x</number>
```

Setting `n` to 2: `dependency cycle involving component 'y.value'`, the
input holds 2, one iteration remains, and every later tick on `n` fails.

```xml
<repeatForSequence name="r" length="$n" indexName="i">
  <number name="x">$r[$i-1].x + $r[$i+1].x</number>
</repeatForSequence>
```

Setting `n` to 2: the same cycle error.

```xml
<graph><repeatForSequence name="r" length="$k"><point name="p">(0,0)</point></repeatForSequence></graph>
<boolean name="b">$r[2].p.x > 0</boolean><number name="k">2 - $b</number>
```

Dragging point 2 to x = 1: `document structure did not settle after 8
rebuilds`. The count reads its own iteration 2, which exists only while
the count is 2.

### Implementation and cost, 2026-10-16

Built as described under The check, behind `LoadOptions::check_cycles`
(default on). The three documents above are now rejected at load with
`Error::Cycle` (`tests/cycles.rs`); the suite and the golden diff against
c28b7c5 are clean. Measured with
`cargo run --release -p cells-bench --example cycle_check_cost` (medians
of seven interleaved loads per side, native, from the binary fixtures; the
whole table was in `packages/benchmark/results/NOTES.md`, which is in git
history up to 04c8a7b):

| fixture | load, check off (ms) | load, check on (ms) | check (ms) | check / load off | build, check off (ms) |
|---|---:|---:|---:|---:|---:|
| chain-1000 | 6.03 | 5.74 | 0.00 | 0.0% | 5.78 |
| chain-100000 | 807.65 | 867.24 | 0.00 | 0.0% | 786.08 |
| points-100 | 0.33 | 0.34 | 0.00 | 0.0% | 0.26 |
| recur-100 | 0.54 | 0.61 | 0.05 | 8.9% | 0.44 |
| recur-1000 | 3.46 | 3.46 | 0.05 | 1.5% | 3.29 |
| repeat-100 | 0.45 | 0.50 | 0.04 | 9.0% | 0.35 |
| repeat-1000 | 2.85 | 2.81 | 0.04 | 1.6% | 2.52 |
| repeat-10000 | 29.03 | 28.93 | 0.05 | 0.2% | 26.95 |
| sir | 3.56 | 3.71 | 0.12 | 3.4% | 3.25 |

The check runs only on documents with a repeat (the `0.00` rows), on the
first build pass, where the repeats have no iterations yet and the abstract
build is the only expansion of their templates. Its cost is independent of
the iteration count: 0.04 to 0.05 ms for the repeat fixtures at 100, 1,000
and 10,000 iterations, 0.12 ms for the SIR simulation (its abstract build
parses the document's math once more). What it scales with is the size of
the document outside the repeats, since the abstract build expands the whole
document at one iteration per repeat: a document of 10,000 free points with
one repeat would pay about the cost of one build pass of those points
(points-10000 builds in about 30 ms). The per-phase profile
(`CELLS_BUILD_PROFILE=1`) on the first pass shows the check at 70 to 80 µs
for repeat-10000 and recur-1000 and 245 µs for SIR, against 50 ms, 5 ms and
4 ms for the pass that builds the settled document. Run-to-run noise on this
laptop is larger than the check on every fixture (the on and off columns
cross).

Recommendation: keep it always on. The cost is negligible against the
load it protects, and switching it off only to save a tenth of a
millisecond would reintroduce a failure the student sees.

### Closing the survey's holes, 2026-10-16

`docs/rebuild-cycles-survey.md` found four constructs the abstract build did
not model (a select inside a repeat, counts coupled through each other's
iterations, a collect's count, the prefill rule); the rules above under The
check now cover them, with the SCC test untouched, and the survey's tests in
`tests/rebuild_cycles.rs` pass. The clamp of a collect index now applies
only to a collect that gathers from a repeat. The cost did not move: 0.04 to
0.06 ms on the repeat and recur fixtures and 0.13 ms on SIR, against 0.04 to
0.05 and 0.12 before, within this laptop's noise.

### One structure view, 2026-10-16

The abstract build was a builder flag that `build/expand/` tested in 36
places. The build now learns structure only through the structure view
(`View`, `build/view.rs`): how many iterations a repeat is stamped with,
which iteration, item or pick an index names, a collect's count, which
options a select builds, and which plans a first-iteration prop gets. The
real build reads the carryover through `Stamped`; the abstract build is the
other implementation (`build/cycles.rs`), so the rules under The check are
its answers, not branches in expand. Edges are still labelled in one place
in the resolver, every slot records its scope when it is made, and the SCC
test is unchanged. The abstract build now runs emit too, with its output
discarded, so the prefill rule is checked by `seed_cells` itself rather than
by a copy in the abstract build; a loop of aliases in the abstract build, a
recurrence folded onto its one iteration, is left to the SCC test rather
than reported by emit. (No longer since ADR 0035: the abstract build stops
at define, which now holds the prefill rule and that step for a loop of
aliases, and runs no emit; see the last section.) `cycles.rs` went from
604 to 492 lines. The golden diff against 6e66632 is identical.

`tests/load_check_is_sound.rs` checks the promise independently of the abstract
build: every golden document, `sir` and every generated fixture, plus the
documents of this ADR and the survey, is loaded at four seeds (one when it
has no load-time choice), and each repeat is stamped at 0 to 4 iterations,
alone and all together, then let settle; no build may fail with
`Error::Cycle` and the counts must settle, and the same counts requested
through the count cells must not fail a rebuild with a cycle or an unsettled
structure. Since 2026-10-18 it also checks each of those builds against the
abstract build's graph (`build/coverage.rs`): every dependency the build
has, between element slots and through any intermediate slots, must be one
the abstract build has, with a label its iterations satisfy; an abstract
build that leaves out a select's other options, or flips a shift's sign,
fails it at once. It passes, and it fails when the abstract build is made to
answer like a stamped build in any one of the options, index or collect
count operations, or when expand reads the carryover's counts directly.

The cost, measured on a different machine from the table above, with the
same example for both commits (medians of eleven rounds; noise at this
size is about 0.01 ms):

| fixture | check at 6e66632 (ms) | check now (ms) |
|---|---:|---:|
| recur-100 | 0.03 | 0.03 |
| recur-1000 | 0.04 | 0.04 |
| repeat-100 | 0.02 to 0.03 | 0.03 |
| repeat-1000 | 0.03 | 0.04 |
| repeat-10000 | 0.04 to 0.05 | 0.06 |
| sir | 0.09 | 0.11 |

About 0.01 ms more, which is the emit pass the abstract build now runs. The
real build's time ("build, check off") did not move beyond run-to-run noise
on any fixture, from 0.2 ms to the 590 ms of chain-100000.

### Every document goes through the abstract build, 2026-10-29

The abstract build now runs for every document (ADR 0015's amendment of the
same date): the first build of a document without repeats or selects no
longer doubles as its check, so a load is one sequence of steps, and the
abstract build's records of what every build reads are made for every
document. What it costs is one more expand and emit at load for such a
document, about the size of its one build, and for a document with symbolic
math the engine work emit does; the abstract build compiles no curve tape
and takes no derivative, since its instructions never run. Measured with
`cycle_check_cost` (medians of 7 loads, release, this laptop; "before" is
177f1a1, the last commit of the two-path load):

| fixture | load before (ms) | load now (ms) | abstract build (ms) | abstract build / load | now / before |
|---|---:|---:|---:|---:|---:|
| adventure-3 | 33.07 | 52.19 | 13.06 | 25% | 1.58 |
| chain-1000 | 2.38 | 3.05 | 0.60 | 20% | 1.28 |
| chain-100000 | 438.41 | 566.73 | 97.99 | 17% | 1.29 |
| curves-100 | 1.70 | 3.21 | 1.27 | 40% | 1.89 |
| fanout-10000 | 61.20 | 69.90 | 11.31 | 16% | 1.14 |
| points-100 | 0.16 | 0.23 | 0.05 | 22% | 1.44 |
| points-1000 | 1.40 | 1.81 | 0.32 | 18% | 1.29 |
| points-10000 | 17.91 | 19.85 | 3.46 | 17% | 1.11 |
| recur-1000 | 2.53 | 3.02 | 0.05 | 2% | 1.19 |
| repeat-1000 | 2.18 | 2.37 | 0.05 | 2% | 1.09 |
| repeat-10000 | 25.78 | 28.02 | 0.06 | 0% | 1.09 |
| select-1000 | 30.68 | 29.66 | 12.98 | 44% | 0.97 |
| selectflat-1000 | 5.08 | 8.77 | 3.00 | 34% | 1.73 |
| sir | 2.68 | 4.08 | 0.13 | 3% | 1.52 |
| sliderstack-1000 | 3.56 | 6.05 | 1.92 | 32% | 1.70 |
| sticky-1000 | 6.02 | 9.86 | 1.63 | 17% | 1.64 |
| symchain-1000 | 45.78 | 57.81 | 10.66 | 18% | 1.26 |
| wording-1000 | 26.43 | 41.53 | 13.34 | 32% | 1.57 |

Over the 41 fixtures without a repeat or a select, a load now takes 1.0
to 2.2 times what it took, the median 1.5, with the abstract build 16% to
41% of it. The fixtures the abstract build already ran for (repeat, recur,
select, sir's abstract-build column) moved within this laptop's run-to-run
noise, about 10%, which the whole table carries. `LoadTimings::cycle_check`
is the abstract build's time, which `check off`
(`LoadOptions::check_cycles`) no longer removes: it only skips the abstract
build's loop checks.

### The abstract build stops at define, 2026-11-05

ADR 0035 ends the abstract build at define: it expands, resolves, runs
its loop checks, merges aliases, orients operators, checks the prefill
rule (now define's, in every build) and classes every cell, and makes no
program. Emit, with its numbering, pool, folds, instructions, seeds and
tapes, runs only in a stamped build. The reason given above under One
structure view for running emit, that `seed_cells` itself checks the
prefill rule, is gone with it: the rule is stated on the definitions, and
admits any counted value where it admitted only a collect's count that
follows its repeats. So the
price of 2026-10-29 for a document without repeats or selects falls from
one more expand and emit to one more expand, resolve and define.

Measured with `cycle_check_cost` (release, a four-core cloud container,
slower than the laptop above, so compare ratios, not times; each figure
is the mean of two runs' medians of 7 loads). "Before" is 6cc1c30, the
commit that proposed ADR 0035; "now" is 48dcb08, the last commit of its
code:

| fixture | abstract build before (ms) | abstract build now (ms) | now / before | load before (ms) | load now (ms) | now / before |
|---|---:|---:|---:|---:|---:|---:|
| adventure-3 | 35.44 | 23.02 | 0.65 | 149.84 | 140.21 | 0.94 |
| chain-1000 | 1.29 | 0.94 | 0.73 | 7.42 | 7.00 | 0.94 |
| chain-100000 | 208.78 | 172.76 | 0.83 | 1714.55 | 1729.08 | 1.01 |
| curves-100 | 1.93 | 1.50 | 0.77 | 8.96 | 9.09 | 1.01 |
| fanout-10000 | 15.79 | 11.11 | 0.70 | 197.46 | 199.86 | 1.01 |
| points-100 | 0.11 | 0.07 | 0.62 | 0.45 | 0.41 | 0.90 |
| points-1000 | 0.87 | 0.47 | 0.54 | 4.14 | 3.80 | 0.92 |
| points-10000 | 11.98 | 6.68 | 0.56 | 68.91 | 60.05 | 0.87 |
| recur-1000 | 0.08 | 0.08 | 0.88 | 25.71 | 28.88 | 1.12 |
| repeat-1000 | 0.08 | 0.07 | 0.94 | 5.48 | 5.54 | 1.01 |
| repeat-10000 | 0.09 | 0.07 | 0.78 | 61.42 | 58.11 | 0.95 |
| select-1000 | 21.21 | 18.50 | 0.87 | 70.46 | 66.28 | 0.94 |
| selectflat-1000 | 1.13 | 0.80 | 0.70 | 8.41 | 7.79 | 0.93 |
| sir | 0.19 | 0.15 | 0.76 | 6.85 | 6.58 | 0.96 |
| sliderstack-1000 | 5.22 | 2.66 | 0.51 | 20.30 | 17.12 | 0.84 |
| sticky-1000 | 11.34 | 6.97 | 0.61 | 35.20 | 29.26 | 0.83 |
| symchain-1000 | 8.98 | 6.71 | 0.75 | 56.49 | 48.27 | 0.85 |
| wording-1000 | 20.63 | 15.86 | 0.77 | 89.47 | 79.61 | 0.89 |

Over the 43 fixtures without a repeat or a select, the abstract build
takes 0.51 to 1.14 times what it took, the median 0.71, and is 5% to 32%
of a load, the median 14%; a load takes 0.81 to 1.37 times what it took,
the median 0.93. The two runs of one binary differ by up to 23% on a
fixture (67% on wordingflat-100, the one fixture whose abstract build
grew), so a single row's load ratio is within noise. The abstract build's
fall is larger than that on most fixtures and goes the same way on every
fixture whose abstract build takes over a millisecond. The repeat and
recur fixtures' abstract builds take under 0.1 ms on either side.

## A prefill is followed (amended 2026-12-23)

A math input's prefill that names a value (`prefill="$h"`) was a seed:
the value the reference named when the input was first built, and a
reference to a computed value (a `<math>` over an input) was refused at
load by the prefill rule. The spec cases and the current core agree that
the input follows its prefill until a value is written to it: while the
reader has entered nothing, a change of `$h` changes the input; an entry
takes over for good, and the input no longer follows. So does a literal
prefill a document reads and writes (`$mi.prefill`, INTERACTION-1.1): a
write to the prefill moves the value until the reader enters one
(#2996, #3602). With `removeStrings`, what is followed is the prefill read
again as an entry is (`SymKind::EntryAsMath`), as itself where its LaTeX
holds no string to remove (mathInput.remove-strings, #3602).

- The input's expression is a follow (`VecOp::Follow`) over a flag of its
  own, whether a value was written (`ENTERED`, saved; not `valueChanged`,
  since an entry equal to the value ends the following and changes
  nothing, INTERACTION-1.8), its `prefill` (the referenced value's
  expression, a number's as math, or the literal's given math) and a given
  math of its own, what was written: the prefill while the flag is 0, else
  what was written.
- **The write rule, generally:** a write to a choice whose selector is an
  essential flag writes the branch that holds what was written, and sets
  the flag, whatever the flag is when the write lands. Nothing written
  reaches the followed source: a write through the input never changes
  `$h`. This is the reader's entry (`updateValue`) and any other write
  to the input's value alike (a binding, an `<updateValue>` targeting it).
- Only an input whose prefill names a value, or whose `prefill` the
  document reads, is planned so; any other keeps its given expression,
  its save and its cost.
- A save holds the flag and what was written. While the flag is 0 the
  prefill is not saved, so a reload follows the source as it is then;
  after an entry the entry is restored, and the source is ignored.
- The prefill rule (a seed must name a value that is not computed) still
  holds for the seeds that remain: a copy with state's (ADR 0056) and a
  matrix input's boxes. The mathInput `prefill="$n"` seed
  (`ScopeConst::Seed`) is gone.


## Amendment, 2026-12-23: a count that reads a number it decides

A section's (or a problem's, or an equation's) number past a repeat or a
load-time choice is a scope constant the template graph does not hold (ADR
0037), so a repeat's count or a select's `numToSelect` that reads such a
number is a loop the graph's reads do not show. The numbering walk records,
with each number, the counts of the repeats and load-time choices counted
before it in its sequence, those that counted anything there; the cycle
check walks each count's reads, and a walk that reaches the number is a
cycle, `doenet-e0005`, marked at the references written on it and boxing
what holds them, the rest shown (NAMES-1.7, DIAGNOSTICS-2.5; #4346).

Only a count is a loop. A repeat whose count is fixed while its values read
such a number (`<repeat for="$s.ownNumber $s.ownNumber">` making sections
before `s`) is no loop here: its count is two whatever the number is, so
the number is too. The current core reports a cycle there, as it rebuilds
the repeat when `for` changes; that difference is accepted (the
orchestrator's decision, 2026-12-23).
