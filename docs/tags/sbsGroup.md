# `<sbsGroup>`

What an `<sbsGroup>` does: it gives the `<sideBySide>`s in it one layout. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript core and
the cells core. What a side by side's panels are, and how widths, margins and alignments that don't fill
the width share it out, are in [`sideBySide.md`](sideBySide.md).

### sbsGroup.layout: its widths, margins and alignments are those of each side by side in it that writes none

**Statement.** The `<sideBySide>`s in an sbsGroup are drawn one below the other, in the order written. Its `width` or
`widths`, `margins`, and `vAlign` or `vAligns` are read as a side by side's are, and hold for each side by side in it.
What a side by side writes of its own comes first, entry by entry: where the group has `widths="20% 60%"` and
the side by side `widths="40%"`, its panels are given 40% and 60%. A `width`, a `vAlign` or a
single value in `margins` gives every entry, so none is left to the group. One with fewer panels than the group has widths
or alignments takes the first ones. A side by side that a `<group>` or a `<repeat>` puts there is one of them
(PLACEMENT-1.1), and an extend or a copy of a side by side takes the layout of the group it is in, not of the one its source is
in (INHERITANCE-2.4, INHERITANCE-1.7). A reader's change to the layout through a bound input is refused, as a side by
side's is (ATTRIBUTES-2.1). What isn't a side by side is drawn where it is, with a warning at it (DIAGNOSTICS-2.1).

`$g.widths`, `$g.margins`, `$g.vAligns` and `$g.gapWidth` are the layout of a side by side in the group that writes none, with as
many panels as the one in it that has the most.

```yaml case
name: with no attributes each side by side is as it is alone
doenetML: <sbsGroup><sideBySide name="s"><p>a</p><p>b</p></sideBySide><sideBySide name="t"><p>c</p></sideBySide></sbsGroup>
expect:
    shows: a b c
    renders:
        s: { widths: [50, 50], margins: [0, 0], valigns: [top, top], gapWidth: 0 }
        t: { widths: [100], margins: [0, 0], valigns: [top], gapWidth: 0 }
```

```yaml case
name: each side by side has the group's widths, margins and alignments, but for those it writes
doenetML: |
    <sbsGroup widths="20% 60%" margins="5%" vAligns="middle bottom">
      <sideBySide name="s"><p>a</p><p>b</p></sideBySide>
      <sideBySide name="t" widths="60% 20%" vAlign="top"><p>c</p><p>d</p></sideBySide>
      <sideBySide name="u" margins="0%"><p>e</p><p>f</p></sideBySide>
    </sbsGroup>
expect:
    shows: a b c d e f
    renders:
        s: { widths: [20, 60], margins: [5, 5], valigns: [middle, bottom], gapWidth: 0 }
        t: { widths: [60, 20], margins: [5, 5], valigns: [top, top], gapWidth: 0 }
        u: { widths: [20, 60], margins: [0, 0], valigns: [middle, bottom], gapWidth: 20 }
```

```yaml case
name: one width or alignment of the group is every panel's
doenetML: <sbsGroup width="30%" vAlign="middle"><sideBySide name="s"><p>a</p><p>b</p></sideBySide><sideBySide name="t"><p>c</p></sideBySide></sbsGroup>
expect:
    shows: a b c
    renders:
        s: { widths: [30, 30], margins: [10, 10], valigns: [middle, middle], gapWidth: 0 }
        t: { widths: [30], margins: [35, 35], valigns: [middle], gapWidth: 0 }
```

```yaml case
# Pinning: that a side by side's own list is filled out from the group's: no principle says so, and both cores do it.
name: what a side by side's own list leaves out is the group's
doenetML: <sbsGroup widths="20% 60%" vAligns="middle bottom"><sideBySide name="s" widths="40%" vAligns="top"><p>a</p><p>b</p></sideBySide></sbsGroup>
expect:
    shows: a b
    renders:
        s: { widths: [40, 60], margins: [0, 0], valigns: [top, bottom], gapWidth: 0 }
```

```yaml case
name: a side by side's own list comes before the group's one width, margins or alignment
doenetML: |
    <sbsGroup width="25%" margins="10%" vAlign="middle">
      <sideBySide name="s" widths="40% 20%" vAligns="top"><p>a</p><p>b</p></sideBySide>
      <sideBySide name="t" margins="15% 5%" vAligns="bottom top"><p>c</p><p>d</p></sideBySide>
    </sbsGroup>
expect:
    shows: a b c d
    renders:
        s: { widths: [40, 20], margins: [10, 10], valigns: [top, middle], gapWidth: 0 }
        t: { widths: [25, 25], margins: [15, 5], valigns: [bottom, top], gapWidth: 10 }
```

