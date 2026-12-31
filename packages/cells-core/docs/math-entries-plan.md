# Plan: a `<math>` written as a tuple holds its entries (ADR 0076 step 8, the storage half)

Status: accepted 2026-11-30, its four decisions as written. All five
steps are done (2026-12-01).

ADR 0076's step 8 is ADR 0064's open work. Its *type* half is done: a
`<math>` that outlining settles as a point or a tuple is a math to an
author (extends, diagnostics, `$m.value`, conversions). This plan is the
*storage* half: `settled_type` stops turning `<math>(1,2)</math>` into a
`<point>` and `<math>(1,2,3)</math>` into the internal `<tuple>`, and a
written tuple is a `<math>` in the build too.

## What breaks today if `settled_type` returns a math

Measured 2026-11-30 by making `settled_type` return `Math` and running the
suite: 22 tests fail, in five groups.

| Group | Tests | Cause |
|---|---|---|
| A. A reference gives one cell where entries are wanted | `iterates::sir_*`, every property test that loads `fixtures/sir.doenet` (`constants`, `live`, `writable`, `round_trip` censuses) | `<functionIterates initialValue="$initial">` reads the math's coordinates (`Source::coord`, `compile/stages/plan/iterates.rs:162-170`): `ArityMismatch` on `<tuple>`'s `coords` |
| B. A point or a shape reads a math's coordinates | `spec/polygon`, `spec/polyline`, `extend::a_reference_into_a_later_math_reads_its_planned_type`, `plan_order::collects_and_maths_plan_in_any_order`, `principles::references_2_2_*` | `x="$m.x"`, `<point extend="$m"/>`, `2$m - 3$P` in a point's text, `vertices="… $P+2$m"`: each reads the point the math is |
| C. Tests that pin the representation | `iterates::tuple_math_and_clamp_number` (`component_type == Tuple`, `$t.n`, `$t.x3`), `outputs::what_a_renderer_reads_is_an_output` (`tu.n`), `extend::a_container_copys_clones_exist_before_planning` (`g2.m.y`), `diagnostics::a_maths_type_is_settled_from_its_text` | They read the point's or tuple's props |
| D. A math in a graph is dragged | `principles::diagnostics_2_1_*` (`move_point` on `<math name="P">(1,2)</math>`) | Only a point can be dragged |
| E. This session's type half | `principles::adr_0024_*` | Built on the point representation (`$m.value` as the point's coordinates) |

## The design

### 1. Entries in cells, the math's value over them (ADR 0064 §1)

