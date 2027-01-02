# A coordinate that is no number is a symbolic number

Status: accepted 2026-12-23 (#3441). Builds on ADR 0046 (the missing
value, a NaN with a payload of its own) and ADR 0005 (a numeric math is
no math cell).

## Context

A point's, a vector's, a circle's center and a shape's vertices hold
their coordinates in number cells. A coordinate written as math that is no
number, `(a, 2)`, or read from a math that holds one (`($x, 2)`, the input
holding `q`), was NaN from the load on, so `$P`, `$P.x`, `$c.center`,
`$l.points[1]`, `$pg.vertices[2]` and `$s.endpoints[1]` showed `NaN`
where the current core shows the math (`(a, 2)`, `a`, `(q, 2)`). The
renderer draws such a coordinate as `null` on both cores, which agrees.

A coordinate stays a number cell: a drag, a constraint, an area and
every operator over it compute with numbers, and the cost of making
every coordinate math is a cell and an engine call per coordinate in
every document.

## Decision

1. **A symbolic number.** A number cell may hold a NaN whose payload is
   the handle of the math it stands for (`program::symbolic`, tag
   `0x7ffa` in the high bits, the handle in the low 32). To everything
   that computes it is a NaN. A moved cell keeps its bits, so an alias,
   a `Copy`, a `Shown`, a `BlankTo` and a `ZeroTo` pass it on.
2. **No operator makes one by accident: no arithmetic result carries a
   payload.** Arithmetic may keep a NaN operand's payload (x86 does) or
   give any payload (wasm32 may), so `a + 1` could read as `a`. Nothing
   relies on what the hardware does: the program clears every value an
   operator computes, forward and inverse, to the plain NaN where it is a
   symbolic number. That is every scalar operator's value and inverse but
   those of (1) (`Op::eval`, `Op::invert`), every vector operator's
   values but an input it passes on as it is (`VecOp::passes`, a
   vector's tail) and its requests (`eval_vec`, the tick's vector
   inversion), and
   every symbolic instruction's values but the coordinate's
   (`step_sym`). `cells-wasm/tests/symbolic_number.rs` checks it on
   x86 and on wasm32 in CI: every scalar operator with a symbolic input
   in each place, and a document's operators of each kind.
