# `<label>`

What a `<label>` written on its own does: placed in a paragraph or a block, and linked to an input
or an answer with `for`, it is drawn where it is written and labels that input; with no `for`, it is
still drawn, with a warning that it labels nothing, unless it is in a `<setup>`. This is a tag spec
([README](README.md)): each statement has an id from what it says, `label.for`, and under it the
cases that check it, run on the JavaScript core and the cells core.

A label inside an input, an answer or a graph object, and a label in a graph, are other statements'.
A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]` and an input its value in brackets.

## Labeling elsewhere

### label.for: a label with `for` is drawn where it is written, and labels the input it names

**Statement.** A `<label>` with `for` naming an input, or an answer with the input it makes, is
drawn where it is written, in a `<p>` or a `<div>`, with its markup, and labels that input (which
the cases don't check: `renders` doesn't read an input's accessible label). It gives no diagnostic. A `for` naming an answer whose
inputs are written inside it is a warning at the label: name the input instead.

```yaml case
name: a label for an answer is drawn in its paragraph
doenetML: <p><label for="$a">Speed</label></p><answer name="a">x</answer>
expect: { shows: "Speed [answer]" }
expectedFailures:
    cells:
        ref: "#3982"
        reason: "for is refused: an error in the label's place, and the label isn't drawn"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$a\">Speed</label>"'
```

```yaml case
name: a label for an answer is drawn in its div
doenetML: <div><label for="$a">Speed</label></div><answer name="a">x</answer>
expect: { shows: "Speed [answer]" }
expectedFailures:
    cells:
        ref: "#3982"
        reason: "for is refused: an error in the label's place, and the label isn't drawn"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$a\">Speed</label>"'
```

```yaml case
name: a label for an input is drawn in its paragraph
doenetML: <p><label for="$mi">Speed</label></p><mathInput name="mi"/>
expect: { shows: "Speed []" }
expectedFailures:
    cells:
        ref: "#3982"
        reason: "for is refused: an error in the label's place, and the label isn't drawn"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$mi\">Speed</label>"'
```

```yaml case
name: a label for an answer with an input written in it is a warning
doenetML: <p><label for="$a">Speed <m>v</m></label></p><answer name="a"><mathInput/><award>x</award></answer>
expect:
    shows: "Speed v [answer]"
    diagnostics:
        - { level: warning, marks: "<label for=\"$a\">Speed <m>v</m></label>", code: doenet-w0024 }
expectedFailures:
    cells:
        ref: "#3982"
        reason: "for is refused: an error in the label's place, and the label isn't drawn"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<label for=\"$a\">Speed <m>v</m></label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$a\">Speed <m>v</m></label>"'
```

### label.alone: a label with no `for` that labels nothing is drawn, with a warning

**Statement.** A `<label>` with no `for`, written where nothing it is in takes a label (in a `<p>` or
a `<div>`), is drawn where it is written, with a warning at it that it labels
nothing. One written in a `<setup>` isn't drawn and gives no warning: an author writes it there to
reference it. The warning is for a `<label>` written where nothing takes it, not for a reference to
one: a reference to a label in a `<p>` shows its text, with its markup (INHERITANCE-1.9), with no
warning.

```yaml case
name: a label that labels nothing is drawn, with a warning
doenetML: <p>See <label>A label</label> here.</p>
expect:
    shows: See A label here.
    diagnostics:
        - { level: warning, marks: <label>A label</label> }
expectedFailures:
    js:
        ref: "#4127"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>A label</label>"'
    cells:
        ref: "#4128"
        reason: "the label isn't drawn (#3982), and no warning (#4128)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<label>A label</label>"'
```

```yaml case
name: a label that labels nothing in a div is drawn, with a warning
doenetML: <div><label>In a div</label></div>
expect:
    shows: In a div
    diagnostics:
        - { level: warning, marks: <label>In a div</label> }
expectedFailures:
    js:
        ref: "#4127"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>In a div</label>"'
    cells:
        ref: "#4128"
        reason: "the label isn't drawn (#3982), and no warning (#4128)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<label>In a div</label>"'
```

```yaml case
name: a label in a setup gives no warning, and a reference to it shows its text
doenetML: <setup><label name="l">Speed</label></setup><p>[$l]</p>
expect: { shows: "[Speed]" }
```
