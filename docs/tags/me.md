# `<me>`

What an `<me>` does: it typesets the LaTeX written in it as a displayed equation, on a line of its
own. What it holds is read as an `<m>`'s is (`m.latex`, `m.block-tags`, `m.answer`, `m.values`, `m.inputs`). A
`<men>` is an `<me>` that is numbered. This is a tag spec ([README](README.md)): each statement has
an id from what it says, `me.display` or `me.number`, and under it the cases that check it, run on
the JavaScript core and the cells core.

A result reads as [`m.md`](m.md)'s do: `shows` reads the equation as text from its LaTeX; a
`<men>`'s number is drawn apart from its LaTeX, so `shows` leaves it out, and the case reads it as
`equationTag`.

## Display

### me.display: an `<me>` draws its LaTeX as a displayed equation, unnumbered

**Statement.** An `<me>` draws the LaTeX written in it as an equation on a line of its own, with no
number. `$e.latex` is its LaTeX.

```yaml case
name: an me, a men and an md are set on lines of their own, and an m in the line
doenetML: <p name="p"><m>x</m> <me>x</me> <men>x</men> <md><mrow>x</mrow><mrow>y</mrow></md></p>
expect: { renders: { p: { values: [inline, display, numbered, aligned] } } }
```

```yaml case
name: an me draws its LaTeX, with no number
doenetML: <p>a</p><me name="e">x^2 + \frac{1}{2}</me><men name="f">y</men><p>{$e.latex} {$e.text} {$f.equationTag}</p>
expect: { shows: "a x^2 + \\frac{1}{2} y {x^2 + \\frac{1}{2}} {x² + 1/2} {1}" }
```

```yaml case
name: a reference and an input in it are read as in an m
doenetML: <number name="n">3</number><me>x = $n + <mathInput name="mi"/></me>
expect: { shows: "3 x = 3 + ＿" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "3 x = 3 + 5" } }
```

```yaml case
name: a math written in an me or a men puts in its value, as in an m
doenetML: <m name="a"><math simplify>x+x</math></m><me name="e"><math simplify>y+y</math></me><men name="f"><math simplify>z+z</math></men><p>{$a.latex} {$a.text} {$e.latex} {$e.text} {$f.latex} {$f.text} {$f.equationTag}</p>
expect: { shows: "2 x2 y2 z{2 x} {2 x} {2 y} {2 y} {2 z} {2 z} {1}" }
```

## Numbering

### me.number: a `<men>` is numbered among the document's equations, and a reference shows its number

**Statement.** A `<men>` is numbered (1), (2), … with the other numbered equations of the document
(a `<men>`, an `<mdn>`'s rows, an `<mrow number>`), across the whole document, not per section, in
the order written; an equation not in the document (in a `<conditionalContent>` whose condition is
false) takes no number, and the ones after it are renumbered when it appears; a hidden one keeps its
number (INHERITANCE-1.12), and one in a `<setup>` takes none (PROPERTIES-2.4). An equation or a display's row shown again, by an `extend`, a `copy` or a
reference, is numbered where it is shown, as a section is (PROPERTIES-2.2), so no two equations have
one number, and a `<ref>` to it shows its own. `$e.equationTag` is its number, and a `<ref>` to it with no content shows
"(1)" (`ref.text`).

```yaml case
name: a men is numbered, and a ref to it shows its number
doenetML: <p>See <ref to="$e"/>.</p><men name="e">E = mc^2</men><p>{$e.equationTag}</p>
expect: { shows: "See (1). E = mc^2 {1}" }
```

```yaml case
name: an equation not shown takes no number, and the rest renumber when it shows
doenetML: <booleanInput name="bi"/><men name="a">a</men><conditionalContent condition="$bi"><men name="b">b</men></conditionalContent><men name="c">c</men><p>{$a.equationTag} {$c.equationTag}</p>
expect: { shows: "[false] a c {1} {2}" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] a b c {1} {3}" } }
```

```yaml case
name: a hidden equation keeps its number
doenetML: <men name="a" hide>a</men><men name="b">b</men><p>{$b.equationTag}</p>
expect: { shows: "b {2}" }
```

```yaml case
name: equations are numbered across the document, not per section
doenetML: <section><men name="a">a</men></section><section><mdn><mrow name="r">b</mrow></mdn><men name="c">c</men></section><p>{$a.equationTag} {$r.equationTag} {$c.equationTag}</p>
expect: { shows: "a \\tag{2}b c {1} {2} {3}" }
```

```yaml case
name: an extend and a copy of an equation, and an extend of a display's rows, are numbered where they are shown
principle: [md.number, ref.text]
doenetML: |
    <men name="m">a</men><men name="n">b</men><men extend="$m" name="c"/><men copy="$m" name="d"/>
    <mdn name="dd"><mrow name="r1">x</mrow><mrow name="r2">y</mrow></mdn><mdn extend="$dd"/><men name="z">z</men>
    <p name="p">$m.equationTag $n.equationTag $c.equationTag $d.equationTag $r1.equationTag $r2.equationTag $z.equationTag <ref to="$c"/></p>
expect: { showsOf: [{ name: p, shows: "1 2 3 4 5 6 9 (3)" }] }
```

```yaml case
name: a reference to an equation takes a number where it is written
doenetML: <men name="m">a</men><p>$m</p><men name="n">b</men><p name="p">$m.equationTag $n.equationTag</p>
expect: { showsOf: [{ name: p, shows: "1 3" }] }
```
