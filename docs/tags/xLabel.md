# `<xLabel>`

What an `<xLabel>` does: written in a `<graph>`, it labels the graph's x-axis. This is a tag spec
([README](README.md)): each statement has an id from what it says, `xLabel.content`, and under it
the cases that check it, run on the JavaScript core and the cells core. Where the label is drawn
along the axis is the graph's `xLabelPosition` ([graph](graph.md), `graph.label-placement`). The
y-axis's label, `<yLabel>`, does the same for the y-axis ([yLabel](yLabel.md)).

A result reads as the principle cases do: `renders` is what the graph is drawn as, its `xLabel`
the label as typeset, math in `\(…\)`, and `xLabelHasLatex` whether it has math; a reference check
is a reference's exact `value`, written at the end of the document without changing it.

## The label

### xLabel.content: an `<xLabel>` in a graph labels its x-axis with what it holds

**Statement.** An `<xLabel>` written in a graph labels the graph's x-axis with its content: text,
math (an `<m>`, a `<math>`), a `<label>`, or a mix of them, and references in it, which it follows
as they change. Of several `<xLabel>`s, the last written is the label (REFERENCES-1.7), and an
`<xLabel>` written in an extend of a graph replaces the source's (REFERENCES-1.6). The label is the
graph's property `xLabel` (`$g.xLabel`), a text. A graph has no attribute `xLabel`: writing one is
an error at the attribute (DIAGNOSTICS-2.8).

```yaml case
name: text labels the x-axis
doenetML: <graph name="g"><xLabel>time</xLabel></graph>
expect:
    renders:
        g: { xLabel: time, xLabelHasLatex: false, yLabel: "" }
    references:
        - { ref: $g.xLabel, value: time }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and $g.xLabel is an unknown property"
        fails:
            - "after the load: renders g: xLabel is"
            - "after the load: $g.xLabel is"
```

```yaml case
name: a label holding math is typeset
doenetML: <graph name="g"><xLabel><m>x^2</m></xLabel></graph>
expect:
    renders:
        g: { xLabel: '\(x^2\)', xLabelHasLatex: true }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn"
        fails:
            - "after the load: renders g: xLabel is"
            - "after the load: renders g: xLabelHasLatex"
```

```yaml case
name: a label follows a reference in it
doenetML: |
    <textInput name="ti" prefill="t"/>
    <graph name="g"><xLabel>Time $ti</xLabel></graph>
expect:
    renders:
        g: { xLabel: Time t }
steps:
    - do: typeText
      name: ti
      value: seconds
      expect:
          renders:
              g: { xLabel: Time seconds }
          references:
              - { ref: $g.xLabel, value: Time seconds }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and $g.xLabel is an unknown property"
        fails:
            - "after the load: renders g: xLabel is"
            - "after step 1 (typeText): renders g: xLabel is"
            - "after step 1 (typeText): $g.xLabel is"
```

```yaml case
name: a label from an answer's submitted response
doenetML: |
    <answer name="a">y</answer>
    <graph name="g"><xLabel><math extend="$a.submittedResponse"/></xLabel></graph>
expect:
    renders:
        g: { xLabel: '\(＿\)', xLabelHasLatex: true }
steps:
    - do: typeMath
      name: a
      value: y
      expect:
          renders:
              g: { xLabel: '\(＿\)' }
    - do: submit
      name: a
      expect:
          renders:
              g: { xLabel: '\(y\)', xLabelHasLatex: true }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn"
        fails:
            - "after the load: renders g: xLabel is"
            - "after the load: renders g: xLabelHasLatex"
            - "after step 1 (typeMath): renders g: xLabel is"
            - "after step 2 (submit): renders g: xLabel is"
            - "after step 2 (submit): renders g: xLabelHasLatex"
```

```yaml case
name: a <label> in it
doenetML: <graph name="g"><xLabel><label>inner</label></xLabel></graph>
expect:
    renders:
        g: { xLabel: inner }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn"
        fails:
            - "after the load: renders g: xLabel is"
```

```yaml case
name: of two, the last written is the label
principle: REFERENCES-1.7
doenetML: <graph name="g"><xLabel>a</xLabel><xLabel>b</xLabel></graph>
expect:
    renders:
        g: { xLabel: b }
    references:
        - { ref: $g.xLabel, value: b }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and $g.xLabel is an unknown property"
        fails:
            - "after the load: renders g: xLabel is"
            - "after the load: $g.xLabel is"
```

