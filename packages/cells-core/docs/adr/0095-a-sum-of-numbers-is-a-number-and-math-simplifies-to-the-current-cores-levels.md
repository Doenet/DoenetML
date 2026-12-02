# A sum of numbers is a number, and math simplifies to the current core's levels

Status: proposed 2026-12-02. Sweep 5's math and functions triage.
Amends ADR 0043 (an operator is numeric or symbolic by its operands'
types) and takes up what it left of ADR 0011 (the current core's
`simplify` levels).

## Context

ADR 0043 decides statically, per element, whether an operator over math
is numeric or symbolic: one operand that can be an expression (a
`<mathInput>`, a math list's entry, a symbolic `<math>`) makes it
symbolic, and it then holds the engine's operator over the operands as
written. So `<sum>1 $mi 2</sum>` with `mi` holding 5 was the expression
`1 + 5 + 2`, where the current core, which decides per evaluation
(`isNumericOperator`: every math operand is a number), gives 8. The user
decided: "It's the job of the `<sum>` tag to *sum* the numbers."

The parity triage of `symbolicEquality`, `math`, `evaluate` and
`functionTag` also met `simplify="numbers"` and its kin, which this core
read as a full simplify, and a few numeric results the current core
gives that this core did not (`(-8)^(1/3)`, `1/x` at 0).

## Decision

1. **A summing or multiplying operator over numbers gives the number**
   (the user's decision). Where ADR 0043's static rule types a list
   operator symbolic only by what its references may hold (every
   operand a number as written, `-2` included, or a reference's leaf),
   its expression's post is `Post::NumberOverNumbers`: when every leaf
   it is instantiated over holds a number as it runs (a math leaf an
   expression that is a number, `5` or `-3`, not `6/2`), the result is
   that number, else the expression as before, simplified and expanded
   as the element says. It applies to `<sum>`, `<product>`, `<mean>`,
   `<min>`, `<max>`, `<mod>`, `<gcd>`, `<lcm>`, `<variance>`,
   `<standardDeviation>` and the running ones (`<cumulativeSum>`,
   `<cumulativeProduct>`, `<cumulativeMin>`, `<cumulativeMax>`,
   `<differences>`), as the current core's `isNumericOperator` does for
   all of them. Only an `Instantiate` knows its leaves
   (`Engine::number_of_numbers`); the build's constants and the
   template graph read the post as its simplify and expand.

   Read as the current core reads it: the whole operator is the number
   when *every* operand is one; an operand that is no number keeps the
   whole expression as written (`1 + x + 2`, not `x + 3`), and math text
   that is no number as written keeps it too (`<sum><math>6/2</math>
   $mi</sum>` is `6/2 + 5`). `forceSymbolic` keeps the expression
   always; `forceNumeric` is ADR 0043's numeric operator. The kind of
   the element stays static: `value` is still the `Evaluate` of `expr`,
   and a request on it is still dropped. An operator reading one math
   value's entries (`<sum>$mi</sum>`, ADR 0063) is unchanged: it
   reduces inside the value.

2. **Simplify levels.** A `<math>`'s `simplify` and a comparison's
   `simplifyOnCompare` take the current core's values: `none`
   (`false`), `full` (bare, `true`), `numbers`, `numbersPreserveOrder`
   and `normalizeOrder`, in any case (`program::simplify_level`); any
   other value is refused, as an invalid attribute value stays an error
   (sweep 5). A level short of full is `Post::Level`, expanded first when
   `expand` says, as `normalizeMathExpression` does, with the engine's
   `evaluate_numbers`, `evaluate_numbers_preserve_order` and
   `default_order`. A `<function>`'s `simplify` carries the level to a
   symbolic evaluation of it in bits 2 and 3 of its `substitutePost`
   code. A comparison of two references in the engine
   (`Post::ComparePair`) now simplifies and expands each side as
   `simplifyOnCompare` and `expandOnCompare` say (`CompareOpts`'s
   `simplify` and `expand`), as a comparison with an expression on a
   side already did.

3. **Numbers as the current core computes them.** A negative base to a
   power `p/q` with `q` odd (up to 15) is the real root in numeric math
   (`math_pow`), as the sampling tape already computed it; a numeric
   evaluation the engine's complex arithmetic leaves without a value is
   the real arithmetic's infinity where there is one (`1/x` at 0 is ∞,
   `1/(-x)` -∞; `Engine::real_where_nan`).

4. **An evaluation's display settings are its function's.** A
   `<function>` and an `<evaluate>` have the display settings (ADR
   0058); an `<evaluate>` that writes none takes its function's
   (`function="$f"`, one bare reference), as a sole child's are taken
   (ADR 0071).

5. **A point constrained to a function rides what an evaluation of it
   reads** (`evalExpr`): an interpolated function's pieces as well as a
   formula, where it rode only the formula, so a point constrained to
   an interpolated function had no `y`.

6. **A math's text writes numeric subscripts and superscripts in their
   Unicode forms** (`x₁`, `x²`, `a₇₊₈₋₉₀`), as the current core's
   `superSubscriptsToUnicode` does for a math's `text`
   (`Engine::display_text`, `sym::display::super_subscripts_to_unicode`).
   A `<mathInput>`'s text keeps them as typed (`z^2`), as the current
   core's does.

## Consequences

- A `<sum>` over a math list of numbers (`<sum>$ml</sum>`) shows the
  number (60, not `10 + 20 + 30`); its `expr` holds the number's
  handle, and `isNumericOperator` as the parity adapter reads it (no
  expression) is still false for it.
- `Post` gains `NumberOverNumbers` and `Level`; `CompareOpts` gains
  `simplify` and `expand`, set only for a pair of references.
- `PlanCtx` gains `may_be_number`.
- The bridge writes a number child of an `<m>` by its own display
  settings (`number_display_latex`), and a list child of one with commas
  (unless `asList="false"`), as the current core's `<m>` does.

## Considered options

- **Combine the numeric operands and keep the rest** (`<sum>1 x 2</sum>`
  as `x + 3`). Rejected: the current core does not (its
  `isNumericOperator` is all or nothing), and its tests expect `1 + x +
  2`; the user's words are read as "only an operator with a non-numeric
  operand stays symbolic".
- **Decide the kind per tick**, so a request could reach a numeric
  operator's inverse. Rejected for ADR 0043's reason: the program's
  shape cannot depend on values.
