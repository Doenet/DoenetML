# A value of several cells inside math is a tuple or a list

Status: proposed 2026-11-26. The user's decisions of sweep 4 on a
reference inside math that names several cells. Follows ADR 0005 (a
`<math>` lowers when its leaves are numeric), ADR 0043 (an operator is
numeric or symbolic by its operands' types), ADR 0041 (every list is a
sequence) and ADR 0083 (math text is read as the current core reads it).

## Context

A reference inside math text (`$P` in `<math>$P + x</math>`) is a leaf
of the expression: one cell, a number or the handle of an expression.
One that named several cells was refused at load, "a reference inside
math must name one cell": a point (`<math>$P</math>`, `<boolean>$P =
(1,2)</boolean>`), a vector, a list (`$numberList`, `$mathList`,
`$pointList`), a sequence, a `<math>` that is a tuple. The current core
reads each as one value of the expression: a point adapts to its
coordinates, a tuple (`(1, 2)`); a list to the list of its entries
(`1, 2.5, 3`), shown in parentheses where it is an operand (`(x, y +
1) + 1`); a list of one entry to that entry (`2 $one` is `2 * 7`); an
empty list to the blank (`＿ + 1`). Ten parity tests met the refusal.

## Decision

1. **A reference inside symbolic math that names several cells is one
   value of the expression: a tuple of a point's or a vector's
   coordinates, a list of a list's entries.** How its cells sit is the
   reference's *leaf shape* (`LeafShape`), which the type pass settles
   from what the reference names (`Types::shaped_leaf`), so its arity is
   settled after the type pass, where every referent's type and list
   length is: a point's or a vector's coordinates (`PropSel::Parts`) or
   an entry of a list that is several cells (`$pl[2]`) are a tuple, of a
   tuple-valued type's entries only (its constant count, not its spare
   cells); a list's entries (`PropAt::List`, `PropAt::Sequence`) a list
   of entries, each a tuple when the list's entries are several cells (a
   point list's). A list whose length only a build knows (a copy of a
   list) has its shape all the same, and the build settles its count.
   The checks record each shaped leaf in `Plans::leaf_shapes`; where the
   build binds the leaves (`Builder::bind_leaves`) and where the
   template graph does (`Stamp::bind_leaves`, with the shape and count
   per leaf in `TemplateOp::shaped`, which the signature reads), the
   leaf is the tuple or the list of the cells (`LeafShape::tree`). A
   list of one entry is that entry, and a reference that names nothing
   or a list of none is the missing value, the blank.
2. **Such a leaf makes the math symbolic**, as a value with entries
   written in the text does (ADR 0041, decision 8): the type pass types
   the math's `expr` math, its value evaluates it (NaN for a tuple or a
   list, as for any value with entries), and no request writes through
   it (ADR 0008). A list whose length only a build knows makes it
   symbolic even when the build finds one entry.
3. **Numeric math still refuses it.** Text that only lowers (a
   `<number>`'s, a point's coordinate, a numeric attribute: `Flow::Math`)
   has no tuple: `<number>$P + 1</number>` and `<point>($P, 1)</point>`
   are refused as before. A text list inside math stays refused ("a text
   value inside math"): the current core parses each text as math, which
   is reading text as math in a tick.
4. **A call over numbers is a number** (the user's decision): ADR 0043's
   rule that `<math>$n + 1</math>` over numbers is a number extends to a
   call of a function numeric lowering knows (ADR 0083's `Func`):
   `<math>sin($n)</math>` lowers, as `<number>sin($n)</number>` does,
   where ADR 0083 kept the call as written (`sin(1)`). A constant call
   (`sin(1)`, `sqrt(2)`) stays as written, as constant text that is no
   number as written does, and a call over a symbol is symbolic. ADR
   0043's Migration records it.

## Considered options

- **Spelling the cells into the math's text when compiled** (`$P` as
  `(cellN<a>, cellN<b>)`). Rejected: the cells a reference names are
  known only once the type pass has followed it, and a copy's only when
  built; the text is parsed before both.
- **A symbolic instruction that makes the tuple or the list from its
  cells**, read as one math leaf. Rejected: an instruction more per
  reference, where the template already instantiates its leaves; the
  shape is a fact of the compile, not of the tick.
- **Comparing two points in a condition (`$P = $Q`)**. Not done: a
  condition decides at planning, before the type pass, that two lone
  references compare as numbers, and its numeric operands are numeric
  math. It stays refused; a side written with entries (`$P = (1,2)`)
  compares in the engine, and now reads the point as a tuple.

## Consequences

- `<math>$P</math>` shows `(1, 2)` and follows the point; `$nl + 1`
  shows `(1, 2.5, 3) + 1`; `<boolean>$P = (1,2)</boolean>` compares the
  coordinates.
- A math over a point or a list costs an `Instantiate` and an
  `Evaluate`, where it was refused.
- `tests/principles.rs` (DIAG-1) now compares a point in a condition
  where it checked the refusal; `tests/template_graph.rs` loads a
  collected point inside symbolic math.

## Migration

Done 2026-11-26. Tested by `tests/math_multi_cell.rs` and
`tests/principles.rs`.
