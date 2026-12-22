# `<regionHalfPlane>`

What a `<regionHalfPlane>` does: which half of the plane it is, how it holds a point constrained to
it, and that it draws nothing. This is a tag spec ([README](README.md)): each statement has an id
from what it says, `regionHalfPlane.region`, and under it the cases that check it, run on the
JavaScript core and the cells core. The statements are grouped under headings that carry no id.
What every constraint shares is stated by the principles; a statement here names the principle,
and its cases check only what is particular to a half plane.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws; `renders` is what a point in a graph is drawn as; a reference check is a reference's exact
`value`, written at the end of the document without changing it.

## The region

### regionHalfPlane.region: one side of a vertical or horizontal line

**Statement.** A `<regionHalfPlane>` is the half of the plane on one side of a line, the line
included. With `horizontal` true (the default), the line is the vertical line `x = boundaryValue`
and the half plane extends horizontally from it; with `horizontal="false"`, the line is the
horizontal line `y = boundaryValue`. `greaterThan` true (the default) is the side where that
coordinate is at least `boundaryValue`, and `greaterThan="false"` the side where it is at most
`boundaryValue`. `boundaryValue` is 0 unless written. So with nothing written it is the right half
plane, `x ≥ 0`. `horizontal`, `boundaryValue` and `greaterThan` are properties, the attributes'
values (PROPERTIES-2.1).

```yaml case
name: the default half plane, and one written
doenetML: |
    <regionHalfPlane name="a"/>
    <regionHalfPlane name="b" horizontal="false" boundaryValue="3" greaterThan="false"/>
    <p name="pa">$a.horizontal $a.boundaryValue $a.greaterThan</p>
    <p name="pb">$b.horizontal $b.boundaryValue $b.greaterThan</p>
expect:
    showsOf:
        - { name: pa, shows: "true 0 true" }
        - { name: pb, shows: "false 3 false" }
    references:
        - { ref: $a.horizontal, value: true }
        - { ref: $a.boundaryValue, value: 0 }
        - { ref: $b.greaterThan, value: false }
```

### regionHalfPlane.draws-nothing: a half plane draws nothing

**Statement.** A `<regionHalfPlane>` draws nothing, in a graph or out of one, and has no element in
a graph: it is a region for a constraint to use. In a graph or at the document's top level that is
no diagnostic; in a paragraph it is a warning that it does nothing there (DIAGNOSTICS-2.1, whose
cases have a half plane among them). A reference to one, `$r`, is another half plane, which draws
nothing either (REFERENCES-1.2).

```yaml case
name: in a graph a half plane draws nothing, with no diagnostic
doenetML: |
    <graph><regionHalfPlane name="r"/><point name="P">(1,1)</point></graph>
    <regionHalfPlane name="s" boundaryValue="2"/>
    <p>after</p>
expect:
    shows: "[graph: point] after"
```

```yaml case
name: a reference to a half plane draws nothing, and a point constrained to it is held by it
principle: REFERENCES-1.2
doenetML: |
    <regionHalfPlane name="r" boundaryValue="2"/>
    <graph><point name="P" x="-3" y="1"><constrainTo>$r</constrainTo></point></graph>
    $r
    <p>after</p>
expect:
    shows: "[graph: point] after"
    renders:
        P: { coords: [2, 1] }
expectedFailures:
    cells:
        ref: "#4165"
        reason: "a bare reference to a half plane is an error, with an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$r"'
```

## Constraining a point

### regionHalfPlane.constraint: a point constrained to a half plane stays in it

**Statement.** A half plane is an object a point can be constrained to, and `<constrainTo>` holds
the point as `<constrainToInterior>` does: as point.constraints states for `<constrainToInterior>`,
a point inside stays where it is, and one outside goes to the nearest point of the half plane's
edge, its line. A drag rests where the constraint puts the drop point (point.drag-constrained): at
the drop inside, on the line nearest the drop outside; a reload restores it (SAVING-2.1). The half
plane may be referenced in the constraint or written inside it, as point.constraints states for
every object; the case with one written inside adds a half plane to that statement's cases. The
constraint follows what the half plane is written from: a `boundaryValue` from an input moves the
line, and the point with it when it would be outside.

```yaml case
name: a point outside goes to the line, and a drag inside or outside ends in the half plane
principle: SAVING-2.1
doenetML: |
    <regionHalfPlane name="r" boundaryValue="2"/>
    <graph><point name="P" x="-3" y="1"><constrainTo>$r</constrainTo></point></graph>
expect:
    renders:
        P: { coords: [2, 1] }
steps:
    - do: drag
      name: P
      to: [5, -4]
      expect:
          renders:
              P: { coords: [5, -4] }
    - do: drag
      name: P
      to: [1, 7]
      expect:
          renders:
              P: { coords: [2, 7] }
    - do: reload
      expect:
          renders:
              P: { coords: [2, 7] }
```

