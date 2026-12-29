# `<latex>`

What a `<latex>` does: it is a text of LaTeX, shown as its characters. This is a tag spec
([README](README.md)): each statement has an id from what it says, `latex.value`, and under it the
cases that check it, run on the JavaScript core and the cells core.

What it shares with other tags is stated by the principles, and checked there: the LaTeX of a value is
its `latex` property, a text read as math keeps its own notation (VALUES-2.7), and a `<latex>` holding a
blank has a `＿` in its place (VALUES-2.3).

## Value

### latex.value: its LaTeX is its text, with the LaTeX of each value in it

**Statement.** A `<latex>` shows its LaTeX as characters, not typeset: the text written in it, with
each value in it as LaTeX, a math, an `<m>` or a math input's value, and a `<text>` as its characters.
`$l.value`, `$l.text` and `$l.latex` are all that LaTeX, and `$l.math` is the math it is. With nothing in it, it is empty.

```yaml case
name: a latex is its text and the LaTeX of the values in it, and shows it as characters
doenetML: |
    <math name="e">x^2/2</math><mathInput name="mi" prefill="y^2"/>
    <p name="p"><latex name="a">\alpha</latex>|<latex name="b">$e.latex</latex>|<latex>a <math>z^3</math> b <m>\beta</m></latex>|<latex><text>foo</text></latex>|<latex>$mi.latex</latex>|<latex>$mi</latex>|<latex/>|</p>
    <p name="q">$b|$b.value|$b.text|$b.latex</p>
expect:
    showsOf:
        - { name: p, shows: "\\alpha|\\frac{x^{2}}{2}|a z^{3} b \\beta|foo|y^{2}|y^{2}||" }
        - { name: q, shows: "\\frac{x^{2}}{2}|\\frac{x^{2}}{2}|\\frac{x^{2}}{2}|\\frac{x^{2}}{2}" }
steps:
    - { do: typeMath, name: mi, value: w, expect: { showsOf: [{ name: p, shows: "\\alpha|\\frac{x^{2}}{2}|a z^{3} b \\beta|foo|w|w||" }] } }
```

```yaml case
name: a latex in a math is read as LaTeX, whatever the math's format, and an m typesets it
principle: VALUES-2.7
doenetML: |
    <latex name="l">\frac{1}{x}</latex>
    <p name="p"><math>$l</math>|<math><latex>\frac{1}{x}</latex></math>|<m>$l</m></p>
expect:
    showsOf: [{ name: p, shows: "\\frac{1}{x}|\\frac{1}{x}|\\frac{1}{x}" }]
    references: [{ ref: $l.math, value: 1/x }]
```

```yaml case
name: a latex alone in a math is the math it writes
principle: VALUES-2.7
doenetML: <p><math><latex>\frac{1}{x}</latex></math></p>
expect: { shows: "\\frac{1}{x}" }
expectedFailures:
    cells:
        ref: "#5505"
        reason: "it is NaN"
        fails:
            - 'after the load: shows'
```

### latex.change: a change to it goes to the one thing in it

**Statement.** A `<latex>` takes a change as a `<text>` does (text.change, INTERACTION-1.2): one with text, one
value or nothing in it takes what an input bound to it is given, as its own text or as that value's. One made from
several pieces takes none (INTERACTION-2.2).

```yaml case
name: a text typed for a latex is its text, the value's in it or its own, through a reload
principle: INTERACTION-1.2
doenetML: |
    <text name="t">hi</text><p name="p"><latex name="l1">$t</latex>|<latex name="l2">\alpha</latex>|<latex name="l3"><math>x</math></latex>|<latex name="l4"/></p>
    <textInput name="i1" bindValueTo="$l1"/><textInput name="i2" bindValueTo="$l2"/><textInput name="i3" bindValueTo="$l3"/><textInput name="i4" bindValueTo="$l4"/>
expect: { showsOf: [{ name: t, shows: hi }, { name: p, shows: "hi|\\alpha|x|" }, { name: i2, shows: "[\\alpha]" }] }
steps:
    - { do: typeText, name: i1, value: bye, expect: { showsOf: [{ name: t, shows: bye }, { name: p, shows: "bye|\\alpha|x|" }] } }
    - { do: typeText, name: i2, value: "\\beta", expect: { showsOf: [{ name: p, shows: "bye|\\beta|x|" }] } }
    - { do: typeText, name: i3, value: y, expect: { showsOf: [{ name: p, shows: "bye|\\beta|y|" }] } }
    - { do: typeText, name: i4, value: z, expect: { showsOf: [{ name: p, shows: "bye|\\beta|y|z" }] } }
    - { do: reload, expect: { showsOf: [{ name: t, shows: bye }, { name: p, shows: "bye|\\beta|y|z" }] } }
expectedFailures:
    cells:
        ref: "#5506"
        reason: "each input is refused"
        fails:
            - 'after the load: i2 shows'
            - 'unexpected error cells-value-does-not-fit at "<textInput name=\"i1\" bindValueTo=\"$l1\"/>"'
            - 'unexpected error cells-value-does-not-fit at "<textInput name=\"i2\" bindValueTo=\"$l2\"/>"'
            - 'unexpected error cells-value-does-not-fit at "<textInput name=\"i3\" bindValueTo=\"$l3\"/>"'
            - 'unexpected error cells-value-does-not-fit at "<textInput name=\"i4\" bindValueTo=\"$l4\"/>"'
            - 'after step 1 (typeText): Error'
```

```yaml case
name: a latex of two pieces takes no text typed for it, and an input bound to it is a warning
principle: [INTERACTION-2.2, INTERACTION-1.1]
doenetML: |
    <p name="p"><latex name="l">a <math name="m">x</math></latex></p><textInput name="ti" bindValueTo="$l"/><mathInput name="free" bindValueTo="$m"/>
expect: { showsOf: [{ name: p, shows: a x }], diagnostics: [{ level: warning, marks: <textInput name="ti" bindValueTo="$l"/> }] }
steps:
    - { do: typeMath, name: free, value: y, expect: { showsOf: [{ name: p, shows: a y }] } }
    - { do: typeText, name: ti, value: q, expect: { showsOf: [{ name: p, shows: a y }, { name: ti, shows: "[a y]" }] } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the input"
        fails:
            - 'no warning at "<textInput name=\"ti\" bindValueTo=\"$l\"/>"'
    cells:
        ref: "#5506"
        reason: "the input is refused"
        fails:
            - 'no warning at "<textInput name=\"ti\" bindValueTo=\"$l\"/>"'
            - 'unexpected error cells-value-does-not-fit at "<textInput name=\"ti\" bindValueTo=\"$l\"/>"'
            - 'after step 2 (typeText): Error'
```
