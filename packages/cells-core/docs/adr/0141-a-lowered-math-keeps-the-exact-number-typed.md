# A lowered math keeps the exact number typed

Status: accepted 2026-12-23 (#4371, #4353), the orchestrator's call; stream 18, which owns ADR 0139, to confirm. Extends ADR 0139 (a symbolic
number). Amends ADR 0005 (a numeric math is lowered to operators).

## Context

INTERACTION-1.3 asks that an entry run back through a formula keep the
kind of number typed. Typing `5` into an input bound to
`<math simplify>2$a</math>`, with `a` a `<math>1</math>`, gives `a` the
value `\frac{5}{2}`, and the input `5`. Typing `1/3` gives `\frac{1}{6}`
and `\frac{1}{3}`. Typing `2.5` gives the decimals `1.25` and `2.5`.

Here both maths are numeric, so ADR 0005 lowers them to number cells and
operators (`2$a` is `Mul`). A number cell holds `2.5`, never `5/2`, so the
entry lands as a decimal. And `1/3` is no number to the bridge, so it is
dropped. That second part is the bridge's, and row 173 fixes it.

ADR 0139 gives a number cell a second form: a NaN whose payload is a math
handle. To everything that computes, that is a NaN. That works for a
coordinate that is no number (`a`), whose number is NaN in the current core
too. It doesn't work here: `a` holding `5/2` must still be `2.5` to
everything that computes (`2$a` is `5`, `<number>$a</number>` is `2.5`, a
point at `($a, 0)` is drawn at 2.5).

## Decision

1. **The number stays a number; the exact form sits beside it.** A
   lowered math's number cell keeps its value as a finite `f64`. The
   program keeps, beside the cells, a sparse map from a cell to an exact
   math, its handle (`Program::exact`, a map from a cell to a handle,
   empty unless a reader types an exact number). The exact form holds
   only while the cell's number is what the math evaluates to: a cell
   whose value changes by any other way loses it (checked where the
   value is written, not where it is read).