```yaml case
# Pinning: that the widths and alignments past the last panel aren't used: no principle says so, and both cores do it.
name: a side by side with fewer panels than the group has widths takes the first ones
doenetML: |
    <sbsGroup widths="20% 30% 40%" vAligns="middle bottom top">
      <sideBySide name="s"><p>a</p></sideBySide>
      <sideBySide name="t"><p>b</p><p>c</p></sideBySide>
      <sideBySide name="u"><p>d</p><p>e</p><p>f</p></sideBySide>
    </sbsGroup>
expect:
    shows: a b c d e f
    renders:
        s: { widths: [20], margins: [40, 40], valigns: [middle] }
        t: { widths: [20, 30], margins: [12.5, 12.5], valigns: [middle, bottom] }
        u: { widths: [20, 30, 40], margins: [1.6666666666666667, 1.6666666666666667], valigns: [middle, bottom, top] }
```

```yaml case
# Pinning: how many panels the group's own properties are for, and that no side by side's own attributes count: no principle says so,
# and both cores do it.
name: the group's own properties are the layout of a side by side that writes none, with the most panels of any in it
doenetML: |
    <sbsGroup name="g" width="20%" margins="5%"><sideBySide width="40%"><p>a</p><p>b</p><p>c</p></sideBySide><sideBySide><p>d</p></sideBySide></sbsGroup>
    <p name="p">$g.widths|$g.margins|$g.vAligns|$g.gapWidth</p>
expect: { showsOf: [{ name: p, shows: "20, 20, 20|5, 5|top, top, top|5" }] }
```

```yaml case
name: the side by sides that a group and a repeat put there have the group's layout
principle: [PLACEMENT-1.1, PLACEMENT-1.2]
doenetML: |
    <sbsGroup widths="20% 60%" vAlign="middle"><group><sideBySide name="s"><p>a</p><p>b</p></sideBySide></group><repeat name="r" for="1 2" valueName="v"><sideBySide name="t"><p>$v</p><p>c</p></sideBySide></repeat></sbsGroup>
expect:
    shows: a b 1 c 2 c
    renders:
        s: { widths: [20, 60], margins: [5, 5], valigns: [middle, middle] }
        "r[1].t": { widths: [20, 60], margins: [5, 5], valigns: [middle, middle] }
        "r[2].t": { widths: [20, 60], margins: [5, 5], valigns: [middle, middle] }
```

```yaml case
name: an extend or a copy of a side by side has the layout of the group it is in, not of its source's
principle: [INHERITANCE-2.4, INHERITANCE-1.7]
doenetML: |
    <sbsGroup widths="20% 60%"><sideBySide name="s"><p>a</p><p>b</p></sideBySide></sbsGroup>
    <sideBySide name="t" extend="$s"/><sideBySide name="u" copy="$s"/>
    <sbsGroup widths="30% 10%"><sideBySide name="v" extend="$s"/><sideBySide name="w" copy="$s"/></sbsGroup>
expect:
    renders:
        s: { widths: [20, 60] }
        t: { widths: [50, 50] }
        u: { widths: [50, 50] }
        v: { widths: [30, 10] }
        w: { widths: [30, 10] }
expectedFailures:
    cells:
        ref: "#5752"
        reason: "an extend has the layout of the group its source is in"
        fails:
            - 'after the load: renders t: widths is [20,60], expected [50,50]'
            - 'after the load: renders v: widths is [20,60], expected [30,10]'
```

```yaml case
name: an extend or a copy of the group has its layout, but for what it writes, and so do the side by sides in it
principle: [REFERENCES-1.5, REFERENCES-2.4, COPIES-1.1, COPIES-1.9]
doenetML: |
    <sbsGroup name="g" widths="25% 15%" margins="5% 10%" vAligns="middle top"><sideBySide name="s" width="20%" vAlign="top"><p>a</p><p>b</p></sideBySide><sideBySide name="t" margins="8%"><p>c</p><p>d</p></sideBySide></sbsGroup>
    <sbsGroup name="h" extend="$g" widths="30% 10%" vAligns="bottom middle"/><sbsGroup name="k" copy="$g" margins="1% 3%"/>
    <p name="ps">$h.s.widths, $h.s.margins, $h.s.vAligns|$h.t.widths, $h.t.margins, $h.t.vAligns</p>
    <p name="pc">$k.s.widths, $k.s.margins, $k.s.vAligns|$k.t.widths, $k.t.margins, $k.t.vAligns</p>
expect:
    showsOf:
        - { name: ps, shows: "20, 20, 5, 10, top, top|30, 10, 8, 8, bottom, middle" }
        - { name: pc, shows: "20, 20, 1, 3, top, top|25, 15, 8, 8, middle, top" }
expectedFailures:
    cells:
        ref: "#5752"
        reason: "the side by sides have the source group's layout"
        fails:
            - 'after the load: ps shows'
            - 'after the load: pc shows'
```

