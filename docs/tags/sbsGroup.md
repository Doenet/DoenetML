# `<sbsGroup>`

What an `<sbsGroup>` does: it gives the `<sideBySide>`s in it one layout. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript core and
the cells core. What a side by side's panels are, and how widths, margins and alignments that don't fill
the width share it out, are in [`sideBySide.md`](sideBySide.md).

### sbsGroup.layout: its widths, margins and alignments are those of each side by side in it that writes none

**Statement.** The `<sideBySide>`s in an sbsGroup are drawn one below the other, in the order written. Its `width` or
`widths`, `margins`, and `vAlign` or `vAligns` are read as a side by side's are, and hold for each side by side in it.
What a side by side writes of its own comes first, entry by entry: where the group has `widths="20% 60%"` and
the side by side `widths="40%"`, its panels are given 40% and 60%.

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
name: an extend or a copy of the group has its layout, but for what it writes, and so do the side by sides in it
principle: [REFERENCES-2.4, COPIES-1.1]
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
principle: [REFERENCES-2.4, COPIES-1.1]
doenetML: |
    <sbsGroup name="g" width="30%" vAlign="middle"><sideBySide name="s"><p>a</p><p>b</p></sideBySide></sbsGroup>
    <sbsGroup name="k" copy="$g"/><sbsGroup name="w" extend="$g" margins="5%"/>
    <p name="p">$k.s.widths, $k.s.vAligns|$w.s.widths, $w.s.vAligns</p>
expect: { showsOf: [{ name: p, shows: "30, 30, middle, middle|30, 30, middle, middle" }] }
```

```yaml case
name: each side by side follows a width of the group that a reader changes
principle: ATTRIBUTES-1.2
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
