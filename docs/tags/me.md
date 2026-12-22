# `<me>`

What an `<me>` does: it typesets the LaTeX written in it as a displayed equation, on a line of its
own. What it holds is read as an `<m>`'s is (`m.latex`, `m.values`, `m.inputs`). A `<men>` is an
`<me>` that is numbered. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `me.display` or `me.number`, and under it the cases that check it, run on the
JavaScript core and the cells core.

A result reads as `m.md`'s do: `shows` reads the equation as text from its LaTeX; a `<men>`'s number
is drawn apart from its LaTeX, so `shows` leaves it out, and the case reads it as `equationTag`.

## Display

### me.display: an `<me>` draws its LaTeX as a displayed equation, unnumbered

**Statement.** An `<me>` draws the LaTeX written in it as an equation on a line of its own, with no
number. `$e.latex` is its LaTeX.

```yaml case
name: an me draws its LaTeX, with no number
doenetML: <p>a</p><me name="e">x^2 + \frac{1}{2}</me><p>{$e.latex}</p>
expect: { shows: "a x^2 + \\frac{1}{2} {x^2 + \\frac{1}{2}}" }
expectedFailures:
    cells:
        ref: "#4266"
        reason: "an me has no latex property: an error box at the reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$e.latex"'
```

```yaml case
name: a reference and an input in it are read as in an m
doenetML: <number name="n">3</number><me>x = $n + <mathInput name="mi"/></me>
expect: { shows: "3 x = 3 + ＿" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "3 x = 3 + 5" } }
```

## Numbering

### me.number: a `<men>` is numbered among the document's equations, and a reference shows its number

**Statement.** A `<men>` is numbered (1), (2), … with the other numbered equations of the document
(a `<men>`, an `<mdn>`'s rows, an `<mrow number>`), in the order shown; an equation not shown takes
no number, and the ones after it are renumbered when it shows. `$e.equationTag` is its number, and a
`<ref>` to it with no content shows "(1)" (`ref.text`).

```yaml case
name: a men is numbered, and a ref to it shows its number
doenetML: <p>See <ref to="$e"/>.</p><men name="e">E = mc^2</men><p>{$e.equationTag}</p>
expect: { shows: "See (1). E = mc^2 {1}" }
expectedFailures:
    cells:
        ref: "#4150"
        reason: "a ref with no content shows nothing"
        fails:
            - "after the load: shows"
```

```yaml case
name: an equation not shown takes no number, and the rest renumber when it shows
doenetML: <booleanInput name="bi"/><men name="a">a</men><conditionalContent condition="$bi"><men name="b">b</men></conditionalContent><men name="c">c</men><p>{$a.equationTag} {$c.equationTag}</p>
expect: { shows: "[false] a c {1} {2}" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] a b c {1} {3}" } }
```