2. **Made only by an entry.** A math input bound to a lowered math has
   the lowered value as math for its expression, as a coordinate's is
   (ADR 0139, #3441, `NumberAsMath { symbolic }`). An entry that is an
   exact number (an integer, a fraction, a radical: no decimal point)
   is requested as that math. Run back through scalar operators, a
   request that carries an exact form is inverted in the engine (`Mul`
   by a constant `k`: `simplify(d / k)`; `Add`: `simplify(d - k)`; the
   operators of `scalar_ops!` with an exact inverse). It lands as the
   number the result evaluates to, and the result itself goes into the
   map. A decimal entry, or one through an operator with no exact
   inverse, lands as a number with no exact form, as today.
3. **Carried forward on a cold path.** A lowered operator whose input
   has an exact form computes its output's exact form in the engine
   (`simplify` of the operator over the inputs' exact forms or numbers),
   beside the number it computes as always. Only scalar arithmetic does:
   `Add`, `Sub`, `Mul`, `Div`, `Negate`, `Pow` by an integer. Any other
   operator drops it. The check is one test of the map's emptiness per
   tick, so a document where no one types an exact number pays nothing:
   no cells, no instructions, no engine calls (perf counts unchanged).
4. **Shown as its math.** Where a lowered math's number is shown (its
   text and LaTeX, a math input's box), the view shows the exact form if
   the cell has one, through ADR 0139's `symbolic_text` path. A
   `<number>` shows its number, as on the current core, where a number of
   a math is its decimal.
5. **Saved.** A touched cell with an exact form is saved with it, as
   ADR 0139 saves a symbolic number under kind `"s"`: its number and its
   math. It is restored to both.
6. **Not a symbolic number.** The map's handles are never a cell's value,
   so ADR 0139's rule stands: no arithmetic result carries a payload, and
   a symbolic number is still NaN to what computes.

7. **As typed, where it lands on a math** (amended 2026-12-25). A math
   shows what is entered as it was entered (math.content), so the map keeps
   two maths beside a number: the one typed (`1+1`, `2/4`) and its
   simplified number. The state of a `<math>` or of its tuple's entry shows
   the first, and gives it to a math that reads it. Arithmetic (3), a
   point's coordinate and a `<number>` read the second. An entry that runs
   back through a formula lands simplified, as in (2). What is saved is the
   math typed; its number is made again on load.
   A point's own coordinate keeps the exact number entered in it, simplified
   (`2/4` is `1/2`). The coordinates of the shapes that write theirs elsewhere
   (a segment's endpoints, a vector's displacement, a curve's points) still
   land as decimals.

## Consequences

- The six #4371/#4353 cases need (2) through (4). A point's coordinate
  written as a product (`x="2$f"`), typed, is (2) through a coordinate.
  Dragged, it writes a decimal, since a drag's request carries no exact
  form.
- The map is cleared with the cells on a rebuild. A structural change
  keeps a surviving cell's entry, as it keeps its value.
- Open: whether an exact form survives a write of the same number by
  another way (a drag landing on 2.5). This decision drops it, since the
  number was written otherwise.

## Considered options

- Store the exact form as an ADR 0139 symbolic number in the cell itself.
  Rejected: the cell would be NaN to every operator and reader that
  computes with it. Making each of them evaluate a payload would put the
  engine in the hot path of every scalar operator.
- Stop lowering a math once a reader may type into it (a math cell, ADR
  0005's other branch). Rejected: the choice is made at build time from
  leaf kinds, and a math cell inverts only by template matching. `2$a`
  set to `5` is no match, and its readers would lose lowered arithmetic.

## Implementation (2026-12-23)

- The map is `Built::exact`. The inverse carries an exact number in
  `RequestEngine::exact`, beside the requested numbers, and reports what
  lands as `Inversion::exact`. The document keeps only those that land on a
  `<math>`'s value (`math_value_cells`), so a `<number>` stays decimal and
  so do its readers. After a recompute, `carry_exact` drops an entry whose
  number its cell no longer holds and computes the arithmetic's
  (`Engine::exact_arith`).
- An exact number is an integer or a fraction (`Engine::is_exact_number`).
  An entry that parses straight to a rational literal is a decimal typed
  (`2.5`, `Engine::is_decimal_literal`): it lands as a number, with no
  exact form.
- Only a math input bound to a `<math simplify>` of one number takes an
  entry as math this way (`NumberAsMath { writes, symbolic: false }`; no
  tuple, free symbol or input in its content,
  `PlanCtx::ref_content_one_number`). A math that
  isn't simplified shows its formula and writes through its leaves (row 77),
  as before.
- Saved as kind `"x"`, its number and its math, and restored to both.
  A quotient of two numbers is saved as its tree, as a
  rational number already is, so a reload saves either the same way.
- A rebuild makes a new `Built` and so drops the map. Keeping a surviving
  cell's entry is open.

## Amendment (2026-12-23): a math cell takes the exact number too

The scope grows past lowered maths. A coordinate written as a product
(`x="2$f"`, `f` a math input) and a `<math simplify>2$a</math>` with `a` a
math input (#4353) are math cells (an `Instantiate` template, ADR 0005's
other branch), not lowered numbers. The same exact carry applies:

- A template with a post (`simplify`, `expand`) inverts as a sum's or a
  product's one changeable term (`Engine::sum_term_values`; a product
  divides by the other factors, none zero or NaN). Its leaves aren't where
  they stand, so it never binds structurally, as a template written as is
  does.
- The value asked is simplified first, as the post shows it, so `1/3`
  solves to `1/6`, not `(1/3)/2`. A decimal typed (`2.5`) is asked as its
  number unless it comes from below already exact.
- What is asked exact from below goes on: a coordinate or an `Evaluate`
  whose output holds an exact number passes it to its expression, and a
  leaf of the template that solves to an exact number records it, as a
  lowered operator's input does.
- A math input bound to a `<math simplify>` that reads a math input stays
  a math cell's math input (`ref_content_one_number` is false), so it
  shows the fraction typed.

A drag still writes a decimal: its request carries no exact form.

## Amendment (2026-12-24): a written coordinate is exact (#2987)

The current core keeps a coordinate as the math it is written as,
simplified: a point at `(1/2, 2)` shows `\frac{1}{2}`, and what is worked
out from it by arithmetic (a line's slope, a vector's displacement) is
exact too. The map now also starts from what is written.

- A coordinate given as a number that is worked out from numbers with no
  decimal (`1/2`, `pi/2`) keeps its text on its given leaf
  (`Leaf::Given`'s second field), whether it stands in a tuple, or in `x`,
  `y`, `z` or `xs`. The build reads the text once, simplifies it and puts it
  in the map beside the number. `0.5` and `1.5/2` stay decimals.
- The map is in `SymState::exact`, so each step carries it as it runs
  (`Program::carry_exact`), a build's folded run included, rather than in a
  pass after the tick. With an empty map nothing is carried.
- Where a step makes math out of numbers (a template, a tuple, a list, a
  text of math), an exact input stands in it as its math, for that step
  alone (`SymKind::makes_math_of_numbers`).
- A `<number>` is a number alone: the map stops at its value
  (`SymState::decimal`), so `<math>$n</math>`, with `n` a `<number>` of a
  coordinate, is `0.5`.
- A circle's center and radius, a segment's midpoint and length, and a line
  segment's slope are decimals, as on the current core.
- A drag or any other write of a coordinate drops its exact number, and a
  saved coordinate comes back as it was saved.
- Not done: a line's `equation` of exact points still has decimal
  coefficients (`2.5 y`), where the current core has `\frac{5 y}{2}`.

## Amendment (2026-12-25): a coordinate read from a math is exact

`<point>$m</point>`, with `m` a math `(2e, 2)`, is at `5.44` and showed it,
where point.properties has the point's coordinates shown as a math is:
`(2 e, 2)`.

- `SymKind::Coordinate`, which reads a coordinate's number from its math,
  puts that math, simplified, in the map beside the number, where it is
  more than a decimal or an integer (`Engine::exact_of`). Any change of the
  math makes it again. The map then starts from a step too, so
  `Program::has_exact` asks for `carry_exact` after each such step, with an
  empty map as well.
- A written coordinate with a decimal in it (`1.5e`) keeps its text as `2e`
  does; one that comes to a decimal (`1.5/2`) has none.
- A `<number>` that aliases such a coordinate has a cell of its own, as one
  of a written coordinate does.
- An entry of a math written as a tuple that is a constant and more than a
  number, `(6/4, 2e)`, is a math cell of its own holding the math as written
  (`Flow::WrittenEntry`), which a drag through it writes. `$m[1]` shows
  `6/4`; a point of it simplifies, `3/2`. In a math that simplifies, it is
  its number with the exact one beside it.
- A coordinate written with a named constant, `2e`, is a number given, which
  a drag writes; it was a constant that took none.
- A circle's center is a decimal however it is given
  (`Flags::center_in_numbers`).
- Not done: what arithmetic makes of one that is no fraction is a decimal
  (the displacement of a vector to `(2e, 2)` from `(1,1)` is `4.44`, on the
  current core `2 e - 1`), and so is the head of a `<vector>$m</vector>`.