```yaml case
name: the lower half plane below y = -1, and constrainToInterior
doenetML: |
    <regionHalfPlane name="r" horizontal="false" greaterThan="false" boundaryValue="-1"/>
    <graph>
      <point name="P" x="3" y="4"><constrainTo>$r</constrainTo></point>
      <point name="Q" x="-3" y="-5"><constrainToInterior>$r</constrainToInterior></point>
      <point name="S" x="-3" y="2"><constrainToInterior>$r</constrainToInterior></point>
    </graph>
expect:
    renders:
        P: { coords: [3, -1] }
        Q: { coords: [-3, -5] }
        S: { coords: [-3, -1] }
```

```yaml case
name: a half plane written inside the constraint
doenetML: <graph><point name="P" coords="(-2, 1)"><constrainTo><regionHalfPlane/></constrainTo></point></graph>
expect:
    shows: "[graph: point]"
    renders:
        P: { coords: [0, 1] }
expectedFailures:
    cells:
        ref: "#3981"
        reason: "a constraint with a half plane written inside it is an error, and the point isn't made"
        fails:
            - "after the load: shows"
            - "after the load: renders P: it is not drawn"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
```

```yaml case
name: a boundaryValue from an input moves the line, and the point held on it
doenetML: |
    <mathInput name="mi" prefill="1"/>
    <regionHalfPlane name="r" boundaryValue="$mi"/>
    <graph><point name="P" x="-3" y="1"><constrainTo>$r</constrainTo></point></graph>
expect:
    renders:
        P: { coords: [1, 1] }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          renders:
              P: { coords: [3, 1] }
```

## Attributes

### regionHalfPlane.attributes: a value that isn't one, an empty `boundaryValue`, and no `filled`

**Statement.** `horizontal` and `greaterThan` are booleans: a text that isn't one
(`horizontal="maybe"`) is an error at the attribute, read as not written (DIAGNOSTICS-2.8). An empty
`boundaryValue` is read as not written, 0, with a warning at it (DIAGNOSTICS-2.8). A half plane is
drawn in no style and has no `filled`: written, it is an attribute the tag doesn't have
(DIAGNOSTICS-2.8).

```yaml case
name: a horizontal that isn't a boolean is an error at it, read as not written
doenetML: |
    <regionHalfPlane name="r" horizontal="maybe"/>
    <graph><point name="P" x="-3" y="1"><constrainTo>$r</constrainTo></point></graph>
expect:
    renders:
        P: { coords: [0, 1] }
    references:
        - { ref: $r.horizontal, value: true }
    diagnostics:
        - { level: error, marks: horizontal="maybe" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the text is read as false, with no diagnostic"
        fails:
            - "after the load: renders P: coords"
            - "after the load: $r.horizontal is"
            - 'after the load: no error at "horizontal=\"maybe\""'
    cells:
        ref: "#3072"
        reason: "the text is read as false, with no diagnostic"
        fails:
            - "after the load: renders P: coords"
            - "after the load: $r.horizontal is"
            - 'after the load: no error at "horizontal=\"maybe\""'
```

```yaml case
name: an empty boundaryValue is as if not written, with a warning
doenetML: |
    <regionHalfPlane name="r" boundaryValue=""/>
    <graph><point name="P" x="-3" y="1"><constrainTo>$r</constrainTo></point></graph>
expect:
    renders:
        P: { coords: [0, 1] }
    references:
        - { ref: $r.boundaryValue, value: 0 }
    diagnostics:
        - { level: warning, marks: boundaryValue="" }
expectedFailures:
    js:
        ref: "#4169"
        reason: "the empty boundaryValue is NaN, with no warning, and the point isn't held"
        fails:
            - "after the load: renders P: coords"
            - "after the load: $r.boundaryValue is"
            - 'after the load: no warning at "boundaryValue=\"\""'
    cells:
        ref: "#4169"
        reason: "the empty boundaryValue is NaN, with no warning, and the point isn't held"
        fails:
            - "after the load: renders P: coords"
            - "after the load: $r.boundaryValue is"
            - 'after the load: no warning at "boundaryValue=\"\""'
```

```yaml case
name: filled isn't an attribute of a half plane
doenetML: <regionHalfPlane name="r" filled/><p>after</p>
expect:
    shows: "⟦⟧ after"
    diagnostics:
        - { level: error, marks: filled }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3075"
        reason: "filled is an unsupported attribute: an error at the whole tag, not at the attribute"
        fails:
            - 'after the load: no error at "filled"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<regionHalfPlane name=\"r\" filled/>"'
```
