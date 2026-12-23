# `<description>`

What a `<description>` does where nothing takes it: written there, or referenced there, it isn't
drawn, and it is a warning. Written in a `<setup>`, it gives no warning, and a reference to it, or an
extend of it, where a description is taken acts as a description written there. What a description
inside an input, a graph or an image says about that tag is that tag's statement. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`description.stray`, and under it the cases that check it, run on the JavaScript core and the cells
core.

## Placement

### description.stray: a description written where nothing takes it isn't drawn, with a warning

**Statement.** A `<description>` written directly where nothing takes it, as in a `<p>` or directly in a
`<document>`, is a child that isn't taken: it isn't drawn, with a warning at the tag it is in
(DIAGNOSTICS-2.1). A reference to a description where nothing takes one acts exactly as a
description written there, whatever it holds: it isn't drawn, with a warning at the reference.

```yaml case
name: a description in a paragraph isn't drawn, with a warning at the paragraph
doenetML: <p>And <description>A desc</description> here.</p>
expect:
    shows: And here.
    diagnostics:
        - { level: warning, marks: "<p>And <description>A desc</description> here.</p>", code: doenet-w0107 }
expectedFailures:
    js:
        ref: "#4127"
        reason: "the description is drawn"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4128"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p>And <description>A desc</description> here.</p>"'
```

```yaml case
name: a description directly in a document isn't drawn, with a warning at the document
doenetML: <document><title>T</title><description>A desc</description><p>b</p></document>
expect:
    shows: T b
    diagnostics:
        - { level: warning, marks: "<document><title>T</title><description>A desc</description><p>b</p></document>", code: doenet-w0107 }
expectedFailures:
    js:
        ref: "#4127"
        reason: "the description is drawn, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<document><title>T</title><description>A desc</description><p>b</p></document>"'
    cells:
        ref: "#4128"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<document><title>T</title><description>A desc</description><p>b</p></document>"'
```

```yaml case
name: a reference to a description in a paragraph isn't drawn, with a warning at the reference
doenetML: <setup><description name="d"><p>A long description</p></description></setup><p>Text $d more</p>
expect:
    shows: Text more
    diagnostics:
        - { level: warning, marks: $d }
expectedFailures:
    js:
        ref: "#4127"
        reason: "the description is drawn, and the warning is at the paragraph"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$d"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>Text $d more</p>"'
    cells:
        ref: "#4128"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "$d"'
```

## Setup

### description.setup: a description in a setup, referenced where a description is taken, describes that component

**Statement.** A `<description>` written in a `<setup>` gives no warning: an author writes it there
to use it elsewhere. A reference to it, `$d`, written where a description is taken (in an `<image>`,
a `<graph>`, an input, a `<mathInput>` and a `<textInput>` included, where it is the input's
description, not its value), or a `<description extend="$d"/>` there, acts as a description written
there: the component is drawn with that description, its content included, with no diagnostic. Each
place a description is drawn opens and closes on its own, as the reader's viewer keeps it: the core
has no state for it, so no case checks it.

A result reads as the principle cases do: `shows` is what the document shows, where a description
is drawn closed and shows nothing. Which description a component is drawn with is read with
`renders` (`description`, the text of its content).

```yaml case
name: a reference to a description in an image describes the image
doenetML: <setup><description name="d"><p>A long description</p></description></setup><image name="i" source="a.png"><shortDescription>sd</shortDescription>$d</image>
expect:
    renders:
        i: { description: A long description }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent for the image"
        fails:
            - "after the load: renders i: description"
```

```yaml case
name: a reference to a description in a graph describes the graph
doenetML: <setup><description name="d"><p>A long description</p></description></setup><graph name="g"><shortDescription>sd</shortDescription>$d</graph>
expect:
    shows: "[graph:]"
    renders:
        g: { description: A long description }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent for the graph"
        fails:
            - "after the load: renders g: description"
```

