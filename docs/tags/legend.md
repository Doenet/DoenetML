# `<legend>`

What a `<legend>` does: written in a `<graph>`, it lists its `<label>`s, each beside a swatch
drawn in the style of an object in the graph, in a corner of the graph. This is a tag spec
([README](README.md)): each statement has an id from what it says, `legend.entries`, and under it
the cases that check it, run on the JavaScript core and the cells core. An object is drawn in the
style its `styleNumber` selects (INHERITANCE-1.11); the legend pairs its labels with those
styles.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: line, legend]`; `renders` is what the legend is drawn as: its `position`, whether
it is `boxed`, and its `entries`, one per label drawn, in order, each with its `swatch` (`line`,
`marker` or `rectangle`), its `label` as typeset and the swatch's `style`.

## Entries

### legend.entries: each label is drawn beside a swatch of the next style in the graph that no label has taken

**Statement.** A legend's `<label>`s are drawn in the order written, each beside a swatch in the
style of an object in its graph. The objects are taken in the order they are written (wherever the
legend is written in the graph), each standing for its style, and each label takes the next style
that no earlier label has taken: objects of one style share one entry. Points are paired apart
from the other objects: a point's style is a style of its own, drawn as a marker swatch in its
marker's shape and color, and another object's as a line swatch in its line's color, width, dash
and opacity. A label may hold math, drawn typeset, and references, which it follows.

```yaml case
name: a line and a point, each its own entry
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <point styleNumber="2">(1,2)</point>
        <legend name="lg"><label>first</label><label>second</label></legend>
    </graph>
expect:
    shows: "[graph: line, point, legend]"
    renders:
        lg:
            entries:
                - swatch: line
                  label: first
                  labelHasLatex: false
                  style: { lineColor: "#1f5dff", lineStyle: solid }
                - swatch: marker
                  label: second
                  style: { markerColor: "#D4042D", markerStyle: square }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "every label is a line swatch with no style"
        fails:
            - "after the load: renders lg: entry 1: style.lineColor"
            - "after the load: renders lg: entry 1: style.lineStyle"
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerStyle"
```

```yaml case
name: objects of one style share one entry
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <line through="(0,1) (1,2)"/>
        <point styleNumber="2">(1,2)</point>
        <legend name="lg"><label>a</label><label>b</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: a, style: { lineColor: "#1f5dff" } }
                - { swatch: marker, label: b, style: { markerColor: "#D4042D" } }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "every label is a line swatch with no style"
        fails:
            - "after the load: renders lg: entry 1: style.lineColor"
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor"
```

```yaml case
name: points are paired apart from lines, even in one style
doenetML: |
    <graph>
        <point>(1,2)</point>
        <point>(3,4)</point>
        <line through="(0,0) (1,1)"/>
        <legend name="lg"><label>points</label><label>line</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: marker, label: points }
                - { swatch: line, label: line, style: { lineColor: "#1f5dff" } }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "every label is a line swatch with no style"
        fails:
            - "after the load: renders lg: entry 1: swatch"
            - "after the load: renders lg: entry 2: style.lineColor"
```

```yaml case
name: a legend written before the objects pairs with them the same way
doenetML: |
    <graph>
        <legend name="lg"><label>first</label><label>second</label></legend>
        <line through="(0,0) (1,1)" styleNumber="3"/>
        <point styleNumber="2">(1,2)</point>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: first }
                - { swatch: marker, label: second, style: { markerColor: "#D4042D" } }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "every label is a line swatch with no style"
        fails:
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor"
```

```yaml case
name: a label holding math is typeset
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg"><label><m>y=x</m></label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { label: '\(y=x\)', labelHasLatex: true }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "the label's math is sent as text"
        fails:
            - "after the load: renders lg: entry 1: label is"
            - "after the load: renders lg: entry 1: labelHasLatex"
```

```yaml case
name: a label follows a reference in it
doenetML: |
    <textInput name="ti" prefill="a"/>
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg"><label>$ti</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { label: a }
steps:
    - do: typeText
      name: ti
      value: the line
      expect:
          renders:
              lg:
                  entries:
                      - { label: the line }
```

### legend.closed-swatches: with `displayClosedSwatches`, a closed shape is drawn as a filled rectangle swatch

**Statement.** With `displayClosedSwatches`, closed shapes (a circle, a polygon) are paired apart
from the other objects, as points are, and each is drawn as a rectangle swatch in its line's style
and its fill. Without it, a closed shape is paired with the lines and drawn as a line swatch.

```yaml case
name: a filled circle, with and without displayClosedSwatches
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <circle styleNumber="2" filled/>
        <legend name="lg1"><label>line</label><label>circle</label></legend>
    </graph>
    <graph>
        <line through="(0,0) (1,1)"/>
        <circle styleNumber="2" filled/>
        <legend name="lg2" displayClosedSwatches><label>line</label><label>circle</label></legend>
    </graph>
