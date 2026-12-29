# `<wrapFunctionPeriodic>`

What a `<wrapFunctionPeriodic>` makes: a function whose values are its function's, wrapped into an
interval as periodic values. This is a tag spec ([README](README.md)): each statement has an id
from what it says, and under it the cases that check it, run on the JavaScript core and the cells
core.

A wrapFunctionPeriodic is a function, so what the [`<function>`](function.md) spec states of
evaluating and drawing a function holds of it: an evaluation `$$w(2)` (function.evaluate), a curve
in a graph (function.graph). The cases read it as the function spec's do: an evaluation written in
a paragraph, a wrapFunctionPeriodic in a `<setup>` or a graph.

## The value

### wrapFunctionPeriodic.value: its function's value moved by whole periods to lie from the lower bound up to the upper

**Statement.** A wrapFunctionPeriodic's content is a function, or a reference to one, symbolic or
numerical (`symbolic="false"`). Its value at an input is its function's value there, wrapped as a
wrapNumberPeriodic wraps (wrapNumberPeriodic.value): moved by a whole number of periods, the
distance from `lowerValue` to `upperValue`, to lie from `lowerValue`, included, up to `upperValue`,
not included; the bounds are `0` and `1` when not written. It has its function's variables.

```yaml case
name: with the bounds 0 and 1, and with bounds written
doenetML: |
    <setup>
      <function name="f">x^3</function>
      <wrapFunctionPeriodic name="w1">$f</wrapFunctionPeriodic>
      <wrapFunctionPeriodic name="w2" lowerValue="-2" upperValue="3">$f</wrapFunctionPeriodic>
      <function name="g" variable="t">t^3</function>
      <wrapFunctionPeriodic name="w3">$g</wrapFunctionPeriodic>
    </setup>
    <p name="p">$$w1(-1.2) $$w1(0.5) $$w1(1.2)|$$w2(-2) $$w2(1.2) $$w2(2)|$$w3(1.2)</p>
expect:
    showsOf:
        - { name: p, shows: "0.272 0.125 0.728|2 1.73 -2|0.728" }
    references:
        - { ref: $w3.variables, value: [t] }
```

```yaml case
principle: function.graph
name: of a numerical function, drawn in a graph
doenetML: |
    <graph>
      <function name="f" symbolic="false">x^3</function>
      <wrapFunctionPeriodic name="w">$f</wrapFunctionPeriodic>
      <wrapFunctionPeriodic name="w2" lowerValue="-2" upperValue="3">$f</wrapFunctionPeriodic>
    </graph>
    <p name="p">$$w(-1.2) $$w(0.5) $$w(1.2)|$$w2(-2) $$w2(1.2) $$w2(2)</p>
expect:
    shows: "[graph: curve, curve, curve] 0.272 0.125 0.728|2 1.73 -2"
    renders:
        w: { kind: curve }
```

### wrapFunctionPeriodic.domain: `domain` limits its values and its curve

**Statement.** `domain` written on a wrapFunctionPeriodic limits it as it does any function
(function.domain): outside it the function has no value, and its curve is drawn over it only.

```yaml case
principle: function.domain
name: evaluated within its domain and outside it, and drawn over it
doenetML: |
    <graph><function name="f">x^3</function><wrapFunctionPeriodic name="w" upperValue="10" domain="[-2,2]">$f</wrapFunctionPeriodic></graph>
    <p name="p">$$w(1) $$w(2) $$w(-2)|$$w(3) $$w(-3)</p>
expect:
    showsOf: [{ name: p, shows: "1 8 2|＿ ＿" }]
    renders:
        w: { extent: [-2, 2], passesThrough: [[1, 1], [3, null]] }
expectedFailures:
    js:
        ref: "#5196"
        reason: "domain limits the curve only"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5196"
        reason: "domain is refused"
        fails:
            - "after the load: p shows"
            - "after the load: renders w: extent"
            - "after the load: renders w: passesThrough"
            - 'after the load: unexpected error cells-unsupported-attribute at "domain=\"[-2,2]\""'
```

## Bounds that can't work

### wrapFunctionPeriodic.impossible: a lowerValue at or above upperValue can't work

**Statement.** When the DoenetML shows `lowerValue` above `upperValue`, or equal to it, a default
included, it is an error at load, at the wrapFunctionPeriodic, with an error box in its place, as
for a wrapNumberPeriodic (wrapNumberPeriodic.impossible).

```yaml case
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-1.2]
name: a lowerValue above upperValue or equal to it, written or by default, is an error, with an error box in its place
doenetML: |
    <setup><function name="f">x^3</function></setup>
    <p>a|<wrapFunctionPeriodic lowerValue="5" upperValue="1">$f</wrapFunctionPeriodic>|<wrapFunctionPeriodic lowerValue="3" upperValue="3">$f</wrapFunctionPeriodic>|<wrapFunctionPeriodic lowerValue="1">$f</wrapFunctionPeriodic></p>
expect:
    shows: "a|⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: '<wrapFunctionPeriodic lowerValue="5" upperValue="1">$f</wrapFunctionPeriodic>' }
        - { level: error, marks: '<wrapFunctionPeriodic lowerValue="3" upperValue="3">$f</wrapFunctionPeriodic>' }
        - { level: error, marks: '<wrapFunctionPeriodic lowerValue="1">$f</wrapFunctionPeriodic>' }
expectedFailures:
    js:
        ref: "#5195"
        reason: "no error; a blank is shown"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<wrapFunctionPeriodic lowerValue=\"5\" upperValue=\"1\">$f</wrapFunctionPeriodic>"'
            - 'after the load: no error at "<wrapFunctionPeriodic lowerValue=\"3\" upperValue=\"3\">$f</wrapFunctionPeriodic>"'
            - 'after the load: no error at "<wrapFunctionPeriodic lowerValue=\"1\">$f</wrapFunctionPeriodic>"'
    cells:
        ref: "#5195"
        reason: "no error; a blank is shown"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<wrapFunctionPeriodic lowerValue=\"5\" upperValue=\"1\">$f</wrapFunctionPeriodic>"'
            - 'after the load: no error at "<wrapFunctionPeriodic lowerValue=\"3\" upperValue=\"3\">$f</wrapFunctionPeriodic>"'
            - 'after the load: no error at "<wrapFunctionPeriodic lowerValue=\"1\">$f</wrapFunctionPeriodic>"'
```

## Open items

- **`$w.formula`, and a wrapFunctionPeriodic written outside a graph**: not stated.
- **`numInputs` written on a wrapFunctionPeriodic**: not stated.