```yaml case
name: a copy, and an extend with an attribute of its own, keep the group's one width and alignment
principle: [REFERENCES-1.5, COPIES-1.1]
doenetML: |
    <sbsGroup name="g" width="30%" vAlign="middle"><sideBySide name="s"><p>a</p><p>b</p></sideBySide></sbsGroup>
    <sbsGroup name="k" copy="$g"/><sbsGroup name="w" extend="$g" margins="5%"/>
    <p name="p">$k.s.widths, $k.s.vAligns|$w.s.widths, $w.s.vAligns</p>
    <p name="q">$k.widths, $k.margins, $k.vAligns|$w.widths, $w.margins, $w.vAligns</p>
expect:
    showsOf:
        - { name: p, shows: "30, 30, middle, middle|30, 30, middle, middle" }
        - { name: q, shows: "30, 30, 10, 10, middle, middle|30, 30, 5, 5, middle, middle" }
expectedFailures:
    cells:
        ref: "#5752"
        reason: "the group's own widths and alignments are those of a group that writes none"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: along a chain of extends of a group, each one's own attributes come first, and reach the side by sides in it
principle: REFERENCES-1.5
doenetML: |
    <sbsGroup name="g" widths="25% 15%" margins="5% 10%" vAligns="middle top"><sideBySide name="s" width="20%" vAlign="top"><p>a</p><p>b</p></sideBySide><sideBySide name="t" margins="8%"><p>c</p><p>d</p></sideBySide></sbsGroup>
    <sbsGroup name="h" extend="$g" widths="30% 10%" margins="1% 3%" vAligns="bottom middle"/><sbsGroup name="k" extend="$h" widths="7%" vAligns="top bottom"/>
    <p name="p">$k.widths, $k.margins, $k.vAligns|$k.s.widths, $k.s.margins, $k.s.vAligns|$k.t.widths, $k.t.margins, $k.t.vAligns</p>
expect:
    showsOf: [{ name: p, shows: "7, 85, 1, 3, top, bottom|20, 20, 1, 3, top, top|7, 61, 8, 8, top, bottom" }]
expectedFailures:
    cells:
        ref: "#5752"
        reason: "the last extend loses the margins, and the side by sides have the first group's layout"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: each side by side follows a width of the group that a reader changes
principle: ATTRIBUTES-1.3
doenetML: |
    <slider name="w" from="10" to="40" initialValue="30"/>
    <sbsGroup width="$w%"><sideBySide name="s"><p>a</p><p>b</p></sideBySide><sideBySide name="t" width="50%"><p>c</p><p>d</p></sideBySide></sbsGroup>
expect: { renders: { s: { widths: [30, 30], margins: [10, 10] }, t: { widths: [50, 50], margins: [0, 0] } } }
steps:
    - { do: slide, name: w, to: 40, expect: { renders: { s: { widths: [40, 40], margins: [5, 5] }, t: { widths: [50, 50], margins: [0, 0] } } } }
expectedFailures:
    cells:
        ref: "#5752"
        reason: "an error: the width takes no reference"
        fails:
            - 'after the load: renders s: it does not resolve (notFound)'
            - 'after the load: renders t: it does not resolve (notFound)'
            - 'after the load: unexpected error cells-banned at "<sbsGroup width=\"$w%\"><sideBySide name=\"s\"><p>a</p><p>b</p></sideBySide><sideBySide name=\"t\" width=\"50%\"><p>c</p><p>d</p></sideBySide></sbsGroup>"'
            - 'after step 1 (slide): renders s: it does not resolve (notFound)'
            - 'after step 1 (slide): renders t: it does not resolve (notFound)'
            - 'after step 1 (slide): unexpected error cells-banned at "<sbsGroup width=\"$w%\"><sideBySide name=\"s\"><p>a</p><p>b</p></sideBySide><sideBySide name=\"t\" width=\"50%\"><p>c</p><p>d</p></sideBySide></sbsGroup>"'
```

