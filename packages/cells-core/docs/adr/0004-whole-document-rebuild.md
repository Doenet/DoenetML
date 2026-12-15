# Structural change rebuilds the whole document inside the tick

Status: accepted. Written before ADRs carried a status line. Amended
2026-12-14: a rebuild carries no derived result from an earlier build.

When a tick changes a structural cell (a repeat's iteration count), the core
rebuilds the entire document from the retained DAST before the tick returns:
components, cells, program and schedule are all new. Iteration counts and
essential values carry over through stable scope ids and essential keys, so
a point that was dragged keeps its position, and an iteration that
disappears and later reappears returns as it was left. The tick reports
`rebuilt`, and the renderer re-reads the component table.

We chose this because it keeps the one invariant that makes everything else
fast: between structural changes the schedule is fixed and the cell array is
a flat `f64` slice. No incremental graph editing, no tombstones, no
re-scheduling of partial programs. The build compiles each template once and
stamps it per iteration through dense per-scope tables, at about a quarter of
a microsecond per component, so a document with 10,000 iterations (60,000
components) rebuilds in about 16 ms natively. The benchmark's `rebuild`
shape measures the curve, the drag setting a repeat's length between n and
n - 1 at 1,000, 10,000 and 100,000 (the cap): its rows in the comparison
page of a committed run (`packages/benchmark/results/`, the newest
`2026-12-11-claude-cloud-*`), and in the browser on its budgets page.

## Considered options

- Bounded repeats: allocate a declared maximum and mark surplus iterations
  inactive. Rejected: it moves the cost to every tick and every document, and
  authors do not know the maximum.
- Incremental graph edits: append and remove cells and instructions in
  place. Rejected for now: it needs a mutable schedule and free lists in the
  cell array, which is exactly the complexity the architecture avoids. It is
  the fallback if the rebuild curve crosses the budget at sizes that matter.
- Scoped rebuild of only the repeat's subtree. Not needed yet; same fallback.

## Consequences

- Cell indices and component indices move on a rebuild. The renderer keys
  its tree by stable component identity (DAST node plus scope), which the
  component table exposes, so a rebuild is an update pass, not a remount.
- The document retains its DAST and a store of every essential value it has
  ever held (per scope and template slot), both small next to the cell array.
- The scheduler checks whether creation order is already a valid evaluation
  order before sorting; for stamped templates it almost always is.
- A count that depends on cells inside its own repeat cannot settle; the
  build gives up after eight passes with an error rather than looping.
- A value-sized array elsewhere in Doenet (solutions of an equation,
  extrema of a function) is the same mechanism: its count is a structural
  cell whose producer happens to be a symbolic evaluation.

## Amendment: a rebuild carries no derived result, 2026-12-14

A rebuild reads the document's IR (the compile, `Compiled`) and its
essential data, and nothing else: the essential values and the keys they
are stored under, the seed and variant, restored values not yet placed,
and which copies have been shown (ADR 0056). It carries no derived result
from an earlier build: no memo, no cached expression, no computed value
of a derived cell, whatever it would save. The rule was followed, not
written. ADR 0015 comes closest: "`Compiled` is immutable and shared, and
depends on the source alone", and its `Session` replaced `Carryover`,
which mixed what the source fixed with what the build computed. But no ADR
says what a rebuild may not read.

Why: a rebuild's result must not depend on history. A document that
reaches the same essential values by two paths (a student types 3, or
types 30 and then deletes the 0) must build the same cells. A save
restored into a fresh load must equal the session it came from. A
rebuild must give what a load at those values gives. A derived result
carried over couples the new build to whatever the old one computed, and
every rule that holds within a build must then hold across builds too.
Equal results would need a canonical key for every carried value. It
would be the one key that is tested only after a rebuild, and the
document would hold two builds' results during the rebuild. The gain is
small: carrying symbolic results across a rebuild (#3109) saved 2–10% of
a rebuild on most bodies; only `simplify` over a `$v` gained much. If
`simplify`'s cost matters, the fix belongs inside one build: a faster
engine, or identical work shared within a build. Not a memo that outlives
the build.

What a document keeps across builds and still obeys the rule, as of this
amendment (`session.rs`):

- **Essential data**: `Session::values`, `touched`, `parked`, `made`,
  the seed and variant. These are what the rule allows.
- **Identity, not results**: the scope table (stable scope ids), the
  constant pool (a document constant's cell position), the runtime
  strings (interned ids), and the math engine's expressions (handles,
  hash-consed, ADR 0011). Each only grows, so an earlier build changes
  which id or position a value gets, never the value. The engine's
  `leaves` table is a cache, but of a pure function of an expression, so
  it cannot change a result. `MathStore::constants` depends on the source
  alone (ADR 0028).
- **Sizes**: `Session::last_build` sizes the next build's tables; it
  changes capacity, never contents.
- **The compile**, and a host's cache of it keyed by the source and the
  load's options: the IR itself, which depends on its inputs alone (ADR
  0015).

One carried value comes close: `Session::counts`, which holds what each
repeat's count cell asked for in the last build. A rebuild's first pass is
stamped at those counts (`Counts::of`), and settle stops as soon as every
count cell agrees with the count its repeat was built at. Settle checks
that the counts are consistent, not that they are the only consistent
ones. If a count could settle at two values, the rebuild would keep the
earlier one, so the result would depend on history. No document is known
to do that: a count that depends on cells inside its own repeat is
already an error. But if one turns up, it breaks this rule, and the fix is
to make the count's settle unique, not to rely on the carried value.