expect:
    renders:
        lg1:
            entries:
                - { swatch: line, label: line }
                - { swatch: line, label: circle }
        lg2:
            entries:
                - { swatch: line, label: line }
                - { swatch: rectangle, label: circle, style: { filled: true } }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "displayClosedSwatches is refused, with an error box, and every swatch is a line"
        fails:
            - "after the load: renders lg2: entry 2: swatch"
            - "after the load: renders lg2: entry 2: its swatch is a line, whose style has no filled"
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg2\" displayClosedSwatches'
```

### legend.for-object: a label with `forObject` is for that object

**Statement.** A `<label>` in a legend with `forObject` takes the style of the object it names,
wherever it is written in the legend; the other labels take the styles left, in order.

```yaml case
name: forObject chooses the object
doenetML: |
    <graph>
        <line name="l" through="(0,0) (1,1)"/>
        <point name="P" styleNumber="3">(1,2)</point>
        <legend name="lg"><label forObject="$P">pt</label><label forObject="$l">ln</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: marker, label: pt }
                - { swatch: line, label: ln, style: { lineColor: "#1f5dff" } }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "forObject is refused, with error boxes, and every swatch is a line with no style"
        fails:
            - "after the load: renders lg: entry 1: swatch"
            - "after the load: renders lg: entry 2: style.lineColor"
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$P\">pt</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$l\">ln</label>"'
```

## Placement

### legend.position: a legend is drawn in a corner, the upper right unless written

**Statement.** A legend is drawn in the graph's upper right corner, unless `position` is
`upperLeft`, `lowerRight` or `lowerLeft`; the keyword is read without case (ATTRIBUTES-1.1), may
come from a reference, which it follows (ATTRIBUTES-1.2), and is a property of the legend
(PROPERTIES-2.1). With `boxed`, it is drawn in an opaque box; without it, over the graph.

```yaml case
name: upper right and not boxed by default
doenetML: |
    <graph><line through="(0,0) (1,1)"/><legend name="lg"><label>a</label></legend></graph>
expect:
    renders:
        lg: { kind: legend, position: upperright, boxed: false }
    references:
        - { ref: $lg.position, value: upperright }
expectedFailures:
    cells:
        ref: "#3989"
        reason: "a legend has no property position"
        fails:
            - "after the load: $lg.position is"
```

```yaml case
name: a corner and a box written
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg" position="lowerLeft" boxed><label>a</label></legend>
    </graph>
expect:
    renders:
        lg: { position: lowerleft, boxed: true }
    references:
        - { ref: $lg.position, value: lowerleft }
expectedFailures:
    cells:
        ref: "#3989"
        reason: "position and boxed are refused, with error boxes"
        fails:
            - "after the load: renders lg: position"
            - "after the load: renders lg: boxed"
            - "after the load: $lg.position is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg\" position=\"lowerLeft\" boxed>'
```

```yaml case
name: a corner from a reference follows it
principle: ATTRIBUTES-1.2
doenetML: |
    <textInput name="ti" prefill="upperLeft"/>
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg" position="$ti"><label>a</label></legend>
    </graph>
expect:
    renders:
        lg: { position: upperleft }
steps:
    - do: typeText
      name: ti
      value: lowerRight
      expect:
          renders:
              lg: { position: lowerright }
expectedFailures:
    cells:
        ref: "#3989"
        reason: "position is refused, with an error box"
        fails:
            - "after the load: renders lg: position"
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg\" position=\"$ti\">'
            - "after step 1 (typeText): renders lg: position"
            - 'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<legend name=\"lg\" position=\"$ti\">'
```

## What a legend holds

### legend.children: a legend holds labels; anything else in it isn't drawn, with a warning

**Statement.** A legend draws only its `<label>`s. Other content written in it (text, a point)
isn't drawn, in the legend or in the graph, with a warning at the legend (DIAGNOSTICS-2.1).

```yaml case
name: text and a point in a legend aren't drawn, with a warning
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg">text<point>(1,2)</point><label>a</label></legend>
    </graph>
expect:
    shows: "[graph: line, legend]"
    renders:
        lg:
            entries:
                - { label: a }
    diagnostics:
        - { level: warning, marks: '<legend name="lg">text<point>(1,2)</point><label>a</label></legend>' }
expectedFailures:
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<legend name=\"lg\">text'
```
