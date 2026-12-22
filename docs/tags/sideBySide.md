# `<sideBySide>`

What a `<sideBySide>` does: it draws its children side by side, as panels, each with a width and
margins, as percentages of the width, and a vertical alignment. This is a tag spec
([README](README.md)): each statement has an id from what it says, `sideBySide.widths`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, the panels' content
in order. How the panels are laid out is read with `renders` (`docs/tags/README.md`): `widths`,
`margins` (each a list of percentages), `valigns` and `gapWidth`.

## Panels

### sideBySide.widths: the panels share the width equally, unless widths, margins and valigns say otherwise

**Statement.** A `<sideBySide>` draws each child as a panel. With no attributes, the panels share
the width equally, with no margins, aligned at the top. `widths` gives each panel's width and
`margins` the margin on each side of every panel, as percentages; what `widths` leaves over is
split into the margins. When the widths and the margins add up to more than the width, they are
scaled down to fit. `valign` (or `valigns`, one per panel) aligns the panels: `top`, `middle` or
`bottom`.

```yaml case
name: two panels share the width equally, with no margins, at the top
doenetML: <sideBySide name="s"><p>left</p><p>right</p></sideBySide>
expect:
    shows: left right
    renders:
        s: { widths: [50, 50], margins: [0, 0], valigns: [top, top], gapWidth: 0 }
```

```yaml case
name: what widths leave over is split into the margins
doenetML: <sideBySide name="s" widths="30% 50%"><p>l</p><p>r</p></sideBySide>
expect:
    shows: l r
    renders:
        s: { widths: [30, 50], margins: [5, 5] }
```

```yaml case
name: widths and margins that add up to more than the width are scaled down, and valign aligns the panels
doenetML: <sideBySide name="s" widths="30% 70%" margins="5% 5%" vAlign="middle"><p>l</p><p>r</p></sideBySide>
expect:
    shows: l r
    renders:
        s: { widths: [25, 58.333333333333336], margins: [4.166666666666667, 4.166666666666667], valigns: [middle, middle] }
```
