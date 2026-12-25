# inputs-ode: a numerical solution is a lazy marker, and an action may write an expression

Status: proposed 2026-12-10. Builds on ADR 0040 (actions), ADR 0041
(values inside math), ADR 0094 (an input's change is its action) and
ADR 0098 (responses).

## Context

The inputs-ode group brings in `<odeSystem>`, `<rightHandSide>`,
`<codeEditor>` and `<subsetOfRealsInput>`. Each of them needs something the
cells core lacked:

- An `<odeSystem>`'s `numericalSolutions` are functions of time that the
  current core integrates lazily, chunk by chunk (`ODESystem.js`,
  `me.math.dsolve`). A function in the cells core is a math cell, which
  `<evaluate>`, `<function extend>` and `$$f(x)` read, so the solution has
  to be an expression that the engine can evaluate.
- A `<codeEditor>` keeps an edit in progress (`immediateValue`) apart from
  its committed `value`. Its content is DoenetML text and not components.
- A `<subsetOfRealsInput>`'s actions (`addPoint`, `toggleInterval`, ...)
  compute a new subset, which is an expression. An action could only
  request numbers (ADR 0040), and an `ActionView` cannot store an
  expression in the engine.

## Decision

1. **A numerical solution is a marker expression.** It is
   `odeSolution(k, (t0, chunk, tol, maxIter, t, (vars), (rhs), (x0)))`,
   made by the operator `SymKind::OdeSolution` from the system's cells.
   When the engine evaluates or substitutes into it, it integrates. It
   uses the same Dormand-Prince integrator as the current core
   (`math_expressions::solve_ode_exprs`), in chunks of `chunkSize`, each
   chunk at `tolerance` with at most `maxIterations` steps. It keeps the
   solved chunks in a cache keyed by the system (`sym::ode::Cache`). So
   any reader of a math function reads the solution, and nothing is
   integrated past the largest time that has been asked for.
   `SymKind::OdeLatex` writes the system as the current core's `latex`
   does.
2. **A `<rightHandSide>` is a math that plays `Role::RightHandSide`.**
   The `<odeSystem>` reads each such child's expression as a math cell
   (`PlanCtx::inner_expr`) and never lowers it to a number.
3. **A code editor's edit is a pair of cells.** `immediateEdit` holds the
   edited text, and `immediateBase` holds the `value` that the edit was
   written over. `immediateValue` is the edit while `immediateBase` still
   equals `value`, and `value` otherwise. So a change of `value`, its own
   or a bound one's, drops an older edit, as the current core's
   `immediateValue` follows `value`. Its children are written back as
   DoenetML (`Dast::source`), with their shared indentation removed, to
   form the prefill (`prefillFromChildren`). The unread-content lint does
   not look inside it. The core never runs the DoenetML it holds.
   *Amended 2026-12-25 (CORE-REQUESTS row 84):* the prefill is the source
   as written (`Dast::content_source`), invalid markup and comments
   included, from the first child's start to the last one's end. Both wires
   give it: the binary one in an optional last section, and JSON by the
   parser's `sources` and positions. `Dast::source` is what is left for a
   DAST sent without them. A `<displayDoenetML>` (ADR 0119) reads the same.
4. **An action may request an expression.**
   `ActionView::request_math(prop, Expr)` collects the expression, and
   `ActionView::math(prop)` reads a math prop's expression. When the
   action call is done, `Document::act` (and a follow-up press) stores
   each collected expression in the engine and adds a request for its
   handle. The tick then inverts it like any other request. The subset
   logic stays in `sym::subset` (`Subset::line`, `Subset::of_line`). The
   number line's rules are ported from `SubsetOfRealsInput.js` and live
   in the component.
5. **A spec can act with text.** The spec harness op
   `act_text("name", "action", "text")` interns the text and passes its
   id as the one argument, as a renderer does for
   `updateImmediateValue`.

## Consequences

- `$$(ode.numericalSolution)(t)` written inside math is not inlined,
  because only a named `<function>` with a formula is. A named
  `<evaluate>` or a `<function extend>` reads the solution.
- A `<subsetOfRealsInput>`'s point and interval indices count from 0
  along the shown line, as the renderer sends them. The shown points and
  intervals are worked out inside the action and are not props.
- The bridge renders both: a `<subsetOfRealsInput>` as its number line,
  and a `<codeEditor>` without results, since the core runs no DoenetML it
  holds.
