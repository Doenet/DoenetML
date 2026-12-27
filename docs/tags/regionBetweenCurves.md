# `<regionBetweenCurves>`

What a `<regionBetweenCurves>` does: which region it is, between the graphs of two functions over
an interval, the properties it gives, and how it holds a point constrained to it. This is a tag spec
([README](README.md)): each statement has an id from what it says, `regionBetweenCurves.region`, and
under it the cases that check it, run on the JavaScript core and the cells core. The statements are
grouped under headings that carry no id. What every graphical object and every constraint shares is
stated by the principles and by `<point>`; a statement here names them, and its cases check only
what is particular to this region. [`<regionBetweenCurveXAxis>`](regionBetweenCurveXAxis.md) is the
region between one function's graph and the x-axis.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: curve, regionBetweenCurves]`; `renders` is what a point in a graph is drawn as; a
reference check is a reference's exact `value`, written at the end of the document without changing
it. A region has no `renders` description yet: how it is shaded isn't checked.

## The region

### regionBetweenCurves.region: the region between two functions' graphs over an interval

**Statement.** A `<regionBetweenCurves>` is the region between the graphs of the two functions
written as its children (references to functions, or functions written there) over the interval
its `boundaryValues` give, two numbers, `0 1` unless written, in either order. With
`flipFunctions`, the functions are functions of `y`, the curves are `x = f(y)`, and the interval is
of `y`. `boundaryValues` and `flipFunctions` are properties, the attributes' values
(PROPERTIES-2.1), and an attribute written on an extend replaces the source's (REFERENCES-1.5). Its
style is described as a `region` (INHERITANCE-1.14). In a graph it is listed among the kinds as
`regionBetweenCurves`.

```yaml case
name: the default interval, one written, flipFunctions, and an extend
doenetML: |
    <graph>
      <function name="f1">sin(x)</function>
      <function name="f2">cos(x)</function>
      <regionBetweenCurves name="r">$f1 $f2</regionBetweenCurves>
      <regionBetweenCurves name="s" boundaryValues="-3 5" flipFunctions styleNumber="2">$f1 $f2</regionBetweenCurves>
      <regionBetweenCurves name="s2" extend="$s" boundaryValues="0 2"/>
    </graph>
    <p name="o">$r.boundaryValues|$r.flipFunctions|$s.boundaryValues|$s.flipFunctions|$s2.boundaryValues $s2.flipFunctions|$r.styleDescriptionWithNoun|$s.styleDescriptionWithNoun</p>
expect:
    shows: "[graph: curve, curve, regionBetweenCurves, regionBetweenCurves, regionBetweenCurves] 0, 1|false|-3, 5|true|0, 2 true|blue region|red region"
    references:
        - { ref: "$r.boundaryValues[1]", value: 0 }
        - { ref: "$r.boundaryValues[2]", value: 1 }
        - { ref: $r.flipFunctions, value: false }
        - { ref: "$s.boundaryValues[1]", value: -3 }
        - { ref: $s.flipFunctions, value: true }
```

### regionBetweenCurves.reference: a reference to a region is another region

**Statement.** A reference to a region, `$r`, is another region, the same (REFERENCES-1.2); in a
graph it is drawn there too.

```yaml case
principle: REFERENCES-1.2
name: a reference to a region in another graph is a region there
doenetML: |
    <graph>
      <function name="f1">x</function>
      <function name="f2">0</function>
      <regionBetweenCurves name="r" boundaryValues="1 3">$f1 $f2</regionBetweenCurves>
    </graph>
    <graph>$r</graph>
expect:
    shows: "[graph: curve, curve, regionBetweenCurves] [graph: regionBetweenCurves]"
expectedFailures:
    cells:
        ref: "#4960"
        reason: "a bare reference to a region is an error, with an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$r"'
```

## Constraining a point

### regionBetweenCurves.constraint: a point constrained to the region is held in it

**Statement.** A region is an object a point can be constrained to, and `<constrainTo>` holds the
point in it: its `x` is put into the interval (the nearest end when it is outside), then its `y`
between the two functions' values at that `x` (the nearer of them when it is outside). With
`flipFunctions`, `y` is put into the interval and `x` between the functions' values at that `y`. A
point inside stays where it is. A drag rests where the constraint puts the drop point
(point.drag-constrained), and a reload restores it (SAVING-2.1). The constraint follows what the
region is written from: `boundaryValues` from an input move the interval, and the point with it when
it would be outside.

