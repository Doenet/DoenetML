# `<ol>`

What an `<ol>` does: it draws its `<li>`s as a numbered list, each item marked by its place, in the
style its `marker` asks for; and what it may hold. This is a tag spec ([README](README.md)): each statement has an id from what it says, `ol.marker`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What lists share with other tags is stated by the principles, and checked there; a statement here
names the principle: a child written where it can't be is a warning (DIAGNOSTICS-2.1). A list
item's own content is the `<li>` spec's ([li.md](li.md)); a bulleted list is the `<ul>` spec's
([ul.md](ul.md)).

A result reads as the principle cases do: `shows` is what the document shows, an item's content
without its marker. What marker an item is drawn with is read with `renders` (`marker`,
`docs/tags/README.md`): `1.`, `a.`, `i.`, `A.`, `I.`.

## Markers

### ol.marker: an ordered list numbers its items, in the style `marker` asks for

**Statement.** The items of an `<ol>` are numbered 1, 2, 3, … in the order shown, each drawn with
its number and a period: `1.`. `marker` sets the style by its first character: `1` numbers, `a`
lowercase letters (`a.`, `b.`), `i` lowercase roman numerals (`i.`, `ii.`), `A` uppercase letters,
`I` uppercase roman numerals.

```yaml case
name: an ordered list numbers its items
doenetML: <ol><li name="a">x</li><li name="b">y</li><li name="c">z</li></ol>
expect:
    shows: x y z
    renders:
        a: { marker: "1." }
        b: { marker: "2." }
        c: { marker: "3." }
```

```yaml case
name: marker sets the style of the numbers
doenetML: |
    <ol marker="a"><li>x</li><li name="a2">y</li></ol>
    <ol marker="i"><li>x</li><li name="i2">y</li></ol>
    <ol marker="A"><li>x</li><li name="A2">y</li></ol>
    <ol marker="I"><li>x</li><li name="I2">y</li></ol>
expect:
    shows: x y x y x y x y
    renders:
        a2: { marker: b. }
        i2: { marker: ii. }
        A2: { marker: B. }
        I2: { marker: II. }
expectedFailures:
    cells:
        ref: "#4123"
        reason: "marker is ignored: every item is numbered 1., 2."
        fails:
            - "after the load: renders a2: marker"
            - "after the load: renders i2: marker"
            - "after the load: renders A2: marker"
            - "after the load: renders I2: marker"
```

## Content

### ol.content: an ordered list holds list items

**Statement.** An `<ol>` holds `<li>`s. Anything else written directly in it is a misplaced child:
it is still shown, with a warning at the list (DIAGNOSTICS-2.1). An `<ol>` may be written in a
`<p>`, and is drawn there.

```yaml case
name: a paragraph written directly in a list is a warning
doenetML: <ol><li>a</li><p>stray</p></ol>
expect:
    shows: a stray
    diagnostics:
        - { level: warning, marks: "<ol><li>a</li><p>stray</p></ol>", code: doenet-w0107 }
expectedFailures:
    cells:
        ref: "#4124"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<ol><li>a</li><p>stray</p></ol>"'
```

```yaml case
name: a list in a paragraph is drawn there
doenetML: <p>Before <ol><li name="a">in p</li></ol></p>
expect:
    shows: Before in p
    renders:
        a: { marker: "1." }
```
