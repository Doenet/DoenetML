# `<ul>`

What a `<ul>` does: it draws its `<li>`s as a bulleted list, each item marked by a bullet in the
style its `marker` asks for. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `ul.marker`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What a `<ul>` shares with an `<ol>` (what it may hold, a misplaced child's warning: `ol.content`;
a hidden item, and the items a composite makes: `ol.marker`) is stated in the `<ol>` spec
([ol.md](ol.md)) and holds here too. A result reads as the principle cases do: `shows`
is what the document shows, an item's content without its bullet. What bullet an item is drawn
with is read with `renders` (`marker`): `•` (a disc), `◦` (a circle), `▪` (a square).

## Markers

### ul.marker: a bulleted list marks each item with a bullet, in the style `marker` asks for

**Statement.** Each item of a `<ul>` is drawn with a bullet: a disc, `•`, unless `marker` asks for
a `circle`, `◦`, or a `square`, `▪`. Without `marker`, a list's bullet follows its depth among the
lists it is in: a disc, then a circle in a list inside an item, then a square, and around again.

```yaml case
name: a bulleted list marks its items with a disc
doenetML: <ul><li name="a">x</li><li name="b">y</li></ul>
expect:
    shows: x y
    renders:
        a: { marker: "•" }
        b: { marker: "•" }
```

```yaml case
name: marker sets the bullet
doenetML: <ul marker="circle"><li name="c">x</li></ul><ul marker="square"><li name="s">y</li></ul>
expect:
    shows: x y
    renders:
        c: { marker: "◦" }
        s: { marker: "▪" }
expectedFailures:
    cells:
        ref: "#4123"
        reason: "marker is ignored: every item is a disc"
        fails:
            - "after the load: renders c: marker"
            - "after the load: renders s: marker"
```

```yaml case
name: nested bulleted lists change their bullets by level
doenetML: <ul><li name="a">a<ul><li name="b">b<ul><li name="c">c<ul><li name="d">d</li></ul></li></ul></li></ul></li></ul>
expect:
    shows: a b c d
    renders:
        a: { marker: "•" }
        b: { marker: "◦" }
        c: { marker: "▪" }
        d: { marker: "•" }
expectedFailures:
    cells:
        ref: "#4126"
        reason: "every level is a disc"
        fails:
            - "after the load: renders b: marker"
            - "after the load: renders c: marker"
```

```yaml case
name: a marker is read without case, and one a bulleted list doesn't take is an error, and the list keeps its bullet
principle: [ul.marker, ATTRIBUTES-1.1]
doenetML: <ul marker="SQUARE"><li name="s">a</li></ul><ul marker="lower-greek"><li name="g">b</li></ul>
expect:
    shows: a b ⟦⟧
    renders:
        s: { marker: "▪" }
        g: { marker: "•" }
    diagnostics:
        - { level: error, marks: marker="lower-greek" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "info i0051 at the whole tag, no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "marker=\"lower-greek\""'
            - "after the load: unexpected info doenet-i0051"
    cells:
        ref: "#4123"
        reason: "marker is ignored, with no diagnostic: every item is a disc"
        fails:
            - "after the load: shows"
            - "after the load: renders s: marker"
            - 'after the load: no error at "marker=\"lower-greek\""'
```
