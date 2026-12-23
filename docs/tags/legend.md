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

```yaml case
name: a function, a circle and a vector are paired as lines, and a label showing points is typeset
doenetML: |
    <graph>
        <function styleNumber="3">(x+5)^2</function>
        <point name="P1" displayDigits="2">(-3,2)</point>
        <circle styleNumber="3" center="(5,-8)"/>
        <vector styleNumber="2" head="(-3,1)" tail="(2,2)"/>
        <point name="P2" displayDigits="2">(-5,6)</point>
        <legend name="lg"><label>parabola and circle</label><label>$P1 and $P2</label><label>vector</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: parabola and circle, labelHasLatex: false, style: { lineColor: "#a6510c" } }
                - swatch: marker
                  label: '\(\left( -3, 2 \right)\) and \(\left( -5, 6 \right)\)'
                  labelHasLatex: true
                  style: { markerColor: "#1f5dff" }
                - { swatch: line, label: vector, labelHasLatex: false, style: { lineColor: "#D4042D" } }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "every label is a line swatch with no style, and its math is sent as text"
        fails:
            - "after the load: renders lg: entry 1: style.lineColor"
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: label is"
            - "after the load: renders lg: entry 2: labelHasLatex"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor"
            - "after the load: renders lg: entry 3: style.lineColor"
```

```yaml case
name: a swatch carries its style's colors in both themes
principle: [legend.entries, INHERITANCE-1.11]
doenetML: |
    <setup>
        <styleDefinition styleNumber="1" lineColor="#1f5dff" lineColorDarkMode="#ffcc00" markerColor="#1f5dff" markerColorDarkMode="#ffcc00" fillColor="#c0d0ff" fillColorDarkMode="#553300"/>
    </setup>
    <graph>
        <function name="f">x^2</function>
        <point name="P">(1,2)</point>
        <circle name="c" filled/>
        <legend name="lg" displayClosedSwatches><label forObject="$f">parabola</label><label forObject="$P">point</label><label forObject="$c">circle</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: parabola, style: { lineColor: "#1f5dff", lineColorDarkMode: "#ffcc00" } }
                - { swatch: marker, label: point, style: { markerColor: "#1f5dff", markerColorDarkMode: "#ffcc00" } }
                - swatch: rectangle
                  label: circle
                  style: { lineColor: "#1f5dff", lineColorDarkMode: "#ffcc00", fillColor: "#c0d0ff", fillColorDarkMode: "#553300" }
expectedFailures:
    cells:
        ref: "#3292, #4068"
        reason: "forObject and displayClosedSwatches are refused, with error boxes, and every swatch is a line with no style"
        fails:
            - "after the load: renders lg: entry 1: style.lineColor"
            - "after the load: renders lg: entry 1: style.lineColorDarkMode"
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColorDarkMode"
            - "after the load: renders lg: entry 3: swatch"
            - "after the load: renders lg: entry 3: style.lineColor"
            - "after the load: renders lg: entry 3: style.lineColorDarkMode"
            - "after the load: renders lg: entry 3: its swatch is a line, whose style has no fillColor"
            - "after the load: renders lg: entry 3: its swatch is a line, whose style has no fillColorDarkMode"
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg\" displayClosedSwatches'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$f\">parabola</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$P\">point</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$c\">circle</label>"'
```

### legend.hidden-objects: a hidden object keeps its label, and its entry isn't drawn

**Statement.** Hiding an object changes only whether it is drawn (INHERITANCE-1.12), so the labels
pair with the objects as written, a hidden one included: a label that takes a hidden object's
style keeps it, and its entry isn't drawn; the labels after it pair as they would if nothing were
hidden. When the object is shown again, its entry is drawn again.

