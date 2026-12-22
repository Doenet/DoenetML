# `<ol>`

What an `<ol>` does: it draws its `<li>`s as a numbered list, each item marked by its place, in the
style its `marker` asks for; and what it may hold. This is a tag spec ([README](README.md)): each
statement has an id from what it says, `ol.marker`,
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
`I` uppercase roman numerals. Without `marker`, a list's style follows its `level`, written, or else
its depth among the lists it is in (a list in a `<part>`, a division drawn as a list item, starting
at depth 2): `1.`, then `a.` in a list inside an item, then `i.`, `A.`, `I.`, and around
again. An item's number is its place among the items drawn: a hidden `<li>` takes none, and the
items after it are numbered as if it weren't there (INHERITANCE-1.12). The `<li>`s a `<repeat>` or
another composite makes in the list are its own items, numbered among the others, with no commas
between them (LISTS-1.1).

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

```yaml case
name: nested ordered lists change their numbers by level
doenetML: <ol><li name="a">a<ol><li name="b">b<ol><li name="c">c<ol><li name="d">d</li></ol></li></ol></li></ol></li></ol>
expect:
    shows: a b c d
    renders:
        a: { marker: "1." }
        b: { marker: a. }
        c: { marker: i. }
        d: { marker: A. }
expectedFailures:
    cells:
        ref: "#4126"
        reason: "every level is numbered 1."
        fails:
            - "after the load: renders b: marker"
            - "after the load: renders c: marker"
            - "after the load: renders d: marker"
```

```yaml case
name: a decorated marker is read by its first character, and level sets the style, around again after five
doenetML: |
    <ol marker="a)"><li>x</li><li name="d">y</li></ol>
    <ol level="2"><li name="l2">x</li></ol>
    <ol level="6"><li name="l6">x</li></ol>
expect:
    shows: x y x x
    renders:
        d: { marker: b. }
        l2: { marker: a. }
        l6: { marker: "1." }
expectedFailures:
    cells:
        ref: "#4123"
        reason: "marker is ignored, and level is refused with an error: every list is numbered 1."
        fails:
            - "after the load: shows"
            - "after the load: renders d: marker"
            - "after the load: renders l2: marker"
            - 'after the load: unexpected error cells-unsupported-attribute at "<ol level=\"2\"><li name=\"l2\">x</li></ol>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<ol level=\"6\"><li name=\"l6\">x</li></ol>"'
```

```yaml case
name: a list in a part starts at the second level, and a bulleted list in a numbered one counts its depth
doenetML: |
    <problem><part><ol><li name="p">x</li></ol></part></problem>
    <ol><li>a<ul><li name="u">b</li></ul></li></ol>
expect:
    shows: x a b
    renders:
        p: { marker: a. }
        u: { marker: "◦" }
expectedFailures:
    cells:
        ref: "#4126"
        reason: "every list is marked as at the first level"
        fails:
            - "after the load: renders p: marker"
            - "after the load: renders u: marker"
```

```yaml case
name: a hidden item takes no number
doenetML: <ol><li>a</li><li hide>b</li><li name="c">c</li></ol>
expect:
    shows: a c
    renders:
        c: { marker: "2." }
expectedFailures:
    cells:
        ref: "#4126"
        reason: "the hidden item keeps its place: c is 3."
        fails:
            - "after the load: renders c: marker"
```

```yaml case
name: the items a repeat makes are the list's own items
doenetML: <ol><li name="a">first</li><repeatForSequence name="r" length="2" valueName="v"><li name="i">$v</li></repeatForSequence></ol>
expect:
    shows: first 1 2
    renders:
        a: { marker: "1." }
        r[1].i: { marker: "2." }
        r[2].i: { marker: "3." }
expectedFailures:
    cells:
        ref: "#4126"
        reason: "commas between the repeat's items, each marked •"
        fails:
            - "after the load: shows"
            - "after the load: renders r[1].i: marker"
            - "after the load: renders r[2].i: marker"
```

## Content

### ol.content: an ordered list holds list items

**Statement.** An `<ol>` holds `<li>`s, written or made by a composite (LISTS-1.1). Anything else
written directly in it is a misplaced child,
with a warning at the list; one that means something on its own, such as a `<p>`, is still drawn
where it is written (DIAGNOSTICS-2.1). An `<ol>` may be written in a
`<p>`, and is drawn there.

```yaml case
name: a paragraph written directly in a list is drawn, with a warning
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
