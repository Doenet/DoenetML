# An operator is numeric or symbolic by its operands' types

Status: proposed 2026-11-23. Implemented for the one-input operators, the
operators over a list of operands and `<angle>`'s measure; see
Consequences for what is left. Extends ADR 0005 (a `<math>` lowers when
its leaves are numeric) from `<math>` to the operators, through ADR 0032's
type pass, with ADR 0011's one engine.

The current core's operators over math (`MathOperators.js`, the abstract
`MathBaseOperator` and `MathBaseOperatorOneInput`) compute over
expressions: `<abs>x</abs>` is `|x|`, `<sum>x 2x</sum>` is `x + 2x`
(`3x` with `simplify`), `<floor>2.1x</floor>` is `floor(2.1 x)`. The list
ones decide per evaluation whether to compute numerically
(`isNumericOperator`: every math operand is a number, unless
`forceSymbolic` or `forceNumeric` says otherwise); the one-input ones
always build the expression and evaluate it when it has no free variable.
This core's operators were numeric only, an operand it could not lower a
NaN.

## Decision

**The kind of an operator's result is decided statically, per element,
by the compile's type pass.** An operator is symbolic when any operand can
be a non-number, and numeric otherwise; `forceSymbolic` and `forceNumeric`
decide it instead (numeric wins when both are written, as in the current
core). "Can be a non-number" is what the type pass decides for math text
(ADR 0032, `Types::symbolic`): a free symbol; a reference to a port that
stands for an expression of type `Math` (a symbolic `<math>`, an unbound
`<mathInput>`, a symbolic operator); or **constant math text that is no
number as written** (`pi/2`, `6/2`, `sqrt(2)`), which the current core
keeps as written. A plain number literal (`3`, `-2.5`) and text whose
only leaves are numeric references (`2$a`) stay numeric. A numeric
operator is exactly today's: the same operators over numbers, the same
inverses, the same cost.

*Refined 2026-11-23:* the third case is the user's decision after the
first cut, which typed constant math text by its value, so that
`<math>6/2</math>` was the number 3 and an angle's `radians="pi/2"` the
number 1.5708. The rule stays static and per element; it only reads the
text as written rather than its folded value, which ADR 0005's lowering
had done for every `<math>`. It applies to a `<math>`'s `expr` as to an
operator's (`Flow::MathHandle`): `<math>6/2</math>` is a math cell
holding `6/2`, its value the evaluated 3, and as an operand it keeps the
operator symbolic (`<sum><math>6/2</math> 17 1</sum>` is
`6/2 + 17 + 1`). A math attribute or a `<number>`'s math text, which no
`expr` reads, still lowers.

An operator over math has two ports beside its operands
(`components/operators/over_math.rs`):

- `expr`: a math cell when the element is symbolic, else no value. It is
  `Flow::MathHandle` over an **operator expression** (`Expr::Operator` in
  the compile's arena, made by `PlanCtx::operator_expr`): the operands'
  expressions (each operand's math text, a literal, or a reference's
  leaf), whose symbols and leaves the type pass reads, and a text the
  engine parses (`SymText::Spelled`, each operand spelled in parentheses:
  `(x) + (2 x)`, `min((x), (3))`). `forceSymbolic` plans `Flow::SymExpr`
  instead, always math; `forceNumeric` plans no value. A build makes it as
  any symbolic math: an `Instantiate` over the operands' leaves, rerun when
  one changes (ADR 0008), or a constant handle when it has none.
- `value`: `Flow::ValueOf(expr, numeric)`, an `Evaluate` of `expr` when the
  type pass typed `expr` math, else an alias of a hidden port holding the
  operator over numbers. The build and the template graph pick one by the
  port's type, as they pick a `<math>`'s value (`Flow::MathValue`).

What the engine does to the instantiated expression is its `Post`, which
grows from a `<math>`'s simplify and expand to the one-input operators:
`Abs`, `Sign`, `Floor` and `Ceil` (a number when the expression evaluates
to one, else `abs(..)` and the like), `RoundDecimals(n)` and
`RoundDigits(n)` (numbers and constants floated, then every number
rounded), and `SmallToZero(threshold)`. One `Post::apply` serves the tick,
the build's constants and the template graph. A list operator applies a
`<math>`'s `simplify` and `expand`.

The engine's parser applies DoenetML's functions (`min`, `max`, `mean`,
`median`, `sum`, `prod`, `variance`, `std`, `count`, as the current core's
`appliedFunctionSymbolsDefault`) and `gcd` and `lcm`, so an operator's text
parses as the function (`min(x, 3)`, not `m i n (x, 3)`), and so does an
author's. `Tree` gains `Call`, a function of several arguments.

`<angle>`'s measure is an expression too (`radiansExpr`, `degreesExpr`,
each standing for `radians` and `degrees`): a measure written as math text
is kept as written (`radians="pi/2"` is `π/2`, `alpha` is `α`), as
`forceSymbolic` keeps it, since the current core keeps it so; a reference
is one when what it names can be; a number or three points are numbers.
The other unit is the engine's conversion, simplified (`180 α/π`).

