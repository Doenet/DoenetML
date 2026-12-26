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

## Open items

- **A `lowerValue` at or above `upperValue`**: not stated, where a wrapNumberPeriodic's bounds that
  can't work are an error (wrapNumberPeriodic.impossible).
- **`$w.formula`, and a wrapFunctionPeriodic written outside a graph**: not stated.
- **The points a wrapFunctionPeriodic is drawn through**: not checked. The JavaScript core sends its
  curve with no heights a case can read.
- **`domain`**: not stated. On the JavaScript core it limits the curve drawn but not an
  evaluation (`$$w(3)` with `domain="[-2,2]"` is a number); the cells core refuses it, with an error.
- **`numInputs`**: not stated; a function of several inputs is not stated by the function spec yet.
