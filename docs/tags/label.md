# `<label>`

What a `<label>` written on its own does: placed in a paragraph or a block, and linked to an input
or an answer with `for`, it is drawn where it is written and labels that input; with no `for`, it is
still drawn, with a warning that it labels nothing, unless it is in a `<setup>`. This is a tag spec
([README](README.md)): each statement has an id from what it says, `label.for`, and under it the
cases that check it, run on the JavaScript core and the cells core.

Which label an input, an answer or a graph object has is INHERITANCE-1.9's.
A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]` and an input its value in brackets.

## Labeling elsewhere

### label.for: a label with `for` is drawn where it is written, and labels the input it names

**Statement.** A `<label>` with `for` naming an input, or an answer with the input it makes, is
drawn where it is written, in a `<p>` or a `<div>`, with its markup, and labels that input (which
the cases don't check: `renders` doesn't read an input's accessible label). It gives no diagnostic. A `for` naming an answer whose
inputs are written inside it is a warning at the label: name the input instead. So is a `for` naming
anything else, or more than one component: the label is drawn, and labels nothing. A `for` on a label
in a graph, or on the label of an object in one, does nothing, with a warning at the label
(DIAGNOSTICS-2.8).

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

```yaml case
name: a label for something that isn't an input or an answer, or for two of them, is drawn, with a warning
doenetML: <p name="t">Hello</p><p><label for="$t">A</label></p><textInput name="i"/><textInput name="j"/><p><label for="$i $j">B</label></p>
expect:
    shows: Hello A [] [] B
    diagnostics:
        - { level: warning, marks: <label for="$t">A</label> }
        - { level: warning, marks: <label for="$i $j">B</label> }
expectedFailures:
    cells:
        ref: "#3982"
        reason: "for is refused, and the label isn't drawn"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<label for=\"$t\">A</label>"'
            - 'after the load: no warning at "<label for=\"$i $j\">B</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$t\">A</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$i $j\">B</label>"'
```

```yaml case
name: a for on a label in a graph does nothing, with a warning
doenetML: <textInput name="i"/><graph><label for="$i">C</label><point>(1,2)<label for="$i">D</label></point></graph>
expect:
    diagnostics:
        - { level: warning, marks: <label for="$i">C</label> }
        - { level: warning, marks: <label for="$i">D</label> }
expectedFailures:
    js:
        ref: "#4374"
        reason: "no warning at the point's label"
        fails:
            - 'after the load: no warning at "<label for=\"$i\">D</label>"'
    cells:
        ref: "#3982"
        reason: "for is refused"
        fails:
            - 'after the load: no warning at "<label for=\"$i\">C</label>"'
            - 'after the load: no warning at "<label for=\"$i\">D</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$i\">C</label>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<label for=\"$i\">D</label>"'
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

## Value

### label.value: a label's value is what it holds, and a change goes to its one child

**Statement.** `$l.value` is the label's text, its math kept as math (INHERITANCE-1.9). `$l.text` is
the label as plain text, its math written as text is (`x²`), and `$l.latex` the same with its math as
LaTeX (`x^2`). A change to any of them, from an input bound to it, goes to what the label holds: a
label of text takes what is typed, and one that holds a single `<math>` or `<m>` takes it as math in
that component; LaTeX typed there may have its delimiters (`\(…\)`) or not. A label of text and math
together takes no change, and an input bound to it is a warning (INTERACTION-2.2).

```yaml case
name: a label's value keeps its math, text writes it as text, and latex as LaTeX
doenetML: <textInput><label name="l">Hello <em>B</em> <m>x^2</m></label></textInput><p name="v">$l.value</p><p name="t">$l.text</p><p name="x">$l.latex</p>
expect: { showsOf: [{ name: v, shows: Hello B x^2 }, { name: t, shows: Hello B x² }, { name: x, shows: Hello B x^2 }] }
expectedFailures:
    cells:
        ref: "#4375, #2866"
        reason: "value is NaN, and a label has no text or latex"
        fails:
            - "after the load: v shows"
            - "after the load: t shows"
            - "after the load: x shows"
            - 'after the load: unexpected error cells-unknown-prop at "$l.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$l.latex"'
```

