# `<yLabel>`

What a `<yLabel>` does: written in a `<graph>`, it labels the graph's y-axis. It does for the
y-axis what an `<xLabel>` does for the x-axis ([xLabel](xLabel.md)), and its cases check the same
for the y-axis. This is a tag spec ([README](README.md)): each statement has an id from what it
says, `yLabel.content`, and under it the cases that check it, run on the JavaScript core and the
cells core. Where the label is drawn is the graph's `yLabelPosition` and `yLabelAlignment`
([graph](graph.md), `graph.label-placement`).

A result reads as the principle cases do: `renders` is what the graph is drawn as, its `yLabel`
the label as typeset, math in `\(…\)`, and `yLabelHasLatex` whether it has math; a reference check
is a reference's exact `value`, written at the end of the document without changing it.

## The label

### yLabel.content: a `<yLabel>` in a graph labels its y-axis with what it holds

**Statement.** A `<yLabel>` written in a graph labels the graph's y-axis with its content, as an
`<xLabel>` labels the x-axis (xLabel.content): text, math, a `<label>`, or a mix of them, and
references in it, which it follows as they change. Of several, the last written is the label
(REFERENCES-1.7). The label is the graph's property `yLabel` (`$g.yLabel`), a text.

```yaml case
name: text labels the y-axis
doenetML: <graph name="g"><yLabel>distance</yLabel></graph>
expect:
    renders:
        g: { yLabel: distance, yLabelHasLatex: false, xLabel: "" }
    references:
        - { ref: $g.yLabel, value: distance }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and $g.yLabel is an unknown property"
        fails:
            - "after the load: renders g: yLabel is"
            - "after the load: $g.yLabel is"
```

```yaml case
name: text and math together
doenetML: <graph name="g"><yLabel>the <math>y/2</math></yLabel></graph>
expect:
    renders:
        g: { yLabel: 'the \(\frac{y}{2}\)', yLabelHasLatex: true }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn"
        fails:
            - "after the load: renders g: yLabel is"
            - "after the load: renders g: yLabelHasLatex"
```

```yaml case
name: a label follows a reference in it
doenetML: |
    <textInput name="ti" prefill="d"/>
    <graph name="g"><yLabel>Height $ti</yLabel></graph>
expect:
    renders:
        g: { yLabel: Height d }
steps:
    - do: typeText
      name: ti
      value: meters
      expect:
          renders:
              g: { yLabel: Height meters }
          references:
              - { ref: $g.yLabel, value: Height meters }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn, and $g.yLabel is an unknown property"
        fails:
            - "after the load: renders g: yLabel is"
            - "after step 1 (typeText): renders g: yLabel is"
            - "after step 1 (typeText): $g.yLabel is"
```

```yaml case
name: of two, the last written is the label
principle: REFERENCES-1.7
doenetML: <graph name="g"><yLabel>a</yLabel><yLabel>b</yLabel></graph>
expect:
    renders:
        g: { yLabel: b }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn"
        fails:
            - "after the load: renders g: yLabel is"
```

```yaml case
name: both axes labeled
doenetML: <graph name="g"><xLabel>t</xLabel><yLabel><m>v</m></yLabel></graph>
expect:
    renders:
        g: { xLabel: t, xLabelHasLatex: false, yLabel: '\(v\)', yLabelHasLatex: true }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no axis labels: none is drawn"
        fails:
            - "after the load: renders g: xLabel is"
            - "after the load: renders g: yLabel is"
            - "after the load: renders g: yLabelHasLatex"
```

## Outside a graph

### yLabel.outside-graph: a `<yLabel>` outside a graph isn't drawn, with a warning; a reference to it is its text

**Statement.** As an `<xLabel>` (xLabel.outside-graph), a `<yLabel>` is a child of a graph (or of a
`<chart>`): written anywhere else, it isn't drawn, with a warning at it (DIAGNOSTICS-2.1), and a
reference to it is its text.

```yaml case
name: a yLabel outside a graph isn't drawn, with a warning, and a reference to it is its text
doenetML: |
    <p name="p">$yl</p>
    <yLabel name="yl">height</yLabel>
expect:
    shows: "height"
    showsOf:
        - { name: p, shows: "height" }
    diagnostics:
        - { level: warning, marks: '<yLabel name="yl">height</yLabel>' }
expectedFailures:
    js:
        ref: "#4083"
        reason: "the yLabel is drawn, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<yLabel name=\"yl\">height</yLabel>"'
    cells:
        ref: "#4061, #3000"
        reason: "no warning, and the reference shows nothing"
        fails:
            - "after the load: shows"
            - "after the load: p shows"
            - 'after the load: no warning at "<yLabel name=\"yl\">height</yLabel>"'
```
