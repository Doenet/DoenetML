# `<styleDefinition>`

What a `<styleDefinition>` does on its own: which style it changes, what it changes of it, what a
style no palette has starts from, in which order several apply, which values its attributes take,
and where it applies. This is a tag spec ([README](README.md)): each statement has an id from what
it says, `styleDefinition.changes`, and under it the cases that check it, run on the JavaScript core
and the cells core.

What a style is, and what is drawn in it, is stated elsewhere; a statement here names it:

- a graphical object in a graph is drawn in the style its `styleNumber` selects, its label in the
  style's text color, and a style attribute written on the object overrides its style's; a style
  number no style is defined for is drawn in the default style (INHERITANCE-1.11);
- which style an object has, written on it or around it, the nearest winning, style 1 by default
  for a graphical object and style 0, the page's text, for everything else (INHERITANCE-1.5,
  #2695); style 0 can't be redefined (INHERITANCE-1.5);
- the palette a division starts from, and what a style number past it draws, is `<stylePalette>`'s
  spec.

A result is read through `renders`, which gives the resolved style of what a graph draws (README,
"Checks of one component"), and, for a text's color or a style's background, through a reference to
the property (`textColor`, `backgroundColor`).

## What a definition changes

### styleDefinition.changes: a definition changes what it writes of one style, and keeps the rest

**Statement.** `<styleDefinition styleNumber="n" …/>` changes style `n` (style 1 when `styleNumber`
isn't written) for every object in its scope (styleDefinition.scope) drawn in that style: each
attribute written replaces the style's value, and every attribute not written keeps the value the
style had. Its attributes are the colors of a line, a marker, a fill, text, a background and a
high-contrast color, each with its `…DarkMode` for the dark theme, `lineWidth`, `lineStyle`,
`lineOpacity`, `markerStyle`, `markerSize`, `markerFilled`, `markerOpacity`, `fillOpacity`,
`fillStyle` and `fillPatternOpacity`. The text color is what a label in that style is drawn in.

```yaml case
name: a definition changes the attributes written and keeps the style's others
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="green"/></setup>
    <graph><point name="P" styleNumber="2">(1,2)</point><line name="l" styleNumber="2" through="(0,0) (1,1)"/></graph>
expect:
    renders:
        P: { style: { markerColor: green, markerStyle: square, markerSize: 5, markerOpacity: 0.7 } }
        l: { style: { lineColor: "#D4042D", lineColorDarkMode: "#F1466A", lineWidth: 2 } }
```

```yaml case
name: with no styleNumber written, a definition changes style 1
doenetML: |
    <setup><styleDefinition markerColor="green"/></setup>
    <graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: green } }
        Q: { style: { markerColor: "#D4042D" } }
```

```yaml case
name: each attribute a definition writes is drawn, in both themes
doenetML: |
    <setup><styleDefinition styleNumber="2" lineColor="green" lineColorDarkMode="yellow" lineWidth="5" lineStyle="dashed" lineOpacity="0.5" markerColor="brown" markerColorDarkMode="orange" markerStyle="diamond" markerSize="8" markerFilled="false" markerOpacity="0.4" fillColor="purple" fillColorDarkMode="pink" fillOpacity="0.6" textColor="teal" textColorDarkMode="cyan"/></setup>
    <graph>
      <point name="P" styleNumber="2">(1,2)<label>A</label></point>
      <circle name="c" styleNumber="2" filled center="(0,0)" radius="1"/>
    </graph>
expect:
    renders:
        P:
            style: { markerColor: brown, markerColorDarkMode: orange, markerStyle: diamond, markerSize: 8, filled: false, markerOpacity: 0.4, labelColor: teal, labelColorDarkMode: cyan }
        c:
            filled: true
            style: { lineColor: green, lineColorDarkMode: yellow, lineWidth: 5, lineStyle: dashed, lineOpacity: 0.5, fillColor: purple, fillColorDarkMode: pink, fillOpacity: 0.6 }
```

```yaml case
name: a background color a definition writes is its style's, read on an object drawn in it
doenetML: |
    <setup><styleDefinition styleNumber="2" backgroundColor="yellow"/><styleDefinition styleNumber="3" backgroundColor="pink"/></setup>
    <graph><point name="P" styleNumber="2">(1,2)</point><point name="Q" styleNumber="3">(3,4)</point></graph>
expect:
    references:
        - { ref: $P.backgroundColor, value: yellow }
        - { ref: $Q.backgroundColor, value: pink }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "backgroundColor isn't a property: the references read null"
        fails:
            - "after the load: $P.backgroundColor is"
            - "after the load: $Q.backgroundColor is"
```

### styleDefinition.new-style: a style number no style has yet starts from the default style

**Statement.** A definition of a style number that its division's palette doesn't have starts what
it draws in a graph from the default style, style 1's look in the `default` palette (a blue circle
of size 5), whatever style 1 has been changed to; in a division that selects a palette, it starts
from the palette's style the number cycles to (stylePalette.cycle). What it writes goes over that.
Its text color, unless the definition writes one, is the page's text color, not the default
style's (#3250): a label drawn in the new style, and text written in it, are in the page's color.