```yaml case
name: the group's widths, margins and alignments written from inputs follow them, in the side by sides that write none
principle: ATTRIBUTES-1.3
doenetML: |
    <mathInput name="w1" prefill="20"/><mathInput name="m" prefill="10"/><textInput name="v" prefill="middle"/>
    <sbsGroup widths="$(w1)% 10%" margins="$(m)%" vAligns="$v bottom"><sideBySide name="s"><p>a</p><p>b</p></sideBySide><sideBySide name="t" margins="0%" vAlign="top"><p>c</p><p>d</p></sideBySide></sbsGroup>
expect:
    renders:
        s: { widths: [20, 10], margins: [10, 10], valigns: [middle, bottom] }
        t: { widths: [20, 10], margins: [0, 0], valigns: [top, top] }
    diagnostics:
        - { level: info, marks: 'widths="$(w1)% 10%"' }
        - { level: info, marks: 'margins="$(m)%"' }
        - { level: info, marks: 'vAligns="$v bottom"' }
steps:
    - do: typeMath
      name: w1
      value: "30"
      expect: { renders: { s: { widths: [30, 10], margins: [10, 10] }, t: { widths: [30, 10], margins: [0, 0] } } }
    - do: typeMath
      name: m
      value: "5"
      expect: { renders: { s: { widths: [30, 10], margins: [5, 5] }, t: { widths: [30, 10], margins: [0, 0] } } }
    - do: typeText
      name: v
      value: top
      expect: { renders: { s: { valigns: [top, bottom] }, t: { valigns: [top, top] } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "widths=\"$(w1)% 10%\""'
            - 'no info at "margins=\"$(m)%\""'
            - 'no info at "vAligns=\"$v bottom\""'
    cells:
        ref: "#5752, #5180"
        reason: "an error: the attributes take no reference; and no info at load where a reader could cause it"
        fails:
            - 'renders s: it does not resolve (notFound)'
            - 'renders t: it does not resolve (notFound)'
            - 'no info at "widths=\"$(w1)% 10%\""'
            - 'no info at "margins=\"$(m)%\""'
            - 'no info at "vAligns=\"$v bottom\""'
            - 'unexpected error cells-banned at "<sbsGroup widths=\"$(w1)% 10%\" margins=\"$(m)%\" vAligns=\"$v bottom\">'
```

```yaml case
name: a reader's change to the group's layout, or to that of a side by side in it, through a bound input is refused
principle: ATTRIBUTES-2.1
doenetML: |
    <sbsGroup name="g" widths="30% 50%"><sideBySide name="s"><p>l</p><p>r</p></sideBySide></sbsGroup>
    <p name="p"><mathInput name="w" bindValueTo="$g.widths[1]"/><mathInput name="m" bindValueTo="$g.margins[1]"/><textInput name="v" bindValueTo="$g.vAligns[1]"/><mathInput name="ws" bindValueTo="$s.widths[1]"/><mathInput name="free"/></p>
expect:
    showsOf: [{ name: p, shows: "[30] [5] [top] [30] []" }]
    renders: { s: { widths: [30, 50], margins: [5, 5], valigns: [top, top] } }
steps:
    - do: typeMath
      name: w
      value: "40"
      expect: { showsOf: [{ name: p, shows: "[30] [5] [top] [30] []" }], renders: { s: { widths: [30, 50], margins: [5, 5] } } }
    - do: typeMath
      name: m
      value: "2"
      expect: { showsOf: [{ name: p, shows: "[30] [5] [top] [30] []" }], renders: { s: { widths: [30, 50], margins: [5, 5] } } }
    - do: typeText
      name: v
      value: middle
      expect: { showsOf: [{ name: p, shows: "[30] [5] [top] [30] []" }], renders: { s: { valigns: [top, top] } } }
    - do: typeMath
      name: ws
      value: "20"
      expect: { showsOf: [{ name: p, shows: "[30] [5] [top] [30] []" }], renders: { s: { widths: [30, 50], margins: [5, 5] } } }
    - do: typeMath
      name: free
      value: "1"
      expect: { showsOf: [{ name: p, shows: "[30] [5] [top] [30] [1]" }], renders: { s: { widths: [30, 50], margins: [5, 5], valigns: [top, top] } } }
expectedFailures:
    js:
        ref: "#4527"
        reason: "the change is taken"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): renders s: widths'
            - 'after step 1 (typeMath): renders s: margins'
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): renders s: widths'
            - 'after step 2 (typeMath): renders s: margins'
            - 'after step 3 (typeText): p shows'
            - 'after step 3 (typeText): renders s: valigns'
            - 'after step 4 (typeMath): p shows'
            - 'after step 4 (typeMath): renders s: widths'
            - 'after step 4 (typeMath): renders s: margins'
            - 'after step 5 (typeMath): p shows'
            - 'after step 5 (typeMath): renders s: widths'
            - 'after step 5 (typeMath): renders s: margins'
            - 'after step 5 (typeMath): renders s: valigns'
```

