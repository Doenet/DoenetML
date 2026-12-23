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
2. **No operator makes one by accident.** Arithmetic keeps a NaN
   operand's payload on most hardware, so `a + 1` would read as `a`. The
   program clears it from every scalar operator's value but those of
   (1), and from every vector operator's (`Op::eval`, `eval_vec`): a
   value computed from a symbolic number is the plain NaN.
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
   has them.
5. **`differs`** tells two symbolic numbers apart by their handles, so a
   coordinate that changes from `a` to `b` propagates.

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
