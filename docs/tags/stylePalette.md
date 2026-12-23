# `<stylePalette>`

What a `<stylePalette>` does on its own: which palette its `palette` names, where the palette it
selects applies, what it does to the `<styleDefinition>`s around it, which of several is selected,
and what a style number past a palette's last style draws. This is a tag spec
([README](README.md)): each statement has an id from what it says, `stylePalette.palettes`, and
under it the cases that check it, run on the JavaScript core and the cells core.

What a style is, and what is drawn in it, is stated elsewhere; a statement here names it:

- a graphical object in a graph is drawn in the style its `styleNumber` selects, its label in the
  style's text color, and a style attribute written on the object overrides its style's
  (INHERITANCE-1.11);
- which style an object has, written on it or around it, the nearest winning, style 1 by default
  for a graphical object and style 0, the page's text, for everything else (INHERITANCE-1.5, #2695);
- what a `<styleDefinition>` changes of a style, and where it applies, is `<styleDefinition>`'s spec.

A result is read through `renders`, which gives the resolved style of what a graph draws (README,
"Checks of one component"), and, for text, through a reference to its `textColor`.

## The palettes

### stylePalette.palettes: `palette` names one of the built-in palettes, a set of styles numbered from 1

**Statement.** `<stylePalette palette="…"/>` selects one of the palettes that come with DoenetML:
`default` (6 styles: blue, red, orange, purple, black and gray), `okabeIto` (8), `tolBright` (7),
`tolMuted` (9), `tolHighContrast` (4), `ibm` (5), `grayscale` (4), `categorical` (10) and
`grumpyNarwhal` (6). Each is a fixed set of styles numbered from 1, and each style gives every part
an object draws its color in the light and the dark theme, a marker shape and size, a line width
and style, opacities and a fill. Every graphical object in the palette's division is drawn in the
palette's style its style number selects (INHERITANCE-1.11). The `default` palette draws lines and
markers at opacity 0.7, but for its style 5 (black), which it draws opaque; the others draw them all
opaque.

```yaml case
name: each built-in palette restyles styles 1 and 2
doenetML: |
    <section name="a"><stylePalette palette="okabeIto"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="b"><stylePalette palette="tolBright"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="c"><stylePalette palette="tolMuted"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="d"><stylePalette palette="tolHighContrast"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="e"><stylePalette palette="ibm"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="f"><stylePalette palette="grayscale"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="g"><stylePalette palette="categorical"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="h"><stylePalette palette="grumpyNarwhal"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <section name="i"><stylePalette palette="default"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
expect:
    renders:
        a.P: { style: { markerColor: "#0072b2", markerOpacity: 1 } }
        a.Q: { style: { markerColor: "#c15400", markerStyle: square } }
        b.P: { style: { markerColor: "#4477aa" } }
        b.Q: { style: { markerColor: "#ee6677" } }
        c.P: { style: { markerColor: "#332288" } }
        c.Q: { style: { markerColor: "#669ab5" } }
        d.P: { style: { markerColor: "#004488" } }
        d.Q: { style: { markerColor: "#b88d29" } }
        e.P: { style: { markerColor: "#648fff" } }
        e.Q: { style: { markerColor: "#6a53d5" } }
        f.P: { style: { markerColor: "#000000" } }
        f.Q: { style: { markerColor: "#323232" } }
        g.P: { style: { markerColor: "#1f77b4" } }
        g.Q: { style: { markerColor: "#e7730c" } }
        h.P: { style: { markerColor: "#b34700" } }
        h.Q: { style: { markerColor: "#1b7a1b" } }
        i.P: { style: { markerColor: "#1f5dff", markerOpacity: 0.7 } }
        i.Q: { style: { markerColor: "#D4042D" } }
```

