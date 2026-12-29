# `<clampFunction>`

What a `<clampFunction>` makes: a function whose values are its function's, held between two
bounds. This is a tag spec ([README](README.md)): each statement has an id from what it says, and
under it the cases that check it, run on the JavaScript core and the cells core.

A clampFunction is a function, so what the [`<function>`](function.md) spec states of evaluating
and drawing a function holds of it: an evaluation `$$c(2)` (function.evaluate), a curve in a graph
(function.graph). The cases read it as the function spec's do: an evaluation written in a
paragraph, a clampFunction in a `<setup>` or a graph.

## The value

### clampFunction.value: its function's value, or the nearer bound when it is outside them

**Statement.** A clampFunction's content is a function, or a reference to one, symbolic or
numerical (`symbolic="false"`). Its value at an input is its function's value there, clamped
between `lowerValue` and `upperValue` as a clampNumber clamps (clampNumber.value): that value when
it lies between them, else the nearer bound; the bounds are `0` and `1` when not written. It has
its function's variables. A `<label>` child labels it (INHERITANCE-1.9). What `$c.formula` gives
is not stated.

```yaml case
name: with the bounds 0 and 1, and with bounds written
doenetML: |
    <setup>
      <function name="f">x^3</function>
      <clampFunction name="c1">$f</clampFunction>
      <clampFunction name="c2" lowerValue="-3" upperValue="5">$f</clampFunction>
      <function name="g" variable="t">t^3</function>
      <clampFunction name="c3">$g</clampFunction>
    </setup>
    <p name="p">$$c1(-2) $$c1(0.5) $$c1(2)|$$c2(-2) $$c2(1.2) $$c2(2)|$$c3(0.5)</p>
expect:
    showsOf:
        - { name: p, shows: "0 0.125 1|-3 1.73 5|0.125" }
    references:
        - { ref: $c3.variables, value: [t] }
```

```yaml case
principle: [function.graph, INHERITANCE-1.9]
name: of a numerical function, drawn in a graph with its label
doenetML: |
    <graph>
      <function name="f" symbolic="false">x^3</function>
      <clampFunction name="c">$f<label>clamp 1</label></clampFunction>
      <clampFunction name="c2" lowerValue="-3" upperValue="5">$f</clampFunction>
    </graph>
    <p name="p">$$c(-2) $$c(0.5) $$c(2)|$$c2(-2) $$c2(1.2) $$c2(2)</p>
expect:
    shows: "[graph: curve, curve, curve] 0 0.125 1|-3 1.73 5"
    renders:
        c: { kind: curve, label: clamp 1, passesThrough: [[-2, 0], [2, 1]] }
        c2: { passesThrough: [[-2, -3], [3, 5]] }
```

## Bounds that can't work

### clampFunction.impossible: a lowerValue above upperValue can't work

**Statement.** When the DoenetML shows `lowerValue` above `upperValue`, a default included, it is an
error at load, at the clampFunction, with an error box in its place, as for a clampNumber
(clampNumber.impossible). Equal bounds can work: every value is that bound.

```yaml case
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-1.2]
name: a lowerValue above upperValue, written or by default, is an error, with an error box in its place
doenetML: |
    <setup><function name="f">x^3</function><clampFunction name="c" lowerValue="3" upperValue="3">$f</clampFunction></setup>
    <p>a|<clampFunction lowerValue="5" upperValue="1">$f</clampFunction>|<clampFunction lowerValue="10">$f</clampFunction>|$$c(1) $$c(5)</p>
expect:
    shows: "a|⟦⟧|⟦⟧|3 3"
    diagnostics:
        - { level: error, marks: '<clampFunction lowerValue="5" upperValue="1">$f</clampFunction>' }
        - { level: error, marks: '<clampFunction lowerValue="10">$f</clampFunction>' }
expectedFailures:
    js:
        ref: "#5195"
        reason: "no error; a blank is shown"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<clampFunction lowerValue=\"5\" upperValue=\"1\">$f</clampFunction>"'
            - 'after the load: no error at "<clampFunction lowerValue=\"10\">$f</clampFunction>"'
    cells:
        ref: "#5195"
        reason: "no error; a blank is shown"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<clampFunction lowerValue=\"5\" upperValue=\"1\">$f</clampFunction>"'
            - 'after the load: no error at "<clampFunction lowerValue=\"10\">$f</clampFunction>"'
```

## Open items

- **`$c.formula`, and a clampFunction written outside a graph**: not stated. The JavaScript core
  shows a blank for the formula; the cells core a formula built with absolute values.
- **`numInputs` written on a clampFunction**: not stated.
- **`domain` written on a clampFunction**: not stated. The JavaScript core limits the curve by it but not
  the values; the cells core refuses it, with an error (#5196, of a wrapFunctionPeriodic).