```yaml case
name: a hidden line keeps its label, whose entry isn't drawn
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <graph>
        <line through="(0,0) (1,1)" hide="$b"/>
        <line styleNumber="2" through="(0,1) (1,2)"/>
        <legend name="lg"><label>first</label><label>second</label></legend>
    </graph>
expect:
    shows: "[true] [graph: line, legend]"
    renders:
        lg:
            entries:
                - { swatch: line, label: second, style: { lineColor: "#D4042D" } }
steps:
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false] [graph: line, line, legend]"
          renders:
              lg:
                  entries:
                      - { swatch: line, label: first, style: { lineColor: "#1f5dff" } }
                      - { swatch: line, label: second, style: { lineColor: "#D4042D" } }
expectedFailures:
    js:
        ref: "#4082"
        reason: "the hidden line's entry is drawn"
        fails:
            - "after the load: renders lg: entries has"
    cells:
        ref: "#2982, #4068"
        reason: "hide is refused on a line, with an error box, and the entries have no style"
        fails:
            - "after the load: shows"
            - "after the load: renders lg: entries has"
            - 'after the load: unexpected error cells-unsupported-attribute at "<line through=\"(0,0) (1,1)\" hide=\"$b\"/>"'
            - "after step 1 (setBoolean): shows"
            - "after step 1 (setBoolean): renders lg: entry 1: style.lineColor"
            - "after step 1 (setBoolean): renders lg: entry 2: style.lineColor"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<line through=\"(0,0) (1,1)\" hide=\"$b\"/>"'
```

### legend.unpaired-labels: a label with no style left to take isn't drawn, with a warning at it

**Statement.** A label for which the graph has no style left to take (more labels than styles, or
a graph with no objects) isn't drawn, with a warning at the label (DIAGNOSTICS-2.1). When the
objects come from a value that can change (a repeat over an input), so that the label may pair
later, it is an info instead (DIAGNOSTICS-2.2), and the label is drawn once it pairs.

```yaml case
name: labels past the objects aren't drawn, with a warning at each
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg"><label>a</label><label>b</label><label>c</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: a }
    diagnostics:
        - { level: warning, marks: "<label>b</label>" }
        - { level: warning, marks: "<label>c</label>" }
expectedFailures:
    js:
        ref: "#4081"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>b</label>"'
            - 'after the load: no warning at "<label>c</label>"'
    cells:
        ref: "#4081, #4068"
        reason: "every label is drawn, with no warning"
        fails:
            - "after the load: renders lg: entries has"
            - 'after the load: no warning at "<label>b</label>"'
            - 'after the load: no warning at "<label>c</label>"'
```

```yaml case
name: a label with no object to pair with yet is an info, and is drawn once it pairs
principle: DIAGNOSTICS-2.2
doenetML: |
    <mathInput name="n" prefill="1"/>
    <graph>
        <repeatForSequence length="$n" valueName="v">
            <line through="(0,$v) (1,$v)" styleNumber="$v"/>
        </repeatForSequence>
        <legend name="lg"><label>a</label><label>b</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: a }
    diagnostics:
        - { level: info, marks: "<label>b</label>" }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders:
              lg:
                  entries:
                      - { swatch: line, label: a }
                      - { swatch: line, label: b, style: { lineColor: "#D4042D" } }
expectedFailures:
    js:
        ref: "#4081"
        reason: "no info"
        fails:
            - 'after the load: no info at "<label>b</label>"'
    cells:
        ref: "#4081, #4068"
        reason: "every label is drawn, with no info, and the entries have no style"
        fails:
            - "after the load: renders lg: entries has"
            - 'after the load: no info at "<label>b</label>"'
            - "after step 1 (typeMath): renders lg: entry 2: style.lineColor"
```