```yaml case
principle: SAVING-2.1
name: a point is held between sin and cos over an interval from inputs
doenetML: |
    <mathInput name="a" prefill="-6"/>
    <mathInput name="b" prefill="4"/>
    <graph>
      <function name="f1">sin(pi x/4)</function>
      <function name="f2">cos(pi x/4)</function>
      <regionBetweenCurves name="r" boundaryValues="$a $b">$f1 $f2</regionBetweenCurves>
      <point name="P">(0,5)<constrainTo>$r</constrainTo></point>
    </graph>
expect:
    references:
        - { ref: $P, value: "(0,1)" }
steps:
    - do: drag
      name: P
      to: [-2, -6]
      expect:
          references:
              - { ref: $P, value: "(-2,-1)" }
    - do: drag
      name: P
      to: [-9, 3]
      expect:
          references:
              - { ref: $P, value: "(-6,1)" }
    - do: drag
      name: P
      to: [-5.2, 0.1]
      expect:
          references:
              - { ref: $P, value: "(-5.2,0.1)" }
    - do: drag
      name: P
      to: [10, -0.2]
      expect:
          references:
              - { ref: $P, value: "(4,-0.2)" }
    - do: typeMath
      name: b
      value: "-2"
      expect:
          references:
              - { ref: $P, value: "(-2,-0.2)" }
    - do: reload
      expect:
          references:
              - { ref: $P, value: "(-2,-0.2)" }
```

```yaml case
name: flipFunctions holds y in the interval and x between the functions
doenetML: |
    <graph>
      <function name="f1">x</function>
      <function name="f2">x+2</function>
      <regionBetweenCurves name="r" boundaryValues="0 4" flipFunctions>$f1 $f2</regionBetweenCurves>
      <point name="P">(9,1)<constrainTo>$r</constrainTo></point>
      <point name="Q">(1,9)<constrainTo>$r</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [3, 1] }
        Q: { coords: [4, 4] }
```

```yaml case
principle: regionBetweenCurves.region
name: functions by reference, and functions written inside
doenetML: |
    <graph>
      <function name="f1">x</function>
      <function name="f2">0</function>
      <regionBetweenCurves name="r" boundaryValues="0 4">$f1 $f2</regionBetweenCurves>
      <point name="P">(2,9)<constrainTo>$r</constrainTo></point>
      <regionBetweenCurves name="s" boundaryValues="4 0"><function>x</function><function>2x</function></regionBetweenCurves>
      <point name="Q">(2,9)<constrainTo>$s</constrainTo></point>
      <point name="R">(9,9)<constrainTo>$s</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 2] }
        Q: { coords: [2, 4] }
        R: { coords: [4, 8] }
```

### regionBetweenCurves.boundary-input: an input bound to `boundaryValues` sets them

**Statement.** `boundaryValues` is a list: a list input bound to it shows the two values, and two
values entered there set them as a whole (INTERACTION-1.7), so the region and a point held in it
follow, after a reload too (SAVING-2.1).

```yaml case
principle: [INTERACTION-1.7, SAVING-2.1]
name: a list input bound to boundaryValues moves the interval
doenetML: |
    <graph>
      <function name="f1">x</function>
      <function name="f2">0</function>
      <regionBetweenCurves name="r" boundaryValues="1 3">$f1 $f2</regionBetweenCurves>
      <point name="P">(9,9)<constrainTo>$r</constrainTo></point>
    </graph>
    <mathInput list name="mi" bindValueTo="$r.boundaryValues"/>
    <p name="o">$r.boundaryValues</p>
expect:
    showsOf:
        - { name: mi, shows: "[1, 3]" }
        - { name: o, shows: "1, 3" }
    renders:
        P: { coords: [3, 3] }
steps:
    - do: typeMath
      name: mi
      value: "2, 5"
      expect:
          showsOf:
              - { name: o, shows: "2, 5" }
          renders:
              P: { coords: [5, 5] }
    - do: reload
      expect:
          showsOf:
              - { name: o, shows: "2, 5" }
          renders:
              P: { coords: [5, 5] }
expectedFailures:
    cells:
        ref: "#4961"
        reason: "a list input bound to boundaryValues is an arity error"
        fails:
            - "after the load: mi shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<mathInput list name=\"mi\" bindValueTo=\"$r.boundaryValues\"/>"'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

## Open items

- **Fewer than two functions**: not stated. With one function or none, both cores make no region
  and leave a point constrained to it where it is, with no diagnostic; whether that is an error at
  the region, as a constraint with no object it can use is (point.constraints), is undecided.
- **More than two functions**: not stated. Both cores use the first two and ignore the rest, with
  no diagnostic. A function that does nothing is a warning by DIAGNOSTICS-2.1, and for `<circle>`
  and `<line>` the maintainer decided that points past those used are ignored with a warning at
  `through` (#4167, #4071); where the warning goes here (the region, or each function past the
  second) isn't decided.
- **`boundaryValues` not two numbers**: not stated. With one value, three, or one that isn't a
  number (`boundaryValues="3"`, `"1 2 3"`, `"a 2"`), the JavaScript core keeps what is written
  (`3`, `1, 2, 3`, `NaN, 2`), with no diagnostic; the cells core gives an error at the region or at
  the attribute, and an empty `boundaryValues=""` is `0, 1` there, the empty list on the JavaScript
  core.
- **Outside a graph**: not stated. `$r` in a `<p>` shows nothing on the JavaScript core, with a
  warning that it is an invalid child; on the cells core it is an error, with an error box.
- **How it is drawn**: not stated. What is shaded, its fill and how a flipped region is drawn have
  no `renders` description.
- **A point constrained to it with a coordinate that isn't a number**: not stated (point.constraints
  doesn't say). The JavaScript core leaves `(a, 9)` where it is, the cells core gives `(NaN, 9)`.
