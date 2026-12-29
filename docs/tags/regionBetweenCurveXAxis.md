# `<regionBetweenCurveXAxis>`

What a `<regionBetweenCurveXAxis>` does: which region it is, between one function's graph and the
x-axis over an interval, the properties it gives, and how it holds a point constrained to it. This
is a tag spec ([README](README.md)): each statement has an id from what it says,
`regionBetweenCurveXAxis.region`, and under it the cases that check it, run on the JavaScript core
and the cells core. The statements are grouped under headings that carry no id. It is
[`<regionBetweenCurves>`](regionBetweenCurves.md) with the x-axis, `y = 0`, as its second curve;
what every graphical object and every constraint shares is stated by the principles and by
`<point>`.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws; `renders` is what a point in a graph is drawn as; a reference check is a reference's exact
`value`, written at the end of the document without changing it. A region has no `renders`
description yet: how it is shaded isn't checked.

## The region

### regionBetweenCurveXAxis.region: the region between a function's graph and the x-axis

**Statement.** A `<regionBetweenCurveXAxis>` is the region between the graph of the function its
`function` names and the x-axis, over the interval its `boundaryValues` give, two numbers, `0 1`
unless written, in either order. `boundaryValues` is a property, the attribute's value
(PROPERTIES-2.1), and an attribute written on an extend replaces the source's (REFERENCES-1.5). Its
style is described as a `region` (INHERITANCE-1.14). In a graph it is listed among the kinds as
`regionBetweenCurveXAxis`. A reference to one, `$r`, is another such region (REFERENCES-1.2); in a
graph it is drawn there too. A region can't be without a `function`: one with none written is an
error at the region, with an error box in its place (DIAGNOSTICS-2.1), and a point constrained to it stays
where it is. `boundaryValues` that aren't two numbers, and a region outside a graph, are as
regionBetweenCurves.diagnostics states.

```yaml case
name: the default interval, one written, and an extend
doenetML: |
    <graph>
      <function name="f">x^2</function>
      <regionBetweenCurveXAxis name="r" function="$f"/>
      <regionBetweenCurveXAxis name="s" function="$f" boundaryValues="-3 8" styleNumber="2"/>
      <regionBetweenCurveXAxis name="s2" extend="$s" boundaryValues="0 3"/>
    </graph>
    <p name="o">$r.boundaryValues|$s.boundaryValues|$s2.boundaryValues|$r.styleDescriptionWithNoun|$s.styleDescriptionWithNoun</p>
expect:
    shows: "[graph: curve, regionBetweenCurveXAxis, regionBetweenCurveXAxis, regionBetweenCurveXAxis] 0, 1|-3, 8|0, 3|blue region|red region"
    references:
        - { ref: "$r.boundaryValues[1]", value: 0 }
        - { ref: "$r.boundaryValues[2]", value: 1 }
        - { ref: "$s2.boundaryValues[2]", value: 3 }
```

```yaml case
principle: REFERENCES-1.2
name: a reference to the region in another graph is a region there
doenetML: |
    <graph>
      <function name="f">x</function>
      <regionBetweenCurveXAxis name="r" function="$f" boundaryValues="1 3"/>
    </graph>
    <graph>$r</graph>
expect:
    shows: "[graph: curve, regionBetweenCurveXAxis] [graph: regionBetweenCurveXAxis]"
expectedFailures:
    cells:
        ref: "#4960"
        reason: "a bare reference to the region is an error, with an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$r"'
```

```yaml case
name: no function is an error at the region
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph><regionBetweenCurveXAxis name="r"/><point name="P">(3,4)</point></graph>
expect: { shows: "[graph: point] ⟦⟧", diagnostics: [{ level: error, marks: '<regionBetweenCurveXAxis name="r"/>' }] }
expectedFailures:
    js:
        ref: "#5235"
        reason: "no region, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<regionBetweenCurveXAxis name=\"r\"/>"'
    cells:
        ref: "#5235"
        reason: "no region, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<regionBetweenCurveXAxis name=\"r\"/>"'
```

