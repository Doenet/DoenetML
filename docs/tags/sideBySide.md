# `<sideBySide>`

What a `<sideBySide>` does: it draws what it holds side by side, as panels, each with a width and
margins, as percentages of the width, and a vertical alignment. This is a tag spec
([README](README.md)): each statement has an id from what it says, `sideBySide.widths`, and under it
the cases that check it, run on the JavaScript core and the cells core.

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
`<text>`, a displayed equation (`<me>`, `<men>`, `<md>`, `<mdn>`) or loose text, is a
warning at it, or at the `<sideBySide>` for loose text (DIAGNOSTICS-2.1), that says to put it in a
`<stack>`. Until the author does, it is
drawn in a panel of its own, as it would be in a `<stack>`, since it means something on its own;
an input there still works.

A component that is never drawn, such as a `<setup>`, a `<moduleAttributes>` or a `<styleDefinition>`,
is no panel and takes no width, written directly or in a `<group>`, a `<module>` or a `<repeat>`. A
`<setup>` there has no diagnostic. A `<styleDefinition>` there changes nothing, with a warning at it
(styleDefinition.scope). Nor is there a panel for what puts nothing in its place now, such as an empty
`<group>` or a `<conditionalContent>` that shows nothing (PLACEMENT-1.1). A panel that is hidden is
still one, and keeps its place and its width: only its content isn't drawn (INHERITANCE-1.12). So does a
`<feedback>` whose condition is false. `widths` and `vAligns`, read as properties, have one entry for
each panel.

**Examples.**
| Written | Result |
|---|---|
| `<sideBySide><p>a</p><answer>x</answer></sideBySide>` | shows `a [answer]`, two panels; a warning at the `<answer>` that says to put it in a `<stack>` |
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
name: a setup and a moduleAttributes, in a group, a module, a repeat or an sbsGroup, or directly, are no panels
doenetML: |
    <sideBySide name="a"><group><setup><number>1</number></setup><graph/></group><group><setup><number>1</number></setup><graph/></group></sideBySide>
    <sideBySide name="b"><module><moduleAttributes><number name="k">1</number></moduleAttributes><graph/></module><module><moduleAttributes><number name="k">1</number></moduleAttributes><graph/></module></sideBySide>
    <sideBySide name="c"><module><moduleAttributes><number name="k">1</number></moduleAttributes><setup><number>1</number></setup><graph/></module><module><moduleAttributes><number name="k">1</number></moduleAttributes><setup><number>1</number></setup><graph/></module></sideBySide>
    <sbsGroup><sideBySide name="d"><module><moduleAttributes><number name="k">1</number></moduleAttributes><setup><number>1</number></setup><graph/></module><module><moduleAttributes><number name="k">1</number></moduleAttributes><setup><number>1</number></setup><graph/></module></sideBySide></sbsGroup>
    <sideBySide name="e"><repeat for="1 2" valueName="v"><setup><number>1</number></setup><graph/></repeat></sideBySide>
    <sideBySide name="f"><setup><number>1</number></setup><graph/><graph/></sideBySide>
    <sideBySide name="g"><group><graph/></group><group><graph/></group></sideBySide>
    <sideBySide name="h" widths="30% 70%" vAligns="top bottom"><setup><number>1</number></setup><graph/><graph/></sideBySide>
expect:
    renders:
        a: { widths: [50, 50], valigns: [top, top] }
        b: { widths: [50, 50], valigns: [top, top] }
        c: { widths: [50, 50], valigns: [top, top] }
        d: { widths: [50, 50], valigns: [top, top] }
        e: { widths: [50, 50], valigns: [top, top] }
        f: { widths: [50, 50], valigns: [top, top] }
        g: { widths: [50, 50], valigns: [top, top] }
        h: { widths: [30, 70], valigns: [top, bottom] }