```yaml case
name: a label of text takes a change to its value, text or latex
doenetML: <textInput><label name="l">Hello</label></textInput><textInput name="v" bindValueTo="$l.value"/><textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/><p name="p">$l</p>
expect: { showsOf: [{ name: p, shows: Hello }] }
steps:
    - { do: typeText, name: v, value: A, expect: { showsOf: [{ name: p, shows: A }] } }
    - { do: typeText, name: t, value: B, expect: { showsOf: [{ name: p, shows: B }] } }
    - { do: typeText, name: x, value: C, expect: { showsOf: [{ name: p, shows: C }] } }
expectedFailures:
    cells:
        ref: "#2866"
        reason: "a label has no text or latex"
        fails:
            - 'after the load: unexpected error cells-unknown-prop at "$l.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$l.latex"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 2 (typeText): p shows"
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 3 (typeText): p shows"
            - 'after step 3 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 3 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
```

```yaml case
name: a label of one math takes a change to its value, text or latex in the math
doenetML: <textInput><label name="l"><math name="m">x^2</math></label></textInput><textInput name="v" bindValueTo="$l.value"/><textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/><p name="p">$m</p>
expect: { showsOf: [{ name: p, shows: "x^{2}" }] }
steps:
    - { do: typeText, name: v, value: y+1, expect: { showsOf: [{ name: p, shows: y + 1 }] } }
    - { do: typeText, name: t, value: z^2, expect: { showsOf: [{ name: p, shows: "z^{2}" }] } }
    - { do: typeText, name: x, value: "\\frac{a}{b}", expect: { showsOf: [{ name: p, shows: "\\frac{a}{b}" }] } }
expectedFailures:
    cells:
        ref: "#4375, #2866"
        reason: "the value takes no change, and a label has no text or latex"
        fails:
            - 'after the load: unexpected error cells-unknown-prop at "$l.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 1 (typeText): p shows"
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 2 (typeText): p shows"
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 3 (typeText): p shows"
            - 'after step 3 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 3 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
```

```yaml case
name: a label of an m takes a change to its value in the m
doenetML: <textInput><label name="l"><m name="m">x^2</m></label></textInput><textInput name="v" bindValueTo="$l.value"/><p name="p">$m</p>
expect: { showsOf: [{ name: p, shows: x^2 }] }
steps:
    - { do: typeText, name: v, value: y+1, expect: { showsOf: [{ name: p, shows: y + 1 }] } }
expectedFailures:
    cells:
        ref: "#4375"
        reason: "the value takes no change"
        fails:
            - "after step 1 (typeText): p shows"
```

```yaml case
name: a label of text and math takes no change to its value, text or latex, with a warning at each input
doenetML: <textInput><label name="l">Hi <m>x</m></label></textInput><textInput name="v" bindValueTo="$l.value"/><textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/><p name="p">$l</p>
expect:
    showsOf: [{ name: p, shows: Hi x }]
    diagnostics: &w
        - { level: warning, marks: <textInput name="v" bindValueTo="$l.value"/> }
        - { level: warning, marks: <textInput name="t" bindValueTo="$l.text"/> }
        - { level: warning, marks: <textInput name="x" bindValueTo="$l.latex"/> }
steps:
    - { do: typeText, name: v, value: Bye, expect: { showsOf: [{ name: p, shows: Hi x }], diagnostics: *w } }
    - { do: typeText, name: t, value: Bye, expect: { showsOf: [{ name: p, shows: Hi x }], diagnostics: *w } }
    - { do: typeText, name: x, value: Bye, expect: { showsOf: [{ name: p, shows: Hi x }], diagnostics: *w } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the bindings"
        fails:
            - 'after the load: no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after the load: no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after the load: no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
    cells:
        ref: "#4375, #2866, #3178, #3982"
        reason: "value is NaN, a label has no text or latex and isn't drawn in a paragraph, and no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after the load: no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after the load: no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$l.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 1 (typeText): p shows"
            - 'after step 1 (typeText): no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 2 (typeText): p shows"
            - 'after step 2 (typeText): no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
            - "after step 3 (typeText): p shows"
            - 'after step 3 (typeText): no warning at "<textInput name=\"v\" bindValueTo=\"$l.value\"/>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"t\" bindValueTo=\"$l.text\"/>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"x\" bindValueTo=\"$l.latex\"/>"'
            - 'after step 3 (typeText): unexpected error cells-unknown-prop at "$l.text"'
            - 'after step 3 (typeText): unexpected error cells-unknown-prop at "$l.latex"'
```

