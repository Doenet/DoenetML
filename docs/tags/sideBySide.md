# `<sideBySide>`

What a `<sideBySide>` does: it draws the block components it holds side by side, as panels, each
with a width and margins, as percentages of the width, and a vertical alignment. This is a tag spec
([README](README.md)): each statement has an id from what it says, `sideBySide.widths`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, the panels' content
in order. How the panels are laid out is read with `renders` (`docs/tags/README.md`): `widths`,
`margins` (each a list of percentages), `valigns` and `gapWidth`, the space left between the panels.

## Panels

### sideBySide.panels: a side by side holds blocks, each a panel; anything else is a warning that says to put it in a stack, and is drawn in a panel of its own

**Statement.** A `<sideBySide>` holds block components, such as a `<p>`, a `<problem>`, a
`<module>`, an `<image>`, a `<feedback>` or a `<slider>` (`slider.placement`), each a panel of its
own; a `<group>` or a `<repeat>` of them gives a panel for each, since what it makes is in its place
(PLACEMENT-1.1, PLACEMENT-1.2). A `<stack>` is one panel, and holds anything (`stack.content`), so
an `<answer>`, an input, a `<math>` or loose text goes in a `<stack>` to be put in a panel.
Anything else written directly in a `<sideBySide>`, such as an `<answer>`, an input, a `<math>`, a
`<text>`, a displayed equation (`<me>`, `<men>`, `<md>`, `<mdn>`) or loose text, is a warning at the
`<sideBySide>` (DIAGNOSTICS-2.1) that says to put it in a `<stack>`. Until the author does, it is
drawn in a panel of its own, as it would be in a `<stack>`, since it means something on its own;
an input there still works.

**Examples.**
| Written | Result |
|---|---|
| `<sideBySide><p>a</p><answer>x</answer></sideBySide>` | shows `a [answer]`, two panels; a warning at the `<sideBySide>` that says to put the `<answer>` in a `<stack>` |
| `<sideBySide><p>a</p><stack><answer>x</answer></stack></sideBySide>` | shows `a [answer]`, two panels, no warning |

```yaml case
name: blocks, and a group or repeat of them, are each a panel, with no warning
doenetML: |
    <sideBySide name="s"><p>one</p><problem><p>two</p></problem><image source="http://example.com/a.png"><shortDescription>a</shortDescription></image><feedback condition="true"><p>three</p></feedback></sideBySide>
    <sideBySide name="t"><module><p>four</p></module><group><p>five</p><p>six</p></group><repeat for="7 8" valueName="v"><p>$v</p></repeat></sideBySide>
    <sideBySide name="u"><p>nine</p><slider name="sl"/></sideBySide>
expect:
    shows: "onetwothree fourfivesix78 nine"
    renders:
        s: { widths: [25, 25, 25, 25] }
        t: { widths: [20, 20, 20, 20, 20] }
        u: { widths: [50, 50] }
expectedFailures:
    js:
        ref: "#4384"
        reason: "a slider in a side by side is a warning and gets no panel"
        fails:
            - "after the load: renders u: widths"
            - 'unexpected warning doenet-w0107 at "<sideBySide name=\"u\">'
```

```yaml case
name: an answer, an input, a math, a text, a displayed equation or loose text is a warning at the side by side, and is still drawn
doenetML: |
    <sideBySide name="s1"><p>a</p><answer name="an">x</answer></sideBySide>
    <sideBySide name="s2"><p>b</p><mathInput name="mi"/></sideBySide>
    <sideBySide name="s3"><p>c</p><math>x+1</math></sideBySide>
    <sideBySide name="s4"><p>d</p><text>hi</text></sideBySide>
    <sideBySide name="s5"><p>e</p>loose words</sideBySide>
    <sideBySide name="s6"><p>f</p><me>y</me></sideBySide>
    <sideBySide name="s7"><p>g</p><men>z</men></sideBySide>
    <sideBySide name="s8"><p>h</p><md><mrow>u</mrow></md></sideBySide>
    <sideBySide name="s9"><p>i</p><mdn><mrow>w</mrow></mdn></sideBySide>
expect:
    shows: "a[answer] b[] cx + 1 dhi eloose words fy gz h\\notag u i\\tag{2}w"
    diagnostics:
        - { level: warning, marks: '<sideBySide name="s1"><p>a</p><answer name="an">x</answer></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s2"><p>b</p><mathInput name="mi"/></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s3"><p>c</p><math>x+1</math></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s4"><p>d</p><text>hi</text></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s5"><p>e</p>loose words</sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s6"><p>f</p><me>y</me></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s7"><p>g</p><men>z</men></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s8"><p>h</p><md><mrow>u</mrow></md></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="s9"><p>i</p><mdn><mrow>w</mrow></mdn></sideBySide>', code: doenet-w0107 }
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
            - 'no warning at "<sideBySide name=\"s9\">'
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

```yaml case
name: an answer, a math or loose text in a stack beside a block makes two panels, with no warning
doenetML: |
    <sideBySide name="s"><p>a</p><stack><answer name="an">x</answer><math>y+1</math> loose words</stack></sideBySide>
expect:
    shows: "a[answer]y + 1 loose words"
    renders:
        s: { widths: [50, 50] }
```

```yaml case
name: until it is put in a stack, what isn't a block is drawn in a panel of its own
doenetML: |
    <sideBySide name="u1"><p>a</p><answer name="an">x</answer><p>b</p><p>c</p></sideBySide>
    <sideBySide name="u2"><p>d</p>loose words<p>e</p><p>f</p></sideBySide>
    <sideBySide name="u3"><p>g</p><math>x+1</math><text>hi</text><p>h</p></sideBySide>
expect:
    shows: "a[answer]bc dloose wordsef gx + 1hih"
    renders:
        u1: { widths: [25, 25, 25, 25] }
        u2: { widths: [25, 25, 25, 25] }
        u3: { widths: [25, 25, 25, 25] }
    diagnostics:
        - { level: warning, marks: '<sideBySide name="u1"><p>a</p><answer name="an">x</answer><p>b</p><p>c</p></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="u2"><p>d</p>loose words<p>e</p><p>f</p></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: '<sideBySide name="u3"><p>g</p><math>x+1</math><text>hi</text><p>h</p></sideBySide>', code: doenet-w0107 }
expectedFailures:
    js:
        ref: "#4384"
        reason: "only blocks get a panel"
        fails:
            - "after the load: renders u1: widths"
            - "after the load: renders u2: widths"
            - "after the load: renders u3: widths"
    cells:
        ref: "#4359"
        reason: "no warning for a child a side by side doesn't take, and loose text gets no panel"
        fails:
            - "after the load: renders u2: widths"
            - 'no warning at "<sideBySide name=\"u1\">'
            - 'no warning at "<sideBySide name=\"u2\">'
            - 'no warning at "<sideBySide name=\"u3\">'
```

### sideBySide.widths: the panels share the width equally, unless widths, margins and vAligns say otherwise

**Statement.** A `<sideBySide>` draws each block it holds as a panel (`sideBySide.panels`). With no
attributes, the panels share the width equally, with no margins, aligned at the top. `widths` gives each panel's width, as a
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
