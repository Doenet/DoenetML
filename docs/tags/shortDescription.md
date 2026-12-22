# `<shortDescription>`

What a `<shortDescription>` does: it gives the component it is written in, a graph, an image, a
video, a chart, an input, an answer, a matching or a card sort, its accessible name, the few words a screen reader says for
it where the reader meets it. It isn't drawn with the document's content. This is a tag spec
([README](README.md)): each statement has an id from what it says, `shortDescription.names`, and
under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, where a short
description shows nothing. What a component is named by is read with `renders`: its
`shortDescription`, the text it is named by (`""` with none); a graph's, an image's and a chart's
`decorative`; and a matrix input's and a fraction input's `boxesNamed`, whether each of its boxes
has a name of its own ([README](README.md#checks-of-one-component)). An answer's is the input's it
makes. A `<slider>` drawn outside a graph is described by its `shortDescription`, with what it draws.

A component a reader would meet with no name, no short description, no label and not `decorative`,
is reported at load by an accessibility diagnostic (DIAGNOSTICS-1.3), which a case checks with
`accessibility`. An answer's short description goes to the one input written in it as its label
does (ANSWERS-1.7). An input written in an `<m>`, an `<me>` or an `<md>` with no short description
and no label is named by the equation it is in, `x = blank + 3`, and isn't reported
(DIAGNOSTICS-1.3); a short description of its own names it instead.

## What it names

### shortDescription.names: a short description is the accessible name of the component it is written in

**Statement.** A `<shortDescription>` written in a `<graph>`, an `<image>`, a `<video>`, a
`<chart>` or an input (a `<textInput>`, a `<mathInput>`, a `<booleanInput>`, a `<choiceInput>`, a
`<matrixInput>`, a `<fractionInput>`, a `<slider>`: `shortDescription.slider`), a `<matching>` or a
`<cardSort>` is that component's accessible name: what a screen reader says for it where the
reader meets it. Written in an `<answer>`, it names the input the answer makes. It isn't drawn with
the document's content. The case runner has no description of a matching or a card sort yet, so no
case reads what they are named by; that a short description names them for the accessibility
diagnostic is DIAGNOSTICS-1.3's case.

```yaml case
name: a graph is named by its short description
doenetML: <graph name="g"><shortDescription>A parabola</shortDescription></graph>
expect:
    shows: "[graph:]"
    renders:
        g: { shortDescription: A parabola }
expectedFailures:
    cells:
        ref: "#3345"
        reason: "the graph is sent no short description"
        fails:
            - "after the load: renders g: shortDescription"
```

```yaml case
name: an image and a video are named by their short descriptions
doenetML: |
    <image name="i" source="a.png"><shortDescription>A cat</shortDescription></image>
    <video name="v" youtube="tJ4ypc5L6uU"><shortDescription>A talk</shortDescription></video>
expect:
    shows: ""
    renders:
        i: { shortDescription: A cat }
        v: { shortDescription: A talk }
```

```yaml case
name: a chart is named by its short description
doenetML: <chart name="c" type="bar"><shortDescription>Bars</shortDescription><number>1</number><number>2</number></chart>
expect:
    renders:
        c: { shortDescription: Bars }
expectedFailures:
    cells:
        ref: "#4220"
        reason: "the chart is sent an empty short description"
        fails:
            - "after the load: renders c: shortDescription"
```

```yaml case
name: an input is named by its short description
doenetML: |
    <textInput name="ti"><shortDescription>Name</shortDescription></textInput>
    <mathInput name="mi"><shortDescription>Speed</shortDescription></mathInput>
    <booleanInput name="bi"><shortDescription>Agree</shortDescription></booleanInput>
    <choiceInput name="ci"><shortDescription>Animal</shortDescription><choice>cat</choice><choice>dog</choice></choiceInput>
    <matrixInput name="mx" numRows="2" numColumns="2"><shortDescription>The matrix</shortDescription></matrixInput>
    <fractionInput name="fi"><shortDescription>A fraction</shortDescription></fractionInput>
expect:
    renders:
        ti: { shortDescription: Name }
        mi: { shortDescription: Speed }
        bi: { shortDescription: Agree }
        ci: { shortDescription: Animal }
        mx: { shortDescription: The matrix }
        fi: { shortDescription: A fraction }
expectedFailures:
    cells:
        ref: "#2927"
        reason: "an input's own short description is sent empty"
        fails:
            - "after the load: renders ti: shortDescription"
            - "after the load: renders mi: shortDescription"
            - "after the load: renders bi: shortDescription"
            - "after the load: renders ci: shortDescription"
            - "after the load: renders mx: shortDescription"
            - "after the load: renders fi: shortDescription"
```

```yaml case
name: an answer's short description names the input it makes
doenetML: |
    <answer name="a"><shortDescription>Speed</shortDescription>x</answer>
    <answer name="b" type="text"><shortDescription>Word</shortDescription>dog</answer>
    <answer name="c"><shortDescription>Animal</shortDescription><choice credit="1">dog</choice><choice>cat</choice></answer>
expect:
    renders:
        a: { shortDescription: Speed }
        b: { shortDescription: Word }
        c: { shortDescription: Animal }
```

### shortDescription.slider: a slider takes a short description, as an input does

**Statement.** A `<slider>` takes a `<shortDescription>`, as an input does: it is the slider's
accessible name, what a screen reader says for it, with no warning. A slider with neither a short
description nor a label is reported as any input is (DIAGNOSTICS-1.3).

```yaml case
name: a slider is named by its short description, and one with no name is reported
principle: DIAGNOSTICS-1.3
doenetML: |
    <slider name="s" from="0" to="5"><shortDescription>Speed</shortDescription></slider>
    <slider name="s2" from="0" to="5"/>
    <slider name="s3" from="0" to="5"><label>Speed</label></slider>
expect:
    renders:
        s: { shortDescription: Speed }
        s2: { shortDescription: "" }
    accessibility:
        - { level: 1, marks: "<slider", code: doenet-a0003 }
expectedFailures:
    js:
        ref: "#4248"
        reason: "a slider takes no short description: a warning, none sent, and no diagnostic for one with no name"
        fails:
            - "after the load: renders s: shortDescription"
            - "after the load: renders s2: shortDescription"
            - 'after the load: unexpected warning doenet-w0107 at "<slider name=\"s\" from=\"0\" to=\"5\"><shortDescription>Speed</shortDescription></slider>"'
            - 'after the load: no accessibility level 1 at "<slider"'
    cells:
        ref: "#2927"
        reason: "the slider's own short description is sent empty"
        fails:
            - "after the load: renders s: shortDescription"
```

## What it holds

### shortDescription.text: a short description is text, and follows the values it reads

**Statement.** A short description's content is read as text, and a reference in it is the value
it names: a reference to an input is the input's value (REFERENCES-1.3, REFERENCES-1.11). When
that value changes, as when the reader types in the input, the name changes with it. An answer's
short description, the input's it makes, changes too.

```yaml case
name: an image's, a video's and an answer's short description follow a text input's value
doenetML: |
    <textInput name="t" prefill="cat"/>
    <image name="i" source="a.png"><shortDescription>A $t here</shortDescription></image>
    <video name="v" youtube="tJ4ypc5L6uU"><shortDescription>A $t here</shortDescription></video>
    <answer name="a"><shortDescription>A $t here</shortDescription>x</answer>
expect:
    renders:
        i: { shortDescription: A cat here }
        v: { shortDescription: A cat here }
        a: { shortDescription: A cat here }
steps:
    - do: typeText
      name: t
      value: dog
      expect:
          renders:
              i: { shortDescription: A dog here }
              v: { shortDescription: A dog here }
              a: { shortDescription: A dog here }
```

```yaml case
name: a graph's short description follows a text input's value
doenetML: |
    <textInput name="t" prefill="cat"/>
    <graph name="g"><shortDescription>A $t here</shortDescription></graph>
expect:
    renders:
        g: { shortDescription: A cat here }
steps:
    - do: typeText
      name: t
      value: dog
      expect:
          renders:
              g: { shortDescription: A dog here }
expectedFailures:
    cells:
        ref: "#3345"
        reason: "the graph is sent no short description"
        fails:
            - "after the load: renders g: shortDescription"
            - "after step 1 (typeText): renders g: shortDescription"
```

```yaml case
name: an input's short description follows a text input's value
doenetML: |
    <textInput name="t" prefill="cat"/>
    <textInput name="ti"><shortDescription>A $t here</shortDescription></textInput>
    <mathInput name="mi"><shortDescription>A $t here</shortDescription></mathInput>
expect:
    renders:
        ti: { shortDescription: A cat here }
        mi: { shortDescription: A cat here }
steps:
    - do: typeText
      name: t
      value: dog
      expect:
          renders:
              ti: { shortDescription: A dog here }
              mi: { shortDescription: A dog here }
expectedFailures:
    cells:
        ref: "#2927"
        reason: "an input's own short description is sent empty"
        fails:
            - "after the load: renders ti: shortDescription"
            - "after the load: renders mi: shortDescription"
            - "after step 1 (typeText): renders ti: shortDescription"
            - "after step 1 (typeText): renders mi: shortDescription"
```

```yaml case
name: a chart's short description follows a text input's value
doenetML: |
    <textInput name="t" prefill="cat"/>
    <chart name="c" type="bar"><shortDescription>A $t here</shortDescription><number>1</number></chart>
expect:
    renders:
        c: { shortDescription: A cat here }
steps:
    - do: typeText
      name: t
      value: dog
      expect:
          renders:
              c: { shortDescription: A dog here }
expectedFailures:
    cells:
        ref: "#4220"
        reason: "the chart is sent an empty short description"
        fails:
            - "after the load: renders c: shortDescription"
            - "after step 1 (typeText): renders c: shortDescription"
```

```yaml case
name: a short description reads a number and the text of a text as text
doenetML: |
    <number name="n">3</number>
    <image name="i" source="a.png"><shortDescription>n is $n, a <text>big</text> cat</shortDescription></image>
expect:
    renders:
        i: { shortDescription: "n is 3, a big cat" }
```

### shortDescription.math: math in a short description reads as plain text, with an advisory

**Statement.** A short description holding math (an `<m>`, a `<math>`, or a reference to a math
value, such as a math input or an `<interval>`) reads as plain text, each math as the text it shows
(`y = x²`). `$c.shortDescription` is that same plain text (`Of x²`). Math written in one gets an
accessibility advisory of level 2 at the `<shortDescription`, to spell the math out in words: a
`<math>` inside a `<text>` and a `<number>` are text here, with none. The goal is #4218, which will
change both: a screen reader is given the math read as words ("x squared"), and the advisory goes
once both viewers do that. A later step there may show `$g.shortDescription` with its math typeset,
as a reference to a label is; the plain text is what a text value of it reads.

```yaml case
name: math in a short description reads as plain text, with an advisory at the short description
doenetML: |
    <image name="i" source="a.png"><shortDescription>The graph of <m>y=x^2</m> and <math>x^3</math></shortDescription></image>
    <graph name="g"><shortDescription>Of <m>x^2</m></shortDescription></graph>
expect:
    renders:
        i: { shortDescription: "The graph of y = x² and x³" }
    references:
        - { ref: $g.shortDescription, value: "Of x²" }
    accessibility:
        - { level: 2, marks: "<shortDescription", code: doenet-a0005 }
        - { level: 2, marks: "<shortDescription", code: doenet-a0005 }
expectedFailures:
    cells:
        ref: "#4247"
        reason: "an <m> reads as its LaTeX, $g.shortDescription is empty, and there is no advisory"
        fails:
            - "after the load: renders i: shortDescription"
            - "after the load: $g.shortDescription is"
            - 'after the load: no accessibility level 2 at "<shortDescription"'
```

```yaml case
name: a math, an m, a reference to an interval or a math input get the advisory; a text and a number don't
doenetML: |
    <interval name="int">(3,4)</interval>
    <math name="m1">4</math>
    <mathInput name="mi" prefill="x"><label>M</label></mathInput>
    <graph><shortDescription>Note that <math>y=x</math></shortDescription></graph>
    <graph><shortDescription>Note that <m>y=x</m></shortDescription></graph>
    <graph><shortDescription>Note that y=x</shortDescription></graph>
    <graph><shortDescription>Note that <text><math>y=x</math></text></shortDescription></graph>
    <graph><shortDescription>Note that $int</shortDescription></graph>
    <graph><shortDescription>Note that <number displayDecimals="$m1">$m1</number></shortDescription></graph>
    <image source="a.png"><shortDescription>Value $mi here</shortDescription></image>
expect:
    accessibility:
        - { level: 2, marks: "<shortDescription", code: doenet-a0005 }
        - { level: 2, marks: "<shortDescription", code: doenet-a0005 }
        - { level: 2, marks: "<shortDescription", code: doenet-a0005 }
        - { level: 2, marks: "<shortDescription", code: doenet-a0005 }
expectedFailures:
    cells:
        ref: "#4247"
        reason: "no advisory"
        fails:
            - 'after the load: no accessibility level 2 at "<shortDescription"'
```

## Several

### shortDescription.last: of several short descriptions, the last is used

**Statement.** A component uses one short description; when more than one is written, the last is
used (REFERENCES-1.7).

```yaml case
name: an image, an answer and a text input are named by their last short description
principle: REFERENCES-1.7
doenetML: |
    <image name="i" source="a.png"><shortDescription>first</shortDescription><shortDescription>second</shortDescription></image>
    <answer name="a"><shortDescription>first</shortDescription><shortDescription>second</shortDescription>x</answer>
    <textInput name="ti"><shortDescription>first</shortDescription><shortDescription>second</shortDescription></textInput>
expect:
    renders:
        i: { shortDescription: second }
        a: { shortDescription: second }
        ti: { shortDescription: second }
expectedFailures:
    cells:
        ref: "#2927"
        reason: "the text input's own short description is sent empty"
        fails:
            - "after the load: renders ti: shortDescription"
```

```yaml case
name: a graph is named by its last short description
principle: REFERENCES-1.7
doenetML: <graph name="g"><shortDescription>first</shortDescription><shortDescription>second</shortDescription></graph>
expect:
    renders:
        g: { shortDescription: second }
expectedFailures:
    cells:
        ref: "#3345"
        reason: "the graph is sent no short description"
        fails:
            - "after the load: renders g: shortDescription"
```

### shortDescription.empty: an empty short description names nothing

**Statement.** An empty `<shortDescription/>`, or one holding only spaces, gives its component no
name: it is named as with none, `""`. It still counts as the last one written, so it replaces one
written before it (`shortDescription.last`). What the accessibility diagnostic makes of one that is a
reference whose value is blank at load: DIAGNOSTICS-1.3.

```yaml case
name: an empty or blank short description names nothing, and replaces one written before it
doenetML: |
    <image name="i" source="a.png"><shortDescription/></image>
    <image name="j" source="a.png"><shortDescription>full</shortDescription><shortDescription>   </shortDescription></image>
    <answer name="a"><shortDescription>full</shortDescription><shortDescription/>x</answer>
    <textInput name="ti"><shortDescription>full</shortDescription><shortDescription/></textInput>
    <textInput name="free"><shortDescription>full</shortDescription></textInput>
expect:
    renders:
        i: { shortDescription: "" }
        j: { shortDescription: "" }
        a: { shortDescription: "" }
        ti: { shortDescription: "" }
        free: { shortDescription: full }
expectedFailures:
    cells:
        ref: "#2927"
        reason: "an input's own short description is sent empty, so the text input's empty one isn't told apart"
        fails:
            - "after the load: renders free: shortDescription"
```

```yaml case
name: an empty short description written last leaves a graph named by nothing
doenetML: <graph name="g"><shortDescription>full</shortDescription><shortDescription/></graph>
expect:
    renders:
        g: { shortDescription: "" }
expectedFailures:
    cells:
        ref: "#3345"
        reason: "the graph is sent no short description"
        fails:
            - "after the load: renders g: shortDescription"
```

## Copies

### shortDescription.copy: a copy's or an extend's own short description replaces its source's

**Statement.** A `<shortDescription>` written in a `copy` or an `extend` of a component names the
copy, and the source keeps its own; a copy or an extend with none written in it is named by its
source's (COPIES-1.11, REFERENCES-1.9, REFERENCES-1.7). This holds for an answer's copy or extend,
whose input is named by the copy's own.

```yaml case
name: an image's extend and copy are named by their own short description, or by the source's
principle: [COPIES-1.11, REFERENCES-1.9]
doenetML: |
    <image name="i" source="a.png"><shortDescription>A</shortDescription></image>
    <image name="e" extend="$i"><shortDescription>B</shortDescription></image>
    <image name="c" copy="$i"><shortDescription>C</shortDescription></image>
    <image name="n" extend="$i"/>
    <image name="m" copy="$i"/>
expect:
    renders:
        i: { shortDescription: A }
        e: { shortDescription: B }
        c: { shortDescription: C }
        n: { shortDescription: A }
        m: { shortDescription: A }
expectedFailures:
    cells:
        ref: "#4223"
        reason: "an extend or a copy with none of its own is named by nothing"
        fails:
            - "after the load: renders n: shortDescription"
            - "after the load: renders m: shortDescription"
```

```yaml case
name: a graph's extend and copy are named by their own short description, or by the source's
principle: [COPIES-1.11, REFERENCES-1.9]
doenetML: |
    <graph name="g"><shortDescription>A</shortDescription></graph>
    <graph name="e" extend="$g"><shortDescription>B</shortDescription></graph>
    <graph name="c" copy="$g"><shortDescription>C</shortDescription></graph>
    <graph name="n" extend="$g"/>
expect:
    renders:
        g: { shortDescription: A }
        e: { shortDescription: B }
        c: { shortDescription: C }
        n: { shortDescription: A }
expectedFailures:
    cells:
        ref: "#3345"
        reason: "a graph is sent no short description"
        fails:
            - "after the load: renders g: shortDescription"
            - "after the load: renders e: shortDescription"
            - "after the load: renders c: shortDescription"
            - "after the load: renders n: shortDescription"
```

```yaml case
name: an input's extend and copy are named by their own short description, or by the source's
principle: [COPIES-1.11, REFERENCES-1.9]
doenetML: |
    <textInput name="t"><shortDescription>A</shortDescription></textInput>
    <textInput name="e" extend="$t"><shortDescription>B</shortDescription></textInput>
    <mathInput name="m"><shortDescription>A</shortDescription></mathInput>
    <mathInput name="c" copy="$m"><shortDescription>C</shortDescription></mathInput>
    <textInput name="n" extend="$t"/>
expect:
    renders:
        t: { shortDescription: A }
        e: { shortDescription: B }
        m: { shortDescription: A }
        c: { shortDescription: C }
        n: { shortDescription: A }
expectedFailures:
    cells:
        ref: "#2927"
        reason: "an input's own short description is sent empty"
        fails:
            - "after the load: renders t: shortDescription"
            - "after the load: renders e: shortDescription"
            - "after the load: renders m: shortDescription"
            - "after the load: renders c: shortDescription"
            - "after the load: renders n: shortDescription"
```

```yaml case
name: an answer's extend and copy are named by their own short description
principle: [COPIES-1.11, REFERENCES-1.9]
doenetML: |
    <answer name="a"><shortDescription>A</shortDescription>x</answer>
    <answer name="e" extend="$a"><shortDescription>B</shortDescription></answer>
    <answer name="c" copy="$a"><shortDescription>C</shortDescription></answer>
expect:
    renders:
        a: { shortDescription: A }
        e: { shortDescription: B }
        c: { shortDescription: C }
expectedFailures:
    js:
        ref: "#4224"
        reason: "the copy's and the extend's input keep the source's short description"
        fails:
            - "after the load: renders e: shortDescription"
            - "after the load: renders c: shortDescription"
    cells:
        ref: "#3015"
        reason: "an extend or a copy of an answer is refused: an error in its place"
        fails:
            - "after the load: renders e: it is not drawn"
            - "after the load: renders c: it is not drawn"
            - 'after the load: unexpected error cells-banned at "<answer name=\"e\" extend=\"$a\"><shortDescription>B</shortDescription></answer>"'
            - 'after the load: unexpected error cells-banned at "<answer name=\"c\" copy=\"$a\"><shortDescription>C</shortDescription></answer>"'
```

```yaml case
name: an answer's extend with no short description of its own is named by the source's
principle: [COPIES-1.11, REFERENCES-1.9]
doenetML: |
    <answer name="a"><shortDescription>A</shortDescription>x</answer>
    <answer name="n" extend="$a"/>
expect:
    renders:
        a: { shortDescription: A }
        n: { shortDescription: A }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "an extend of an answer is refused: an error in its place"
        fails:
            - "after the load: renders n: it is not drawn"
            - 'after the load: unexpected error cells-banned at "<answer name=\"n\" extend=\"$a\"/>"'
```

## Property

### shortDescription.property: `$c.shortDescription` is the text of its short description, an answer's included

**Statement.** `$c.shortDescription`, of a component that takes a short description, is the text of
the one it is named by, `""` with none. An `<answer>` has the property too, as it has `label`: the
text of the short description written in it.

```yaml case
name: the short description of a graph, an image and an input is a property
doenetML: |
    <graph name="g"><shortDescription>A parabola</shortDescription></graph>
    <image name="i" source="a.png"><shortDescription>A cat</shortDescription></image>
    <textInput name="ti"><shortDescription>Name</shortDescription></textInput>
expect:
    references:
        - { ref: $g.shortDescription, value: A parabola }
        - { ref: $i.shortDescription, value: A cat }
        - { ref: $ti.shortDescription, value: Name }
```

```yaml case
name: the short description of a graph and an image with none is empty
doenetML: <graph name="g"/><image name="i" source="a.png"/><p>[$g.shortDescription][$i.shortDescription]</p>
expect:
    shows: "[graph:] [][]"
expectedFailures:
    cells:
        ref: "#2984"
        reason: "the property is unknown when none is written: an error box for each"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g.shortDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.shortDescription"'
```

```yaml case
name: an answer's short description is a property, as its label is
doenetML: <answer name="a"><label>L</label><shortDescription>Speed</shortDescription>x</answer><p>$a.label, $a.shortDescription</p>
expect:
    shows: "[answer] L, Speed"
expectedFailures:
    js:
        ref: "#4225"
        reason: "an answer has no shortDescription property: an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0106 at "$a.shortDescription"'
```

## Setup

### shortDescription.setup: a short description in a setup, referenced where one is taken, names that component

**Statement.** A `<shortDescription>` written in a `<setup>` gives no warning: an author writes it
there to use it elsewhere. A reference to it, `$sd`, written where a short description is taken (in
a `<graph>`, an `<image>`, or an input, where it is the input's short description, not its value),
or a `<shortDescription extend="$sd"/>` there, acts as a short description written there: the
component is named by it, with no diagnostic. This is the rule for a `<description>`
(`description.setup`).

```yaml case
name: a short description in a setup gives no warning
doenetML: <setup><shortDescription name="sd">From setup</shortDescription></setup><p>x</p>
expect:
    shows: x
```

```yaml case
name: a reference to a setup's short description, or an extend of it, names a graph
doenetML: |
    <setup><shortDescription name="sd">From setup</shortDescription></setup>
    <graph name="g">$sd</graph>
    <graph name="h"><shortDescription extend="$sd"/></graph>
expect:
    shows: "[graph:] [graph:]"
    renders:
        g: { shortDescription: From setup }
        h: { shortDescription: From setup }
    accessibility: []
expectedFailures:
    cells:
        ref: "#4222"
        reason: "the reference is drawn as text in the graph, and the graph is sent no short description; each graph is reported"
        fails:
            - "after the load: shows"
            - "after the load: renders g: shortDescription"
            - "after the load: renders h: shortDescription"
            - 'after the load: unexpected accessibility level 1 doenet-a0001 at "<graph"'
```

```yaml case
name: a reference to a setup's short description names an image
doenetML: |
    <setup><shortDescription name="sd">From setup</shortDescription></setup>
    <image name="i" source="a.png">$sd</image>
    <image name="j" source="a.png"><shortDescription extend="$sd"/></image>
expect:
    shows: ""
    renders:
        i: { shortDescription: From setup }
        j: { shortDescription: From setup }
    accessibility: []
expectedFailures:
    cells:
        ref: "#4222"
        reason: "the reference is drawn as text beside the image, which is named by nothing; each image is reported, the one named by the extend too"
        fails:
            - "after the load: shows"
            - "after the load: renders i: shortDescription"
            - 'after the load: unexpected accessibility level 1 doenet-a0001 at "<image"'
```

```yaml case
name: a reference to a setup's short description names a text input, and isn't its value
doenetML: |
    <setup><shortDescription name="sd">From setup</shortDescription></setup>
    <textInput name="ti">$sd</textInput>
expect:
    shows: "[]"
    renders:
        ti: { shortDescription: From setup }
    accessibility: []
expectedFailures:
    js:
        ref: "#4135"
        reason: "the reference is read as the input's value: a warning at it, and no short description, so the input is reported"
        fails:
            - "after the load: renders ti: shortDescription"
            - 'after the load: unexpected warning doenet-w0107 at "$sd"'
            - 'after the load: unexpected accessibility level 1 doenet-a0003 at "<textInput"'
    cells:
        ref: "#4222"
        reason: "the reference becomes the input's value, and the input is reported"
        fails:
            - "after the load: shows"
            - "after the load: renders ti: shortDescription"
            - 'after the load: unexpected accessibility level 1 doenet-a0003 at "<textInput"'
```

## Placement

### shortDescription.stray: a short description where nothing takes it isn't drawn, with a warning

**Statement.** A `<shortDescription>` written where nothing takes it, as in a `<p>`, is a child that
isn't taken: it isn't drawn, with a warning at the tag it is in (DIAGNOSTICS-2.1). A reference to a
short description where nothing takes one acts exactly as one written there: it isn't drawn, with a
warning at the reference. This is the rule for a `<description>` (`description.stray`).

```yaml case
name: a short description in a paragraph isn't drawn, with a warning at the paragraph
principle: DIAGNOSTICS-2.1
doenetML: <p>And <shortDescription>stray</shortDescription> here.</p>
expect:
    shows: And here.
    diagnostics:
        - { level: warning, marks: "<p>And <shortDescription>stray</shortDescription> here.</p>", code: doenet-w0107 }
expectedFailures:
    cells:
        ref: "#4093"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p>And <shortDescription>stray</shortDescription> here.</p>"'
```

```yaml case
name: a reference to a short description in a paragraph isn't drawn, with a warning at the reference
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><shortDescription name="sd">From setup</shortDescription></setup>
    <graph name="g"><shortDescription name="sd2">A parabola</shortDescription></graph>
    <p>Say $sd now, $sd2 too.</p>
expect:
    shows: "[graph:] Say now, too."
    diagnostics:
        - { level: warning, marks: $sd }
        - { level: warning, marks: $sd2 }
expectedFailures:
    js:
        ref: "#4127"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "$sd"'
            - 'after the load: no warning at "$sd2"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>Say $sd now, $sd2 too.</p>"'
    cells:
        ref: "#4222"
        reason: "the references are drawn as text, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$sd"'
            - 'after the load: no warning at "$sd2"'
```

## Boxes

### shortDescription.boxes: each box of a matrix input and a fraction input has a name of its own

**Statement.** A `<matrixInput>` is drawn as a box per entry, and a `<fractionInput>` as a box for
its numerator and one for its denominator. Each box has an accessible name of its own, which tells
the boxes apart (its row and column; numerator or denominator), beside the input's own short
description. Its wording is the core's, in the reader's language, and isn't stated here.

```yaml case
name: each box of a matrix input and a fraction input has a name of its own
doenetML: |
    <matrixInput name="mx" numRows="2" numColumns="2"><shortDescription>The matrix</shortDescription></matrixInput>
    <fractionInput name="fi"><shortDescription>A fraction</shortDescription></fractionInput>
expect:
    renders:
        mx: { boxesNamed: true, shortDescription: The matrix }
        fi: { boxesNamed: true, shortDescription: A fraction }
expectedFailures:
    cells:
        ref: "#4219"
        reason: "each box is sent an empty short description; and the input's own is sent empty (#2927)"
        fails:
            - "after the load: renders mx: boxesNamed"
            - "after the load: renders fi: boxesNamed"
            - "after the load: renders mx: shortDescription"
            - "after the load: renders fi: shortDescription"
```

## Attributes

### shortDescription.attribute: `shortDescription` is not an attribute

**Statement.** A short description is written as a child. `shortDescription="…"` written as an
attribute is an attribute the tag doesn't have: an error at the attribute, the component made as if
it weren't written, named by nothing, with an error box after it (DIAGNOSTICS-2.8).

```yaml case
name: the attribute form of a short description is an error at the attribute
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g" shortDescription="graph attr"/>
    <image name="i" source="a.png" shortDescription="image attr"/>
    <textInput name="ti" shortDescription="input attr"/>
    <answer name="a" shortDescription="answer attr">x</answer>
expect:
    shows: "[graph:] ⟦e0004⟧ ⟦e0004⟧ [] ⟦e0004⟧ [answer] ⟦e0004⟧"
    renders:
        g: { shortDescription: "" }
        i: { shortDescription: "" }
        ti: { shortDescription: "" }
        a: { shortDescription: "" }
    diagnostics:
        - { level: error, marks: 'shortDescription="graph attr"', code: doenet-e0004 }
        - { level: error, marks: 'shortDescription="image attr"', code: doenet-e0004 }
        - { level: error, marks: 'shortDescription="input attr"', code: doenet-e0004 }
        - { level: error, marks: 'shortDescription="answer attr"', code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box follows a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4221"
        reason: "the attribute is taken as the short description, or ignored, with no error"
        fails:
            - "after the load: shows"
            - "after the load: renders g: shortDescription"
            - "after the load: renders i: shortDescription"
            - "after the load: renders ti: shortDescription"
            - "after the load: renders a: shortDescription"
            - 'after the load: no error at "shortDescription=\"graph attr\""'
            - 'after the load: no error at "shortDescription=\"image attr\""'
            - 'after the load: no error at "shortDescription=\"input attr\""'
            - 'after the load: no error at "shortDescription=\"answer attr\""'
```

### shortDescription.description-attribute: the old `description` attribute is a short description, with a warning

**Statement.** The attribute `description="…"`, from an old version of DoenetML, is read as a
short description written as a child, with a deprecation warning at the attribute: write a
`<shortDescription>` child instead.

```yaml case
name: an image's description attribute is its short description, with a deprecation warning
doenetML: <image name="i" source="a.png" description="A tree"/>
expect:
    renders:
        i: { shortDescription: A tree }
    diagnostics:
        - { level: warning, marks: 'description="A tree"', code: doenet-w0120 }
    accessibility: []
```

### shortDescription.decorative: a graph, an image or a chart can be decorative

**Statement.** A `<graph>`, an `<image>` and a `<chart>` take `decorative`: written, the component
is decoration, which a screen reader passes over, named by nothing. `$c.decorative` is that
attribute's value, a boolean, `false` when it isn't written (PROPERTIES-2.1, TYPES-2.1).

```yaml case
name: an image can be decorative
principle: PROPERTIES-2.1
doenetML: |
    <image name="i" source="a.png" decorative/>
    <image name="j" source="a.png"><shortDescription>A cat</shortDescription></image>
expect:
    renders:
        i: { decorative: true }
        j: { decorative: false }
    references:
        - { ref: $i.decorative, value: true }
        - { ref: $j.decorative, value: false }
expectedFailures:
    cells:
        ref: "#4220"
        reason: "$i.decorative is a number, 1 or 0"
        fails:
            - "after the load: $i.decorative is"
            - "after the load: $j.decorative is"
```

```yaml case
name: a graph can be decorative
principle: PROPERTIES-2.1
doenetML: |
    <graph name="g" decorative/>
    <graph name="h"><shortDescription>A parabola</shortDescription></graph>
expect:
    renders:
        g: { decorative: true }
        h: { decorative: false }
    references:
        - { ref: $g.decorative, value: true }
        - { ref: $h.decorative, value: false }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "decorative is refused on a graph: an error, and no decorative property"
        fails:
            - "after the load: renders g: decorative"
            - "after the load: $g.decorative is"
            - "after the load: $h.decorative is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<graph name=\"g\" decorative/>"'
```

```yaml case
name: a chart can be decorative
principle: PROPERTIES-2.1
doenetML: |
    <chart name="c" type="bar" decorative><number>1</number></chart>
    <chart name="d" type="bar"><shortDescription>Bars</shortDescription><number>1</number></chart>
expect:
    renders:
        c: { decorative: true }
        d: { decorative: false }
    references:
        - { ref: $c.decorative, value: true }
        - { ref: $d.decorative, value: false }
expectedFailures:
    cells:
        ref: "#4220"
        reason: "decorative is refused on a chart: an error, and no decorative property"
        fails:
            - "after the load: renders c: decorative"
            - "after the load: $c.decorative is"
            - "after the load: $d.decorative is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<chart name=\"c\" type=\"bar\" decorative><number>1</number></chart>"'
```
