# `<md>`

What an `<md>` does: it typesets several aligned equations, one `<mrow>` per line, displayed. What
each row holds is read as an `<m>`'s is (`m.latex`, `m.values`, `m.inputs`). An `<mdn>` is an `<md>`
whose rows are numbered. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `md.rows` or `md.number`, and under it the cases that check it, run on the JavaScript
core and the cells core.

A result reads as `m.md`'s do: `shows` reads the display as text from its LaTeX, rows joined by
`\\` and each unnumbered row marked `\notag`.

## Rows

### md.rows: an `<md>` draws its rows as aligned lines

**Statement.** An `<md>` draws each `<mrow>` as a line, aligned at the `&` written in each, with no
numbers. `$d.latex` is its LaTeX.

```yaml case
name: an md draws its rows, aligned, with no numbers
doenetML: <md name="d"><mrow>x &= 1</mrow><mrow>y &= 2</mrow></md>
expect: { shows: "\\notag x & = 1\\\\\\notag y & = 2" }
```

## Numbering

### md.number: an `<mdn>` numbers each row, and an `<mrow number>` numbers one row of an `<md>`

**Statement.** An `<mdn>` numbers each of its rows, and an `<mrow number>` in an `<md>` is numbered
alone; they are numbered with the document's other numbered equations (`me.number`).
`$r.equationTag` is a row's number, and a `<ref>` to a numbered row shows "(2)".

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