```yaml case
name: a reference to a description in a choice input describes the input
doenetML: <setup><description name="d"><p>A long description</p></description></setup><choiceInput name="ci"><shortDescription>sd</shortDescription>$d<choice>a</choice><choice>b</choice></choiceInput>
expect:
    renders:
        ci: { description: A long description }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "the reference among the choices is refused: an error in the input's place"
        fails:
            - "after the load: renders ci: it is not drawn"
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"ci\">'
```

```yaml case
name: an extend of a description describes the image and the input it is written in
doenetML: |
    <setup><description name="d"><p>A long description</p></description></setup>
    <image name="i" source="a.png"><shortDescription>sd</shortDescription><description extend="$d"/></image>
    <mathInput name="mi"><shortDescription>sd</shortDescription><description extend="$d"/></mathInput>
expect:
    shows: "[]"
    renders:
        i: { description: A long description }
        mi: { description: A long description }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent for the image or the input"
        fails:
            - "after the load: renders i: description"
            - "after the load: renders mi: it is drawn as a mathInput, which has no description"
```

```yaml case
name: a reference to a description in a math input or a text input describes the input
doenetML: <setup><description name="d"><p>Use m/s.</p></description></setup><mathInput name="mi">$d</mathInput><textInput name="ti">$d</textInput>
expect:
    shows: "[] []"
    renders:
        mi: { description: Use m/s. }
        ti: { description: Use m/s. }
expectedFailures:
    js:
        ref: "#4135"
        reason: "the reference is read as the input's value: a warning at it, and no description"
        fails:
            - "after the load: renders mi: it is drawn as a mathInput, which has no description"
            - "after the load: renders ti: it is drawn as a textInput, which has no description"
            - 'after the load: unexpected warning doenet-w0107 at "$d"'
    cells:
        ref: "#4134"
        reason: "the reference is refused as the input's value: an error in each input's place"
        fails:
            - "after the load: shows"
            - "after the load: renders mi:"
            - "after the load: renders ti:"
            - "after the load: unexpected error cells-no-default-prop"
            - "after the load: unexpected error cells-value-does-not-fit"
```

```yaml case
name: a description written in a graph describes the graph
doenetML: <graph name="g"><shortDescription>Hi</shortDescription><description><p>Hello!</p></description></graph>
expect: { renders: { g: { description: "Hello!" } } }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent for the graph"
        fails:
            - "after the load: renders g: description"
```

## Written

### description.written: a description written in an answer or an input describes the input

**Statement.** A `<description>` written in an `<answer>`, or directly in a `<mathInput>` or a
`<textInput>`, describes the input the reader types in: it is drawn with that input, in a closed
disclosure the reader opens, with no diagnostic. The input an answer makes is the one it describes.
Written in an answer that holds its inputs, it describes the one input written in it, when that
input has no description of its own; with several inputs, or an input with a description of its
own, it describes none, with a warning at the `<description>` (ANSWERS-1.7, whose cases check it).

```yaml case
name: a description written in an answer describes the input it makes
doenetML: |
    <answer name="a"><label>Speed</label><description><p>Use m/s.</p></description>x</answer>
    <answer name="b" type="text"><label>Word</label><description><p>One word.</p></description>x</answer>
expect:
    shows: "[answer] [answer]"
    renders:
        a: { description: Use m/s. }
        b: { description: One word. }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent"
        fails:
            - "after the load: renders a: it is drawn as an answer, which has no description"
            - "after the load: renders b: it is drawn as an answer, which has no description"
```

```yaml case
name: a description written in a math input or a text input describes it
doenetML: <mathInput name="mi"><description><p>Use m/s.</p></description></mathInput><textInput name="ti"><description><p>One word.</p></description></textInput>
expect:
    shows: "[] []"
    renders:
        mi: { description: Use m/s. }
        ti: { description: One word. }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent"
        fails:
            - "after the load: renders mi: it is drawn as a mathInput, which has no description"
            - "after the load: renders ti: it is drawn as a textInput, which has no description"
```