A written tuple keeps **one cell per entry**, as a point's coordinates are
kept (ADR 0064 §1: "keeps its entries in cells of their own … but it is a
`<math>`"). Its `expr` is a tuple **over those cells**, and its `value`
follows it. Not one handle cell: ADR 0041 rejected keeping a written list
inside a handle because "a handle has no cells to request", and the
engine's inverses confirm it. A `<math>`'s handle is a `Const`, which a
request cannot write (`tick/invert.rs:174-193`). Two `Entry` inverses into
one handle would overwrite each other (`invert.rs:443-472` and
`:179-193`).

This is how a `<matrix>` is already held: an `Instantiate` over its
entries' cells, with `Post::Matrix`, whose inverse writes each changed
entry to its leaf cell (`invert.rs:359-410`, `Engine::template_entry_cells`,
`sym/engine.rs:363-372`). A tuple is the same with a tuple's template:

- `entries`: a static sequence (ADR 0041 decision 2, "a fact of the
  source"), one cell per written entry, declared on `<math>` as a named
  sequence (ADR 0086). Each cell is what the entry's text plans to: a
  lowered number chain where it is numeric (a drag writes its given
  leaves), a math cell where it is symbolic (`(x, 1)`).
- `expr`: `Instantiate` of the written tuple, its leaves those cells.
  Its inverse is the matrix arm generalized to a tuple (a `Post::Tuple`, or
  the arm keyed on the template's shape). So a `<mathInput
  bindValueTo="$m"/>` that types `(3, 4)` writes both entries.
- `value`: what a math's `value` is (`Evaluate(expr)`). It has to be
  checked first what `Engine::evaluate` gives for a tuple (`sym/engine.rs:830`,
  undetermined). If it is no tuple, `value` of a math with entries is
  `expr` itself, as a symbolic math's is.

A symbolic tuple (`(x, 1)`) takes the same layout. Today it is one handle,
because a point's coordinates must be numbers (ADR 0064 step 1). With
entries it needs no special case, and `$m[1]` is `x` as an alias.

### 2. An index and a name are an entry, an alias where the layout is static

`$m[k]` of a math with entries binds entry `k` as an alias (ADR 0041
decision 3: "binding follows the layout"), not as an `Entry` projection
inside the handle. That projection stays for a math whose entries only
the run knows (a `<mathInput>`'s, a symbolic result). A literal index past
them is already a load error (ADR 0076 step 7, `cells-no-entry`).

`$m.x`, `$m.y`, `$m.z` and `$m.x1`… name entries 1, 2, 3, `k`, as the
current core's aliases of `vector` do (`mathVectorMatrixStateVariables.ts:267-286`;
the JS core has them). So group C's `$m.x` reads keep working, and
`written_prop` (ADR 0076 step 8, type half) is dropped.

### 3. Where a point is wanted, a math with two entries gives its entries

A point's coordinates from a reference to a math (`coords="$m"`,
`<point>$m</point>`, `<point extend="$m"/>`, the iterates' initial value,
a vertex) are its entries 1 and 2, which is REFERENCES-2.2's math → point
conversion. `Source::coord(p, j)` resolves to entry `j + 1` where the
referent is a math with entries. That is three places that must agree:
the type pass's `arity` (`compile/stages/seal/types.rs:445`), the build's
`resolve` (`build/expand/resolve.rs:29`) and the template graph's
(`compile/graph/mod.rs:1328`). A math with another count gives the
missing value there, with `doenet-i0053` ("not a pair"). A math whose
entries only the run knows is read through `Evaluate(Entry(m, j))`, as
`over_value::point_item` already reads one (`components/values/over_value.rs:146-160`).

### 4. A math in a graph is a label at its anchor (ADR 0047)

Decided here, for review: a `<math>` in a `<graph>` is drawn as its LaTeX
at its anchor, as every value is (ADR 0047) and as the current JS core
draws one (`doenetml-legacy/src/Viewer/renderers/math.tsx:79-151`). It is not a
draggable point. Today's draggable point is a side effect of
`settled_type`. Group D's math row moves to dragging the anchor, or to a
`<point>` of the math.

## Steps

Each step leaves the suite passing. Steps 1 and 2 add the representation
without changing what any document is. Steps 3 and 4 move the
`<tuple>` and then the `<point>` cases onto it. Step 5 removes the old
representation.

1. **A math with entries, unused.** Declare `entries` on `<math>` (a
   static named sequence, its count from the written text: move
   `written_entries` from `compile/read/refs.rs` into the definition's
   static count). The planner, given `ParsedMath::Entries` for a type that
   stays `Math`, wires the entries, `expr` as `Instantiate` over them and
   `value` (after the `Evaluate` check). Add the tuple inverse beside the
   matrix's. Unit and property tests on a math made this way, through a
   test-only switch in `settled_type`. The perf census stays unchanged:
   nothing settles this way yet.
   **Done** (2026-11-30). `<math>` declares a named sequence `entries`,
   empty for any other math. A math written as a tuple plans each entry
   as itself where it is a literal or a reference (a given number a
   request writes, an alias), else as `Flow::MathEntry`, which the type
   pass types like a math's `expr` (a math cell where symbolic, else a
   number) and the build and the template graph lower or hold as a
   handle. Its `expr` is `SymKind::Tuple` over the entries' ports
   (`ElemWiring::sequence_ports`), which builds the tuple from numbers and
   handles alike, told which is which when it is bound (`kinds`, as a
   join is). Its inverse writes each entry that a desired tuple of as
   many entries changes, a number to a numeric entry and a handle to a
   symbolic one; a symbolic entry of constant text is no state, as a
   `<math>x</math>` is not. `value` stays `Evaluate(expr)`, which is NaN
   for a tuple, as it is for a symbolic math today. The switch is
   `cells_core::testing::math_with_entries`, and `$m[k]` still reads the
   entry in the handle. `lists_entries` tells a list of entries from a
   type with only a named sequence (in `handle_sel`, a list over a
   math's value and variant counting). Tests: `tests/math_entries.rs`,
   each document checked against the reference oracle, the template
   graph and a round trip of every request. Left for step 2: the static
   count a reference among a list's children reads (`written_entries`
   stays in `compile/read/refs.rs`).
2. **Entries are read as entries.** Bind `$m[k]` and `$m.x`/`.y`/`.z`/`.xk`
   of a math with entries to the entry cell. Resolve `Source::coord` on
   one (section 3) in the type pass, the build and the graph together, with
   `doenet-i0053` for a count that is not 2. Add REFERENCES-2.2's math → point and
   math → vector to `Conversion::built_prop` (read `entries`). Still
   behind the switch; the coverage tests (`template_graph`, `live`) prove
   the build and the graph agree.
   **Done** (2026-11-30). `$m[k]` and `$m.x`, `.y`, `.z`, `.xk` of a math
   holding its entries are an entry step on `entries` (as `$s.means[2]`),
   so a literal binds the entry's cell and a request writes it
   (`held_entries`, `held_entry` in `compile/read/refs.rs`; a literal
   past them is `cells-no-entry`). A container copy's math holds its
   original's. A reference read at coordinates (`Sel::Coord`: a point's
   `coords`, `<point>$m</point>`, a vertex, an iterate's initial value)
   is made, once every element is planned, a reference to `entries` where
   the math holds as many as are read, else the missing value with
   `doenet-i0053` (`compile/stages/plan/entries.rs`), so the type pass,
   the build and the template graph needed no change. REFERENCES-2.2's math to
   point and vector over an extend read `entries` (`Conversion::built_prop`),
   `doenet-i0053` and nothing extended where the math holds no pair, and a
   math still settled as a point falls back to the point it is. A
   type holds entries only if it declares `entries` (not an `<interval>`
   written `(1, 2)`). A math among a list's children is one entry, the
   whole tuple, as a `<mathInput>` holding one is: no list reads a
   math's entries, so the static count the first draft named is not
   needed.
   Measured with the switch on for every document: 8 of the 22 failures
   remain. The SIR fixture loads, and every property test that loads it
   passes. Left: vector arithmetic in a point's text and vertices (step
   4), the drag of a math as a point (decision 2, step 4), and tests
   that read a point's or a tuple's props (`$tu.n`, `x3`, `g2.m.y`
   through the document API, the settled type in a diagnostic, the
   reference child of `$m.value`). Found: `$s.value` of a symbolic math
   shows `NaN` where its `expr` shows the expression, today as well;
   a tuple math is the same, which step 4 decides with the reference
   child's test.
3. **A tuple of three or more entries is a math.** `settled_type` stops
   returning `Tuple`. The internal `<tuple>` stays for `<functionIterates>`'s
   own iterates. `plan_initial_value` (`iterates.rs:162`) reads the
   math's entries. Fix group A (SIR) and group C's tuple tests (`$t.x3`
   → `$t[3]` or `$t.x3` by name). Update the bridge (`tuple` contract →
   `math`), `bridge.test.ts:1105`, `interactive.test.ts:183,260`,
   `cells-viewer` (`interactive.test.tsx:111`, `TupleView`), and the
   parity harness's `math` readers (`numDimensions`, `vector`, `x`…), then
   regenerate the parity gap list. Paste the SIR bench rows in the PR
   (performance harness, `src/test/perf/`).
   **Done** (2026-11-30). `settled_type` keeps a tuple of three or more
   entries a math, which `holds_entries` says holds them; the switch now
   covers pairs only. The SIR fixture loads with its initial value a math,
   read at three coordinates by its iterates. A `$ref` child naming a
   prop that stands for an expression (a math's `value`) shows the
   expression where it holds one, as math text reads it: `<p>$s.value</p>`
   of `<math>x+1</math>` showed `NaN`, and of a tuple math now shows the
   tuple (the build's `place` and the template graph's alike). Tests:
   `diagnostics::a_maths_type_is_settled_from_its_text`,
   `iterates::tuple_math_and_clamp_number` (by `$t[1]`, `$t.x3`,
   `$t.numDimensions`) and `outputs` (a tuple math's `expr`, `value` and
   `entries`); the bridge's (`props("math")`, the same LaTeX) and the
   interactive reads of the worker and the cells viewer drop
   `tuple.x3`/`tuple.x8`. The perf census and cost snapshots did not
   change. Not run here: the prototype's tests and the parity sweep,
   which need the worker's optimized wasm build (`wasm-opt` cannot be
   downloaded in this environment); the bridge's tests ran against a
   `--no-opt` build.
4. **A pair is a math.** `settled_type` returns `Math` always. Fix
   group B (vector arithmetic, point extends, a polygon's vertices), group
   D (section 4, the drawing change) and group E. The bridge stops sending
   such a math as a `point`; the prototype draws it with `ValueInGraph`,
   so no renderer change is needed. Update `line.test.ts:764` and
   `linesegment.test.ts:362` expectations in the parity harness if they
   move.
   **Done** (2026-12-01). `settled_type` returns a math for every
   `<math>`, and `holds_entries` holds every tuple of two entries or more;
   the test switch is gone. A point written as vector arithmetic reads a
   math holding a pair by its entries (`plan_entry` in
   `compile/read/vector_math.rs`), so `2$m - 3$P` and a polygon's
   `$P+2$m` keep their values and drags. Tests: the settled-type
   diagnostic test (every math a math, `$a.x` its entry), a container
   copy's `$g2.m.y` by a reference, and DIAGNOSTICS-2.1's math row compared
   through a math input bound to it, as a math in a graph is a label
   (decision 2). The bridge's and the cells viewer's tests pass against a
   `--no-opt` build.
5. **The old representation goes.** Remove `Settle::FromMathText`'s
   type change (keep what it records: the parsed text),
   `ParsedMath::Entries` for a point, `TypeDecl::Presents(Math)` for
   `Tuple`/`MathValue` where it no longer applies, `written_prop`, the
   settled-math branches in `compile/stages/outline/copies.rs` (ADR 0076
   step 8, type half), and the `Tuple`-of-a-math references in the docs.
   Mark ADR 0064 §1-§2 and ADR 0076 step 8 done.
   **Done** (2026-12-01). A `<math>` plans only as a math: one cell, or
   its entries (`math::plan`); the point and tuple branches, the point
   and tuple `wiring_of` outside their own modules, `written_prop` and
   the settled-math branches of `plan_extend` are gone, and an extend
   decides from the referent's own type alone (`extend_as`), with
   `doenet-i0053` where a math held as a point's coordinates is not a
   pair. `Settle::FromMathText` stays: it records the parsed text, and an
   `<interval>` and a `<subsetOfReals>` still settle by it. The internal
   `Tuple` stays, with its `Presents(Math)`, as a `<functionIterates>`
   iterate, which no renderer shows; the viewer's `tuple` contract is
   left for a later cleanup.

## Decisions to confirm

1. **Entries in cells, not one writable handle** (section 1). This
   follows ADR 0064 §1 and ADR 0041's rejected option. The alternative, a
   handle written by `Entry` inverses, needs a merge of several writes to
   one handle and leaves no cell for a drag.
2. **A math in a graph is a label, not a point** (section 4). This
   changes what authors see: `<graph><math>(1,2)</math></graph>` stops
   being draggable. It matches ADR 0047 and the current JS core.
3. **`$m.x` stays** as entry 1's name (section 2), as in the JS core,
   though ADR 0064's Consequences said "a math holding a tuple has no x".
   ADR 0064 should be amended.
4. **Symbolic tuples take the same layout** (`(x, 1)` gets entries).
   Simpler, but every symbolic tuple gains cells and an `Instantiate`,
   which the perf census will show.

## Risks

- `Evaluate` of a tuple handle is undetermined (section 1); step 1 starts
  by finding out.
- The inverse of the tuple's `Instantiate` has to combine with point
  groups (ADR 0006): a drag of a point whose coordinates are a math's two
  entries is one request per coordinate, on different cells. That is the
  case the matrix arm already handles per entry, but a test must show
  both coordinates land.
- Other sessions are changing math reading (ADR 0083) and inlining
  evaluations (ADR 0088) in the same files (`compile/read/maths.rs`,
  `components/values/math.rs`). Merge often, and land steps 1-2 before
  touching `settled_type`.
- The perf census snapshots change at steps 3 and 4 on purpose: update
  them deliberately, with before and after bench rows.