expectedFailures:
    cells:
        ref: "#5540"
        reason: "each one counts as a panel"
        fails:
            - "after the load: renders a: widths"
            - "after the load: renders a: valigns"
            - "after the load: renders b: widths"
            - "after the load: renders b: valigns"
            - "after the load: renders c: widths"
            - "after the load: renders c: valigns"
            - "after the load: renders d: widths"
            - "after the load: renders d: valigns"
            - "after the load: renders e: widths"
            - "after the load: renders e: valigns"
            - "after the load: renders f: widths"
            - "after the load: renders f: valigns"
            - "after the load: renders h: widths"
            - "after the load: renders h: valigns"
```

```yaml case
name: the widths and vAligns properties have an entry for each panel, and none for what is never drawn
principle: PROPERTIES-1.1
doenetML: |
    <sideBySide name="a"><setup><number>1</number></setup><p>one</p><p>two</p></sideBySide>
    <sideBySide name="b"><group><p>three</p></group><p>four</p></sideBySide>
    <sideBySide name="c"><module><moduleAttributes><number name="k">1</number></moduleAttributes><setup><number>1</number></setup><p>five</p></module><p>six</p></sideBySide>
    <sideBySide name="d"><repeat for="1 2" valueName="v"><setup><number>1</number></setup><p>$v</p></repeat></sideBySide>
    <p name="p">$a.widths | $a.vAligns</p><p name="q">$b.widths | $b.vAligns</p><p name="r">$c.widths | $c.vAligns</p><p name="t">$d.widths | $d.vAligns</p>
expect:
    showsOf:
        - { name: p, shows: "50, 50 | top, top" }
        - { name: q, shows: "50, 50 | top, top" }
        - { name: r, shows: "50, 50 | top, top" }
        - { name: t, shows: "50, 50 | top, top" }
expectedFailures:
    cells:
        ref: "#5540, #5553"
        reason: "a setup counts as a panel, and the properties show nothing where a group, a module or a repeat gives one"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
            - "after the load: t shows"
```

```yaml case
name: a styleDefinition is no panel, and changes nothing there, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <sideBySide name="a"><styleDefinition styleNumber="2" markerColor="green"/><graph><point name="P" styleNumber="2">(1,2)</point></graph><p>two</p></sideBySide>
expect:
    renders: { a: { widths: [50, 50] }, P: { style: { markerColor: "#D4042D" } } }
    diagnostics: [{ level: warning, marks: '<styleDefinition styleNumber="2" markerColor="green"/>' }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the side by side"
        fails:
            - 'after the load: no warning at "<styleDefinition styleNumber=\"2\" markerColor=\"green\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"a\"><styleDefinition styleNumber=\"2\" markerColor=\"green\"/><graph><point name=\"P\" styleNumber=\"2\">(1,2)</point></graph><p>two</p></sideBySide>"'
    cells:
        ref: "#5540, #5232"
        reason: "it counts as a panel, and the warning is at the side by side"
        fails:
            - "after the load: renders a: widths"
            - 'after the load: no warning at "<styleDefinition styleNumber=\"2\" markerColor=\"green\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"a\"><styleDefinition styleNumber=\"2\" markerColor=\"green\"/><graph><point name=\"P\" styleNumber=\"2\">(1,2)</point></graph><p>two</p></sideBySide>"'
```

```yaml case
name: an empty group and a conditional that shows nothing are no panels, and one that shows something is
principle: PLACEMENT-1.1
doenetML: |
    <booleanInput name="b"/>
    <sideBySide name="s"><p>one</p><group></group><p>two</p></sideBySide>
    <sideBySide name="t"><p>three</p><conditionalContent condition="$b"><p>four</p></conditionalContent><p>five</p></sideBySide>
    <sideBySide name="u"><p>six</p><conditionalContent><case condition="$b"><p>seven</p></case><else><p>eight</p></else></conditionalContent></sideBySide>
expect: { renders: { s: { widths: [50, 50] }, t: { widths: [50, 50] }, u: { widths: [50, 50] } } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { t: { widths: [33.333333333333336, 33.333333333333336, 33.333333333333336] }, u: { widths: [50, 50] } } } }
expectedFailures:
    cells:
        ref: "#5554"
        reason: "the cases that aren't shown count as panels"
        fails:
            - "after the load: renders t: widths"
            - "after the load: renders u: widths"
            - "after step 1 (setBoolean): renders u: widths"
