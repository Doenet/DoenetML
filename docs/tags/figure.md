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
2" when it has none.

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

### figure.name: a figure's number and name are its `figureEnumeration` and `figureName`

**Statement.** `$f.figureEnumeration` is a figure's number, "1", and `$f.figureName` its name,
"Figure 1", as a table's are `tableEnumeration` and `tableName`. `number` is an attribute, not a
property: `$f.number` names nothing, an error at the reference (DIAGNOSTICS-2.7).

```yaml case
name: a figure's number and name are properties
doenetML: <figure name="f"><p>x</p><caption>Cap</caption></figure><p>[$f.figureEnumeration] [$f.figureName]</p>
expect: { shows: "x Figure 1: Cap [1] [Figure 1]" }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a figure has neither property: an error at each reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$f.figureEnumeration"'
            - 'after the load: unexpected error cells-unknown-prop at "$f.figureName"'
```

```yaml case
name: number is no property of a figure
doenetML: <figure name="f"><p>x</p></figure><p>[$f.number]</p>
expect:
    shows: "x Figure 1 [⟦⟧]"
    diagnostics:
        - { level: error, marks: $f.number, code: doenet-e0106 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "$f.number gives 1, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$f.number"'
```
