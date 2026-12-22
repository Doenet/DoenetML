# `<ul>`

What a `<ul>` does: it draws its `<li>`s as a bulleted list, each item marked by a bullet in the
style its `marker` asks for. This is a tag spec ([README](README.md)): each statement has an id from what it says, `ul.marker`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What a `<ul>` shares with an `<ol>` (what it may hold, a misplaced child's warning) is stated in the
`<ol>` spec ([ol.md](ol.md)) and holds here too. A result reads as the principle cases do: `shows`
is what the document shows, an item's content without its bullet. What bullet an item is drawn
with is read with `renders` (`marker`): `•` (a disc), `◦` (a circle), `▪` (a square).

## Markers

### ul.marker: a bulleted list marks each item with a bullet, in the style `marker` asks for

**Statement.** Each item of a `<ul>` is drawn with a bullet: a disc, `•`, unless `marker` asks for
a `circle`, `◦`, or a `square`, `▪`.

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
