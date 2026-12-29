# A piecewise function has cases, and letters may follow a value

Status: proposed 2026-12-03. Amends ADR 0049 (a piecewise function had no
formula) and ADR 0074 decision 5 (letters whose parameters follow a value
were refused). Builds on ADR 0019 (what is rendered is live), ADR 0038 (the
core names no type) and ADR 0053 (text in the tick).

## Context

Two user decisions of sweep 6, and the math and function gaps of its list
(decisions 4 to 10):

- `<me>f(x)=$f</me>` over a `<piecewiseFunction>` was refused (`cannot copy
  a <piecewiseFunction>`, 7 tests of `piecewisefunction.test.ts`): like the
  current core's, it had no formula (`formula` is `＿` there), and math that
  read it was refused. The current core shows one only through its own
  `latex`, which combines the pieces into a `cases` environment. The user
  chose a combined CASES expression that math can read.
- `<sequence type="letters" length="$n">` was refused: a tick would have had
  to make the letters of numbers it could not know (ADR 0074 decision 3
  kept "no tick makes a string" for letters). The user chose to pre-make the
  letter strings up to a bound and refuse beyond it.

## Decision

1. **A `<piecewiseFunction>`'s `expr` is its cases**
   (`SymKind::PiecewiseCases`, `sym/piecewise.rs`), computed in the tick
   from its variable and its pieces' cells as the current core's `latex`
   combines them: each piece whose domain is numeric takes what of its
   domain no earlier piece took (`find_effective_domains_piecewise_children`,
   the function's own domain ignored), a piece that takes nothing is
   dropped, pieces of one formula share a line (their subsets joined), and a
   piece on the whole line is the last line, `otherwise`, taking over an
   earlier line of its formula. Each formula is in the function's variable:
   `variables` when written, else its first piece's. The value is
   `piecewise((f1, c1), (f2, c2), ..)`, each condition inequalities in the
   variable (`x > 0`, `1 < x < 2`, `x = 4`, an `or` of several), `true` for
   otherwise; the formula alone when the first piece is on the whole line.
   It is the type's default prop (`$f.formula` too), so `<math>$f</math>`
   reads it and `$f` copies; LaTeX writes it as the current core's `latex`
   (`\begin{cases} 1 & \text{if } x > 0\\ 0 & \text{otherwise}
   \end{cases}`), rounded by a function's display settings, which the type
   now has.
2. **Math notation encloses what it writes** (`encloses: Notation` on
   `<m>`, `<me>`, `<md>`, `<mrow>`): a component drawn only in a graph (a
   `<function>`, a `<piecewiseFunction>`) is rendered inside math notation,
   as its value, so the cells the bridge writes it from are live (ADR
   0019). The bridge writes a function in notation by its formula, a
   piecewise function by its cases.
3. **Letters may follow a value.** A structural sequence of letters
   (`StructuralLetterSequence`) whose `from`, `to`, `step` or `length` is a
   reference counts as a sequence of numbers counts, in the tick: `from` and
   `to` read as letters (`SymKind::LetterNumber`), the case from the literal
   `from` (else `to`) or, for a reference, in the tick
   (`SymKind::LettersLowercase`, lower unless all upper case). The compile
   interns the letters of 1 to `MAX_LETTERS` = 702 (`a` to `zz`; the
   current core has no bound, `maxNumber` is not an attribute of
   `<sequence>`), in the case or both cases the entry may take.
   `SymKind::Letters` is now a lookup that makes no string, so an entry past
   `zz` is the missing value.

Sweep 6 also closed these math and function gaps, each as the current core
does it:

4. **A reduction of many operands is chunked** (`operators::reduce`): a
   `<sum>`, `<product>`, `<min>`, `<max>` or `<mean>` of more than 63
   operands reduces chunks of 63 and then the chunks' results (a mean is the
   sum of chunk sums over the count), and a `<variance>` or
   `<standardDeviation>` reduces chunk sums and sums of squares
   (`Reduction::SumOfSquares`) and combines them
   (`Reduction::VarianceOfSums`); up to `MAX_REDUCED` = 63 x 63 operands,
   refused beyond.
