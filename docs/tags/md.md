# `<md>`

What an `<md>` does: it typesets several aligned equations, one `<mrow>` per line, displayed. What
each row holds is read as an `<m>`'s is (`m.latex`, `m.block-tags`, `m.answer`, `m.values`, `m.inputs`). An
`<mdn>` is an `<md>` whose rows are numbered. This is a tag spec ([README](README.md)): each
statement has an id from what it says, `md.rows` or `md.number`, and under it the cases that check
it, run on the JavaScript core and the cells core.

A result reads as [`m.md`](m.md)'s do: `shows` reads the display as text from its LaTeX, rows joined
by `\\` and each unnumbered row marked `\notag`.

## Rows

### md.rows: an `<md>` draws its rows as aligned lines

**Statement.** An `<md>` draws each `<mrow>` as a line, aligned at the `&` written in each, with no
numbers. `\amp` written in a row is the same as `&`: the row is aligned there, the LaTeX keeps it as
written, and the text leaves it out, as it leaves out `&`. `$d.latex` is its LaTeX, and `$d.text`
its text, the rows' texts joined by `\\` and a line break, a numbered row's number after it.

```yaml case
name: an md draws its rows, aligned, with no numbers
doenetML: <md name="d"><mrow>x &= 1</mrow><mrow>y &= 2</mrow></md><p>{$d.latex}</p>
expect: { shows: "\\notag x & = 1\\\\\\notag y & = 2 {\\notag x & = 1\\\\\\notag y & = 2}" }
expectedFailures:
    cells:
        ref: "#4266"
        reason: "an md has no latex property: an error box at the reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$d.latex"'
```

```yaml case
name: a row aligned with \amp is drawn as one aligned with &, and its text leaves both out
doenetML: <md name="d"><mrow>q \amp = \sin(x)</mrow><mrow>y &= 2</mrow></md><p>{$d.latex}</p><p>{$d.text}</p>
expect: { shows: "\\notag q \\amp = \\sin(x)\\\\\\notag y & = 2 {\\notag q \\amp = \\sin(x)\\\\\\notag y & = 2} {q = sin(x)\\\\\ny = 2}" }
expectedFailures:
    cells:
        ref: "#4266"
        reason: "an md has no latex or text property: an error box at each reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$d.latex"'
            - 'after the load: unexpected error cells-unknown-prop at "$d.text"'
```

```yaml case
name: a reference and an input in it are read as in an m
doenetML: <number name="n">3</number><md><mrow>x &= $n + <mathInput name="mi"/></mrow></md>
expect: { shows: "3 \\notag x & = 3 + ＿" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "3 \\notag x & = 3 + 5" } }
```

## Numbering

### md.number: an `<mdn>` numbers each row, and an `<mrow number>` numbers one row of an `<md>`

**Statement.** An `<mdn>` numbers each of its rows but an `<mrow number="false">`, and an `<mrow
number>` in an `<md>` is numbered alone; they are numbered with the document's other numbered
equations (`me.number`). `$r.equationTag` is a row's number, and a `<ref>` to a numbered row shows
"(2)".

```yaml case
name: an mdn numbers its rows, and an mrow number one row, with the document's other equations
doenetML: <men name="e">x^2</men><md name="d"><mrow name="r1">a</mrow><mrow name="r2" number>b</mrow></md><mdn name="d2"><mrow name="r3">c</mrow><mrow name="r4">d</mrow></mdn><p><ref to="$r2"/> <ref to="$r4"/> {$r2.equationTag} {$r4.equationTag}</p>
expect: { shows: "x^2 \\notag a\\\\\\tag{2}b \\tag{3}c\\\\\\tag{4}d (2) (4) {2} {4}" }
expectedFailures:
    cells:
        ref: "#4150"
        reason: "a ref with no content shows nothing"
        fails:
            - "after the load: shows"
```

```yaml case
name: an mrow number="false" in an mdn is not numbered, and text gives each row's number
doenetML: <mdn name="d"><mrow>a</mrow><mrow number="false">b</mrow></mdn><md name="e"><mrow>x &= 1</mrow><mrow number>y &= 2</mrow></md><p>{$d.text}</p><p>{$e.text}</p>
expect: { shows: "\\tag{1}a\\\\\\notag b \\notag x & = 1\\\\\\tag{2}y & = 2 {a (1)\\\\\nb} {x = 1\\\\\ny = 2 (2)}" }
expectedFailures:
    cells:
        ref: "#4266"
        reason: "an md has no text property: an error box at each reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$d.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.text"'
```
