# `<figure>`

What a `<figure>` does: it draws its content with a caption, named "Figure" and its number.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`figure.caption`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, a figure's content
and then its caption.

## Caption

### figure.caption: figures are numbered in order, and the caption follows the content

**Statement.** The figures of a document are numbered 1, 2, 3, … in the order written, on one counter
shared with the tables, not the sections'. A figure draws its content, then its caption: "Figure 1: " and its `<caption>`, or "Figure
2" when it has none. A figure in a `<setup>` takes no number (PROPERTIES-2.4).

```yaml case
name: a figure draws its content and then its caption
doenetML: <figure><p>content</p><caption>Cap</caption></figure><figure><p>x</p></figure>
expect: { shows: "content Figure 1: Cap x Figure 2" }
```

```yaml case
name: figures share their counter with tables, not with sections
doenetML: <figure><p>a</p></figure><table><title>t</title><tabular><row><cell>1</cell></row></tabular></table><section><figure><p>b</p></figure></section>
expect: { shows: "a Figure 1 t 1 b Figure 3" }
```

```yaml case
name: figures and tables in a div, a cascade, a step of one or cascades nested in it are numbered with those around them, apart from the sections
principle: [table.number, PROPERTIES-2.2]
doenetML: |
    <section name="a"/><figure name="f1"><caption>a</caption></figure><div><figure name="f2"><caption>b</caption></figure><section name="b"/></div>
    <cascade><section name="c"><figure name="f3"><caption>c</caption></figure></section><section/><cascade><cascade><table name="t4"><tabular><row><cell>1</cell></row></tabular></table></cascade></cascade></cascade>
    <figure name="f5"/>
    <p name="p">$f1.figureName, $f2.figureName, $f3.figureName, $t4.tableName, $f5.figureName|$a.sectionNumber $b.sectionNumber $c.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "Figure 1, Figure 2, Figure 3, Table 4, Figure 5|1 2 3" }] }
```

### figure.name: a figure's number and name are its `figureEnumeration` and `figureName`

**Statement.** `$f.figureEnumeration` is a figure's number, "1", and `$f.figureName` its name,
"Figure 1", as a table's are `tableEnumeration` and `tableName`. The name is in the document's
language (document.language). With `number="false"` a figure has no number, is named "Figure", and
takes no place in the count. `number` is an attribute, not a
property: `$f.number` names nothing, an error at the reference (DIAGNOSTICS-2.7).

```yaml case
name: a figure's number and name are properties
doenetML: <figure name="f"><p>x</p><caption>Cap</caption></figure><p>[$f.figureEnumeration] [$f.figureName]</p>
expect: { shows: "x Figure 1: Cap [1] [Figure 1]" }
```

```yaml case
name: a figure with number="false" is named Figure, with a colon before a caption, and takes no number
doenetML: <figure name="f" number="false"><p>x</p><caption>Cap</caption></figure><figure name="g" number="false"><p>y</p></figure><figure name="h"><p>z</p></figure><p>$f.figureName|$g.figureName|$h.figureName</p>
expect: { shows: "x Figure: Cap y Figure z Figure 1 Figure|Figure|Figure 1" }
```

```yaml case
name: the name is in the document's language, and the number isn't
principle: document.language
locale: es
doenetML: <figure name="f"><p>x</p><caption>Cap</caption></figure><figure name="g"><p>y</p></figure><figure name="h" number="false"><p>z</p></figure><p>$f.figureName|$g.figureName|$h.figureName|$g.figureEnumeration</p>
expect: { shows: "x Figura 1: Cap y Figura 2 z Figura Figura 1|Figura 2|Figura|2" }
steps:
    - { do: load, doenetML: '<document lang="fr"><figure name="f"><p>x</p></figure><p>$f.figureName</p></document>', expect: { shows: "x Figure 1 Figure 1" } }
```

```yaml case
name: number is no property of a figure
doenetML: <figure name="f"><p>x</p></figure><p>[$f.number]</p>
expect:
    shows: "x Figure 1 [⟦⟧]"
    diagnostics:
        - { level: error, marks: $f.number, code: doenet-e0106 }
```
