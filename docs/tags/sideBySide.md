# `<sideBySide>`

What a `<sideBySide>` does: it draws its children side by side, as panels, each with a width and
margins, as percentages of the width, and a vertical alignment. This is a tag spec
([README](README.md)): each statement has an id from what it says, `sideBySide.widths`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, the panels' content
in order. How the panels are laid out is read with `renders` (`docs/tags/README.md`): `widths`,
`margins` (each a list of percentages), `valigns` and `gapWidth`, the space left between the panels.

## Panels

### sideBySide.widths: the panels share the width equally, unless widths, margins and vAligns say otherwise

**Statement.** A `<sideBySide>` draws each child as a panel. With no attributes, the panels share
the width equally, with no margins, aligned at the top. `widths` gives each panel's width, as a
percentage, and `margins` one or two percentages, the margin before and after each panel (one value
for both), the same for every panel. What is left of the width goes, in this order: to the panels
with no width, shared equally; else, when no margins are written, to the margins; else to the gap
between the panels (`gapWidth`), or with one panel to its trailing margin. When the widths and the
margins add up to more than the width, a panel with no width gets none, and the rest are scaled
down to fit. `vAlign` (or `vAligns`, one per panel) aligns the panels: `top`, `middle` or `bottom`;
a panel `vAligns` leaves out is at the top.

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
name: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels
doenetML: <sideBySide name="s" widths="60% 80%" margins="5% 5%" vAlign="middle"><p>l</p><p>r</p></sideBySide>
expect:
    shows: l r
    renders:
        s: { widths: [37.5, 50], margins: [3.125, 3.125], valigns: [middle, middle] }
```

```yaml case
name: what widths and margins leave over is the gap, and vAligns aligns each panel
doenetML: <sideBySide name="s" widths="30% 30%" margins="5% 5%" vAligns="top bottom"><p>l</p><p>r</p></sideBySide>
expect:
    shows: l r
    renders:
        s: { widths: [30, 30], margins: [5, 5], valigns: [top, bottom], gapWidth: 20 }
```

```yaml case
name: panels with no width share what is left
doenetML: <sideBySide name="s" widths="30%"><p>a</p><p>b</p><p>c</p></sideBySide>
expect:
    shows: a b c
    renders:
        s: { widths: [30, 35, 35], margins: [0, 0] }
```

```yaml case
name: with one panel, what is left is its trailing margin
doenetML: <sideBySide name="s" widths="40%" margins="5%"><p>a</p></sideBySide>
expect:
    shows: a
    renders:
        s: { widths: [40], margins: [5, 55], gapWidth: 0 }
```

```yaml case
name: past the width, a panel with no width gets none, and a short vAligns leaves the rest at the top
doenetML: <sideBySide name="s" widths="50% 50%" vAligns="middle"><p>a</p><p>b</p><p>c</p></sideBySide>
expect:
    shows: a b c
    renders:
        s: { widths: [50, 50, 0], margins: [0, 0], valigns: [middle, top, top] }
```
