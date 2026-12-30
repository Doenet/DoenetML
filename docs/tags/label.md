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
the cases don't check: `renders` doesn't read an input's accessible label). It gives no diagnostic.
A `for` naming an answer whose inputs are written inside it is an error at `for`: name the input
instead. So is a `for` naming anything else, or more than one component (DIAGNOSTICS-2.8): the label
is drawn, and labels nothing. A `for` on a label in a graph, or on the label of an object in one,
does nothing, with a warning at the label (DIAGNOSTICS-2.8).

```yaml case
name: a label for an answer is drawn in its paragraph
doenetML: <p><label for="$a">Speed</label></p><answer name="a">x</answer>
expect: { shows: "Speed [answer]" }
```

```yaml case
name: a label for an answer is drawn in its div
doenetML: <div><label for="$a">Speed</label></div><answer name="a">x</answer>
expect: { shows: "Speed [answer]" }
```

```yaml case
name: a label for an input is drawn in its paragraph
doenetML: <p><label for="$mi">Speed</label></p><mathInput name="mi"/>
expect: { shows: "Speed []" }
```

```yaml case
name: a label for an answer with an input written in it is an error at for
doenetML: <p><label for="$a">Speed <m>v</m></label></p><answer name="a"><mathInput/><award>x</award></answer>
expect:
    shows: "Speed v ⟦⟧ [answer]"
    diagnostics:
        - { level: error, marks: 'for="$a"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the label, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"$a\""'
            - 'after the load: unexpected warning doenet-w0024 at "<label for=\"$a\">Speed <m>v</m></label>"'
    cells:
        ref: "#5234"
        reason: "a warning at the label, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"$a\""'
            - 'after the load: unexpected warning doenet-w0024 at "<label for=\"$a\">Speed <m>v</m></label>"'
```

```yaml case
name: a label for something that isn't an input or an answer, or for two of them, is drawn, with an error at for
doenetML: <p name="t">Hello</p><p><label for="$t">A</label></p><textInput name="i"/><textInput name="j"/><p><label for="$i $j">B</label></p>
expect:
    shows: Hello A ⟦⟧ [] [] B ⟦⟧
    diagnostics:
        - { level: error, marks: 'for="$t"' }
        - { level: error, marks: 'for="$i $j"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the label, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"$t\""'
            - 'after the load: no error at "for=\"$i $j\""'
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$t\">A</label>"'
            - 'after the load: unexpected warning doenet-w0022 at "<label for=\"$i $j\">B</label>"'
    cells:
        ref: "#5234"
        reason: "a warning at the label, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"$t\""'
            - 'after the load: no error at "for=\"$i $j\""'
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$t\">A</label>"'
            - 'after the load: unexpected warning doenet-w0022 at "<label for=\"$i $j\">B</label>"'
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
```

```yaml case
name: a for that names nothing, on a label in a graph, is an error at the reference beside the warning that a for does nothing there, and the label is drawn
principle: DIAGNOSTICS-2.5
doenetML: <graph name="g"><label name="l" for="$typo">hi</label></graph><p>$l</p>
expect:
    shows: "[graph: label] ⟦⟧ hi"
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
        - { level: warning, marks: '<label name="l" for="$typo">hi</label>', code: doenet-w0021 }
```

```yaml case
name: a label for an answer names the choice input the answer makes
doenetML: <p><label for="$ans">Pick one:</label></p><p><answer name="ans"><choice>A</choice><choice>B</choice></answer></p>
expect: { shows: "Pick one: [answer]", accessibility: [] }
```

```yaml case
principle: REFERENCES-1.5
name: a reference to a label an index picks doesn't take its for
doenetML: |
    <mathInput name="n" prefill="1"><label>n</label></mathInput><repeat name="r" for="a b" type="text" valueName="v"><p><label name="lr" for="$ti">R $v</label><textInput name="ti"/></p></repeat><p name="p">$r[$n].lr|<label extend="$r[$n].lr"/></p>
expect: { showsOf: [{ name: p, shows: "R a|R a" }], accessibility: [], diagnostics: [{ level: info, marks: "$r[$n].lr" }, { level: info, marks: '<label extend="$r[$n].lr"/>' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "R b|R b" }], accessibility: [] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave the index naming nothing, and nothing says so at load"
        fails:
            - 'no info at "$r[$n].lr"'
            - 'no info at "<label extend=\"$r[$n].lr\"/>"'
```