```yaml case
name: each built-in palette has the number of styles stated; the next number is its style 1 again
doenetML: |
    <section name="a"><stylePalette palette="okabeIto"/><graph><point name="L" styleNumber="8">(1,2)</point><point name="N" styleNumber="9">(3,4)</point></graph></section>
    <section name="b"><stylePalette palette="tolBright"/><graph><point name="L" styleNumber="7">(1,2)</point><point name="N" styleNumber="8">(3,4)</point></graph></section>
    <section name="c"><stylePalette palette="tolMuted"/><graph><point name="L" styleNumber="9">(1,2)</point><point name="N" styleNumber="10">(3,4)</point></graph></section>
    <section name="d"><stylePalette palette="tolHighContrast"/><graph><point name="L" styleNumber="4">(1,2)</point><point name="N" styleNumber="5">(3,4)</point></graph></section>
    <section name="e"><stylePalette palette="ibm"/><graph><point name="L" styleNumber="5">(1,2)</point><point name="N" styleNumber="6">(3,4)</point></graph></section>
    <section name="f"><stylePalette palette="grayscale"/><graph><point name="L" styleNumber="4">(1,2)</point><point name="N" styleNumber="5">(3,4)</point></graph></section>
    <section name="g"><stylePalette palette="categorical"/><graph><point name="L" styleNumber="10">(1,2)</point><point name="N" styleNumber="11">(3,4)</point></graph></section>
    <section name="h"><stylePalette palette="grumpyNarwhal"/><graph><point name="L" styleNumber="6">(1,2)</point><point name="N" styleNumber="7">(3,4)</point></graph></section>
    <section name="i"><stylePalette palette="default"/><graph><point name="L" styleNumber="6">(1,2)</point><point name="N" styleNumber="7">(3,4)</point></graph></section>
expect:
    renders:
        a.L: { style: { markerColor: "#c58700" } }
        a.N: { style: { markerColor: "#0072b2" } }
        b.L: { style: { markerColor: "#939393" } }
        b.N: { style: { markerColor: "#4477aa" } }
        c.L: { style: { markerColor: "#aa4499" } }
        c.N: { style: { markerColor: "#332288" } }
        d.L: { style: { markerColor: "#000000" } }
        d.N: { style: { markerColor: "#004488" } }
        e.L: { style: { markerColor: "#865a00" } }
        e.N: { style: { markerColor: "#648fff" } }
        f.L: { style: { markerColor: "#939393" } }
        f.N: { style: { markerColor: "#000000" } }
        g.L: { style: { markerColor: "#12a2b1" } }
        g.N: { style: { markerColor: "#1f77b4" } }
        h.L: { style: { markerColor: "#b026ff" } }
        h.N: { style: { markerColor: "#b34700" } }
        i.L: { style: { markerColor: "#636363" } }
        i.N: { style: { markerColor: "#1f5dff" } }
```

```yaml case
name: a palette gives each part its colors in both themes, its line width and its fill
doenetML: |
    <stylePalette palette="okabeIto"/>
    <graph>
      <line name="l" through="(0,0) (1,1)"/>
      <circle name="c" filled center="(0,0)" radius="1"><label>c</label></circle>
      <point name="P" styleNumber="3">(1,2)<label>P</label></point>
    </graph>
expect:
    renders:
        l: { style: { lineColor: "#0072b2", lineColorDarkMode: "#0072b2", lineWidth: 4, lineOpacity: 1 } }
        c:
            filled: true
            style: { fillColor: "#0072b2", fillColorDarkMode: "#0072b2", fillOpacity: 0.3, labelColor: "#0072b2" }
        P:
            style: { markerColor: "#009e73", markerColorDarkMode: "#009e73", labelColor: "#008561", labelColorDarkMode: "#009e73" }
```