```yaml case
name: the value, text and latex of a label holding a text, a math and a number
doenetML: <textInput><label name="l"><text>Hi</text> <math>x_2/y</math> <number>1</number></label></textInput><p name="v">$l.value</p><p name="t">$l.text</p><p name="x">$l.latex</p>
expect: { showsOf: [{ name: v, shows: "Hi \\frac{x_{2}}{y} 1" }, { name: t, shows: Hi x₂/y 1 }, { name: x, shows: "Hi \\frac{x_{2}}{y} 1" }] }
expectedFailures:
    cells:
        ref: "#4375, #2866"
        reason: "the math in the value is plain text, and a label has no text or latex"
        fails:
            - "after the load: v shows"
            - "after the load: t shows"
            - "after the load: x shows"
            - 'after the load: unexpected error cells-unknown-prop at "$l.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$l.latex"'
```

```yaml case
name: a change to an extend of a label changes both
doenetML: <textInput><label name="l">Hello</label></textInput><textInput><label name="k" extend="$l"/></textInput><textInput name="v" bindValueTo="$k.value"/><p name="p">$l.value|$k.value</p>
expect: { showsOf: [{ name: p, shows: Hello|Hello }] }
steps:
    - { do: typeText, name: v, value: A, expect: { showsOf: [{ name: p, shows: A|A }] } }
```

```yaml case
name: a point's label of one math, or one m, takes LaTeX typed or from an updateValue, with or without its delimiters
doenetML: |
    <graph><point name="P">(1,2)<label><math name="m">P/3</math></label></point><point name="Q">(3,4)<label><m name="k">\frac{P}{4}</m></label></point></graph>
    <textInput name="ti" bindValueTo="$P.label"/><textInput name="tj" bindValueTo="$Q.label"/>
    <updateValue name="uv" target="$P.label" newValue="\frac{R}{3}" type="text"/><updateValue name="uw" target="$Q.label" newValue="\frac{R}{4}" type="text"/>
    <p name="p">$m|$k</p>
expect: { showsOf: [{ name: p, shows: "\\frac{P}{3}|\\frac{P}{4}" }] }
steps:
    - { do: typeText, name: ti, value: "\\frac{Q}{3}", expect: { showsOf: [{ name: p, shows: "\\frac{Q}{3}|\\frac{P}{4}" }] } }
    - { do: typeText, name: tj, value: "\\frac{Q}{4}", expect: { showsOf: [{ name: p, shows: "\\frac{Q}{3}|\\frac{Q}{4}" }] } }
    - { do: click, name: uv, expect: { showsOf: [{ name: p, shows: "\\frac{R}{3}|\\frac{Q}{4}" }] } }
    - { do: click, name: uw, expect: { showsOf: [{ name: p, shows: "\\frac{R}{3}|\\frac{R}{4}" }] } }
    - { do: typeText, name: ti, value: "\\(\\frac{S}{3}\\)", expect: { showsOf: [{ name: p, shows: "\\frac{S}{3}|\\frac{R}{4}" }] } }
    - { do: typeText, name: tj, value: "\\(\\frac{S}{4}\\)", expect: { showsOf: [{ name: p, shows: "\\frac{S}{3}|\\frac{S}{4}" }] } }
expectedFailures:
    cells:
        ref: "#4375"
        reason: "the math takes no change"
        fails:
            - "after step 1 (typeText): p shows"
            - "after step 2 (typeText): p shows"
            - "after step 3 (click): p shows"
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 4 (click): p shows"
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uw\"'
            - "after step 5 (typeText): p shows"
            - 'after step 5 (typeText): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 5 (typeText): unexpected warning doenet-w0223 at "<updateValue name=\"uw\"'
            - "after step 6 (typeText): p shows"
            - 'after step 6 (typeText): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 6 (typeText): unexpected warning doenet-w0223 at "<updateValue name=\"uw\"'
```

```yaml case
name: a label's value in another label is typeset
doenetML: <graph><point name="P"><label name="l">Hi <m>x^2</m></label></point><point name="Q"><label>$l.value</label></point></graph>
expect: { renders: { P: { label: "Hi \\(x^2\\)" }, Q: { label: "Hi \\(x^2\\)" } } }
expectedFailures:
    cells:
        ref: "#4375"
        reason: "value is NaN"
        fails:
            - "after the load: renders Q: label"
```
