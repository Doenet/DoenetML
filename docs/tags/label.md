# `<label>`

What a `<label>` written on its own does: placed in a paragraph or a block, and linked to an input
or an answer with `for`, it is drawn where it is written and labels that input. This is a tag spec
([README](README.md)): each statement has an id from what it says, `label.for`, and under it the
cases that check it, run on the JavaScript core and the cells core.

A label inside an input, an answer or a graph object, and a label in a graph, are other statements'.
A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]` and an input its value in brackets.

## Labeling elsewhere

### label.for: a label with `for` is drawn where it is written, and labels the input it names

**Statement.** A `<label>` with `for` naming an input, or an answer with the input it makes, is
drawn where it is written, in a `<p>` or a `<div>`, with its markup, and labels that input: a
reader of the input hears the label's words. It gives no diagnostic. A `for` naming an answer whose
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