```yaml case
name: the default palette draws lines and markers at opacity 0.7, its style 5 opaque
doenetML: |
    <graph><point name="P" styleNumber="2">(1,2)</point><point name="Q" styleNumber="5">(3,4)</point><line name="l" styleNumber="6" through="(0,0) (1,1)"/><line name="m" styleNumber="5" through="(0,1) (1,2)"/></graph>
expect:
    renders:
        P: { style: { markerOpacity: 0.7 } }
        Q: { style: { markerOpacity: 1 } }
        l: { style: { lineOpacity: 0.7 } }
        m: { style: { lineOpacity: 1 } }
```

```yaml case
name: a palette's styles draw markers in the palette's own shapes
doenetML: |
    <stylePalette palette="categorical"/>
    <graph><point name="P5" styleNumber="5">(1,1)</point><point name="P6" styleNumber="6">(2,2)</point><point name="P7" styleNumber="7">(3,3)</point></graph>
expect:
    renders:
        P5: { style: { markerStyle: triangledown } }
        P6: { style: { markerStyle: triangleleft } }
        P7: { style: { markerStyle: triangleright } }
```

### stylePalette.name: the name is read without case; an unknown one is an error, an empty one a warning

**Statement.** A palette's name is a keyword, read without case (ATTRIBUTES-1.1): `okabeito` and
`OKABEITO` select `okabeIto`. A name that is no palette is an error at `palette` (DIAGNOSTICS-2.8),
and `palette=""` a warning (#3250); either way the tag is made as if `palette` weren't written,
which selects the `default` palette (stylePalette.default).

```yaml case
principle: ATTRIBUTES-1.1
name: a palette's name is read without case
doenetML: <stylePalette palette="OKABEITO"/><graph><point name="P">(1,2)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#0072b2" } }
```

```yaml case
name: an unknown palette is an error, and the default palette is selected
doenetML: |
    <stylePalette palette="noSuchPalette"/>
    <graph><point name="P">(1,2)</point><point name="Q" styleNumber="8">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff" } }
        Q: { style: { markerColor: "#D4042D", markerStyle: square } }
    diagnostics:
        - { level: error, marks: palette="noSuchPalette" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - 'after the load: no error at "palette=\"noSuchPalette\""'
            - 'after the load: unexpected info doenet-i0048 at "<stylePalette palette=\"noSuchPalette\"/>'
    cells:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - 'after the load: no error at "palette=\"noSuchPalette\""'
            - 'after the load: unexpected info doenet-i0048 at "<stylePalette palette=\"noSuchPalette\"/>'
```

```yaml case
name: an empty palette is a warning, read as not written
doenetML: |
    <stylePalette palette=""/>
    <graph><point name="Q" styleNumber="8">(3,4)</point></graph>
expect:
    renders:
        Q: { style: { markerColor: "#D4042D", markerStyle: square } }
    diagnostics:
        - { level: warning, marks: palette="" }
expectedFailures:
    js:
        ref: "#4199"
        reason: "an info at the whole tag, not a warning at the attribute"
        fails:
            - 'after the load: no warning at "palette=\"\""'
            - 'after the load: unexpected info doenet-i0048 at "<stylePalette palette=\"\"/>'
    cells:
        ref: "#4199"
        reason: "an info at the whole tag, not a warning at the attribute"
        fails:
            - 'after the load: no warning at "palette=\"\""'
            - 'after the load: unexpected info doenet-i0048 at "<stylePalette palette=\"\"/>'
```

### stylePalette.reference: `palette` may be a reference, and the palette follows it as it changes

**Statement.** `palette` may be written as a reference (ATTRIBUTES-1.2): the palette it names is
selected, and when the value changes, everything the palette styles is redrawn in the palette it
names now (#3250).

```yaml case
principle: ATTRIBUTES-1.2
name: a palette named by a reference follows it as it changes
doenetML: |
    <textInput name="pal" prefill="okabeIto"/>
    <section name="a"><stylePalette palette="$pal"/><graph><point name="P">(1,2)</point></graph></section>
expect:
    renders:
        a.P: { style: { markerColor: "#0072b2" } }
steps:
    - do: typeText
      name: pal
      value: tolBright
      expect:
          renders:
              a.P: { style: { markerColor: "#4477aa" } }
expectedFailures:
    cells:
        ref: "#4203"
        reason: "a palette from a reference is ignored, with a warning: the default palette"
        fails:
            - "after the load: renders a.P: style.markerColor"
            - 'after the load: unexpected warning cells-unsupported at "<stylePalette palette=\"$pal\"/>'
            - "after step 1 (typeText): renders a.P: style.markerColor"
            - 'after step 1 (typeText): unexpected warning cells-unsupported at "<stylePalette palette=\"$pal\"/>'
```

### stylePalette.default: with no palette, the default palette's styles; `<stylePalette/>` selects it

**Statement.** A document with no `<stylePalette>` draws in the `default` palette's six styles, and
a style number past them that no `<styleDefinition>` names is drawn in the default style, style 1's
look in the `default` palette, whatever style 1 has been changed to (INHERITANCE-1.11).
`<stylePalette/>` with no `palette` selects the `default` palette as any palette is selected: the
definitions around its division are left out (stylePalette.resets) and a style number past 6
cycles (stylePalette.cycle).

```yaml case
name: <stylePalette/> selects the default palette; it leaves out the definitions around it, and cycles
doenetML: |
    <setup><styleDefinition styleNumber="1" markerColor="green"/></setup>
    <styleDefinition styleNumber="2" markerColor="green"/>
    <graph><point name="A">(1,2)</point><point name="B" styleNumber="8">(1,2)</point><point name="F" styleNumber="2">(1,2)</point></graph>
    <section name="s"><stylePalette/><graph><point name="C">(1,2)</point><point name="D" styleNumber="8">(1,2)</point><point name="E" styleNumber="2">(1,2)</point></graph></section>
expect:
    renders:
        A: { style: { markerColor: green } }
        B: { style: { markerColor: "#1f5dff", markerStyle: circle } }
        s.C: { style: { markerColor: "#1f5dff" } }
        F: { style: { markerColor: green } }
        s.D: { style: { markerColor: "#D4042D", markerStyle: square } }
        s.E: { style: { markerColor: "#D4042D" } }
```

## Where a palette applies

### stylePalette.scope: a palette styles the document or division it is in, before or after it, and the divisions inside

**Statement.** A `<stylePalette>` written in a `<document>` or a division (a `<section>`, a
`<problem>`, an `<aside>`, …), directly, in its `<setup>`, or put there by a `<group>`, a `<repeat>`
or a `<case>` (PLACEMENT-1.2), selects the palette of that division: everything in it, written
before or after the palette, and in the divisions inside it, unless one selects its own. It doesn't
reach outside the division. Written anywhere else (in a `<p>`, a `<div>` or a `<graph>`, or in a
`<setup>` inside one of them) it selects nothing, and is a warning (DIAGNOSTICS-2.1).

```yaml case
name: a palette styles its division, before or after it, and the divisions in it; not outside
doenetML: |
    <section name="s">
      <graph><point name="P">(1,2)</point></graph>
      <subsection name="t"><graph><point name="Q">(1,2)</point></graph></subsection>
      <stylePalette palette="okabeIto"/>
    </section>
    <section name="u"><graph><point name="R">(1,2)</point></graph></section>
expect:
    renders:
        s.P: { style: { markerColor: "#0072b2" } }
        s.t.Q: { style: { markerColor: "#0072b2" } }
        u.R: { style: { markerColor: "#1f5dff" } }
```

```yaml case
name: a palette in a setup, a problem and an aside
doenetML: |
    <setup><stylePalette palette="tolBright"/></setup>
    <graph><point name="P">(1,2)</point></graph>
    <problem name="pr"><stylePalette palette="okabeIto"/><graph><point name="Q">(1,2)</point></graph></problem>
    <aside name="as"><stylePalette palette="ibm"/><graph><point name="R">(1,2)</point></graph></aside>
expect:
    renders:
        P: { style: { markerColor: "#4477aa" } }
        pr.Q: { style: { markerColor: "#0072b2" } }
        as.R: { style: { markerColor: "#648fff" } }
```

```yaml case
name: a subsection's palette replaces its section's
doenetML: |
    <stylePalette palette="okabeIto"/>
    <section name="s"><graph><point name="P">(1,2)</point></graph>
      <subsection name="t"><stylePalette palette="tolBright"/><graph><point name="Q">(1,2)</point></graph></subsection>
    </section>
expect:
    renders:
        s.P: { style: { markerColor: "#0072b2" } }
        s.t.Q: { style: { markerColor: "#4477aa" } }
```

```yaml case
principle: PLACEMENT-1.2
name: put in a division by a group, a repeat or a case, a palette is the division's
doenetML: |
    <section name="s1"><group><stylePalette palette="okabeIto"/></group><graph><point name="A">(1,2)</point></graph></section>
    <section name="s2"><repeatForSequence from="1" to="1"><stylePalette palette="okabeIto"/></repeatForSequence><graph><point name="B">(1,2)</point></graph></section>
    <section name="s3"><conditionalContent><case condition="true"><stylePalette palette="okabeIto"/></case></conditionalContent><graph><point name="C">(1,2)</point></graph></section>
expect:
    renders:
        s1.A: { style: { markerColor: "#0072b2" } }
        s2.B: { style: { markerColor: "#0072b2" } }
        s3.C: { style: { markerColor: "#0072b2" } }
expectedFailures:
    cells:
        ref: "#4195"
        reason: "a palette a group, a repeat or a case puts in a section is ignored: the default blue"
        fails:
            - "after the load: renders s1.A: style.markerColor"
            - "after the load: renders s2.B: style.markerColor"
            - "after the load: renders s3.C: style.markerColor"
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a palette in a paragraph, a graph or a div is a warning and styles nothing
doenetML: |
    <p><stylePalette palette="okabeIto"/>a</p>
    <graph><stylePalette palette="okabeIto"/><point name="P">(1,2)</point></graph>
    <div><stylePalette palette="okabeIto"/>b</div>
expect:
    shows: "a [graph: point] b"
    renders:
        P: { style: { markerColor: "#1f5dff" } }
    diagnostics:
        - { level: warning, marks: <p><stylePalette palette="okabeIto"/>a</p> }
        - { level: warning, marks: '<graph><stylePalette palette="okabeIto"/><point name="P">(1,2)</point></graph>' }
        - { level: warning, marks: <div><stylePalette palette="okabeIto"/>b</div> }
expectedFailures:
    cells:
        ref: "#4196"
        reason: "no warning for a palette where nothing reads it"
        fails:
            - 'after the load: no warning at "<p><stylePalette palette=\"okabeIto\"/>a</p>"'
            - 'after the load: no warning at "<graph><stylePalette palette=\"okabeIto\"/><point name=\"P\">(1,2)</point></graph>"'
            - 'after the load: no warning at "<div><stylePalette palette=\"okabeIto\"/>b</div>"'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a palette in a setup in a graph or a paragraph is a warning and styles nothing
doenetML: |
    <p><setup><stylePalette palette="okabeIto"/></setup>a</p>
    <graph><setup><stylePalette palette="tolBright"/></setup><point name="P">(1,2)</point></graph>
    <graph><point name="Q">(1,2)</point></graph>
expect:
    shows: "a [graph: point] [graph: point]"
    renders:
        P: { style: { markerColor: "#1f5dff" } }
        Q: { style: { markerColor: "#1f5dff" } }
    diagnostics:
        - { level: warning, marks: <stylePalette palette="okabeIto"/> }
        - { level: warning, marks: <stylePalette palette="tolBright"/> }
expectedFailures:
    js:
        ref: "#4197"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<stylePalette palette=\"okabeIto\"/>"'
            - 'after the load: no warning at "<stylePalette palette=\"tolBright\"/>"'
    cells:
        ref: "#4197"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<stylePalette palette=\"okabeIto\"/>"'
            - 'after the load: no warning at "<stylePalette palette=\"tolBright\"/>"'
```

### stylePalette.resets: a palette starts its division's styles afresh

**Statement.** A division that selects a palette starts its styles from that palette: the
`<styleDefinition>`s of the divisions around it don't reach it. The definitions in the division
itself apply over the palette, whether written before or after the `<stylePalette>`, and so do those
in the divisions inside it.

```yaml case
name: a palette in a division leaves out the definitions around it; those in it and in its divisions apply over it, before or after
doenetML: |
    <setup><styleDefinition styleNumber="1" markerColor="green"/></setup>
    <styleDefinition styleNumber="5" markerColor="green"/>
    <section name="s1">
      <styleDefinition styleNumber="2" markerSize="9"/>
      <stylePalette palette="okabeIto"/>
      <styleDefinition styleNumber="3" markerSize="7"/>
      <graph><point name="A">(1,2)</point><point name="B" styleNumber="2">(1,2)</point><line name="l" styleNumber="2" through="(0,0) (1,1)"/><point name="E" styleNumber="3">(1,2)</point><point name="H" styleNumber="5">(1,2)</point></graph>
      <subsection name="t"><styleDefinition styleNumber="4" markerSize="8"/><graph><point name="F" styleNumber="2">(1,2)</point><point name="G" styleNumber="4">(1,2)</point></graph></subsection>
    </section>
    <section name="s2"><graph><point name="C">(1,2)</point><point name="D" styleNumber="5">(1,2)</point></graph></section>
expect:
    renders:
        s1.A: { style: { markerColor: "#0072b2" } }
        s1.B: { style: { markerColor: "#c15400", markerSize: 9 } }
        s1.l: { style: { lineColor: "#c15400" } }
        s1.E: { style: { markerColor: "#009e73", markerSize: 7 } }
        s1.t.F: { style: { markerColor: "#c15400", markerSize: 9 } }
        s1.t.G: { style: { markerColor: "#cc79a7", markerSize: 8 } }
        s1.H: { style: { markerColor: "#000000" } }
        s2.C: { style: { markerColor: green } }
        s2.D: { style: { markerColor: green } }
```

```yaml case
name: a palette in a subsection leaves out its section's definitions
doenetML: |
    <section name="s"><styleDefinition styleNumber="2" markerSize="9"/>
      <graph><point name="A" styleNumber="2">(1,2)</point></graph>
      <subsection name="t"><stylePalette palette="okabeIto"/><graph><point name="B" styleNumber="2">(1,2)</point></graph></subsection>
    </section>
expect:
    renders:
        s.A: { style: { markerColor: "#D4042D", markerSize: 9 } }
        s.t.B: { style: { markerColor: "#c15400", markerSize: 5 } }
```

### stylePalette.one: a division selects one palette, the last written

**Statement.** Of several `<stylePalette>`s in one division, the last in the document's order is
selected (a `<setup>`'s among the others, in its place), and each before it is a warning: it is
ignored in deference to the last (DIAGNOSTICS-2.1).

```yaml case
name: of two palettes in a division, the last is selected, and the first is a warning
doenetML: |
    <stylePalette palette="okabeIto"/>
    <stylePalette palette="tolBright"/>
    <graph><point name="P">(1,2)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#4477aa" } }
    diagnostics:
        - { level: warning, marks: <stylePalette palette="okabeIto"/> }
```

```yaml case
name: the order is the document's, a setup's palette among the others, before or after
doenetML: |
    <setup><stylePalette palette="tolBright"/></setup>
    <stylePalette palette="okabeIto"/>
    <graph><point name="P">(1,2)</point></graph>
    <section name="s"><stylePalette palette="ibm"/><setup><stylePalette palette="tolMuted"/></setup><graph><point name="Q">(1,2)</point></graph></section>
expect:
    renders:
        P: { style: { markerColor: "#0072b2" } }
        s.Q: { style: { markerColor: "#332288" } }
    diagnostics:
        - { level: warning, marks: <stylePalette palette="tolBright"/> }
        - { level: warning, marks: <stylePalette palette="ibm"/> }
```

## Style numbers past the palette

### stylePalette.cycle: past a selected palette's last style, the styles repeat

**Statement.** In a division that selects a palette (its own or one around it), a style number past
the palette's last style draws in the style as many places back as the palette has styles: in
`okabeIto`'s 8, style 10 is style 2 and style 17 style 1. A `<styleDefinition>` of such a number
starts from the style it cycles to (styleDefinition.new-style).

```yaml case
name: a style number past the palette's last style takes the style as many places back as the palette has styles
doenetML: |
    <stylePalette palette="okabeIto"/>
    <graph><point name="P" styleNumber="10">(1,2)</point><point name="Q" styleNumber="17">(3,4)</point></graph>
    <section name="s"><graph><point name="R" styleNumber="18">(1,2)</point></graph></section>
expect:
    renders:
        P: { style: { markerColor: "#c15400", markerStyle: square } }
        Q: { style: { markerColor: "#0072b2", markerStyle: circle } }
        s.R: { style: { markerColor: "#c15400", markerStyle: square } }
```

```yaml case
name: a definition of a style past the palette's last starts from the style it cycles to
doenetML: |
    <stylePalette palette="okabeIto"/>
    <styleDefinition styleNumber="10" markerSize="8"/>
    <graph><point name="P" styleNumber="10">(1,2)</point><point name="Q" styleNumber="18">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#c15400", markerStyle: square, markerSize: 8 } }
        Q: { style: { markerColor: "#c15400", markerStyle: square, markerSize: 5 } }
```

## The page's text

### stylePalette.page-text: a palette restyles styles 1 and up, never the page's text

**Statement.** A palette restyles styles 1 and up. Style 0, the page's text (INHERITANCE-1.5,
#2695), is the same under every palette: unstyled text, and a label written with `styleNumber="0"`,
keep the page's text color. Text written in a style, and a label in its object's style, take the
palette's text color for that style.

```yaml case
principle: INHERITANCE-1.5
name: a palette restyles style 1 and the label in it, not the page's text
doenetML: |
    <stylePalette palette="okabeIto"/>
    <graph><point name="P">(1,2)<label>A</label></point><point name="Q">(3,4)<label styleNumber="0">B</label></point></graph>
expect:
    renders:
        P: { style: { markerColor: "#0072b2", labelColor: "#0072b2" } }
        Q: { style: { markerColor: "#0072b2", labelColor: black, labelColorDarkMode: white } }
```

```yaml case
principle: INHERITANCE-1.5
name: under a palette, unstyled text keeps the page's text color; text written in a style takes the palette's
doenetML: |
    <stylePalette palette="categorical"/>
    <styleDefinition styleNumber="3" textColor="green"/>
    <p><text name="t">a</text> <text name="two" styleNumber="2">b</text> <text name="twelve" styleNumber="12">c</text> <text name="three" styleNumber="3">d</text> <m name="m">x</m></p>
expect:
    shows: "a b c d x"
    references:
        - { ref: $t.textColor, value: black }
        - { ref: $m.textColor, value: black }
        - { ref: $two.textColor, value: orange }
        - { ref: $twelve.textColor, value: orange }
        - { ref: $three.textColor, value: green }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "textColor isn't a property: every reference reads null"
        fails:
            - "after the load: $t.textColor is"
            - "after the load: $two.textColor is"
            - "after the load: $twelve.textColor is"
            - "after the load: $three.textColor is"
            - "after the load: $m.textColor is"
```