```yaml case
name: an xLabel in an extend replaces the source's
principle: REFERENCES-1.6
doenetML: |
    <graph name="g"><xLabel>first</xLabel></graph>
    <graph name="h" extend="$g"><xLabel>other</xLabel></graph>
expect:
    renders:
        g: { xLabel: first }
        h: { xLabel: other }
    references:
        - { ref: $h.xLabel, value: other }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and $h.xLabel is an unknown property"
        fails:
            - "after the load: renders g: xLabel is"
            - "after the load: renders h: xLabel is"
            - "after the load: $h.xLabel is"
```

```yaml case
name: a graph has no attribute xLabel
principle: DIAGNOSTICS-2.8
doenetML: <graph name="g" xLabel="x"/>
expect:
    shows: "[graph] ⟦⟧"
    renders:
        g: { xLabel: "" }
    diagnostics:
        - { level: error, marks: 'xLabel="x"', code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box follows the graph"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3075"
        reason: "the error is marked at the whole graph"
        fails:
            - 'after the load: no error at "xLabel=\"x\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<graph name=\"g\" xLabel=\"x\"/>"'
```

### xLabel.hidden: a hidden `<xLabel>` isn't drawn, and the graph's `xLabel` still reads it

**Statement.** A hidden `<xLabel>` isn't drawn: the graph draws no label on its x-axis. Nothing
else about it changes (INHERITANCE-1.12): the graph's `xLabel` is still its text, and when it is
shown again it is drawn.

```yaml case
name: a hidden xLabel isn't drawn, and $g.xLabel is still its text
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <graph name="g"><xLabel hide="$b">time</xLabel></graph>
expect:
    renders:
        g: { xLabel: "" }
    references:
        - { ref: $g.xLabel, value: time }
steps:
    - do: setBoolean
      name: b
      value: false
      expect:
          renders:
              g: { xLabel: time }
          references:
              - { ref: $g.xLabel, value: time }
expectedFailures:
    js:
        ref: "#4082"
        reason: "the hidden label is drawn"
        fails:
            - "after the load: renders g: xLabel"
    cells:
        ref: "#2982, #3000"
        reason: "hide is refused on an xLabel, with an error box, and a graph has no axis labels"
        fails:
            - "after the load: $g.xLabel is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<xLabel hide=\"$b\">time</xLabel>"'
            - "after step 1 (setBoolean): renders g: xLabel"
            - "after step 1 (setBoolean): $g.xLabel is"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<xLabel hide=\"$b\">time</xLabel>"'
```

## Outside a graph

### xLabel.outside-graph: an `<xLabel>` outside a graph isn't drawn, with a warning; a reference to it is its text

**Statement.** An `<xLabel>` is a child of a graph (or of a `<chart>`). Written anywhere else, it
isn't drawn, with a warning at it: a parent that doesn't take a child warns of it
(DIAGNOSTICS-2.1). A reference to an `<xLabel>` (`$xl`), wherever it is written, is its text, as a
reference to a `<label>` is.

```yaml case
name: an xLabel outside a graph isn't drawn, with a warning, and a reference to it is its text
doenetML: |
    <xLabel name="xl">time</xLabel>
    <p name="p">$xl</p>
expect:
    shows: "time"
    showsOf:
        - { name: p, shows: "time" }
    diagnostics:
        - { level: warning, marks: '<xLabel name="xl">time</xLabel>' }
expectedFailures:
    js:
        ref: "#4083"
        reason: "the xLabel is drawn, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<xLabel name=\"xl\">time</xLabel>"'
    cells:
        ref: "#4061, #3000"
        reason: "no warning, and the reference shows nothing"
        fails:
            - "after the load: shows"
            - "after the load: p shows"
            - 'after the load: no warning at "<xLabel name=\"xl\">time</xLabel>"'
```

```yaml case
name: a reference to an xLabel in a graph is its text
doenetML: |
    <graph name="g"><xLabel name="xl">time</xLabel></graph>
    <p name="p">$xl</p>
expect:
    showsOf:
        - { name: p, shows: "time" }
    renders:
        g: { xLabel: time }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and the reference shows nothing"
        fails:
            - "after the load: p shows"
            - "after the load: renders g: xLabel"
```