```yaml case
name: boundaryValues that isn't two numbers is an error at it, and one written empty is read as not written, with a warning
principle: [regionBetweenCurves.diagnostics, DIAGNOSTICS-2.8]
doenetML: |
    <setup><function name="f">x</function></setup>
    <graph><regionBetweenCurveXAxis name="a" function="$f" boundaryValues="3"/><regionBetweenCurveXAxis name="b" function="$f" boundaryValues="1 2 3"/><regionBetweenCurveXAxis name="c" function="$f" boundaryValues="a 2"/><regionBetweenCurveXAxis name="d" function="$f" boundaryValues=""/></graph>
    <p name="p">$a.boundaryValues; $b.boundaryValues; $c.boundaryValues; $d.boundaryValues</p>
expect: { showsOf: [{ name: p, shows: "0, 1; 0, 1; 0, 1; 0, 1" }], diagnostics: [{ level: error, marks: 'boundaryValues="3"' }, { level: error, marks: 'boundaryValues="1 2 3"' }, { level: error, marks: 'boundaryValues="a 2"' }, { level: warning, marks: 'boundaryValues=""' }] }
expectedFailures:
    js:
        ref: "#5234, #5247"
        reason: "read as written, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "boundaryValues=\"3\""'
            - 'after the load: no error at "boundaryValues=\"1 2 3\""'
            - 'after the load: no error at "boundaryValues=\"a 2\""'
            - 'after the load: no warning at "boundaryValues=\"\""'
    cells:
        ref: "#5234, #5247"
        reason: "an error at the region for another count, which has no boundaryValues then, and no diagnostic for an empty one"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "boundaryValues=\"3\""'
            - 'after the load: no error at "boundaryValues=\"1 2 3\""'
            - 'after the load: no warning at "boundaryValues=\"\""'
            - 'after the load: unexpected error cells-unsupported at "<regionBetweenCurveXAxis name=\"a\" function=\"$f\" boundaryValues=\"3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<regionBetweenCurveXAxis name=\"b\" function=\"$f\" boundaryValues=\"1 2 3\"/>"'
```

## Constraining a point

### regionBetweenCurveXAxis.constraint: a point constrained to the region is held in it

**Statement.** The region is an object a point can be constrained to, and `<constrainTo>` holds the
point in it as regionBetweenCurves.constraint states, with the x-axis as the second function: its
`x` is put into the interval, then its `y` between the function's value at that `x` and 0. A point
inside stays where it is. A point with a coordinate that is a blank, or isn't a number, keeps its
coordinates: it isn't constrained until the coordinate is a number. The constraint follows what the
region is written from, and an extend of the region holds a point as the region it is.

```yaml case
name: points held between y = x - 2 and the x-axis, over an interval written backward
doenetML: |
    <mathInput name="mi"/>
    <graph>
      <function name="f">x-2</function>
      <regionBetweenCurveXAxis name="r" function="$f" boundaryValues="4 0"/>
      <regionBetweenCurveXAxis name="r2" extend="$r" boundaryValues="0 3"/>
      <point name="A">(1,5)<constrainTo>$r</constrainTo></point>
      <point name="B">(3,5)<constrainTo>$r</constrainTo></point>
      <point name="C">(9,-5)<constrainTo>$r</constrainTo></point>
      <point name="E">(9,-5)<constrainTo>$r2</constrainTo></point>
      <point name="I">(1,-0.5)<constrainTo>$r</constrainTo></point>
      <point name="D" x="$mi" y="9"><constrainTo>$r</constrainTo></point>
    </graph>
expect:
    renders:
        A: { coords: [1, 0] }
        B: { coords: [3, 1] }
        C: { coords: [4, 0] }
        E: { coords: [3, 0] }
        I: { coords: [1, -0.5] }
        D: { coords: [null, 9] }
    diagnostics:
        - { level: info, marks: 'x="$mi"' }
steps:
    - do: typeMath
      name: mi
      value: "3.5"
      expect:
          renders:
              D: { coords: [3.5, 1.5] }
    - do: drag
      name: B
      to: [2.5, -3]
      expect:
          renders:
              B: { coords: [2.5, 0] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "x=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "x=\"$mi\""'
```

## Open items

- **`function` as a property**: not stated. `$r.function` names nothing on both cores (an error);
  the reference page lists `function` as an attribute only.
- **How it is drawn**: not stated, as for `<regionBetweenCurves>` (its Open items).