5. **`unordered` follows a sole reference**: a `<math>` (`<coords>`) whose
   content is one reference to a math that is `unordered` is unordered too,
   as a display setting is (`unordered: display`), and a comparison reads it
   so (`condition.rs` `written_unordered`, through at most 8 references).
6. **A label may be the LaTeX of math a prop reference holds**: a
   `<function>`'s `label` is read as other labels are, and a label whose
   value is math (`<label>$m.value</label>`) is that math's LaTeX in
   `\(..\)`, as the current core's.
7. **An `<evaluate>` simplifies or expands its value as written**
   (`simplify`, `expand`; `curve::post_code`); otherwise as its function
   says.
8. **`<extractMath>` and `<extractMathOperator>`** (`sym/extract.rs`) read
   the math's tree as the current core's (`["+", "a", ...]`): an operand, a
   called function, its arguments, the number of operands, or every
   operand; and the top operator, a string. A tick makes no string (ADR
   0053), so the compile interns every operator the current core's tree may
   name (`extract::OPERATORS`) and `SymKind::MathOperator` looks it up; an
   operator not among them (an author's own operation) is the missing
   value. An `operand` with no `operandNumber` warns (doenet-w0058).
9. **A `<math>` may read numbers in scientific notation**
   (`parseScientificNotation`, read while outlining as `format` is, ADR
   0083: `ParseOpts::scientific`).
10. **A `<math>` simplifies under its `assumptions`**
    (`SymKind::SimplifyAssuming`): with a full `simplify`, its expression
    (expanded first when `expand` says, as `normalizeMathExpression` does)
    is simplified under the assumptions, a relation, an `and` of them or a
    list of either, read as a `<math>`'s own text is (`x ∈ R` is the
    engine's to read) and may follow a value. A simplify short of full
    ignores them.

## Consequences

- Parity: `piecewisefunction.test.ts` 2 → 9; `uniqueVariants.test.ts` gains
  "can get unique with repeat without variants"; decisions 4 to 10:
  `mathoperators.test.ts` 28 → 36 (chunked reductions, `<extractMath>`,
  `<extractMathOperator>`), `math.test.ts` 30 → 34 (scientific notation,
  assumptions), `evaluate.test.ts` 15 → 17, `functionTag.test.ts` 88 → 90
  (labels with math), `value_references.test.ts` 6 → 7 (`unordered`).
- Not done: a piece whose domain is not numeric (`(s, t)`) is left out of
  the cases, as it is of the evaluation; the current core shows it
  (`{s} < x < t`, "latex combines pieces", "ignore function pieces with
  non-numerical domain"). A piecewise function inside a `<function>`
  stays refused (an element inside math, PLACEMENT-1.1). The words `if`, `or` and
  `otherwise` are English (locales are out of scope). A letters sequence
  whose `from`, `to` and `length` all are given rounds its step as numbers
  do; the current core floors it.
- Cost: a `<piecewiseFunction>` has one more cell and instruction (its
  cases); a structural sequence of letters with a parameter that follows a
  value interns 702 strings (1404 when its case follows a value). A
  reduction past 63 operands has a hidden cell and instruction per chunk;
  an `<extractMathOperator>` interns the 49 operator strings; a `<math>`
  with `assumptions` has two hidden cells (its expression and the
  assumptions) and one instruction more.
- Not done here: `parseScientificNotation` on a `<mathInput>` or
  `<matrixInput>` (their tests read `rawRendererValue`, out of scope);
  `assumptions` in a comparison; a `<math>` inside a `<round>` (an element
  inside math, PLACEMENT-1.1).

## Migration

2026-12-03: ADR 0049's "Like the current core's, it has no formula" and ADR
0074 decision 5's "Its `from`, `to`, `step` and `length` must be literal" are
superseded as above; both ADRs carry a note.