*Extended 2026-11-25* (ADR 0075) to the list operators whose results
are lists: `<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`,
`<cumulativeMax>` and `<differences>`. Each entry is `Flow::HeldOf(expr,
numeric)`, the operator expression over its prefix when the type pass
types it math, else the number; every entry's expression is over all the
operands, so the element is one kind. `forceSymbolic` and `forceNumeric`
decide instead.

## Considered options

- **Decide at tick time, per value**, as the current core does. Rejected
  for the reason ADR 0005 gives: the program's shape cannot depend on
  values, and the numeric fast path, with its inverses, would be lost to a
  check on every run.
- **Lower every operator through its expression** (an `<abs>` as the math
  `abs(x)`, lowered when numeric), so a `<math>` and an operator are one
  thing. Rejected: the lowering knows `+ - * / ^` and a few calls, and an
  operator's own numeric instruction (`Reduce`, a rounding projection, an
  `<abs>`'s inverse, a `<min>` of one operand that writes it) would be
  lost or re-derived.
- **A symbolic instruction per operator** (`SymKind::Abs`, ..) over the
  operands' cells. Rejected: an operand may be a number or an expression,
  which an instruction cannot tell from a cell; a template's leaves already
  say which (`Tree::Cell { math }`), and an `Instantiate` already reruns on
  a changed leaf.

## Consequences

- An operand the type pass cannot prove a number makes the element
  symbolic, even when its value is a number at every tick: a `<sum>` over
  an unbound `<mathInput>` holding `1` is an `Instantiate` and an
  `Evaluate` (four instructions more in `fold.spec`'s references case),
  and gives the same number.
- Constant math text that is no number as written costs an `Evaluate`
  where it lowered to a constant before, and its value is no longer state
  a request may write; it never was for anything but a literal, which
  stays given. `<abs>pi</abs>` is symbolic, and evaluates to the number.
- A request on a symbolic operator is dropped: no inverse is symbolic. The
  current core writes `abs`'s argument (`absInverse`); here, a request
  that would change a numeric operator's kind (typing `x` into an input
  bound to `<abs>-9</abs>`) cannot, as the kind is fixed when compiled.
- A symbolic `<round>` reads `numDecimals` and `numDigits`, and a symbolic
  `<setSmallToZero>` its `threshold`, as written: with a reference, the
  element is numeric only.
- `<median>` and `<count>` are numeric only, as in the current core;
  `<clampNumber>`, `<wrapNumberPeriodic>`, `<isInteger>` and `<isNumber>`
  stay numeric (the current core's are NaN over math too).
- A `<variance>` or `<standardDeviation>` is symbolic only when
  `population` is written as a literal: the expression's shape depends on
  it.
- Element children (`<sum><math>x</math> 3</sum>`) and a list a reference
  names are an operator's entries by ADR 0041 step 2 (`list_entries`);
  `over_math::operand_exprs` reads each entry as math (`entry_math`), a
  reference's or an element child's as a leaf, so a math child makes the
  operator symbolic. An element child of a one-input operator is refused.
- Left: `<extractMath>` and `<convertSetToList>` (the math tokenizer has no
  sets, and extracting needs the engine's tree), and the current core's
  `simplify` levels (ADR 0011).

## Migration

- 2026-11-26 (ADR 0089, the user's decision of sweep 4): the rule that
  makes `<math>$n + 1</math>` over numbers a number extends to calls of
  the functions numeric lowering knows (ADR 0083's `Func`):
  `<math>sin($n)</math>` is a number, lowered as `<number>sin($n)</number>`
  is, where ADR 0083 kept it symbolic, showing `sin(1)`. A call is no
  longer a reason a math is symbolic (`calls_written` is gone); constant
  text with a call (`sin(1)`, `sqrt(2)`) still is, as text that is no
  number as written, and so is a call over a symbol (`sin(x)`). A request
  through such a math reaches the call and is dropped there (no inverse),
  as through a `<number>`'s.
- 2026-12-02 (ADR 0095, the user's decision of sweep 5: "It's the job of
  the `<sum>` tag to *sum* the numbers"): a list operator the static rule
  types symbolic only by what its references may hold (every operand a
  number as written or a reference) gives the number when every operand
  holds one as it runs (`Post::NumberOverNumbers`): `<sum>1 $mi 2</sum>`
  with `mi` holding 5 is 8, not `1 + 5 + 2`, and a `<sum>` over a math
  list of numbers is their sum. The element's kind is still static
  (`value` evaluates `expr`, a request on it is dropped); an operand that
  is no number, math text that is none as written (`6/2`) and
  `forceSymbolic` keep the expression as written. The first Consequence
  above (a `<sum>` over an unbound `<mathInput>` holding `1` "gives the
  same number" through an `Instantiate` and an `Evaluate`) now shows that
  number too. The simplify levels left above (`numbers`,
  `numbersPreserveOrder`, `normalizeOrder`) are taken up there as well.