```yaml case
name: entries follow the styles of objects that come and go, and a label mixing text and math is typeset
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph>
        <repeatForSequence length="$n" valueName="v">
            <function styleNumber="floor($v/2+1/2)">sin(x)+$v</function>
        </repeatForSequence>
        <legend name="lg"><label>hi</label><label><m>\int_a^b f(x) \,dx</m> is it!</label><label>only this</label><label><m>x^2</m></label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: hi }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          renders:
              lg:
                  entries:
                      - { swatch: line, label: hi }
                      - { swatch: line, label: '\(\int_a^b f(x) \,dx\) is it!', labelHasLatex: true }
    - do: typeMath
      name: n
      value: "4"
      expect:
          renders:
              lg:
                  entries:
                      - { swatch: line, label: hi }
                      - { swatch: line, label: '\(\int_a^b f(x) \,dx\) is it!' }
    - do: typeMath
      name: n
      value: "8"
      expect:
          renders:
              lg:
                  entries:
                      - { swatch: line, label: hi }
                      - { swatch: line, label: '\(\int_a^b f(x) \,dx\) is it!' }
                      - { swatch: line, label: only this }
                      - { swatch: line, label: '\(x^2\)', labelHasLatex: true }
    - do: typeMath
      name: n
      value: "1"
      expect:
          renders:
              lg:
                  entries:
                      - { swatch: line, label: hi }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "every label is drawn, and its math is sent as text"
        fails:
            - "after the load: renders lg: entries has"
            - "after step 1 (typeMath): renders lg: entries has"
            - "after step 2 (typeMath): renders lg: entries has"
            - "after step 3 (typeMath): renders lg: entry 2: label is"
            - "after step 3 (typeMath): renders lg: entry 4: label is"
            - "after step 3 (typeMath): renders lg: entry 4: labelHasLatex"
            - "after step 4 (typeMath): renders lg: entries has"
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

```yaml case
name: a closed shape in a line's style is paired apart with displayClosedSwatches
doenetML: |
    <graph>
        <function styleNumber="3">(x+5)^2</function>
        <circle styleNumber="3" center="(5,-8)"/>
        <vector styleNumber="2" head="(-3,1)" tail="(2,2)"/>
        <legend name="lg" displayClosedSwatches><label>parabola</label><label>circle</label><label>vector</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: line, label: parabola, style: { lineColor: "#a6510c" } }
                - { swatch: rectangle, label: circle, style: { lineColor: "#a6510c" } }
                - { swatch: line, label: vector, style: { lineColor: "#D4042D" } }
expectedFailures:
    cells:
        ref: "#4068"
        reason: "displayClosedSwatches is refused, with an error box, and every swatch is a line with no style"
        fails:
            - "after the load: renders lg: entry 1: style.lineColor"
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: style.lineColor"
            - "after the load: renders lg: entry 3: style.lineColor"
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg\" displayClosedSwatches'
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

```yaml case
name: forObject naming an object shown again in another graph is for it there
doenetML: |
    <graph>
        <point name="p">(3,4)</point>
        <point name="Q" styleNumber="2">(4,5)</point>
    </graph>
    <graph>
        $p $Q
        <legend name="lg"><label forObject="$Q">Q</label><label forObject="$p">p</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: marker, label: Q, style: { markerColor: "#D4042D" } }
                - { swatch: marker, label: p, style: { markerColor: "#1f5dff" } }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "forObject is refused, with error boxes, and every swatch is a line with no style"
        fails:
            - "after the load: renders lg: entry 1: swatch"
            - "after the load: renders lg: entry 1: its swatch is a line, whose style has no markerColor"
            - "after the load: renders lg: entry 2: swatch"
            - "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor"
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$Q\">Q</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label forObject=\"$p\">p</label>"'
```

## Placement

### legend.position: a legend is drawn in a corner, the upper right unless written

**Statement.** A legend is drawn in the graph's upper right corner, unless `position` is
`upperLeft`, `lowerRight` or `lowerLeft`; the keyword is read without case (ATTRIBUTES-1.1), may
come from a reference, which it follows (ATTRIBUTES-1.2), and is a property of the legend
(PROPERTIES-2.1). A reference that is blank for now (a text input left empty) is read as not
written: the legend is drawn upper right, with an info at `position` while it is blank, which goes
once it has a value (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9), as for a line's `labelPosition`
(line.label-position). With `boxed`, it is drawn in an opaque box; without it, over the graph.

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