```yaml case
principle: [label.for, DIAGNOSTICS-2.2]
name: a for that names no input now, and one once an index changes, is an info at the reference, and the label is drawn
doenetML: |
    <mathInput name="n" prefill="5"/><repeat name="r" for="1 2"><p><textInput name="ti"/></p></repeat><p name="p"><label for="$r[$n].ti">M</label></p>
expect: { showsOf: [{ name: p, shows: M }], diagnostics: [{ level: info, marks: "$r[$n].ti" }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: M }] } }
expectedFailures:
    js:
        ref: "#5793, #3949"
        reason: "a warning at the label too, and the info goes once the index names an input"
        fails:
            - 'unexpected warning doenet-w0023 at "<label for=\"$r[$n].ti\">M</label>"'
            - 'after step 1 (typeMath): no info at "$r[$n].ti"'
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
```

```yaml case
name: a label of text takes a change to its value, text or latex
doenetML: <textInput><label name="l">Hello</label></textInput><textInput name="v" bindValueTo="$l.value"/><textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/><p name="p">$l</p>
expect: { showsOf: [{ name: p, shows: Hello }] }
steps:
    - { do: typeText, name: v, value: A, expect: { showsOf: [{ name: p, shows: A }] } }
    - { do: typeText, name: t, value: B, expect: { showsOf: [{ name: p, shows: B }] } }
    - { do: typeText, name: x, value: C, expect: { showsOf: [{ name: p, shows: C }] } }
```

```yaml case
name: a label of text drawn where it is written shows a change to it, as an extend of it does, and a copy doesn't, through a reload
doenetML: |
    <p><label name="l" for="$i">a</label> <label extend="$l" for="$i" /> <label copy="$l" for="$i" /></p>
    <textInput name="i" bindValueTo="$l" />
expect: { shows: "a a a [a]" }
steps:
    - { do: typeText, name: i, value: "b c", expect: { shows: "b c b c a [b c]" } }
    - { do: reload, expect: { shows: "b c b c a [b c]" } }
```

```yaml case
name: a label of one math takes a change to its value, text or latex in the math
doenetML: <textInput><label name="l"><math name="m">x^2</math></label></textInput><textInput name="v" bindValueTo="$l.value"/><textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/><p name="p">$m</p>
expect: { showsOf: [{ name: p, shows: "x^{2}" }] }
steps:
    - { do: typeText, name: v, value: y+1, expect: { showsOf: [{ name: p, shows: y + 1 }] } }
    - { do: typeText, name: t, value: z^2, expect: { showsOf: [{ name: p, shows: "z^{2}" }] } }
    - { do: typeText, name: x, value: "\\frac{a}{b}", expect: { showsOf: [{ name: p, shows: "\\frac{a}{b}" }] } }
```

```yaml case
name: a label of an m takes a change to its value in the m
doenetML: <textInput><label name="l"><m name="m">x^2</m></label></textInput><textInput name="v" bindValueTo="$l.value"/><p name="p">$m</p>
expect: { showsOf: [{ name: p, shows: x^2 }] }
steps:
    - { do: typeText, name: v, value: y+1, expect: { showsOf: [{ name: p, shows: y + 1 }] } }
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
```

```yaml case
name: the value, text and latex of a label holding a text, a math and a number
doenetML: <textInput><label name="l"><text>Hi</text> <math>x_2/y</math> <number>1</number></label></textInput><p name="v">$l.value</p><p name="t">$l.text</p><p name="x">$l.latex</p>
expect: { showsOf: [{ name: v, shows: "Hi \\frac{x_{2}}{y} 1" }, { name: t, shows: Hi x₂/y 1 }, { name: x, shows: "Hi \\frac{x_{2}}{y} 1" }] }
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
```

```yaml case
name: a label's value in another label is typeset
doenetML: <graph><point name="P"><label name="l">Hi <m>x^2</m></label></point><point name="Q"><label>$l.value</label></point></graph>
expect: { renders: { P: { label: "Hi \\(x^2\\)" }, Q: { label: "Hi \\(x^2\\)" } } }
```
