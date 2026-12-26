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
        c: { kind: curve, label: clamp 1 }
```

## Open items

- **A `lowerValue` above `upperValue`**: not stated. Both cores give the lower bound everywhere,
  where a clampNumber's bounds that can't work are an error (clampNumber.impossible).
- **`$c.formula`, and a clampFunction written outside a graph**: not stated. The JavaScript core
  shows a blank for the formula; the cells core a formula built with absolute values.
- **The points a clampFunction is drawn through**: not checked. The JavaScript core sends its curve
  with no heights a case can read.
- **`numInputs`**: not stated; a function of several inputs is not stated by the function spec yet.