```yaml case
name: a corner from an empty input is read as not written, with an info until it has a value
principle: [legend.position, DIAGNOSTICS-2.8]
doenetML: |
    <textInput name="ti"/>
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg" position="$ti"><label>a</label></legend>
    </graph>
expect:
    renders:
        lg: { position: upperright }
    references:
        - { ref: $lg.position, value: upperright }
    diagnostics:
        - { level: info, marks: position="$ti" }
steps:
    - do: typeText
      name: ti
      value: lowerLeft
      expect:
          renders:
              lg: { position: lowerleft }
          references:
              - { ref: $lg.position, value: lowerleft }
expectedFailures:
    js:
        ref: "#4210"
        reason: "an info at the whole legend, not at the attribute, which stays once the input has a value"
        fails:
            - 'after the load: no info at "position=\"$ti\""'
            - 'after the load: unexpected info doenet-i0048 at "<legend name=\"lg\" position=\"$ti\">'
            - 'after step 1 (typeText): unexpected info doenet-i0048 at "<legend name=\"lg\" position=\"$ti\">'
    cells:
        ref: "#3989"
        reason: "position is refused, with an error box"
        fails:
            - "after the load: $lg.position is"
            - 'after the load: no info at "position=\"$ti\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg\" position=\"$ti\">'
            - "after step 1 (typeText): renders lg: position"
            - "after step 1 (typeText): $lg.position is"
            - 'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<legend name=\"lg\" position=\"$ti\">'
```

```yaml case
name: a corner it can't read is an error at the attribute, and the legend is drawn upper right
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph>
        <line through="(0,0) (1,1)"/>
        <legend name="lg" position="middle"><label>a</label></legend>
    </graph>
expect:
    shows: "[graph: line, legend] ⟦⟧"
    renders:
        lg: { position: upperright }
    references:
        - { ref: $lg.position, value: upperright }
    diagnostics:
        - { level: error, marks: 'position="middle"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole legend, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "position=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<legend name=\"lg\" position=\"middle\"><label>a</label></legend>"'
    cells:
        ref: "#3989"
        reason: "position is refused, with an error box at the whole legend"
        fails:
            - "after the load: $lg.position is"
            - 'after the load: no error at "position=\"middle\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<legend name=\"lg\" position=\"middle\"><label>a</label></legend>"'
```

## What a legend holds

### legend.children: a legend holds labels; anything else in it isn't drawn, with a warning

**Statement.** A legend draws only its `<label>`s. Other content written in it (text, a point)
isn't drawn, in the legend or in the graph, with a warning at the legend: an exception, in
DIAGNOSTICS-2.1, to its rule that a misplaced tag that means something on its own is still drawn.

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

### legend.outside-graph: a legend outside a graph isn't drawn, with a warning

**Statement.** A legend is a child of a graph. Written anywhere else, it isn't drawn, with a
warning at the legend: a parent that doesn't take a child warns of it (DIAGNOSTICS-2.1).

```yaml case
name: a legend outside a graph isn't drawn, with a warning
doenetML: |
    <p>a</p>
    <legend><label>b</label></legend>
expect:
    shows: "a"
    diagnostics:
        - { level: warning, marks: "<legend><label>b</label></legend>" }
expectedFailures:
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<legend><label>b</label></legend>"'
```

## Open items

- **`layer`.** Which layer a legend's swatches and box are drawn on (`layer`, 1 unless written) is
  not stated yet: `renders` doesn't describe a legend's layer.
- **The box's color.** A boxed legend's box is painted the graph's background color unless the
  legend's style names a `backgroundColor`; this is not stated yet: `renders` doesn't describe the
  box's color, nor the labels' text color.