```yaml case
name: a style no palette has starts from the default style, whatever style 1 is
doenetML: |
    <setup><styleDefinition styleNumber="1" markerColor="green"/><styleDefinition styleNumber="9" markerSize="8" lineWidth="7"/></setup>
    <graph><point name="P" styleNumber="9">(1,2)</point><line name="l" styleNumber="9" through="(0,0) (1,1)"/><point name="Q" styleNumber="7">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff", markerColorDarkMode: "#648FFF", markerStyle: circle, markerSize: 8, markerOpacity: 0.7 } }
        l: { style: { lineColor: "#1f5dff", lineWidth: 7, lineOpacity: 0.7 } }
        Q: { style: { markerColor: "#1f5dff", markerStyle: circle, markerSize: 5 } }
```

```yaml case
name: a new style with no text color of its own draws its text in the page's color
doenetML: |
    <setup><styleDefinition styleNumber="20" markerSize="8"/></setup>
    <graph><point name="P" styleNumber="20">(1,2)<label>A</label></point></graph>
    <text name="t" styleNumber="20">a</text>
expect:
    shows: "[graph: point] a"
    renders:
        P: { style: { markerColor: "#1f5dff", markerSize: 8, labelColor: black, labelColorDarkMode: white } }
    references:
        - { ref: $t.textColor, value: black }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "textColor isn't a property: the reference reads null"
        fails:
            - "after the load: $t.textColor is"
```

### styleDefinition.order: definitions of one style apply in the document's order

**Statement.** Several definitions of one style in a division apply in the order they are written
in the document, a `<setup>`'s in its place, each over the ones before: for an attribute written in
two, the later one is drawn, and an attribute written in only one is kept.

```yaml case
name: definitions of one style apply in document order, each over the last, a setup's before or after
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="green" markerStyle="diamond"/><styleDefinition styleNumber="4" markerColor="green"/><styleDefinition styleNumber="4" markerColor="brown"/></setup>
    <styleDefinition styleNumber="2" markerColor="brown" markerSize="9"/>
    <graph><point name="P" styleNumber="2">(1,2)</point><point name="R" styleNumber="4">(3,4)</point></graph>
    <section name="s"><styleDefinition styleNumber="3" markerColor="brown" markerSize="9"/><setup><styleDefinition styleNumber="3" markerColor="green" markerStyle="square"/></setup><graph><point name="Q" styleNumber="3">(1,2)</point></graph></section>
expect:
    renders:
        P: { style: { markerColor: brown, markerStyle: diamond, markerSize: 9 } }
        R: { style: { markerColor: brown } }
        s.Q: { style: { markerColor: green, markerStyle: square, markerSize: 9 } }
```

## The values a definition takes

### styleDefinition.style-number: `styleNumber` is a whole number from 1, written as text; 0, below or a reference is an error, and the definition changes nothing

