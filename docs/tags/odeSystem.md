# `<odeSystem>`

What an `<odeSystem>` does: a system of first-order differential equations with initial conditions,
how it is written out, and its numerical solutions, functions that are evaluated and graphed. This
is a tag spec ([README](README.md)): each statement has an id from what it says,
`odeSystem.solution`, and under it the cases that check it, run on the JavaScript core and the cells
core. A `<rightHandSide>`, one equation's right side, has no spec of its own. What a function taken
from a property does (evaluated, extended, drawn) is stated by the [`<function>`](function.md) spec.
What a numerical solution shows where it is written as itself, `$ode.numericalSolution`, is open
(#2080).

A result reads as the principle cases do: `shows` is what the document shows, the system as LaTeX
with a row per equation, each unnumbered row marked `\notag`; `renders` says which points a
solution's curve passes through.

## The system

### odeSystem.shows: an equation for each right-hand side, then the initial conditions

**Statement.** An `<odeSystem>` shows a row `dx/dt = …` for each `<rightHandSide>` in it, in order,
then a row `x(0) = …` for each initial condition. Its `latex` is that, and a reference to it shows
it. A right-hand side follows what it reads, and is simplified only as its own `simplify` says. With
`hideInitialCondition` the initial conditions aren't shown.

```yaml case
principle: VALUES-1.1
name: one equation, whose right-hand side and initial condition are inputs
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="ic" prefill="1"/>
    <odeSystem name="ode" initialConditions="$ic"><rightHandSide simplify>$a x</rightHandSide></odeSystem>
    <p name="p">$ode.latex</p><p name="q">$ode</p>
expect:
    showsOf:
        - { name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 1\\notag" }
        - { name: p, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 1\\notag" }
        - { name: q, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 1\\notag" }
steps:
    - do: typeMath
      name: ic
      value: "3"
      expect:
          showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 3\\notag" }]
    - do: typeMath
      name: a
      value: "-2"
      expect:
          showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= -2x\\notag\\\\x(0) &= 3\\notag" }]
```

```yaml case
name: two equations
doenetML: <odeSystem name="ode" initialConditions="1 3"><rightHandSide>-0.2y</rightHandSide><rightHandSide>0.1x + 0.3y</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: ode, shows: "\\frac{dx}{dt} &= -0.2y\\notag\\\\\\frac{dy}{dt} &= 0.1x+0.3y\\notag\\\\x(0) &= 1\\notag\\\\y(0) &= 3\\notag" }
```

```yaml case
name: a right-hand side with no simplify stays as written
doenetML: <odeSystem name="ode" hideInitialCondition><rightHandSide>2x+3x</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: ode, shows: "\\frac{dx}{dt} &= 2x+3x\\notag" }
```

```yaml case
name: hideInitialCondition, written and from an input
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <odeSystem name="m" initialConditions="1" hideInitialCondition><rightHandSide>x</rightHandSide></odeSystem>
    <odeSystem name="n" initialConditions="1" hideInitialCondition="not $b"><rightHandSide>x</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: m, shows: "\\frac{dx}{dt} &= x\\notag" }
        - { name: n, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 1\\notag" }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: n, shows: "\\frac{dx}{dt} &= x\\notag" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: n, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 1\\notag" }] } }
```

### odeSystem.no-equation: with no `<rightHandSide>` it shows nothing, with a warning

**Statement.** An `<odeSystem>` with no `<rightHandSide>` has no equation to show or to solve: it shows
nothing, with a warning at the tag (DIAGNOSTICS-2.1).

```yaml case
principle: DIAGNOSTICS-2.1
name: one with nothing in it, and one with its attributes alone
doenetML: a<odeSystem/>b<odeSystem variables="x" initialConditions="1"/>c
expect:
    shows: abc
    diagnostics:
        - { level: warning, marks: <odeSystem/> }
        - { level: warning, marks: '<odeSystem variables="x" initialConditions="1"/>' }
expectedFailures:
    js:
        ref: "#5592"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<odeSystem/>"'
            - 'after the load: no warning at "<odeSystem variables=\"x\" initialConditions=\"1\"/>"'
    cells:
        ref: "#5592"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<odeSystem/>"'
            - 'after the load: no warning at "<odeSystem variables=\"x\" initialConditions=\"1\"/>"'
```

### odeSystem.variables: `variables` and `independentVariable` name its variables

**Statement.** The dependent variables are those `variables` lists, one per right-hand side in order.
One that isn't listed has its usual name: `x`; `x` and `y`; `x`, `y` and `z`; or, with more than
three right-hand sides, `x_1`, `x_2` and on. A variable listed past the last right-hand side names
nothing. The independent variable is `independentVariable`, `t` unless written.

```yaml case
name: the usual names of one, three and six
doenetML: |
    <odeSystem name="a" hideInitialCondition><rightHandSide>q</rightHandSide></odeSystem>
    <odeSystem name="b" hideInitialCondition><rightHandSide>q</rightHandSide><rightHandSide>r</rightHandSide><rightHandSide>s</rightHandSide></odeSystem>
    <odeSystem name="c" initialConditions="a b c d e f"><rightHandSide>q</rightHandSide><rightHandSide>r</rightHandSide><rightHandSide>s</rightHandSide><rightHandSide>u</rightHandSide><rightHandSide>v</rightHandSide><rightHandSide>w</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: a, shows: "\\frac{dx}{dt} &= q\\notag" }
        - { name: b, shows: "\\frac{dx}{dt} &= q\\notag\\\\\\frac{dy}{dt} &= r\\notag\\\\\\frac{dz}{dt} &= s\\notag" }
        - { name: c, shows: "\\frac{dx_{1}}{dt} &= q\\notag\\\\\\frac{dx_{2}}{dt} &= r\\notag\\\\\\frac{dx_{3}}{dt} &= s\\notag\\\\\\frac{dx_{4}}{dt} &= u\\notag\\\\\\frac{dx_{5}}{dt} &= v\\notag\\\\\\frac{dx_{6}}{dt} &= w\\notag\\\\x_{1}(0) &= a\\notag\\\\x_{2}(0) &= b\\notag\\\\x_{3}(0) &= c\\notag\\\\x_{4}(0) &= d\\notag\\\\x_{5}(0) &= e\\notag\\\\x_{6}(0) &= f\\notag" }
```

```yaml case
name: every variable named, then some, and another independent variable
doenetML: |
    <odeSystem name="a" hideInitialCondition variables="j k l m"><rightHandSide>q</rightHandSide><rightHandSide>r</rightHandSide><rightHandSide>s</rightHandSide><rightHandSide>u</rightHandSide></odeSystem>
    <odeSystem name="b" hideInitialCondition variables="j k"><rightHandSide>q</rightHandSide><rightHandSide>r</rightHandSide><rightHandSide>s</rightHandSide><rightHandSide>u</rightHandSide></odeSystem>
    <odeSystem name="c" initialConditions="0" independentVariable="x" variables="y"><rightHandSide>x^2</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: a, shows: "\\frac{dj}{dt} &= q\\notag\\\\\\frac{dk}{dt} &= r\\notag\\\\\\frac{dl}{dt} &= s\\notag\\\\\\frac{dm}{dt} &= u\\notag" }
        - { name: b, shows: "\\frac{dj}{dt} &= q\\notag\\\\\\frac{dk}{dt} &= r\\notag\\\\\\frac{dx_{3}}{dt} &= s\\notag\\\\\\frac{dx_{4}}{dt} &= u\\notag" }
        - { name: c, shows: "\\frac{dy}{dx} &= x^{2}\\notag\\\\y(0) &= 0\\notag" }
```

```yaml case
name: a variable past the last right-hand side names nothing
doenetML: |
    <odeSystem name="ode" initialConditions="1" variables="y z"><rightHandSide>y</rightHandSide></odeSystem>
    <p name="p">$ode.variables</p>
expect:
    showsOf:
        - { name: ode, shows: "\\frac{dy}{dt} &= y\\notag\\\\y(0) &= 1\\notag" }
        - { name: p, shows: "y" }
```

```yaml case
principle: DIAGNOSTICS-2.9
name: variables from inputs, renamed, change the system and not its solution
doenetML: |
    <mathInput name="iv" prefill="t"/><mathInput name="dv" prefill="x"/>
    <odeSystem name="ode" initialConditions="1" independentVariable="$iv" variables="$dv"><rightHandSide>$dv</rightHandSide></odeSystem>
    <p name="p"><round numDecimals="4">$$(ode.numericalSolution)(1)</round></p>
expect:
    showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 1\\notag" }, { name: p, shows: "2.7183" }]
    diagnostics:
        - { level: info, marks: 'independentVariable="$iv"' }
        - { level: info, marks: 'variables="$dv"' }
steps:
    - { do: typeMath, name: iv, value: "s", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{ds} &= x\\notag\\\\x(0) &= 1\\notag" }, { name: p, shows: "2.7183" }] } }
    - { do: typeMath, name: dv, value: "v_1", expect: { showsOf: [{ name: ode, shows: "\\frac{dv_{1}}{ds} &= v_{1}\\notag\\\\v_{1}(0) &= 1\\notag" }, { name: p, shows: "2.7183" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "independentVariable=\"$iv\""'
            - 'no info at "variables=\"$dv\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "independentVariable=\"$iv\""'
            - 'no info at "variables=\"$dv\""'
```

### odeSystem.variables-invalid: a variable that isn't a symbol, or is used twice, leaves no solution

**Statement.** An entry of `variables`, or an `independentVariable`, that isn't a symbol is an error
at the attribute, which is read as not written (DIAGNOSTICS-2.8), as a function's is
(function.variables). Two variables with one name, or one with the independent variable's, make the
equations ambiguous: as written, a warning at `variables` (DIAGNOSTICS-2.4). Where the names can
change, there is an info at the attribute at load (DIAGNOSTICS-2.9). While a name isn't a symbol, or
is used twice, the system shows the names as they are, and its solution is known at the start alone,
where it is the initial condition.

```yaml case
principle: DIAGNOSTICS-2.8
name: a variable that is an expression is an error, and is read as not written
doenetML: |
    <odeSystem name="a" hideInitialCondition variables="y" independentVariable="sin(x)"><rightHandSide>5y</rightHandSide></odeSystem>
    <odeSystem name="b" hideInitialCondition variables="sin(y)"><rightHandSide>5x</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: a, shows: "\\frac{dy}{dt} &= 5y\\notag" }
        - { name: b, shows: "\\frac{dx}{dt} &= 5x\\notag" }
    diagnostics:
        - { level: error, marks: 'independentVariable="sin(x)"' }
        - { level: error, marks: 'variables="sin(y)"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "a warning, and the invalid name is used"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - 'after the load: no error at "independentVariable=\"sin(x)\""'
            - 'after the load: no error at "variables=\"sin(y)\""'
            - 'after the load: unexpected warning doenet-w0017 at "independentVariable=\"sin(x)\""'
            - 'after the load: unexpected warning doenet-w0017 at "variables=\"sin(y)\""'
    cells:
        ref: "#5537"
        reason: "the independent variable is left empty"
        fails:
            - "after the load: a shows"
```

```yaml case
principle: DIAGNOSTICS-2.4
name: two variables with one name, and one with the independent variable's, are warnings at variables
doenetML: |
    <odeSystem name="a" variables="y" independentVariable="y"><rightHandSide>5y</rightHandSide></odeSystem>
    <odeSystem name="b" variables="x x"><rightHandSide>5x</rightHandSide><rightHandSide>3x</rightHandSide></odeSystem>
expect:
    diagnostics:
        - { level: warning, marks: variables="y" }
        - { level: warning, marks: variables="x x" }
expectedFailures:
    js:
        ref: "#5538"
        reason: "the warning is at the tag"
        fails:
            - 'after the load: no warning at "variables=\"x x\""'
            - 'after the load: unexpected warning doenet-w0046 at "<odeSystem name=\"b\" variables=\"x x\">'
    cells:
        ref: "#5538"
        reason: "the warning is at the tag"
        fails:
            - 'after the load: no warning at "variables=\"y\""'
            - 'after the load: no warning at "variables=\"x x\""'
            - 'after the load: unexpected warning doenet-w0045 at "<odeSystem name=\"a\" variables=\"y\" independentVariable=\"y\">'
            - 'after the load: unexpected warning doenet-w0046 at "<odeSystem name=\"b\" variables=\"x x\">'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: with two variables of one name, a value past the start leaves the rest of the document
doenetML: |
    <odeSystem name="b" variables="x x" initialConditions="4 5"><rightHandSide>5x</rightHandSide><rightHandSide>5x</rightHandSide></odeSystem>
    <p name="p">$$b.numericalSolutions[1](0) <boolean>$$b.numericalSolutions[1](1) > 0</boolean></p>
expect:
    showsOf: [{ name: p, shows: "4 false" }]
    diagnostics: [{ level: warning, marks: 'variables="x x"' }]
expectedFailures:
    js:
        ref: "#5564, #5538"
        reason: "the document does not load"
        fails:
            - "does not load: Error: dopri"
    cells:
        ref: "#5538"
        reason: "the warning is at the tag"
        fails:
            - 'after the load: no warning at "variables=\"x x\""'
            - 'after the load: unexpected warning doenet-w0046 at "<odeSystem name=\"b\"'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: while the variables from inputs can't be used, the solution is known only at the start
doenetML: |
    <mathInput name="iv" prefill="t"/><mathInput name="dv" prefill="x"/>
    <odeSystem name="ode" initialConditions="4" independentVariable="$iv" variables="$dv"><rightHandSide>$dv</rightHandSide></odeSystem>
    <p name="p">$$(ode.numericalSolution)(0)</p><p name="q"><boolean>$$(ode.numericalSolution)(1) > 0</boolean></p>
expect:
    showsOf: [{ name: p, shows: "4" }, { name: q, shows: "true" }]
    diagnostics:
        - { level: info, marks: 'independentVariable="$iv"' }
        - { level: info, marks: 'variables="$dv"' }
steps:
    - { do: typeMath, name: iv, value: "", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{d＿} &= x\\notag\\\\x(0) &= 4\\notag" }, { name: p, shows: "4" }, { name: q, shows: "false" }] } }
    - { do: typeMath, name: iv, value: "1", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{d1} &= x\\notag\\\\x(0) &= 4\\notag" }, { name: p, shows: "4" }, { name: q, shows: "false" }] } }
    - { do: typeMath, name: iv, value: "v", expect: { showsOf: [{ name: p, shows: "4" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: dv, value: "v", expect: { showsOf: [{ name: ode, shows: "\\frac{dv}{dv} &= v\\notag\\\\v(0) &= 4\\notag" }, { name: p, shows: "4" }, { name: q, shows: "false" }] } }
    - { do: typeMath, name: dv, value: "ab", expect: { showsOf: [{ name: ode, shows: "\\frac{dab}{dv} &= ab\\notag\\\\ab(0) &= 4\\notag" }, { name: p, shows: "4" }, { name: q, shows: "false" }] } }
    - { do: typeMath, name: dv, value: "a", expect: { showsOf: [{ name: p, shows: "4" }, { name: q, shows: "true" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "independentVariable=\"$iv\""'
            - 'after the load: no info at "variables=\"$dv\""'
            - 'after step 1 (typeMath): no info at "variables=\"$dv\""'
            - 'after step 2 (typeMath): no info at "variables=\"$dv\""'
            - 'after step 3 (typeMath): no info at "independentVariable=\"$iv\""'
            - 'after step 3 (typeMath): no info at "variables=\"$dv\""'
            - 'after step 4 (typeMath): no info at "independentVariable=\"$iv\""'
            - 'after step 5 (typeMath): no info at "independentVariable=\"$iv\""'
            - 'after step 6 (typeMath): no info at "independentVariable=\"$iv\""'
            - 'after step 6 (typeMath): no info at "variables=\"$dv\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "independentVariable=\"$iv\""'
            - 'no info at "variables=\"$dv\""'
```

### odeSystem.initial-conditions: `initialConditions` are the values at the start, 0 unless written

**Statement.** `initialConditions` lists the value of each variable, in order, where the independent
variable is `initialIndependentVariableValue`, 0 unless written. One not listed is 0.

```yaml case
name: some listed, and none
doenetML: |
    <odeSystem name="a" initialConditions="c 3"><rightHandSide>q</rightHandSide><rightHandSide>r</rightHandSide><rightHandSide>s</rightHandSide></odeSystem>
    <odeSystem name="b"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$a.initialConditions | $b.initialConditions</p>
expect:
    showsOf:
        - { name: a, shows: "\\frac{dx}{dt} &= q\\notag\\\\\\frac{dy}{dt} &= r\\notag\\\\\\frac{dz}{dt} &= s\\notag\\\\x(0) &= c\\notag\\\\y(0) &= 3\\notag\\\\z(0) &= 0\\notag" }
        - { name: b, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 0\\notag" }
        - { name: p, shows: "c, 3, 0 | 0" }
```

```yaml case
principle: VALUES-1.2
name: an initial condition from an empty input shows a blank
doenetML: |
    <mathInput name="ic"/>
    <odeSystem name="ode" initialConditions="$ic"><rightHandSide>x</rightHandSide></odeSystem>
expect:
    showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= ＿\\notag" }]
steps:
    - { do: typeMath, name: ic, value: "2", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(0) &= 2\\notag" }] } }
expectedFailures:
    cells:
        ref: "#5560"
        reason: "nothing is shown after the equals sign"
        fails:
            - "after the load: ode shows"
```

```yaml case
name: a start that isn't 0 moves the solution with it
doenetML: |
    <mathInput name="t0" prefill="0"/>
    <odeSystem name="ode" initialConditions="1" initialIndependentVariableValue="$t0"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$ode.initialIndependentVariableValue: <round numDecimals="1">$$(ode.numericalSolution)(12)</round></p>
expect:
    showsOf: [{ name: p, shows: "0: 162754.8" }]
    diagnostics: [{ level: info, marks: 'initialIndependentVariableValue="$t0"' }]
steps:
    - { do: typeMath, name: t0, value: "11", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(11) &= 1\\notag" }, { name: p, shows: "11: 2.7" }] } }
    - { do: typeMath, name: t0, value: "9", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= x\\notag\\\\x(9) &= 1\\notag" }, { name: p, shows: "9: 20.1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "initialIndependentVariableValue=\"$t0\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "initialIndependentVariableValue=\"$t0\""'
```

### odeSystem.display-digits: its display attributes say how its numbers show

**Statement.** `displayDigits`, `avoidScientificNotation` and the other display attributes written on
an `<odeSystem>` say how the numbers of its equations and initial conditions show, and those its
solutions give, as on a `<number>` (INHERITANCE-1.8).

```yaml case
principle: INHERITANCE-1.8
name: displayDigits, from an input
doenetML: |
    <mathInput name="d" prefill="10"/>
    <odeSystem name="ode" displayDigits="$d" initialConditions="9.87654321987654321"><rightHandSide>0.123456789123456789x</rightHandSide></odeSystem>
expect:
    diagnostics: [{ level: info, marks: 'displayDigits="$d"' }]
    showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= 0.1234567891x\\notag\\\\x(0) &= 9.87654322\\notag" }]
steps:
    - { do: typeMath, name: d, value: "2", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= 0.12x\\notag\\\\x(0) &= 9.9\\notag" }] } }
    - { do: typeMath, name: d, value: "14", expect: { showsOf: [{ name: ode, shows: "\\frac{dx}{dt} &= 0.12345678912346x\\notag\\\\x(0) &= 9.8765432198765\\notag" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$d\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$d\""'
```

```yaml case
principle: INHERITANCE-1.8
name: avoidScientificNotation writes a large and a small number out
doenetML: |
    <odeSystem name="a" initialConditions="0.000000000007"><rightHandSide>2000000000000000000000x</rightHandSide></odeSystem>
    <odeSystem name="b" initialConditions="0.000000000007" avoidScientificNotation><rightHandSide>2000000000000000000000x</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: a, shows: "\\frac{dx}{dt} &= 2 10^{21}x\\notag\\\\x(0) &= 7 10^{-12}\\notag" }
        - { name: b, shows: "\\frac{dx}{dt} &= 2000000000000000000000x\\notag\\\\x(0) &= 0.000000000007\\notag" }
expectedFailures:
    cells:
        ref: "#5537"
        reason: "avoidScientificNotation is ignored"
        fails:
            - "after the load: b shows"
```

```yaml case
principle: INHERITANCE-1.8
name: a value of its solution takes its displayDigits
doenetML: |
    <odeSystem name="ode" displayDigits="5" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$$(ode.numericalSolution)(1) $$ode.numericalSolutions[1](1)</p>
    <function name="f" extend="$ode.numericalSolution" hide/><p name="q">$$f(1)</p>
expect:
    showsOf: [{ name: p, shows: "2.7183 2.7183" }, { name: q, shows: "2.7183" }]
expectedFailures:
    cells:
        ref: "#5537"
        reason: "the value has a number's own digits"
        fails:
            - "after the load: p shows"
```

### odeSystem.number: with `number` its first row is numbered as an equation

**Statement.** With `number`, off unless written, a system is an equation numbered with the
document's others: its first row has the number, which is its `equationTag`, and the next numbered
equation the next.

```yaml case
name: a numbered system before a numbered equation
doenetML: |
    <odeSystem name="a" number initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
    <men name="m">y</men>
    <p name="p">$a.equationTag $m.equationTag</p>
expect:
    showsOf:
        - { name: a, shows: "\\frac{dx}{dt} &= x\\tag{1}\\\\x(0) &= 1\\notag" }
        - { name: p, shows: "1 2" }
```

## Solutions

### odeSystem.solution: `numericalSolutions[i]` is the solution for the `i`th variable, a function

**Statement.** `numericalSolutions` has a function of the independent variable for each dependent
variable, computed numerically, to within `tolerance`; `numericalSolution` is the first. Each is
evaluated, `$$ode.numericalSolutions[2](3)`, made into a `<function>` with `extend`, and drawn in a
graph, alone or two as the coordinates of a `<curve>`. It follows the right-hand sides and the
initial conditions as they change, by a drag of a point they are written from among them. An index
after `numericalSolution`, one function, reaches nothing: it is an error (DIAGNOSTICS-2.7,
NAMES-1.3).

```yaml case
principle: [INTERACTION-1.2, SAVING-2.1]
name: an exponential, evaluated in each way and drawn, as its parameter and its start change
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="ic" prefill="1"/><number name="z" fixed hide>0</number>
    <odeSystem name="ode" initialConditions="$ic"><rightHandSide>$a x</rightHandSide></odeSystem>
    <graph><function name="f" extend="$ode.numericalSolution"/><point name="P" x="$z" y="$ic"/></graph>
    <p name="p"><round numDecimals="4">$$f(1)</round> <round numDecimals="4"><evaluate function="$f" input="1"/></round> <round numDecimals="4">$$ode.numericalSolutions[1](1)</round></p>
    <p name="q"><round numDecimals="2">$$f(5)</round></p>
expect:
    diagnostics: [{ level: info, marks: 'y="$ic"' }]
    showsOf: [{ name: p, shows: "2.7183 2.7183 2.7183" }, { name: q, shows: "148.41" }]
    renders: { f: { passesThrough: [[1, 2.71828], [2, 7.38906]] } }
steps:
    - { do: typeMath, name: ic, value: "3", expect: { showsOf: [{ name: p, shows: "8.1548 8.1548 8.1548" }] } }
    - { do: typeMath, name: a, value: "-2", expect: { showsOf: [{ name: p, shows: "0.406 0.406 0.406" }], renders: { f: { passesThrough: [[1, 0.40601], [2, 0.05495]] } } } }
    - { do: drag, name: P, to: [0, -5], expect: { showsOf: [{ name: p, shows: "-0.6767 -0.6767 -0.6767" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "-0.6767 -0.6767 -0.6767" }] } }
    - { do: typeMath, name: ic, value: "0", expect: { showsOf: [{ name: p, shows: "0 0 0" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "y=\"$ic\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "y=\"$ic\""'
```

```yaml case
name: the two solutions of a linear system
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="b" prefill="3"/>
    <odeSystem name="ode" initialConditions="$a $b"><rightHandSide>-0.2y</rightHandSide><rightHandSide>0.1x + 0.3y</rightHandSide></odeSystem>
    <setup><function name="f1" extend="$ode.numericalSolutions[1]"/><function name="f2" extend="$ode.numericalSolutions[2]"/></setup>
    <graph><curve name="c" parMin="0" parMax="10"><function>$f1</function><function>$f2</function></curve><point name="P" x="$a" y="$b"/></graph>
    <p name="p"><round numDecimals="3">$$f1(2)</round> <round numDecimals="3">$$f2(2)</round> <round numDecimals="3">$$f1(10)</round> <round numDecimals="3">$$f2(10)</round></p>
expect:
    diagnostics: [{ level: info, marks: 'x="$a"' }, { level: info, marks: 'y="$b"' }]
    showsOf: [{ name: p, shows: "-0.672 5.557 -29.977 40.85" }]
    renders: { c: { passesThrough: [[1, 3], [-0.6716, 5.5572]] } }
steps:
    - { do: typeMath, name: a, value: "3", expect: {} }
    - { do: typeMath, name: b, value: "-1", expect: { showsOf: [{ name: p, shows: "3.394 -0.951 3.484 1.952" }] } }
    - { do: drag, name: P, to: [-5, 2], expect: { showsOf: [{ name: p, shows: "-5.837 2.172 -8.921 0.766" }], renders: { c: { passesThrough: [[-5, 2], [-5.8366, 2.1724]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "x=\"$a\""'
            - 'no info at "y=\"$b\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "x=\"$a\""'
            - 'no info at "y=\"$b\""'
```

```yaml case
name: the solutions written in a curve, each extended there with a name
doenetML: |
    <odeSystem name="ode" initialConditions="1 3"><rightHandSide>-0.2y</rightHandSide><rightHandSide>0.1x + 0.3y</rightHandSide></odeSystem>
    <graph><curve name="c" parMin="0" parMax="10"><function name="f1" extend="$ode.numericalSolutions[1]"/><function name="f2" extend="$ode.numericalSolutions[2]"/></curve></graph>
    <p name="p"><round numDecimals="3">$$f1(2)</round> <round numDecimals="3">$$f2(2)</round></p>
expect:
    showsOf: [{ name: p, shows: "-0.672 5.557" }]
    renders: { c: { passesThrough: [[1, 3], [-0.6716, 5.5572]] } }
expectedFailures:
    cells:
        ref: "#5539, #5263"
        reason: "a function in a curve takes no extend and no name"
        fails:
            - "after the load: p shows"
            - "after the load: renders c: passesThrough"
            - 'after the load: unexpected error cells-unsupported-attribute at "name=\"f1\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "extend=\"$ode.numericalSolutions[1]\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "name=\"f2\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "extend=\"$ode.numericalSolutions[2]\""'
            - 'after the load: unexpected error doenet-e0104 at "$$f1(2)"'
            - 'after the load: unexpected error doenet-e0104 at "$$f2(2)"'
```

```yaml case
name: a right-hand side that reads the independent variable, and a system that isn't linear
doenetML: |
    <odeSystem name="a" initialConditions="1"><rightHandSide>2t</rightHandSide></odeSystem>
    <odeSystem name="b" variables="theta omega" initialConditions="0.1 0"><rightHandSide>omega</rightHandSide><rightHandSide>-sin(theta)</rightHandSide></odeSystem>
    <p name="p"><round numDecimals="4">$$a.numericalSolutions[1](3)</round> <round numDecimals="3">$$b.numericalSolutions[1](1)</round></p>
expect:
    showsOf: [{ name: p, shows: "10 0.054" }]
```

```yaml case
principle: [NAMES-1.3, DIAGNOSTICS-2.7]
name: an index after numericalSolution is an error, and one after numericalSolutions picks a solution
doenetML: |
    <odeSystem name="ode" initialConditions="1 3"><rightHandSide>-0.2y</rightHandSide><rightHandSide>0.1x + 0.3y</rightHandSide></odeSystem>
    <p name="p"><round numDecimals="3">$$ode.numericalSolutions[2](2)</round></p>
    <p name="q">$ode.numericalSolution[2]</p>
expect:
    showsOf: [{ name: p, shows: "5.557" }, { name: q, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: "$ode.numericalSolution[2]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the index is a blank with a warning, not an error"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$ode.numericalSolution[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$ode.numericalSolution[2]"'
    cells:
        ref: "#5537"
        reason: "the index is a blank with no diagnostic"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$ode.numericalSolution[2]"'
```

### odeSystem.limits: `chunkSize`, `tolerance` and `maxIterations` say how far it is solved

**Statement.** A solution is computed from the start on, in stretches of the independent variable
`chunkSize` long, 10 unless written, each to within `tolerance`, a relative error, 0.000001 unless
written, in at most `maxIterations` steps, 1000 unless written. Where a stretch would take more
steps the solution ends: past there it is `NaN`, as it is before the start. Where it can't be
computed because something it is computed from is blank (a right-hand side, an initial condition, a
variable or the start), it is a blank past the start, not `NaN` (VALUES-2.3), and with a blank start
everywhere. More iterations, shorter stretches or a larger tolerance take it further. One of the
three settings that isn't a number is an error at it, read as not written (DIAGNOSTICS-2.8). A blank
one, as an empty input gives, is read as not written too.

```yaml case
principle: VALUES-2.3
name: a solution past where it can be computed, and each way to reach there
doenetML: |
    <mathInput name="T" prefill="10"/><mathInput name="tol" parseScientificNotation prefill="1E-6"/><mathInput name="mi" prefill="1000"/><mathInput name="cs" prefill="10"/>
    <odeSystem name="ode" initialConditions="1" maxIterations="$mi" tolerance="$tol" chunkSize="$cs"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p"><number displayDigits="6">$$(ode.numericalSolution)($T)</number></p>
expect:
    showsOf: [{ name: p, shows: "22026.5" }]
    diagnostics:
        - { level: info, marks: 'maxIterations="$mi"' }
        - { level: info, marks: 'tolerance="$tol"' }
        - { level: info, marks: 'chunkSize="$cs"' }
steps:
    - { do: typeMath, name: T, value: "20", expect: { showsOf: [{ name: p, shows: "NaN" }] } }
    - { do: typeMath, name: mi, value: "2000", expect: { showsOf: [{ name: p, shows: "485165000" }] } }
    - { do: typeMath, name: tol, value: "1E-8", expect: { showsOf: [{ name: p, shows: "NaN" }] } }
    - { do: typeMath, name: mi, value: "5000", expect: { showsOf: [{ name: p, shows: "485165000" }] } }
    - { do: typeMath, name: mi, value: "1000", expect: { showsOf: [{ name: p, shows: "NaN" }] } }
    - { do: typeMath, name: cs, value: "1", expect: { showsOf: [{ name: p, shows: "485165000" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxIterations=\"$mi\""'
            - 'no info at "tolerance=\"$tol\""'
            - 'no info at "chunkSize=\"$cs\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxIterations=\"$mi\""'
            - 'no info at "tolerance=\"$tol\""'
            - 'no info at "chunkSize=\"$cs\""'
```

```yaml case
name: a smaller tolerance, from an input, gives a solution nearer the exact one
doenetML: |
    <mathInput name="tol" parseScientificNotation prefill="1E-6"/>
    <odeSystem name="ode" initialConditions="1" tolerance="$tol"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p"><round numDecimals="3">$$(ode.numericalSolution)(5)</round></p><p name="q"><round numDecimals="7">$$(ode.numericalSolution)(5)</round></p>
expect:
    showsOf: [{ name: p, shows: "148.413" }]
    diagnostics: [{ level: info, marks: 'tolerance="$tol"' }]
steps:
    - { do: typeMath, name: tol, value: "1E-10", expect: { showsOf: [{ name: p, shows: "148.413" }, { name: q, shows: "148.4131591" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "tolerance=\"$tol\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "tolerance=\"$tol\""'
```

```yaml case
name: before the start, with a right-hand side of an unknown, and at the start of each
doenetML: |
    <odeSystem name="a" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
    <odeSystem name="b" initialConditions="4"><rightHandSide>k x</rightHandSide></odeSystem>
    <p name="p">$$a.numericalSolutions[1](-1) $$a.numericalSolutions[1](0) $$b.numericalSolutions[1](1) $$b.numericalSolutions[1](0)</p>
expect:
    showsOf: [{ name: p, shows: "NaN 1 NaN 4" }]
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a chunkSize that is no number is an error, read as not written
doenetML: |
    <odeSystem name="o" initialConditions="1" chunkSize="x"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$$(o.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "2.72" }]
    diagnostics: [{ level: error, marks: 'chunkSize="x"' }]
expectedFailures:
    js:
        ref: "#5571"
        reason: "the document does not load"
        fails:
            - "does not load: Error: workspace.calculatedNumericSolutions[chunk] is not a function"
    cells:
        ref: "#5571"
        reason: "the value is NaN, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "chunkSize=\"x\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a maxIterations that is no number is an error, read as not written
doenetML: |
    <odeSystem name="o" initialConditions="1" maxIterations="x"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$$(o.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "2.72" }]
    diagnostics: [{ level: error, marks: 'maxIterations="x"' }]
expectedFailures:
    js:
        ref: "#5571"
        reason: "the value is NaN, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "maxIterations=\"x\""'
    cells:
        ref: "#5571"
        reason: "the value is NaN, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "maxIterations=\"x\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a tolerance that is no number is an error, read as not written
doenetML: |
    <odeSystem name="o" initialConditions="1" tolerance="x"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$$(o.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "2.72" }]
    diagnostics: [{ level: error, marks: 'tolerance="x"' }]
expectedFailures:
    js:
        ref: "#5571"
        reason: "no error"
        fails:
            - 'after the load: no error at "tolerance=\"x\""'
    cells:
        ref: "#5571"
        reason: "no error"
        fails:
            - 'after the load: no error at "tolerance=\"x\""'
```

```yaml case
principle: VALUES-2.3
name: a blank parameter or initial condition gives a blank, and a symbol NaN
doenetML: |
    <mathInput name="a"/><mathInput name="ic" prefill="1"/>
    <odeSystem name="ode" initialConditions="$ic"><rightHandSide>$a x</rightHandSide></odeSystem>
    <p name="p">$$(ode.numericalSolution)(0) $$(ode.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "1 ＿" }]
steps:
    - { do: typeMath, name: a, value: "1", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: a, value: "q", expect: { showsOf: [{ name: p, shows: "1 NaN" }] } }
    - { do: typeMath, name: a, value: "1", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: ic, value: "", expect: { showsOf: [{ name: p, shows: "＿ ＿" }] } }
    - { do: typeMath, name: ic, value: "1", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
expectedFailures:
    js:
        ref: "#5590"
        reason: "it is NaN while what it is computed from is blank"
        fails:
            - "after the load: p shows"
            - "after step 4 (typeMath): p shows"
    cells:
        ref: "#5590"
        reason: "it is NaN while what it is computed from is blank"
        fails:
            - "after the load: p shows"
            - "after step 4 (typeMath): p shows"
```

```yaml case
principle: VALUES-2.3
name: a blank variable gives a blank, and one that can't be a variable NaN
doenetML: |
    <mathInput name="v" prefill="x"/><mathInput name="iv" prefill="t"/>
    <odeSystem name="ode" initialConditions="1" variables="$v" independentVariable="$iv"><rightHandSide>$v</rightHandSide></odeSystem>
    <p name="p">$$(ode.numericalSolution)(0) $$(ode.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "1 2.72" }]
    diagnostics: [{ level: info, marks: 'variables="$v"' }, { level: info, marks: 'independentVariable="$iv"' }]
steps:
    - { do: typeMath, name: v, value: "", expect: { showsOf: [{ name: p, shows: "1 ＿" }] } }
    - { do: typeMath, name: v, value: "1", expect: { showsOf: [{ name: p, shows: "1 NaN" }] } }
    - { do: typeMath, name: v, value: "x", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: iv, value: "", expect: { showsOf: [{ name: p, shows: "1 ＿" }] } }
    - { do: typeMath, name: iv, value: "1", expect: { showsOf: [{ name: p, shows: "1 NaN" }] } }
expectedFailures:
    js:
        ref: "#3949, #5590"
        reason: "no info at load where a reader could cause it; it is NaN while what it is computed from is blank"
        fails:
            - 'after the load: no info at "variables=\"$v\""'
            - 'after the load: no info at "independentVariable=\"$iv\""'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): no info at "independentVariable=\"$iv\""'
            - 'after step 2 (typeMath): no info at "independentVariable=\"$iv\""'
            - 'after step 3 (typeMath): no info at "variables=\"$v\""'
            - 'after step 3 (typeMath): no info at "independentVariable=\"$iv\""'
            - "after step 4 (typeMath): p shows"
            - 'after step 4 (typeMath): no info at "variables=\"$v\""'
            - 'after step 5 (typeMath): no info at "variables=\"$v\""'
    cells:
        ref: "#5180, #5590"
        reason: "no info at load where a reader could cause it; it is NaN while what it is computed from is blank"
        fails:
            - 'no info at "variables=\"$v\""'
            - 'no info at "independentVariable=\"$iv\""'
            - "after step 1 (typeMath): p shows"
            - "after step 4 (typeMath): p shows"
```

```yaml case
principle: [VALUES-2.3, DIAGNOSTICS-2.8]
name: a blank start gives a blank, and a blank maxIterations or tolerance is read as not written
doenetML: |
    <mathInput name="t0" prefill="0"/><mathInput name="mi" prefill="1000"/><mathInput name="tol" prefill="0.000001"/>
    <odeSystem name="ode" initialConditions="1" initialIndependentVariableValue="$t0" maxIterations="$mi" tolerance="$tol"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$$(ode.numericalSolution)(0) $$(ode.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "1 2.72" }]
    diagnostics: [{ level: info, marks: 'initialIndependentVariableValue="$t0"' }, { level: info, marks: 'maxIterations="$mi"' }, { level: info, marks: 'tolerance="$tol"' }]
steps:
    - { do: typeMath, name: t0, value: "", expect: { showsOf: [{ name: p, shows: "＿ ＿" }] } }
    - { do: typeMath, name: t0, value: "0", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: mi, value: "1000", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: tol, value: "", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
expectedFailures:
    js:
        ref: "#3949, #5590, #5571"
        reason: "no info at load where a reader could cause it; it is NaN while the start is blank, and while maxIterations is"
        fails:
            - 'no info at "initialIndependentVariableValue=\"$t0\""'
            - 'no info at "maxIterations=\"$mi\""'
            - 'no info at "tolerance=\"$tol\""'
            - "after step 1 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
    cells:
        ref: "#5180, #5590, #5571"
        reason: "no info at load where a reader could cause it; it is NaN while the start is blank, and while maxIterations is"
        fails:
            - 'no info at "initialIndependentVariableValue=\"$t0\""'
            - 'no info at "maxIterations=\"$mi\""'
            - 'no info at "tolerance=\"$tol\""'
            - "after step 1 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a blank chunkSize is read as not written
doenetML: |
    <mathInput name="cs" prefill="10"/>
    <odeSystem name="ode" initialConditions="1" chunkSize="$cs"><rightHandSide>x</rightHandSide></odeSystem>
    <p name="p">$$(ode.numericalSolution)(0) $$(ode.numericalSolution)(1)</p>
expect:
    showsOf: [{ name: p, shows: "1 2.72" }]
    diagnostics: [{ level: info, marks: 'chunkSize="$cs"' }]
steps:
    - { do: typeMath, name: cs, value: "", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
    - { do: typeMath, name: cs, value: "5", expect: { showsOf: [{ name: p, shows: "1 2.72" }] } }
expectedFailures:
    js:
        ref: "#3949, #5571"
        reason: "no info at load where a reader could cause it; the core refuses the change"
        fails:
            - 'after the load: no info at "chunkSize=\"$cs\""'
            - 'after step 1 (typeMath): Error: The core refused the action "updateValue": workspace.calculatedNumericSolutions[chunk] is not a function'
    cells:
        ref: "#5180, #5571"
        reason: "no info at load where a reader could cause it; it is NaN while chunkSize is blank"
        fails:
            - 'no info at "chunkSize=\"$cs\""'
            - "after step 1 (typeMath): p shows"
```

## Properties

### odeSystem.properties: its right-hand sides, initial conditions, variables and settings

**Statement.** `rightHandSides`, also `rhss`, `initialConditions` and `variables` are lists, one
entry per equation, read whole or by an index (PROPERTIES-1.5); `rightHandSide`, also `rhs`, and
`initialCondition` are the first of each. `independentVariable`, `initialIndependentVariableValue`,
`chunkSize`, `tolerance`, `maxIterations`, `hideInitialCondition` and `number` are the attributes'
values (PROPERTIES-2.1).

```yaml case
name: the lists, their entries and their first, and another system written from them
doenetML: |
    <odeSystem name="ode" initialConditions="c 3"><rightHandSide>a*x*y+z</rightHandSide><rightHandSide>x/y</rightHandSide></odeSystem>
    <p name="p">$ode.rhss | $ode.rightHandSides | $ode.rhs | $ode.rightHandSide | $ode.rhss[2]</p>
    <p name="q">$ode.initialConditions | $ode.initialCondition | $ode.initialConditions[2] | $ode.variables | $ode.variables[2]</p>
    <odeSystem name="swap" initialConditions="$ode.initialConditions"><rightHandSide>$ode.rhss[2]</rightHandSide><rightHandSide>$ode.rhss[1]</rightHandSide></odeSystem>
expect:
    showsOf:
        - { name: p, shows: "axy+z, \\frac{x}{y} | axy+z, \\frac{x}{y} | axy+z | axy+z | \\frac{x}{y}" }
        - { name: q, shows: "c, 3 | c | 3 | x, y | y" }
        - { name: swap, shows: "\\frac{dx}{dt} &= \\frac{x}{y}\\notag\\\\\\frac{dy}{dt} &= axy+z\\notag\\\\x(0) &= c\\notag\\\\y(0) &= 3\\notag" }
```

```yaml case
principle: PROPERTIES-2.1
name: the settings, not written and written
doenetML: |
    <setup><odeSystem name="a"><rightHandSide>x</rightHandSide></odeSystem><odeSystem name="b" independentVariable="s" initialIndependentVariableValue="2" chunkSize="5" tolerance="0.01" maxIterations="50" hideInitialCondition number><rightHandSide>x</rightHandSide></odeSystem></setup>
    <p name="p">$a.independentVariable $a.initialIndependentVariableValue $a.chunkSize $a.tolerance $a.maxIterations $a.hideInitialCondition $a.number</p>
    <p name="q">$b.independentVariable $b.initialIndependentVariableValue $b.chunkSize $b.tolerance $b.maxIterations $b.hideInitialCondition $b.number</p>
expect:
    showsOf:
        - { name: p, shows: "t 0 10 0.000001 1000 false false" }
        - { name: q, shows: "s 2 5 0.01 50 true true" }
```