```yaml case
name: an attribute that can't be read is an error at it, and is read as not written
principle: DIAGNOSTICS-2.8
doenetML: <sbsGroup widths="30% abc" vAlign="up"><sideBySide name="s"><p>a</p><p>b</p></sideBySide></sbsGroup>
expect:
    shows: a b ⟦⟧⟦⟧
    renders: { s: { widths: [50, 50], margins: [0, 0], valigns: [top, top], gapWidth: 0 } }
    diagnostics:
        - { level: error, marks: 'widths="30% abc"' }
        - { level: error, marks: 'vAlign="up"' }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "only the entry is read as not given, with no error and no box"
        fails:
            - 'after the load: shows'
            - 'after the load: renders s: widths is [30,70], expected [50,50]'
            - 'after the load: no error at "widths=\"30% abc\""'
            - 'after the load: no error at "vAlign=\"up\""'
    cells:
        ref: "#3072"
        reason: "no error at either"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "widths=\"30% abc\""'
            - 'after the load: no error at "vAlign=\"up\""'
```

```yaml case
name: a length is an error at the attribute, and is read as not written, as the group's widths are percentages
principle: DIAGNOSTICS-2.8
doenetML: <sbsGroup width="100px" margins="1px"><sideBySide name="s"><p>a</p><p>b</p></sideBySide></sbsGroup>
expect:
    shows: a b ⟦⟧⟦⟧
    renders: { s: { widths: [50, 50], margins: [0, 0], valigns: [top, top], gapWidth: 0 } }
    diagnostics:
        - { level: error, marks: 'width="100px"' }
        - { level: error, marks: 'margins="1px"' }
expectedFailures:
    js:
        ref: "#5284"
        reason: "a warning at the tag, and the lengths are read as percentages"
        fails:
            - 'after the load: shows'
            - 'after the load: renders s: widths is [49.01960784313725,49.01960784313725], expected [50,50]'
            - 'after the load: renders s: margins is [0.49019607843137253,0.49019607843137253], expected [0,0]'
            - 'after the load: no error at "width=\"100px\""'
            - 'after the load: no error at "margins=\"1px\""'
            - 'after the load: unexpected warning doenet-w0018 at "<sbsGroup width=\"100px\" margins=\"1px\"><sideBySide name=\"s\"><p>a</p><p>b</p></sideBySide></sbsGroup>"'
            - 'after the load: unexpected warning doenet-w0019 at "<sbsGroup width=\"100px\" margins=\"1px\"><sideBySide name=\"s\"><p>a</p><p>b</p></sideBySide></sbsGroup>"'
    cells:
        ref: "#5284"
        reason: "a warning at the tag, and the lengths are read as percentages"
        fails:
            - 'after the load: shows'
            - 'after the load: renders s: widths is [49.01960784313725,49.01960784313725], expected [50,50]'
            - 'after the load: renders s: margins is [0.49019607843137253,0.49019607843137253], expected [0,0]'
            - 'after the load: no error at "width=\"100px\""'
            - 'after the load: no error at "margins=\"1px\""'
            - 'after the load: unexpected warning doenet-w0018 at "<sbsGroup width=\"100px\" margins=\"1px\"><sideBySide name=\"s\"><p>a</p><p>b</p></sideBySide></sbsGroup>"'
            - 'after the load: unexpected warning doenet-w0019 at "<sbsGroup width=\"100px\" margins=\"1px\"><sideBySide name=\"s\"><p>a</p><p>b</p></sideBySide></sbsGroup>"'
```

```yaml case
name: what isn't a side by side is drawn, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <sbsGroup><p>x</p><sideBySide><p>a</p></sideBySide></sbsGroup>
expect: { shows: x a, diagnostics: [{ level: warning, marks: <p>x</p> }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<p>x</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<sbsGroup><p>x</p><sideBySide><p>a</p></sideBySide></sbsGroup>"'
    cells:
        ref: "#5232"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p>x</p>"'
```

## Open items

- **`margins="auto"` on a side by side whose group has margins**: it is as if no margins were written (sideBySide.widths), which
  would leave the group's. The cells core does that. On the JavaScript core what is left of the width goes to the margins, as with no
  group. On both cores an empty `margins=""` sets the group's aside, where an empty `widths=""` takes the group's.
- **A group with no side by side that writes no `margins`**: what they are isn't stated. Both cores show `∞, ∞`.
