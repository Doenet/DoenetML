# `<sideBySide>`

What a `<sideBySide>` does: it draws its children, block components, side by side, as panels, each with a width and
margins, as percentages of the width, and a vertical alignment. This is a tag spec
([README](README.md)): each statement has an id from what it says, `sideBySide.widths`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, the panels' content
in order. How the panels are laid out is read with `renders` (`docs/tags/README.md`): `widths`,
`margins` (each a list of percentages), `valigns` and `gapWidth`, the space left between the panels.

## Panels

### sideBySide.panels: a side by side holds blocks, each a panel; anything else is a warning, and is still drawn

**Statement.** A `<sideBySide>` holds block components, such as a `<p>`, a `<problem>`, a
`<module>`, an `<image>` or a `<feedback>`, each a panel of its own; a `<group>` or a `<repeat>`
of them gives a panel for each. Anything else in it, such as an `<answer>`, an input, a `<math>`, a
`<text>`, an `<me>` or an `<md>`, a `<slider>` or loose text, is a warning at the `<sideBySide>`
(DIAGNOSTICS-2.1), and is still drawn, since it means something on its own; an input there still
works.

```yaml case
name: blocks, and a group or repeat of them, are each a panel, with no warning
doenetML: |
    <sideBySide name="s"><p>one</p><problem><p>two</p></problem><image source="http://example.com/a.png"><shortDescription>a</shortDescription></image><feedback condition="true"><p>three</p></feedback></sideBySide>
    <sideBySide name="t"><module><p>four</p></module><group><p>five</p><p>six</p></group><repeat for="7 8" valueName="v"><p>$v</p></repeat></sideBySide>
expect:
    shows: "onetwothree fourfivesix78"
    renders:
        s: { widths: [25, 25, 25, 25] }
        t: { widths: [20, 20, 20, 20, 20] }
```

```yaml case
name: an answer, an input, a math, a text, typeset math, a slider or loose text is a warning at the side by side, and is still drawn
doenetML: |
    <sideBySide name="s1"><p>a</p><answer name="an">x</answer></sideBySide>
    <sideBySide name="s2"><p>b</p><mathInput name="mi"/></sideBySide>
    <sideBySide name="s3"><p>c</p><math>x+1</math></sideBySide>
    <sideBySide name="s4"><p>d</p><text>hi</text></sideBySide>
    <sideBySide name="s5"><p>e</p><me>y^2</me></sideBySide>
    <sideBySide name="s6"><p>f</p><md><mrow>z</mrow></md></sideBySide>
    <sideBySide name="s7"><p>g</p><slider name="sl"/></sideBySide>
    <sideBySide name="s8"><p>h</p>loose words</sideBySide>
expect:
    shows: "a[answer] b[] cx + 1 dhi ey^2 f\\notag z g hloose words"
    diagnostics:
        - { level: warning, marks: '<sideBySide name="s1"><p>a</p><answer name="an">x</answer></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s2"><p>b</p><mathInput name="mi"/></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s3"><p>c</p><math>x+1</math></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s4"><p>d</p><text>hi</text></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s5"><p>e</p><me>y^2</me></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s6"><p>f</p><md><mrow>z</mrow></md></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s7"><p>g</p><slider name="sl"/></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s8"><p>h</p>loose words</sideBySide>', code: doenet-w0107 }
expectedFailures:
    cells:
        ref: "#4359"
        reason: "no warning for a child a side by side doesn't take"
        fails:
            - 'no warning at "<sideBySide name=\"s1\">'
            - 'no warning at "<sideBySide name=\"s2\">'
            - 'no warning at "<sideBySide name=\"s3\">'
            - 'no warning at "<sideBySide name=\"s4\">'
            - 'no warning at "<sideBySide name=\"s5\">'
            - 'no warning at "<sideBySide name=\"s6\">'
            - 'no warning at "<sideBySide name=\"s7\">'
            - 'no warning at "<sideBySide name=\"s8\">'
```

```yaml case
name: a choice input in a side by side is a warning, and still works for an award that reads it
doenetML: |
    <problem>
      <sideBySide name="sc"><choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>
      <answer name="a"><award><when>$ci.selectedValue = 4</when></award></answer>
      <p name="p">$a.creditAchieved</p>
    </problem>
expect:
    showsOf: [{ name: p, shows: "0" }]
    diagnostics:
        - { level: warning, marks: '<sideBySide name="sc"><choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>', code: doenet-w0107 }
steps:
    - do: choose
      name: ci
      text: "4"
      expect: { diagnostics: [{ level: warning, marks: '<sideBySide name="sc"><choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>', code: doenet-w0107 }] }
    - do: submit
      name: a
      expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: [{ level: warning, marks: '<sideBySide name="sc"><choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>', code: doenet-w0107 }] }
    - do: choose
      name: ci
      text: "3"
      expect: { diagnostics: [{ level: warning, marks: '<sideBySide name="sc"><choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>', code: doenet-w0107 }] }
    - do: submit
      name: a
      expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: [{ level: warning, marks: '<sideBySide name="sc"><choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>', code: doenet-w0107 }] }
expectedFailures:
    cells:
        ref: "#4359"
        reason: "no warning for a child a side by side doesn't take"
        fails:
            - 'no warning at "<sideBySide name=\"sc\">'
```

### sideBySide.widths: the panels share the width equally, unless widths, margins and vAligns say otherwise

**Statement.** A `<sideBySide>` draws each block it holds as a panel (`sideBySide.panels`). With no attributes, the panels share
the width equally, with no margins, aligned at the top. `widths` gives each panel's width, as a
percentage, and `margins` one or two percentages, the margin before and after each panel (one value
for both), the same for every panel. What is left of the width goes, in this order: to the panels
with no width, shared equally; else, when no margins are written, to the margins; else to the gap
between the panels (`gapWidth`), or with one panel to its trailing margin. When the widths and the
margins add up to the width or more, a panel with no width gets none, and the rest are scaled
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
doenetML: <sideBySide name="s" widths="75% 50%" vAligns="middle"><p>a</p><p>b</p><p>c</p></sideBySide>
expect:
    shows: a b c
    renders:
        s: { widths: [60, 40, 0], margins: [0, 0], valigns: [middle, top, top] }
```