3. **Made only for a coordinate.** The compile records the
   expressions written as coordinates (`Plans::coord_exprs`,
   `plan_coord`); the build makes a symbolic constant only of those. A
   coordinate that reads a math reads it through `SymKind::Coordinate`,
   `Evaluate` that keeps a math that gives no number as its symbolic
   number; of a value whose number is its expression evaluated (a math
   input's `value`), it reads the expression, and of a numeric math,
   which holds none, the number. A `<number>` of the same math is NaN, as
   in the current core.
4. **Shown as its math.** The view, the document's text and the core
   API's `readProperties` (`symbolic_text`) show a symbolic number as the
   math it stands for, rounded by the value's display settings where it
   has them. A math that reads one (`<math>$w.x</math>`, a cell leaf
   the engine fills) takes that math. A `<number>` written with one,
   `<number>$P.x</number>`, and a reference to such a number show NaN,
   as the current core evaluates it; only what a reference makes of the
   coordinate itself (`$P.x`) shows the math
   (`Document::number_shown_math`, `tests/symbolic_math.rs`).
5. **Arithmetic on coordinates makes math (phase 2).** Where the
   current core computes a coordinate from coordinates as math, the
   program does too, in a cold path beside the numbers: a pair's ends
   (`VecOp::Pair`: a vector's head, its tail plus its displacement), and
   a difference of coordinates (`Op::SubCoord`: a vector's or a ray's
   displacement from its two ends), a mean of points (`VecOp::Centroid`:
   a segment's midpoint, a polygon's center), a length
   (`sqrt((x2 - x1)^2 + (y2 - y1)^2)`: a segment's, by
   `VecOp::SegmentMeasures`; a vector's magnitude in the plane and a
   circle's radius from its center to a point, by
   `VecOp::CircleCenterPoint`; a vector's of any other count of
   coordinates, by `VecOp::Magnitude`), and a circle's diameter, circumference and
   area (`Op::MulCoord`), where an
   input is a symbolic number are made by the engine,
   `math_expressions::simplify`d as the current core's `.simplify()`,
   and stored, a new symbolic number of a new expression, never an
   input's bits. The engine keeps one handle per distinct expression,
   so repeated values reuse theirs: a long run of changes over the same
   values doesn't grow it, and each new value is one expression, reclaimed
   once nothing holds it (ADR 0142, `tests/symbolic_growth.rs`). Arithmetic a `<number>` computes
   stays NaN, as the current core's `<number>` of a math is. A
   reference to a number prop shown as math (`$s.length`) shows its math
   (`NumberAsMath { symbolic: true }`).
   A pair run backward (a drag of a vector) leaves a symbolic coordinate
   as it is: a symbolic number asked for counts as not asked, and an
   input left as it is doesn't block the others' writes, so a vector
   `(1,2,a)` dragged by two coordinates keeps its third (INTERACTION-1.6).
6. **`differs`** tells two symbolic numbers apart by their handles, so a
   coordinate that changes from `a` to `b` propagates.
7. **Saved state.** A JSON number cannot hold a NaN's payload, and a
   handle means nothing after a reload. A symbolic number in a touched
   cell is saved as the math it stands for, under its own kind `"s"`
   (its text, or its tree where text can't say it, as a math is saved),
   and restored as a symbolic number of that math. State another
   release saved is refused anyway, so the new kind breaks no old state.
   A coordinate never touched comes back from its default.

## Consequences

- Echoes of a coordinate show its math with no new cell; a coordinate
  written `a` costs a constant math cell, the handle.
- What is computed from a symbolic coordinate (a vector's displacement,
  a segment's length, slope and midpoint) is still NaN. Giving those
  their math is operator by operator: a scalar operator's math form over
  symbolic inputs, and a vector operator's (`SegmentMeasures`).
- A `<number>` written as a reference to a coordinate that is no number
  (`<number>$P.x</number>`) shows the math, where the current core shows
  `NaN`.

## Amendment (2026-12-24): a lowered math takes a symbolic entry

Stream 4, at the orchestrator's call; stream 18, which owns this ADR, told
before the push. Decision 3 widens past coordinates. A math the build
lowers to a number (ADR 0005) dropped an entry that is no number:
`<math name="a">1</math><mathInput>$a</mathInput>`, typed `x`, kept `1`,
where the current core gives `x [x]`. A list of such maths bound to a list
input (`<list>$a $b</list>`, typed `x, y`) dropped it too.

1. **A lowered math's own value takes a symbolic number.** A math input
   bound to a `<math>` that writes one number and nothing else (no
   reference, `extend` or `copy`; `PlanCtx::ref_content_one_number(p,
   true)`) reads it through `NumberAsMath { writes: true, symbolic: true }`,
   as a coordinate is read. So does a math list's entry naming one, in
   the list itself and in a list input's entries. An entry that is no
   number lands as a symbolic number of its math, and a number lands as a
   number, as before.
2. **A number leaf's write, kept only on a math.** A template's leaf that
   reads a number cell, given an expression that is no number, writes it
   as a symbolic number when the cell is essential
   (`Inversion::symbolic_leaves`). The document keeps that write only
   where the cell is a math's value (`math_value_cells`), so a `<number>`
   still refuses the entry.
3. **Two symbolic writes differ.** The document writes a value that
   `differs` (decision 6) from the old one, so `z` typed over `x` lands.
   Before, any two NaNs counted as the same write.
4. **A list of points read whole** (`$c.throughPoints`, `$g.vertices`)
   shows a symbolic coordinate as its math, as each point does.

Everything that computes from such a math still sees NaN, as decision 2
asks: `<number>$a</number>` is NaN, as in the current core. A math that
computes from it (`<math>$a+1</math>`, lowered) shows NaN where the current
core shows `x + 1`; that waits on decision 5's arithmetic, operator by
operator. The cells are roots of reclamation like every other cell (ADR
0142), and a touched one saves as kind `"s"` (decision 7).
`tests/symbolic_entry.rs` pins the single input, the list and the point
lists.

## Amendment (2026-12-24): a point that is one math, whole (#4070)

A vertex, an endpoint, a through point or a center written as a symbol
(`through="A B"`, `center="A"`) is no pair, and the spec keeps its math:
`$l.points[1]` is `A`, not `(A, ＿)`, with no diagnostic. Its x cell holds the
symbolic number of `A`, as decision 1 has it, and its y cell holds `WHOLE`, a
second payload beside the missing one (ADR 0046): `is_missing` answers true
for it, so whatever computes, draws or tests a coordinate sees a blank, and
only what shows the point as math asks `is_whole(x, y)` and shows x's math
alone (`rendered_text`, `point_latex`, `coords`, a tuple made of the pair, a
template that reads both). A point whose x is no symbolic number is never
whole, so a write to either coordinate makes it an ordinary point again.

A number written where a point goes stays an error (`vertices="(1,2) 3"`),
and its point is blank. `cells-point-not-numerical` is gone.
`tests/whole_math_point.rs` pins it.

## Amendment (2026-12-24): a lowered math read as math keeps its written form

A math lowered to a number, read as math by a list or a math input, showed
its number: `<list type="math">$m</list>` with `m` written `2/4` gave `0.5`,
and `<mathInput>$a+1</mathInput>` gave `4`. The spec has it as written
(math.content, VALUES-1.1, mathInput.child-formula).

1. **`NumberAsWritten { symbolic }`** (value, written, expression) takes
   the place of `NumberAsMath` there (`PlanCtx::lowered_math`). It shows
   the first of the last two that is math while that evaluates to the
   value, else the value, so `7` typed over `2/4` shows `7`. The request
   reaches its source along one path, the value (`reads_fallback`).
2. **A request** that is a number runs back through the chain's scalar
   inverses, as before. Math that is no number runs back through the
   formula's template: `y` typed in `<mathInput>$a+1</mathInput>` asks `a`
   for `y - 1`. As in "a lowered math takes a symbolic entry", point 2,
   only a math keeps it, and a `<number>` refuses it.

`tests/written_form.rs` pins these.
3. **Math that reads such a math holds it as written too**: `<math>$q+x</math>`
   with `q` written `$n^2` is `2^2 + x`, and so are `<math>$q</math>`,
   `$q.value`, a `<sum>`'s operands and an extend's copy
   (`Builder::lowered_form`, the template graph's of the same name). What
   computes with it reads its number, as before. `isNumber` reads the text
   (VALUES-2.9).
4. **The text is bounded** (`MAX_WRITTEN_DEPTH`, `MAX_WRITTEN_NODES`): each
   math that reads another adds a level, and one that reads it twice
   doubles it, so a chain of a thousand overflowed the stack where its
   numbers cost nothing. Past the bound the operator gives the number,
   the same value.
5. **Not yet**: an entry of a tuple (`($q, 1)`) is still its number (#3163).

## Amendment (2026-12-25): a math that holds a blank (#4478)

A coordinate computed from an empty input, `(1, $mi + 2)`, is the math
`＿ + 2`: a math holds a blank as a part (VALUES-2.3). Its symbolic number
has a bit more set, so what computes with it (`is_blank_number`) gives a
blank, where a symbol gives the plain NaN: `<number>$P.y</number>` is `＿`.
A coordinate that is the blank alone stays the missing value. The two
points of a tail and a displacement (`VecOp::Pair`) are blank coordinate by
coordinate, and a text or a list written with a symbolic coordinate holds
its math.

## Amendment (2026-12-25): a line through symbolic points

A line through `(a,b)` and `(c,d)` showed a blank equation and `NaN`. As on
the current core, it has its equation, slope, intercepts and coefficients
as math (`SymKind::LineMath`, `Engine::line_math`), simplified, each
number's math planned only where the document names it. A slope or a
direction puts the second point by a symbolic first one as math too
(`symbolic_polar`). A line whose slope is a symbol is blank: the current
core's has blanks in its equation, and what an equation with symbols means
is open (#4066). `tests/line.rs` pins it.

## Amendment (2026-12-25): arithmetic a coordinate is written with

`<point>($P.x+1, 3)</point>` with `P` at `(a, 2)` was `(＿, 3)`: the build
took the coordinate for a number, since `$P.x` is a number cell. It is now
read as one that names a math is (`Plans::coord_maths`): its number, or its
math where that is none. Which references may hold a symbolic number is told
from how their cells are planned (`Plans::symbol_from`), followed through
what passes one on or computes with one (an alias, a copy, a constraint, a
segment's midpoint), so a coordinate of numbers alone costs what it did.