**Statement.** A definition's `styleNumber` is read as an integer is, rounded to the nearest
(ATTRIBUTES-1.1). Style 0 is the page's text, which a definition can't change (INHERITANCE-1.5),
and no style is numbered below 0: `styleNumber="0"` or a negative number is an error at the
attribute, and the definition changes no style (#3250). The style number is read when the document
loads, so it must be written as text: written as a reference, it is an error at the attribute, and
the definition changes no style (#3250).

```yaml case
principle: ATTRIBUTES-1.1
name: a definition's styleNumber is rounded
doenetML: |
    <setup><styleDefinition styleNumber="1.6" markerColor="green"/></setup>
    <graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff" } }
        Q: { style: { markerColor: green } }
```

```yaml case
principle: INHERITANCE-1.5
name: styleNumber 0 or a negative one is an error, and no style changes
doenetML: |
    <setup><styleDefinition styleNumber="0" markerColor="green" textColor="red"/><styleDefinition styleNumber="-1" markerSize="9"/></setup>
    <graph><point name="P">(1,2)<label>A</label></point><point name="Q">(3,4)<label styleNumber="0">B</label></point></graph>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff", markerSize: 5, labelColor: "#2963FF" } }
        Q: { style: { labelColor: black } }
    diagnostics:
        - { level: error, marks: styleNumber="0" }
        - { level: error, marks: styleNumber="-1" }
expectedFailures:
    cells:
        ref: "#4198"
        reason: "no error, and both definitions restyle style 1"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders P: style.labelColor"
            - 'after the load: no error at "styleNumber=\"0\""'
            - 'after the load: no error at "styleNumber=\"-1\""'
```

```yaml case
name: a styleNumber written as a reference is an error, and no style changes
doenetML: |
    <number name="n">2</number>
    <setup><styleDefinition styleNumber="$n" markerColor="green"/></setup>
    <graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph>
expect:
    shows: "2 ⟦⟧ [graph: point, point]"
    renders:
        P: { style: { markerColor: "#1f5dff" } }
        Q: { style: { markerColor: "#D4042D" } }
    diagnostics:
        - { level: error, marks: styleNumber="$n" }
expectedFailures:
    cells:
        ref: "#4204"
        reason: "no error, and the definition restyles style 1"
        fails:
            - 'after the load: shows "2\n\n[graph: point, point]", expected "2 ⟦⟧ [graph: point, point]"'
            - "after the load: renders P: style.markerColor"
            - 'after the load: no error at "styleNumber=\"$n\""'
```

### styleDefinition.colors: a color is any color CSS draws, read without case

**Statement.** A color attribute takes any color CSS draws: a named color (`orangered`,
`lightgreen`, `transparent`, …), `#rgb`, `#rrggbb` and `#rrggbbaa`, and the `rgb()` and `hsl()`
forms. It is read without case, and drawn as written.

```yaml case
name: named colors, hex colors with and without alpha, rgb() and hsl() are drawn as written
doenetML: |
    <setup>
      <styleDefinition styleNumber="2" markerColor="orangered"/>
      <styleDefinition styleNumber="3" markerColor="lightgreen"/>
      <styleDefinition styleNumber="4" markerColor="transparent"/>
      <styleDefinition styleNumber="5" markerColor="rgb(10, 20, 30)"/>
      <styleDefinition styleNumber="6" markerColor="hsl(120, 50%, 50%)"/>
      <styleDefinition styleNumber="7" markerColor="#abc"/>
      <styleDefinition styleNumber="8" markerColor="#11223344"/>
      <styleDefinition styleNumber="9" markerColor="Yellow"/>
    </setup>
    <graph>
      <point name="P2" styleNumber="2">(1,2)</point><point name="P3" styleNumber="3">(1,2)</point>
      <point name="P4" styleNumber="4">(1,2)</point><point name="P5" styleNumber="5">(1,2)</point>
      <point name="P6" styleNumber="6">(1,2)</point><point name="P7" styleNumber="7">(1,2)</point>
      <point name="P8" styleNumber="8">(1,2)</point><point name="P9" styleNumber="9">(1,2)</point>
    </graph>
expect:
    renders:
        P2: { style: { markerColor: orangered } }
        P3: { style: { markerColor: lightgreen } }
        P4: { style: { markerColor: transparent } }
        P5: { style: { markerColor: "rgb(10, 20, 30)" } }
        P6: { style: { markerColor: "hsl(120, 50%, 50%)" } }
        P7: { style: { markerColor: "#abc" } }
        P8: { style: { markerColor: "#11223344" } }
        P9: { style: { markerColor: yellow } }
```

### styleDefinition.dark-mode: a color written for the light theme gives the dark theme one, unless that is written too

**Statement.** A color written without its `…DarkMode` partner gives the dark theme a color made
from it, so that it reads on the dark page; one written for the dark theme is drawn as written. A
text color written this way is what a label in that style is drawn in, in each theme.

```yaml case
# Pinning: no statement decides the exact dark-mode color made from a light one. Both cores
# agree; the case marks what they do, so that a change shows.
name: a color written without its dark-mode partner gets one made from it; one written is kept
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="RED" lineColor="green" lineColorDarkMode="Yellow" fillColor="#123456" textColor="green"/></setup>
    <graph><point name="P" styleNumber="2">(1,2)<label>A</label></point><circle name="c" styleNumber="2" filled center="(0,0)" radius="1"/></graph>
expect:
    renders:
        P: { style: { markerColor: red, markerColorDarkMode: "#ff3333", labelColor: green, labelColorDarkMode: "#80ff80" } }
        c: { style: { lineColor: green, lineColorDarkMode: yellow, fillColor: "#123456", fillColorDarkMode: "#2363a4" } }
```

### styleDefinition.values: a value a definition can't take is an error, and the style keeps its own; an empty one a warning

**Statement.** A value the DoenetML shows an attribute can't take is an error at the attribute
(DIAGNOSTICS-2.8): a keyword the attribute doesn't take (a `markerStyle` that is no shape, a
`lineStyle` that is no line style), text where it reads a number, an opacity outside 0 to 1, a
negative `lineWidth` or `markerSize`, and text that is no color (styleDefinition.colors). The
definition is made as if the attribute weren't written, so the style keeps its own value for it.
An attribute written empty is read as not written, with a warning (#3250).

```yaml case
name: a keyword or a number a definition can't read is an error, and the style keeps its own
doenetML: |
    <setup><styleDefinition styleNumber="2" markerStyle="blob" markerSize="big" lineStyle="wavy" markerColor="green"/></setup>
    <graph><point name="P" styleNumber="2">(1,2)</point><line name="l" styleNumber="2" through="(0,0) (1,1)"/></graph>
expect:
    renders:
        P: { style: { markerColor: green, markerStyle: square, markerSize: 5 } }
        l: { style: { lineStyle: solid } }
    diagnostics:
        - { level: error, marks: markerStyle="blob" }
        - { level: error, marks: markerSize="big" }
        - { level: error, marks: lineStyle="wavy" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the marker shape blob and a size of null are drawn"
        fails:
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.markerSize"
            - 'after the load: no error at "markerStyle=\"blob\""'
            - 'after the load: no error at "markerSize=\"big\""'
            - 'after the load: no error at "lineStyle=\"wavy\""'
    cells:
        ref: "#3072"
        reason: "silent: the marker shape blob and a size of null are drawn"
        fails:
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.markerSize"
            - 'after the load: no error at "markerStyle=\"blob\""'
            - 'after the load: no error at "markerSize=\"big\""'
            - 'after the load: no error at "lineStyle=\"wavy\""'
```

```yaml case
name: an opacity outside 0 to 1, or a negative width or size, is an error; 0 and 1 are not
doenetML: |
    <setup>
      <styleDefinition styleNumber="2" lineOpacity="1.5" markerOpacity="-0.2" fillOpacity="2" lineWidth="-1" markerSize="-3"/>
      <styleDefinition styleNumber="3" lineOpacity="0" markerOpacity="1" fillOpacity="0" lineWidth="0" markerSize="0"/>
    </setup>
    <graph>
      <point name="P" styleNumber="2">(1,2)</point><circle name="c" styleNumber="2" filled center="(0,0)" radius="1"/>
      <point name="Q" styleNumber="3">(3,4)</point><circle name="d" styleNumber="3" filled center="(4,0)" radius="1"/>
    </graph>
expect:
    renders:
        P: { style: { markerOpacity: 0.7, markerSize: 5 } }
        c: { style: { lineOpacity: 0.7, fillOpacity: 0.3, lineWidth: 2 } }
        Q: { style: { markerOpacity: 1, markerSize: 0 } }
        d: { style: { lineOpacity: 0, fillOpacity: 0, lineWidth: 0 } }
    diagnostics:
        - { level: error, marks: lineOpacity="1.5" }
        - { level: error, marks: markerOpacity="-0.2" }
        - { level: error, marks: fillOpacity="2" }
        - { level: error, marks: lineWidth="-1" }
        - { level: error, marks: markerSize="-3" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the values are drawn as written"
        fails:
            - "after the load: renders P: style.markerOpacity"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders c: style.lineOpacity"
            - "after the load: renders c: style.fillOpacity"
            - "after the load: renders c: style.lineWidth"
            - 'after the load: no error at "lineOpacity=\"1.5\""'
            - 'after the load: no error at "markerOpacity=\"-0.2\""'
            - 'after the load: no error at "fillOpacity=\"2\""'
            - 'after the load: no error at "lineWidth=\"-1\""'
            - 'after the load: no error at "markerSize=\"-3\""'
    cells:
        ref: "#3072"
        reason: "silent: the values are drawn as written"
        fails:
            - "after the load: renders P: style.markerOpacity"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders c: style.lineOpacity"
            - "after the load: renders c: style.fillOpacity"
            - "after the load: renders c: style.lineWidth"
            - 'after the load: no error at "lineOpacity=\"1.5\""'
            - 'after the load: no error at "markerOpacity=\"-0.2\""'
            - 'after the load: no error at "fillOpacity=\"2\""'
            - 'after the load: no error at "lineWidth=\"-1\""'
            - 'after the load: no error at "markerSize=\"-3\""'
```

```yaml case
name: text that is no color is an error, and the style keeps its own color
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="notacolor" lineColor="#12345" fillColor="rgb(1, 2)"/></setup>
    <graph><point name="P" styleNumber="2">(1,2)</point><circle name="c" styleNumber="2" filled center="(0,0)" radius="1"/></graph>
expect:
    renders:
        P: { style: { markerColor: "#D4042D" } }
        c: { style: { lineColor: "#D4042D", fillColor: "#D4042D" } }
    diagnostics:
        - { level: error, marks: markerColor="notacolor" }
        - { level: error, marks: lineColor="#12345" }
        - { level: error, marks: fillColor="rgb(1, 2)" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the text is drawn as the color"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders c: style.lineColor"
            - "after the load: renders c: style.fillColor"
            - 'after the load: no error at "markerColor=\"notacolor\""'
            - 'after the load: no error at "lineColor=\"#12345\""'
            - 'after the load: no error at "fillColor=\"rgb(1"'
    cells:
        ref: "#3072"
        reason: "silent: the text is drawn as the color"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders c: style.lineColor"
            - "after the load: renders c: style.fillColor"
            - 'after the load: no error at "markerColor=\"notacolor\""'
            - 'after the load: no error at "lineColor=\"#12345\""'
            - 'after the load: no error at "fillColor=\"rgb(1"'
```

```yaml case
name: an empty attribute is a warning, read as not written
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="" markerSize=""/><styleDefinition styleNumber="" markerStyle="diamond"/></setup>
    <graph><point name="P" styleNumber="2">(1,2)</point><point name="Q">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#D4042D", markerSize: 5 } }
        Q: { style: { markerStyle: diamond } }
    diagnostics:
        - { level: warning, marks: markerColor="" }
        - { level: warning, marks: markerSize="" }
        - { level: warning, marks: styleNumber="" }
expectedFailures:
    js:
        ref: "#4199"
        reason: 'silent: an empty color and a size of null are drawn, and a definition with styleNumber="" changes no style'
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders Q: style.markerStyle"
            - 'after the load: no warning at "markerColor=\"\""'
            - 'after the load: no warning at "markerSize=\"\""'
            - 'after the load: no warning at "styleNumber=\"\""'
    cells:
        ref: "#4199"
        reason: "silent: an empty color and a size of null are drawn"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.markerSize"
            - 'after the load: no warning at "markerColor=\"\""'
            - 'after the load: no warning at "markerSize=\"\""'
            - 'after the load: no warning at "styleNumber=\"\""'
```

### styleDefinition.reference: a value but the style number may be a reference, and the style follows it as it changes

**Statement.** Every attribute of a definition but `styleNumber` (a color, a size, a width, an
opacity, a shape) may be written as a reference (ATTRIBUTES-1.2): the style takes the value, and
when the value changes, everything drawn in the style is redrawn with the new one (#3250). A value
from a reference that can change, while it is one the attribute can't take (styleDefinition.values),
is an info and is read as not written (DIAGNOSTICS-2.8, Exceptions), so the style keeps its own
value; the info goes when the value is one the attribute takes (DIAGNOSTICS-2.9).

```yaml case
principle: ATTRIBUTES-1.2
name: a color and a size from references follow them as they change
doenetML: |
    <textInput name="c" prefill="green"/><mathInput name="s" prefill="8"/>
    <setup><styleDefinition styleNumber="2" markerColor="$c" markerSize="$s"/></setup>
    <graph><point name="Q" styleNumber="2">(1,2)</point></graph>
expect:
    renders:
        Q: { style: { markerColor: green, markerSize: 8 } }
steps:
    - do: typeText
      name: c
      value: brown
      expect:
          renders:
              Q: { style: { markerColor: brown, markerSize: 8 } }
    - do: typeMath
      name: s
      value: "3"
      expect:
          renders:
              Q: { style: { markerColor: brown, markerSize: 3 } }
expectedFailures:
    cells:
        ref: "#4203"
        reason: "a value from a reference is ignored, with a warning: style 2 unchanged"
        fails:
            - "after the load: renders Q: style.markerColor"
            - "after the load: renders Q: style.markerSize"
            - 'after the load: unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
            - "after step 1 (typeText): renders Q: style.markerColor"
            - "after step 1 (typeText): renders Q: style.markerSize"
            - 'after step 1 (typeText): unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
            - "after step 2 (typeMath): renders Q: style.markerColor"
            - "after step 2 (typeMath): renders Q: style.markerSize"
            - 'after step 2 (typeMath): unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: a color or a size from a reference that the definition can't take is an info that follows it, and the style keeps its own
doenetML: |
    <textInput name="c" prefill="notacolor"/><mathInput name="s" prefill="-3"/>
    <setup><styleDefinition styleNumber="2" markerColor="$c" markerSize="$s"/></setup>
    <graph><point name="Q" styleNumber="2">(1,2)</point></graph>
expect:
    renders:
        Q: { style: { markerColor: "#D4042D", markerSize: 5 } }
    diagnostics:
        - { level: info, marks: markerColor="$c" }
        - { level: info, marks: markerSize="$s" }
steps:
    - do: typeText
      name: c
      value: brown
      expect:
          renders:
              Q: { style: { markerColor: brown, markerSize: 5 } }
          diagnostics:
              - { level: info, marks: markerSize="$s" }
    - do: typeMath
      name: s
      value: "3"
      expect:
          renders:
              Q: { style: { markerColor: brown, markerSize: 3 } }
    - do: typeText
      name: c
      value: notacolor
      expect:
          renders:
              Q: { style: { markerColor: "#D4042D", markerSize: 3 } }
          diagnostics:
              - { level: info, marks: markerColor="$c" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the color and the size are drawn as typed"
        fails:
            - "after the load: renders Q: style.markerColor"
            - "after the load: renders Q: style.markerSize"
            - 'after the load: no info at "markerColor=\"$c\""'
            - 'after the load: no info at "markerSize=\"$s\""'
            - "after step 1 (typeText): renders Q: style.markerSize"
            - 'after step 1 (typeText): no info at "markerSize=\"$s\""'
            - "after step 3 (typeText): renders Q: style.markerColor"
            - 'after step 3 (typeText): no info at "markerColor=\"$c\""'
    cells:
        ref: "#4203"
        reason: "a value from a reference is ignored, with a warning and no info: style 2 unchanged"
        fails:
            - 'after the load: no info at "markerColor=\"$c\""'
            - 'after the load: no info at "markerSize=\"$s\""'
            - 'after the load: unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
            - "after step 1 (typeText): renders Q: style.markerColor"
            - 'after step 1 (typeText): no info at "markerSize=\"$s\""'
            - 'after step 1 (typeText): unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
            - "after step 2 (typeMath): renders Q: style.markerColor"
            - "after step 2 (typeMath): renders Q: style.markerSize"
            - 'after step 2 (typeMath): unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
            - "after step 3 (typeText): renders Q: style.markerSize"
            - 'after step 3 (typeText): no info at "markerColor=\"$c\""'
            - 'after step 3 (typeText): unexpected warning cells-unsupported at "<styleDefinition styleNumber=\"'
```

## Where a definition applies

### styleDefinition.scope: a definition styles the document or division it is in, before or after it, and the divisions inside

**Statement.** A `<styleDefinition>` written in a `<document>` or a division, directly, in its
`<setup>`, or put there by a `<group>`, a `<repeat>` or a `<case>` (PLACEMENT-1.2), changes its
style for everything in that division, written before or after it, and in the divisions inside,
which may change it again for themselves. It doesn't reach outside the division. Written anywhere
else (in a `<p>` or a `<graph>`, or in a `<setup>` inside one of them) it changes nothing, and is a
warning (DIAGNOSTICS-2.1).

```yaml case
name: a definition styles its division, before or after it, and the divisions in it, which may change it again; not outside
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="green"/></setup>
    <section name="s1">
      <graph><point name="A" styleNumber="2">(1,2)</point></graph>
      <subsection name="t"><graph><point name="B" styleNumber="2">(1,2)</point></graph></subsection>
      <subsection name="u"><styleDefinition styleNumber="2" markerSize="7"/><graph><point name="E" styleNumber="2">(1,2)</point></graph></subsection>
      <styleDefinition styleNumber="2" markerSize="9"/>
    </section>
    <section name="s2"><graph><point name="C" styleNumber="2">(1,2)</point></graph></section>
    <graph><point name="D" styleNumber="2">(1,2)</point></graph>
expect:
    renders:
        s1.A: { style: { markerColor: green, markerSize: 9 } }
        s1.t.B: { style: { markerColor: green, markerSize: 9 } }
        s1.u.E: { style: { markerColor: green, markerSize: 7 } }
        s2.C: { style: { markerColor: green, markerSize: 5 } }
        D: { style: { markerColor: green, markerSize: 5 } }
```

```yaml case
principle: PLACEMENT-1.2
name: put in a division by a group, a repeat or a case, a definition is the division's
doenetML: |
    <section name="s1"><group><styleDefinition styleNumber="2" markerColor="green"/></group><graph><point name="A" styleNumber="2">(1,2)</point></graph></section>
    <section name="s2"><repeatForSequence from="1" to="1"><styleDefinition styleNumber="2" markerColor="green"/></repeatForSequence><graph><point name="B" styleNumber="2">(1,2)</point></graph></section>
    <section name="s3"><conditionalContent><case condition="true"><styleDefinition styleNumber="2" markerColor="green"/></case></conditionalContent><graph><point name="C" styleNumber="2">(1,2)</point></graph></section>
expect:
    renders:
        s1.A: { style: { markerColor: green } }
        s2.B: { style: { markerColor: green } }
        s3.C: { style: { markerColor: green } }
expectedFailures:
    cells:
        ref: "#4195"
        reason: "a definition a group, a repeat or a case puts in a section is ignored: style 2's red"
        fails:
            - "after the load: renders s1.A: style.markerColor"
            - "after the load: renders s2.B: style.markerColor"
            - "after the load: renders s3.C: style.markerColor"
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a definition in a paragraph or a graph is a warning and styles nothing
doenetML: |
    <p><styleDefinition styleNumber="2" markerColor="green"/>a</p>
    <graph><styleDefinition styleNumber="2" markerColor="green"/><point name="P" styleNumber="2">(1,2)</point></graph>
expect:
    shows: "a [graph: point]"
    renders:
        P: { style: { markerColor: "#D4042D" } }
    diagnostics:
        - { level: warning, marks: <p><styleDefinition styleNumber="2" markerColor="green"/>a</p> }
        - { level: warning, marks: '<graph><styleDefinition styleNumber="2" markerColor="green"/><point name="P" styleNumber="2">(1,2)</point></graph>' }
expectedFailures:
    cells:
        ref: "#4196"
        reason: "no warning for a definition where nothing reads it"
        fails:
            - 'after the load: no warning at "<p><styleDefinition styleNumber=\"2\" markerColor=\"green\"/>a</p>"'
            - 'after the load: no warning at "<graph><styleDefinition styleNumber=\"'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a definition in a setup in a graph or a paragraph is a warning and styles nothing
doenetML: |
    <p><setup><styleDefinition styleNumber="2" markerSize="9"/></setup>a</p>
    <graph><setup><styleDefinition styleNumber="2" markerColor="green"/></setup><point name="P" styleNumber="2">(1,2)</point></graph>
    <graph><point name="Q" styleNumber="2">(1,2)</point></graph>
expect:
    shows: "a [graph: point] [graph: point]"
    renders:
        P: { style: { markerColor: "#D4042D" } }
        Q: { style: { markerColor: "#D4042D", markerSize: 5 } }
    diagnostics:
        - { level: warning, marks: <styleDefinition styleNumber="2" markerSize="9"/> }
        - { level: warning, marks: <styleDefinition styleNumber="2" markerColor="green"/> }
expectedFailures:
    js:
        ref: "#4197"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<styleDefinition styleNumber=\"2\" markerSize=\"9\"/>"'
            - 'after the load: no warning at "<styleDefinition styleNumber=\"2\" markerColor=\"green\"/>"'
    cells:
        ref: "#4197"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<styleDefinition styleNumber=\"2\" markerSize=\"9\"/>"'
            - 'after the load: no warning at "<styleDefinition styleNumber=\"2\" markerColor=\"green\"/>"'
```

```yaml case
# Pinning: no statement decides whether a graph extended into another division is drawn in the
# styles of the division it is written in or of its source's. Both cores agree; the case marks what
# they do, so that a change shows.
name: a graph extended into another division is drawn in that division's styles
doenetML: |
    <section name="s1"><styleDefinition styleNumber="2" markerColor="green"/><graph name="g"><point name="A" styleNumber="2">(1,2)</point></graph></section>
    <section name="s2"><graph extend="$s1.g" name="g2"/></section>
expect:
    renders:
        s1.A: { style: { markerColor: green } }
        s2.g2.A: { style: { markerColor: "#D4042D" } }
```

### styleDefinition.wrapper: `<styleDefinitions>` isn't needed: its definitions are its division's, with a warning

**Statement.** `<styleDefinitions>`, a wrapper around definitions that older documents write in a
`<setup>`, is retired. The definitions in it apply as they would written without it: to the
division the wrapper is in, whether it is in that division's `<setup>` or written there directly.
The wrapper is a warning that it isn't needed (DIAGNOSTICS-2.1, #3250).

```yaml case
name: the definitions in a <styleDefinitions> are its division's, and the wrapper is a warning
doenetML: |
    <setup><styleDefinitions><styleDefinition styleNumber="2" markerColor="green"/></styleDefinitions></setup>
    <section name="s"><styleDefinitions><styleDefinition styleNumber="2" markerSize="9"/></styleDefinitions><graph><point name="Q" styleNumber="2">(1,2)</point></graph></section>
    <graph><point name="P" styleNumber="2">(1,2)</point></graph>
expect:
    renders:
        P: { style: { markerColor: green, markerSize: 5 } }
        s.Q: { style: { markerColor: green, markerSize: 9 } }
    diagnostics:
        - { level: warning, marks: <styleDefinitions><styleDefinition styleNumber="2" markerColor="green"/></styleDefinitions> }
        - { level: warning, marks: <styleDefinitions><styleDefinition styleNumber="2" markerSize="9"/></styleDefinitions> }
expectedFailures:
    js:
        ref: "#4202"
        reason: "no warning in a setup; outside one, the definitions are ignored"
        fails:
            - "after the load: renders s.Q: style.markerSize"
            - 'after the load: no warning at "<styleDefinitions><styleDefinition styleNumber=\"2\" markerColor=\"green\"/></styleDefinitions>"'
    cells:
        ref: "#4202"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<styleDefinitions><styleDefinition styleNumber=\"2\" markerColor=\"green\"/></styleDefinitions>"'
            - 'after the load: no warning at "<styleDefinitions><styleDefinition styleNumber=\"2\" markerSize=\"9\"/></styleDefinitions>"'
```

## Contrast

### styleDefinition.contrast: a style color with too little contrast is reported at the attribute that sets it

**Statement.** A style's colors are judged as the style is in each document or division a
definition of it is written in, with the definitions that reach it there (styleDefinition.scope),
whether or not anything is drawn in the style. Each pair with too little contrast to be read gets an
accessibility diagnostic of level 1: the text color against the style's background color, or
against the page where the style has none; the high-contrast color against the page; and a line or
a marker color, at its opacity, against the page. Each is judged in the light theme and in the dark
theme, with the dark-mode color written or the one made from the light color
(styleDefinition.dark-mode). Where a text color passes in the light theme and the dark-mode color
made from it doesn't, its diagnostic says so, and suggests a light color and a dark-mode color that
would pass. The message names the style's number and the colors compared, says so where it is the
dark theme's, and gives the contrast found and the one required: 4.5 to 1 for text and the
high-contrast color, 3 to 1 for a line or a marker.
The diagnostic marks the attribute that sets the color, which is what the author changes: of the
two that make the pair, the one the definitions write, and, where they write both a text color and
a background color, the one written later in the document. Which of a line's or a marker's color
and its opacity is marked, where both are written, isn't stated. A value that is no color isn't
judged: the style keeps its own (styleDefinition.values). A reference to a property of an object
drawn in the style doesn't report it again.

The cases check each diagnostic's level and the text it marks; its code is a note, and no case reads
the words of its message (the Tier 3 note of [the diagnostics](../principles/diagnostics.md)): what
the message says, as stated here, no case checks.

```yaml case
name: a text color with too little contrast with the page is reported once, at the attribute that sets it
doenetML: |
    <styleDefinition styleNumber="1" textColor="#ff9900"/>
    <p>The color of <text name="t">Hello</text> is $t.textColor.</p>
expect:
    accessibility:
        - { level: 1, marks: 'textColor="#ff9900"', code: doenet-a0007 }
expectedFailures:
    cells:
        ref: "#4611, #2983"
        reason: "the diagnostic marks the <styleDefinition> tag; a text has no textColor property"
        fails:
            - 'after the load: unexpected error cells-unknown-prop at "$t.textColor"'
            - 'after the load: no accessibility level 1 at "textColor=\"#ff9900\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0007 at "<styleDefinition"'
```

```yaml case
name: where the definitions write a text color and a background color, the one written later is marked
doenetML: |
    <styleDefinition styleNumber="15" textColor="#777777" backgroundColor="#c8c8c8"/>
    <styleDefinition styleNumber="21" textColor="#777777"/>
    <styleDefinition styleNumber="21" backgroundColor="#c8c8c8"/>
    <setup><styleDefinition styleNumber="4" textColor="#777777"/></setup>
    <styleDefinition styleNumber="4" backgroundColor="#c8c8c8"/>
expect:
    accessibility:
        - { level: 1, marks: 'backgroundColor="#c8c8c8"', code: doenet-a0007 }
        - { level: 1, marks: 'backgroundColor="#c8c8c8"', code: doenet-a0007 }
        - { level: 1, marks: 'backgroundColor="#c8c8c8"', code: doenet-a0007 }
expectedFailures:
    cells:
        ref: "#4611"
        reason: "each diagnostic marks the <styleDefinition> tag"
        fails:
            - 'after the load: no accessibility level 1 at "backgroundColor=\"#c8c8c8\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0007 at "<styleDefinition"'
```

```yaml case
name: a text color written after the background color is the one marked
doenetML: |
    <styleDefinition styleNumber="15" backgroundColor="#c8c8c8" textColor="#777777"/>
    <styleDefinition styleNumber="21" backgroundColor="#c8c8c8"/>
    <styleDefinition styleNumber="21" textColor="#777777"/>
    <setup><styleDefinition styleNumber="4" backgroundColor="#c8c8c8"/></setup>
    <styleDefinition styleNumber="4" textColor="#777777"/>
expect:
    accessibility:
        - { level: 1, marks: 'textColor="#777777"', code: doenet-a0007 }
        - { level: 1, marks: 'textColor="#777777"', code: doenet-a0007 }
        - { level: 1, marks: 'textColor="#777777"', code: doenet-a0007 }
expectedFailures:
    cells:
        ref: "#4611"
        reason: "each diagnostic marks the <styleDefinition> tag"
        fails:
            - 'after the load: no accessibility level 1 at "textColor=\"#777777\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0007 at "<styleDefinition"'
```

```yaml case
name: a style is judged in each division a definition of it is written in, with the definitions that reach it
doenetML: |
    <styleDefinition styleNumber="3" textColor="#555555"/>
    <section>
      <styleDefinition styleNumber="3" backgroundColor="#eeeeee"/>
      <subsection>
        <styleDefinition styleNumber="3" backgroundColor="#999999"/>
      </subsection>
      <subsection>
        <styleDefinition styleNumber="3" textColor="#111111" backgroundColor="#9a9a9a"/>
      </subsection>
      <subsection><p>a</p></subsection>
    </section>
expect:
    accessibility:
        - { level: 1, marks: 'backgroundColor="#999999"', code: doenet-a0007 }
expectedFailures:
    cells:
        ref: "#4611"
        reason: "the diagnostic marks the <styleDefinition> tag"
        fails:
            - 'after the load: no accessibility level 1 at "backgroundColor=\"#999999\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0007 at "<styleDefinition"'
```

```yaml case
name: a high-contrast, a line or a marker color with too little contrast with the page is reported at it
doenetML: |
    <styleDefinition styleNumber="10" highContrastColor="#f0f0f0"/>
    <styleDefinition styleNumber="11" lineColor="#eeeeee"/>
    <styleDefinition styleNumber="12" markerColor="#eeeeee"/>
    <styleDefinition styleNumber="13" lineOpacity="0.1"/>
expect:
    accessibility:
        - { level: 1, marks: 'highContrastColor="#f0f0f0"', code: doenet-a0007 }
        - { level: 1, marks: 'lineColor="#eeeeee"', code: doenet-a0007 }
        - { level: 1, marks: 'markerColor="#eeeeee"', code: doenet-a0007 }
        - { level: 1, marks: 'lineOpacity="0.1"', code: doenet-a0007 }
        - { level: 1, marks: 'lineOpacity="0.1"', code: doenet-a0007 }
expectedFailures:
    cells:
        ref: "#4611"
        reason: "each diagnostic marks the <styleDefinition> tag"
        fails:
            - 'after the load: no accessibility level 1 at "highContrastColor=\"#f0f0f0\""'
            - 'after the load: no accessibility level 1 at "lineColor=\"#eeeeee\""'
            - 'after the load: no accessibility level 1 at "markerColor=\"#eeeeee\""'
            - 'after the load: no accessibility level 1 at "lineOpacity=\"0.1\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0007 at "<styleDefinition"'
```

```yaml case
name: a color written for the dark theme is judged against the dark page
doenetML: |
    <styleDefinition styleNumber="4" textColor="black" textColorDarkMode="black"/>
    <styleDefinition styleNumber="5" lineColorDarkMode="black"/>
    <styleDefinition styleNumber="6" backgroundColorDarkMode="#eeeeee"/>
expect:
    accessibility:
        - { level: 1, marks: 'textColorDarkMode="black"', code: doenet-a0007 }
        - { level: 1, marks: 'lineColorDarkMode="black"', code: doenet-a0007 }
        - { level: 1, marks: 'backgroundColorDarkMode="#eeeeee"', code: doenet-a0007 }
expectedFailures:
    cells:
        ref: "#4611"
        reason: "each diagnostic marks the <styleDefinition> tag"
        fails:
            - 'after the load: no accessibility level 1 at "textColorDarkMode=\"black\""'
            - 'after the load: no accessibility level 1 at "lineColorDarkMode=\"black\""'
            - 'after the load: no accessibility level 1 at "backgroundColorDarkMode=\"#eeeeee\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0007 at "<styleDefinition"'
```

```yaml case
name: a text color whose dark-mode color made from it has too little contrast is reported at it
doenetML: <styleDefinition styleNumber="23" textColor="#a14545"/>
expect:
    accessibility:
        - { level: 1, marks: 'textColor="#a14545"', code: doenet-a0009 }
expectedFailures:
    cells:
        ref: "#4611"
        reason: "the diagnostic marks the <styleDefinition> tag"
        fails:
            - 'after the load: no accessibility level 1 at "textColor=\"#a14545\""'
            - 'after the load: unexpected accessibility level 1 doenet-a0009 at "<styleDefinition"'
```

```yaml case
name: a value that is no color is not judged
doenetML: |
    <styleDefinition styleNumber="20" textColor="notARealColor"/>
    <styleDefinition styleNumber="20" lineColor="stillNotAColor"/>
    <styleDefinition styleNumber="20" markerColor="nope"/>
    <styleDefinition styleNumber="20" highContrastColor="badColor"/>
expect:
    accessibility: []
    diagnostics:
        - { level: error, marks: textColor="notARealColor" }
        - { level: error, marks: lineColor="stillNotAColor" }
        - { level: error, marks: markerColor="nope" }
        - { level: error, marks: highContrastColor="badColor" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the text is taken as the color"
        fails:
            - 'after the load: no error at "textColor=\"notARealColor\""'
            - 'after the load: no error at "lineColor=\"stillNotAColor\""'
            - 'after the load: no error at "markerColor=\"nope\""'
            - 'after the load: no error at "highContrastColor=\"badColor\""'
    cells:
        ref: "#3072"
        reason: "silent: the text is taken as the color"
        fails:
            - 'after the load: no error at "textColor=\"notARealColor\""'
            - 'after the load: no error at "lineColor=\"stillNotAColor\""'
            - 'after the load: no error at "markerColor=\"nope\""'
            - 'after the load: no error at "highContrastColor=\"badColor\""'
```

## Open items

- What a style's text color draws outside a graph, and a style's descriptions and the words they
  use (the `…Word` attributes, such as `lineColorWord` and `markerStyleWord`), are for a later spec.
- `highContrastColor`, `fillStyle` and `fillPatternOpacity`, and the `…DarkMode` partners of
  `highContrastColor` and `backgroundColor`, are in styleDefinition.changes with no case: what a
  graph draws doesn't give them, and no property reads them (a style's descriptions name its fill
  style, and are for the later spec).
