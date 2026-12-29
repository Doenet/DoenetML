# Screening: the `<odeSystem>` tests

Where each of the JavaScript core's `<odeSystem>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`odeSystem.md`](../odeSystem.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`odesystem.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/odesystem.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

A numerical solution is compared to the exact one to within a tolerance in the tests. The cases compare it
rounded, by a `<round>` or by a display attribute, since two solvers may differ in the last digits.

## [`odesystem.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/odesystem.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 18 | 1D linear system | tag spec case | `odeSystem.solution: an exponential, evaluated in each way and drawn, as its parameter and its start change`, `odeSystem.shows: one equation, whose right-hand side and initial condition are inputs`, `odeSystem.limits: a smaller tolerance, from an input, gives a solution nearer the exact one` | `x' = ax` with `a`, the initial condition and the tolerance from inputs, the condition also from a point dragged: the equations shown, and the solution evaluated at several times. | internal |
| 145 | effect of max iterations, chunksize | tag spec case | `odeSystem.limits: a solution past where it can be computed, and each way to reach there` | A solution is `NaN` past where `maxIterations` lets it be computed, until more iterations or a smaller chunk reach there; a smaller tolerance puts it out of reach again. | internal |
| 283 | change variables 1D | tag spec case | `odeSystem.variables: variables from inputs, renamed, change the system and not its solution`, `odeSystem.variables-invalid: while the variables from inputs can't be used, the solution is known only at the start`, `odeSystem.limits: a blank variable gives a blank, and one that can't be a variable NaN` | Both variables from inputs: renamed, emptied, given a value that is no variable, given the same name, and named apart again. Past the start the test has `NaN` for an emptied one too; the case has a blank (VALUES-2.3, #5590). | internal |
| 446 | display digits | tag spec case | `odeSystem.display-digits: displayDigits, from an input` | `displayDigits` from an input rounds the coefficients and the initial condition shown. |  |
| 492 | initial independent variable value | tag spec case | `odeSystem.initial-conditions: a start that isn't 0 moves the solution with it` | `initialIndependentVariableValue` from an input: the initial condition shown at it, and the solution from it. |  |
| 576 | display initial conditions | tag spec case | `odeSystem.shows: hideInitialCondition, written and from an input` | `hideInitialCondition` from an input, on, off and on again. |  |
| 614 | 2D linear system | tag spec case | `odeSystem.solution: the two solutions of a linear system`, `odeSystem.shows: two equations`, `odeSystem.solution: the solutions written in a curve, each extended there with a name` | Two equations with initial conditions from inputs and from a point dragged: the equations shown, and each solution evaluated and drawn as a parametrized curve. | internal |
| 761 | higher dimensional ode | tag spec case | `odeSystem.variables: the usual names of one, three and six`, `odeSystem.variables: every variable named, then some, and another independent variable`, `odeSystem.initial-conditions: some listed, and none` | Six equations with their variables unnamed, all named and three named. |  |
| 837 | copy rightHandSide, initial conditions | tag spec case | `odeSystem.properties: the lists, their entries and their first, and another system written from them` | The right-hand sides and the initial conditions as lists, by entry and by the first, and a second system written from them. The test also reads `rhs1`, `rightHandSide2` and `initialCondition2`, names the JavaScript core keeps with a warning (PROPERTIES-1.5); the case writes the index. | internal |
| 922 | warnings | tag spec case | `odeSystem.variables-invalid: a variable that is an expression is an error, and is read as not written`, `odeSystem.variables-invalid: two variables with one name, and one with the independent variable's, are warnings at variables` | A dependent variable that is the independent one, a variable that is an expression, and two with one name. The test has a warning for each. For an expression the cases have an error at the attribute, read as not written (DIAGNOSTICS-2.8, #4292), and for a name used twice a warning at `variables` (#5538). |  |
| 984 | avoidScientificNotation in odeSystem latex | tag spec case | `odeSystem.display-digits: avoidScientificNotation writes a large and a small number out` | `avoidScientificNotation` writes a large coefficient and a small initial condition out. |  |
| 1010 | an index after numericalSolutions selects a solution; after numericalSolution it indexes that function, which has no entries (NAMES-1.3, DIAGNOSTICS-2.1) | tag spec case | `odeSystem.solution: an index after numericalSolution is an error, and one after numericalSolutions picks a solution` | `numericalSolutions[2]` is the second solution, and `numericalSolution[2]` nothing. The test has a warning and a blank there; the case has an error (DIAGNOSTICS-2.7, #2674). | NAMES-1.3, DIAGNOSTICS-2.1, changed |