```

```yaml case
name: a feedback whose condition is false keeps its panel and its width
doenetML: |
    <booleanInput name="b"/>
    <sideBySide name="s"><p>one</p><feedback condition="false"><p>two</p></feedback></sideBySide>
    <sideBySide name="t" widths="30% 20% 50%"><p>three</p><feedback condition="$b"><p>four</p></feedback><p>five</p></sideBySide>
expect:
    shows: "[false] one three five"
    renders: { s: { widths: [50, 50] }, t: { widths: [30, 20, 50] } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] one three four five", renders: { t: { widths: [30, 20, 50] } } } }
```

```yaml case
name: a hidden panel keeps its place and its width
principle: INHERITANCE-1.12
doenetML: |
    <booleanInput name="b"/>
    <sideBySide name="s" widths="20% 30% 50%"><p>one</p><p hide>two</p><p>three</p></sideBySide>
    <sideBySide name="t"><p>four</p><p hide="$b">five</p></sideBySide>
    <p name="p">$s.widths</p>
expect:
    shows: "[false] one three four five 20, 30, 50"
    renders: { s: { widths: [20, 30, 50] }, t: { widths: [50, 50] } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { t: { widths: [50, 50] } } } }
```

```yaml case
name: an answer, an input, a math, a text, a displayed equation is a warning at it, and loose text one at the side by side, and each is still drawn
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
        - { level: warning, marks: '<answer name="an">x</answer>' }
        - { level: warning, marks: '<mathInput name="mi"/>' }
        - { level: warning, marks: <math>x+1</math> }
        - { level: warning, marks: <text>hi</text> }
        - { level: warning, marks: '<sideBySide name="s5"><p>e</p>loose words</sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: <me>y</me> }
        - { level: warning, marks: <men>z</men> }
        - { level: warning, marks: <md><mrow>u</mrow></md> }
        - { level: warning, marks: <mdn><mrow>w</mrow></mdn> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<answer name=\"an\">x</answer>"'
            - 'after the load: no warning at "<mathInput name=\"mi\"/>"'
            - 'after the load: no warning at "<math>x+1</math>"'
            - 'after the load: no warning at "<text>hi</text>"'
            - 'after the load: no warning at "<me>y</me>"'
            - 'after the load: no warning at "<men>z</men>"'
            - 'after the load: no warning at "<md><mrow>u</mrow></md>"'
            - 'after the load: no warning at "<mdn><mrow>w</mrow></mdn>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s1\"><p>a</p><answer name=\"an\">x</answer></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s2\"><p>b</p><mathInput name=\"mi\"/></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s3\"><p>c</p><math>x+1</math></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s4\"><p>d</p><text>hi</text></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s6\"><p>f</p><me>y</me></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s7\"><p>g</p><men>z</men></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s8\"><p>h</p><md><mrow>u</mrow></md></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"s9\"><p>i</p><mdn><mrow>w</mrow></mdn></sideBySide>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<answer name=\"an\">x</answer>"'
            - 'after the load: no warning at "<mathInput name=\"mi\"/>"'
            - 'after the load: no warning at "<math>x+1</math>"'
            - 'after the load: no warning at "<text>hi</text>"'
            - 'after the load: no warning at "<me>y</me>"'
            - 'after the load: no warning at "<men>z</men>"'
            - 'after the load: no warning at "<md><mrow>u</mrow></md>"'
            - 'after the load: no warning at "<mdn><mrow>w</mrow></mdn>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s1\"><p>a</p><answer name=\"an\">x</answer></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s2\"><p>b</p><mathInput name=\"mi\"/></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s3\"><p>c</p><math>x+1</math></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s4\"><p>d</p><text>hi</text></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s6\"><p>f</p><me>y</me></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s7\"><p>g</p><men>z</men></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s8\"><p>h</p><md><mrow>u</mrow></md></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"s9\"><p>i</p><mdn><mrow>w</mrow></mdn></sideBySide>"'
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
        - { level: warning, marks: '<choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput>' }
steps:
    - do: choose
      name: ci
      text: "4"
      expect: { diagnostics: [{ level: warning, marks: '<choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput>' }] }
    - do: submit
      name: a
      expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: [{ level: warning, marks: '<choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput>' }] }
    - do: choose
      name: ci
      text: "3"
      expect: { diagnostics: [{ level: warning, marks: '<choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput>' }] }
    - do: submit
      name: a
      expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: [{ level: warning, marks: '<choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput>' }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'no warning at "<choiceInput name=\"ci\"><choice>3</choice><choice>4</choice></choiceInput>"'
            - 'unexpected warning doenet-w0107 at "<sideBySide name=\"sc\"><choiceInput name=\"ci\"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'no warning at "<choiceInput name=\"ci\"><choice>3</choice><choice>4</choice></choiceInput>"'
            - 'unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"sc\"><choiceInput name=\"ci\"><choice>3</choice><choice>4</choice></choiceInput></sideBySide>"'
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
        - { level: warning, marks: '<answer name="an">x</answer>' }
        - { level: warning, marks: '<sideBySide name="u2"><p>d</p>loose words<p>e</p><p>f</p></sideBySide>', code: doenet-w0107 }
        - { level: warning, marks: <math>x+1</math> }
        - { level: warning, marks: <text>hi</text> }
expectedFailures:
    js:
        ref: "#4384, #5232"
        reason: "only blocks get a panel, and the warning is at the side by side"
        fails:
            - "after the load: renders u1: widths"
            - "after the load: renders u2: widths"
            - "after the load: renders u3: widths"
            - 'after the load: no warning at "<answer name=\"an\">x</answer>"'
            - 'after the load: no warning at "<math>x+1</math>"'
            - 'after the load: no warning at "<text>hi</text>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"u1\"><p>a</p><answer name=\"an\">x</answer><p>b</p><p>c</p></sideBySide>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sideBySide name=\"u3\"><p>g</p><math>x+1</math><text>hi</text><p>h</p></sideBySide>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<answer name=\"an\">x</answer>"'
            - 'after the load: no warning at "<math>x+1</math>"'
            - 'after the load: no warning at "<text>hi</text>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"u1\"><p>a</p><answer name=\"an\">x</answer><p>b</p><p>c</p></sideBySide>"'
            - 'after the load: unexpected warning cells-side-by-side-not-a-block at "<sideBySide name=\"u3\"><p>g</p><math>x+1</math><text>hi</text><p>h</p></sideBySide>"'
```

### sideBySide.widths: the panels share the width equally, unless widths, margins and vAligns say otherwise

**Statement.** A `<sideBySide>` draws the panels `sideBySide.panels` gives it. With no attributes,
the panels share the width equally, with no margins, aligned at the top. `widths` gives each panel's
width, as a percentage, and `margins` one or two percentages, the margin before and after each panel
(one value for both), the same for every panel. What is left of the width goes, in this order: to
the panels with no width, shared equally; else, when no margins are written, to the margins; else to
the gap between the panels (`gapWidth`), or with one panel to its trailing margin. When the widths
and the margins add up to the width or more, a panel with no width gets none, and the rest are
scaled down to fit. `vAlign` (or `vAligns`, one per panel) aligns the panels: `top`, `middle` or
`bottom`; a panel `vAligns` leaves out is at the top. `width` gives every panel the same width, as
`widths` would with that width once per panel. `margins="auto"` is as if no margins were written. A
`width`, `margins` or `vAlign` whose value can't be read (`width="banana"`, `vAlign="up"`, or a
length such as `width="50px"`, as a side by side's widths are percentages), or a `widths`, `margins`
or `vAligns` with one entry that can't be read (`widths="30% abc 40%"`), is read as not written,
whole, and DIAGNOSTICS-2.8 gives the diagnostic: written in the DoenetML, an error at the attribute
and a box after the side by side; from a value that can change, such as an input's, an info at load. As its
widths are never lengths, `$sbs.absoluteMeasurements` is always `false`, as it is for an
`<sbsGroup>`.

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

```yaml case
name: one panel with no attributes is the whole width, and four share it equally
doenetML: |
    <sideBySide name="s"><p>a</p></sideBySide>
    <sideBySide name="t"><p>b</p><p>c</p><p>d</p><p>e</p></sideBySide>
expect:
    shows: a b c d e
    renders:
        s: { widths: [100], margins: [0, 0], valigns: [top], gapWidth: 0 }
        t: { widths: [25, 25, 25, 25], margins: [0, 0], valigns: [top, top, top, top], gapWidth: 0 }
```

```yaml case
name: a singular width is every panel's width
doenetML: |
    <sideBySide name="s" width="49%" margins="0%"><p>a</p><p>b</p></sideBySide>
    <sideBySide name="t" width="20%" margins="5%"><p>c</p><p>d</p><p>e</p></sideBySide>
    <sideBySide name="u" width="80%" vAlign="middle"><p>g</p></sideBySide>
expect:
    shows: a b c d e g
    renders:
        s: { widths: [49, 49], margins: [0, 0], gapWidth: 2 }
        t: { widths: [20, 20, 20], margins: [5, 5], gapWidth: 5 }
        u: { widths: [80], margins: [10, 10], valigns: [middle], gapWidth: 0 }
```

```yaml case
name: margins="auto" is as if no margins were written
doenetML: |
    <sideBySide name="s" width="60%" margins="auto"><p>a</p></sideBySide>
    <sideBySide name="t" widths="20%" margins="auto"><p>b</p><p>c</p></sideBySide>
    <sideBySide name="u" widths="30% 50%" margins="auto"><p>d</p><p>e</p></sideBySide>
expect:
    shows: a b c d e
    renders:
        s: { widths: [60], margins: [20, 20], gapWidth: 0 }
        t: { widths: [20, 80], margins: [0, 0], gapWidth: 0 }
        u: { widths: [30, 50], margins: [5, 5], gapWidth: 0 }
```

```yaml case
name: a width, margins or alignment written that can't be read is an error at it, and read as not written
principle: [sideBySide.widths, DIAGNOSTICS-2.8]
doenetML: |
    <sideBySide name="s" width="banana"><p>a</p><p>b</p></sideBySide>
    <sideBySide name="t" widths="30% 50%" margins="hello"><p>c</p><p>d</p></sideBySide>
    <sideBySide name="u" vAlign="up"><p>e</p><p>f</p></sideBySide>
expect:
    shows: a b ⟦⟧ c d ⟦⟧ e f ⟦⟧
    renders:
        s: { widths: [50, 50], margins: [0, 0] }
        t: { widths: [30, 50], margins: [5, 5] }
        u: { widths: [50, 50], valigns: [top, top] }
    diagnostics:
        - { level: error, marks: width="banana" }
        - { level: error, marks: margins="hello" }
        - { level: error, marks: vAlign="up" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "a warning at the width, silence for the margins and the alignment, and no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "width=\"banana\""'
            - 'after the load: no error at "margins=\"hello\""'
            - 'after the load: no error at "vAlign=\"up\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"banana\""'
```

```yaml case
name: a width from an input is read as not written while it can't be read, with an info at load
principle: [sideBySide.widths, DIAGNOSTICS-2.8]
doenetML: |
    <mathInput name="w" prefill="30"/>
    <sideBySide name="s" width="$(w)%"><p>a</p><p>b</p></sideBySide>
expect:
    shows: "[30] a b"
    renders:
        s: { widths: [30, 30], margins: [10, 10] }
    diagnostics:
        - { level: info, marks: width="$(w)%" }
steps:
    - do: typeMath
      name: w
      value: hello
      expect:
          renders:
              s: { widths: [50, 50], margins: [0, 0] }
    - do: typeMath
      name: w
      value: "40"
      expect:
          renders:
              s: { widths: [40, 40], margins: [5, 5] }
expectedFailures:
    js:
        ref: "#3072"
        reason: "no info while the width can't be read"
        fails:
            - 'no info at "width=\"$(w)%\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "width=\"$(w)%\""'
```

```yaml case
name: a widths with one entry that can't be read is an error at it, and read whole as not written
principle: [sideBySide.widths, DIAGNOSTICS-2.8]
doenetML: <sideBySide name="s" widths="30% abc 40%"><p>a</p><p>b</p><p>c</p></sideBySide>
expect:
    shows: a b c ⟦⟧
    renders:
        s: { widths: [33.333333333333336, 33.333333333333336, 33.333333333333336], margins: [0, 0] }
    diagnostics:
        - { level: error, marks: widths="30% abc 40%" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "only the entry is read as not given, with no error and no box"
        fails:
            - "after the load: shows"
            - "after the load: renders s: widths"
            - 'after the load: no error at "widths=\"30% abc 40%\""'
```

```yaml case
name: a widths with one entry from an input is read whole as not written while it can't be read, with an info at load
principle: [sideBySide.widths, DIAGNOSTICS-2.8]
doenetML: |
    <mathInput name="w" prefill="40"/>
    <sideBySide name="s" widths="30% $(w)%"><p>a</p><p>b</p></sideBySide>
expect:
    shows: "[40] a b"
    renders:
        s: { widths: [30, 40], margins: [7.5, 7.5] }
    diagnostics:
        - { level: info, marks: widths="30% $(w)%" }
steps:
    - do: typeMath
      name: w
      value: hello
      expect:
          renders:
              s: { widths: [50, 50], margins: [0, 0] }
    - do: typeMath
      name: w
      value: "20"
      expect:
          renders:
              s: { widths: [30, 20], margins: [12.5, 12.5] }
expectedFailures:
    js:
        ref: "#3072"
        reason: "only the entry is read as not given, with no info"
        fails:
            - 'after step 1 (typeMath): renders s: widths'
            - 'no info at "widths=\"30% $(w)%\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "widths=\"30% $(w)%\""'
```

```yaml case
name: an extend's widths, margins and vAligns replace the source's, and the rest come from the source
principle: [sideBySide.widths, REFERENCES-1.5]
doenetML: |
    <sideBySide name="s" widths="5% 10% 15% 20%" margins="5% 2%" vAligns="middle"><p>a</p><p>b</p><p>c</p><p>d</p></sideBySide>
    <sideBySide name="s2" extend="$s" widths="30% 10%" margins="1% 3%" vAligns="bottom middle top bottom"/>
    <sideBySide name="s3" extend="$s2" widths="7% 8% 11% 12%" vAligns="top bottom"/>
expect:
    shows: a b c d a b c d a b c d
    renders:
        s: { widths: [5, 10, 15, 20], margins: [5, 2], valigns: [middle, top, top, top], gapWidth: 7.333333333333333 }
        s2: { widths: [30, 10, 22, 22], margins: [1, 3], valigns: [bottom, middle, top, bottom], gapWidth: 0 }
        s3: { widths: [7, 8, 11, 12], margins: [1, 3], valigns: [top, bottom, top, top], gapWidth: 15.333333333333334 }
```

```yaml case
name: widths, margins and vAligns written from inputs follow them
principle: [sideBySide.widths, ATTRIBUTES-1.3]
doenetML: |
    <mathInput name="w1" prefill="20"/><mathInput name="w2" prefill="10"/><mathInput name="m" prefill="10"/><textInput name="v" prefill="middle"/>
    <sideBySide name="s" widths="$(w1)% $(w2)%" margins="$(m)%" vAligns="$v bottom"><p>l</p><p>r</p></sideBySide>
expect:
    shows: "[20] [10] [10] [middle] l r"
    renders:
        s: { widths: [20, 10], margins: [10, 10], valigns: [middle, bottom], gapWidth: 30 }
    diagnostics:
        - { level: info, marks: 'widths="$(w1)% $(w2)%"' }
        - { level: info, marks: 'margins="$(m)%"' }
        - { level: info, marks: 'vAligns="$v bottom"' }
steps:
    - do: typeMath
      name: w1
      value: "30"
      expect: { renders: { s: { widths: [30, 10], margins: [10, 10], gapWidth: 20 } } }
    - do: typeMath
      name: m
      value: "5"
      expect: { renders: { s: { widths: [30, 10], margins: [5, 5], gapWidth: 40 } } }
    - do: typeText
      name: v
      value: "top"
      expect: { renders: { s: { valigns: [top, bottom] } } }
    - do: typeMath
      name: w2
      value: "90"
      expect: { renders: { s: { widths: [21.428571428571427, 64.28571428571429], margins: [3.5714285714285716, 3.5714285714285716], gapWidth: 0 } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "widths=\"$(w1)% $(w2)%\""'
            - 'no info at "margins=\"$(m)%\""'
            - 'no info at "vAligns=\"$v bottom\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "widths=\"$(w1)% $(w2)%\""'
            - 'no info at "margins=\"$(m)%\""'
            - 'no info at "vAligns=\"$v bottom\""'
```

```yaml case
name: a reader's change to the widths, margins or vAligns through a bound input is refused
principle: [sideBySide.widths, ATTRIBUTES-2.1]
doenetML: |
    <sideBySide name="s" widths="30% 50%"><p>l</p><p>r</p></sideBySide>
    <mathInput name="w1" bindValueTo="$s.widths[1]"/><mathInput name="m1" bindValueTo="$s.margins[1]"/><textInput name="v1" bindValueTo="$s.vAligns[1]"/>
expect:
    shows: "l r [30] [5] [top]"
    renders:
        s: { widths: [30, 50], margins: [5, 5], valigns: [top, top] }
steps:
    - do: typeMath
      name: w1
      value: "40"
      expect: { shows: "l r [30] [5] [top]", renders: { s: { widths: [30, 50], margins: [5, 5] } } }
    - do: typeMath
      name: m1
      value: "2"
      expect: { shows: "l r [30] [5] [top]", renders: { s: { widths: [30, 50], margins: [5, 5] } } }
    - do: typeText
      name: v1
      value: "middle"
      expect: { shows: "l r [30] [5] [top]", renders: { s: { valigns: [top, top] } } }
    - do: reload
      expect: { shows: "l r [30] [5] [top]", renders: { s: { widths: [30, 50], margins: [5, 5], valigns: [top, top] } } }
expectedFailures:
    js:
        ref: "#4527"
        reason: "the change is taken, and kept on reload"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): renders s: widths"
            - "after step 1 (typeMath): renders s: margins"
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): renders s: widths"
            - "after step 2 (typeMath): renders s: margins"
            - "after step 3 (typeText): shows"
            - "after step 3 (typeText): renders s: valigns"
            - "after step 4 (reload): shows"
            - "after step 4 (reload): renders s: widths"
            - "after step 4 (reload): renders s: margins"
            - "after step 4 (reload): renders s: valigns"
```

```yaml case
name: in a group of side by sides, a width that can't be read is an error at it, and the side by side takes the group's widths, or a group shares out the whole width
principle: DIAGNOSTICS-2.8
doenetML: |
    <sbsGroup widths="30% 60%"><sideBySide name="s0"><p>a</p><p>b</p></sideBySide><sideBySide name="sW" width="-20%"><p>c</p><p>d</p></sideBySide></sbsGroup>
    <sbsGroup width="-30%"><sideBySide name="gW"><p>e</p><p>f</p></sideBySide></sbsGroup>
expect:
    renders:
        s0: { widths: [30, 60] }
        sW: { widths: [30, 60] }
        gW: { widths: [50, 50] }
    diagnostics:
        - { level: error, marks: width="-20%" }
        - { level: error, marks: width="-30%" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at each, not an error"
        fails:
            - 'after the load: no error at "width=\"-20%\""'
            - 'after the load: no error at "width=\"-30%\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"-20%\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"-30%\""'
    cells:
        ref: "#5092"
        reason: "a negative width is taken, with no error"
        fails:
            - 'after the load: renders sW: widths'
            - 'after the load: renders gW: widths'
            - 'after the load: no error at "width=\"-20%\""'
            - 'after the load: no error at "width=\"-30%\""'
```

```yaml case
name: a width in pixels is an error at it, and read as not written
principle: [sideBySide.widths, DIAGNOSTICS-2.8]
doenetML: |
    <sideBySide name="s" width="30px"><p>a</p><p>b</p></sideBySide>
expect:
    shows: a b ⟦⟧
    renders: { s: { widths: [50, 50], margins: [0, 0] } }
    diagnostics: [{ level: error, marks: width="30px" }]
expectedFailures:
    js:
        ref: "#5284"
        reason: "a warning at the tag, and the width is read as a percentage"
        fails:
            - "after the load: shows"
            - "after the load: renders s: widths"
            - "after the load: renders s: margins"
            - 'after the load: no error at "width=\"30px\""'
            - 'after the load: unexpected warning doenet-w0018 at "<sideBySide name=\"s\" width=\"30px\"><p>a</p><p>b</p></sideBySide>"'
    cells:
        ref: "#5284"
        reason: "a warning at the tag, and the width is read as a percentage"
        fails:
            - "after the load: shows"
            - "after the load: renders s: widths"
            - "after the load: renders s: margins"
            - 'after the load: no error at "width=\"30px\""'
            - 'after the load: unexpected warning doenet-w0018 at "<sideBySide name=\"s\" width=\"30px\"><p>a</p><p>b</p></sideBySide>"'
```

```yaml case
# Pinned: both cores agree, and no principle decides it.
name: absoluteMeasurements is false, with no widths, with widths, with one written as a length, and for a group
doenetML: |
    <sideBySide name="a"><p>x</p></sideBySide><sideBySide name="b" widths="20% 30%"><p>x</p><p>y</p></sideBySide><sideBySide name="c" width="50px"><p>x</p></sideBySide>
    <sbsGroup name="g" widths="20% 30%"><sideBySide name="d"><p>x</p><p>y</p></sideBySide></sbsGroup>
    <p name="p">$a.absoluteMeasurements $b.absoluteMeasurements $c.absoluteMeasurements $g.absoluteMeasurements $d.absoluteMeasurements</p>
expect:
    showsOf: [{ name: p, shows: false false false false false }]
    diagnostics: [{ level: error, marks: width="50px" }]
expectedFailures:
    js:
        ref: "#5284"
        reason: "a warning at the tag, and the width is read as a percentage"
        fails:
            - 'after the load: no error at "width=\"50px\""'
            - 'after the load: unexpected warning doenet-w0018 at "<sideBySide name=\"c\" width=\"50px\"><p>x</p></sideBySide>"'
    cells:
        ref: "#5284"
        reason: "a warning at the tag, and the width is read as a percentage"
        fails:
            - 'after the load: no error at "width=\"50px\""'
            - 'after the load: unexpected warning doenet-w0018 at "<sideBySide name=\"c\" width=\"50px\"><p>x</p></sideBySide>"'
```
