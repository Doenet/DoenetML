# `<orbitalDiagram>`

What an `<orbitalDiagram>` does: rows of boxes holding the electrons of an atom as arrows, how they
are written, their labels, and a diagram that is another's. This is a tag spec
([README](README.md)): each statement has an id from what it says, `orbitalDiagram.content`, and
under it the cases that check it, run on the JavaScript core and the cells core. An atom's own is
its `orbitalDiagram` (atom.properties). An [`<orbitalDiagramInput>`](orbitalDiagramInput.md), in which a reader builds a diagram, has a page of its own.

A diagram isn't text: `shows` gives nothing for it. A `renders` check reads its `orbitals`, its rows
from the bottom up, each its `label` and its `boxes`, a box's arrows from left to right as `U` and
`D`, or `""` for an empty one.

### orbitalDiagram.content: each tuple is a row, each entry a box

**Statement.** The content of an `<orbitalDiagram>` is its rows, from the lowest sublevel, drawn at
the bottom, up: each a tuple in parentheses with an entry for each box. An entry is `u` for an arrow
up, `d` for one down, `ud` or `du` for both, in that order, and `e` or nothing between the commas
for an empty box. A row of one box may leave out the parentheses. With nothing written it has one
row with no box.

```yaml case
name: rows of boxes, some empty, with labels
doenetML: <orbitalDiagram name="o" labels="a b">(u,d, e, d) (e)</orbitalDiagram>
expect:
    renders:
        o:
            orbitals:
                - { label: a, boxes: [U, D, "", D] }
                - { label: b, boxes: [""] }
```

```yaml case
name: two arrows in a box, an empty entry, and a row with no parentheses
doenetML: <orbitalDiagram name="o" labels="1s 2s 2p">(ud) (du) (u, u, )</orbitalDiagram><orbitalDiagram name="s">u d</orbitalDiagram>
expect:
    renders:
        o:
            orbitals:
                - { label: 1s, boxes: [UD] }
                - { label: 2s, boxes: [DU] }
                - { label: 2p, boxes: [U, U, ""] }
        s:
            orbitals:
                - { label: "", boxes: [U] }
                - { label: "", boxes: [D] }
```

```yaml case
name: with nothing written it has one row with no box
doenetML: <orbitalDiagram name="o"/>
expect:
    renders:
        o: { orbitals: [{ label: "", boxes: [] }] }
```

### orbitalDiagram.labels: `labels` names the rows, from the bottom up

**Statement.** `labels` is a list of texts, one per row in the order the rows are written, each drawn
at the left of its row. A row past the last label has none, and a label past the last row does
nothing, with a warning at `labels` (DIAGNOSTICS-2.1).

```yaml case
name: fewer labels than rows
doenetML: <orbitalDiagram name="o" labels="1s">(u) (d)</orbitalDiagram>
expect:
    renders:
        o:
            orbitals:
                - { label: 1s, boxes: [U] }
                - { label: "", boxes: [D] }
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a label with no row is a warning
doenetML: <orbitalDiagram name="o" labels="1s 2s">(u)</orbitalDiagram>
expect:
    renders:
        o: { orbitals: [{ label: 1s, boxes: [U] }] }
    diagnostics:
        - { level: warning, marks: labels="1s 2s" }
expectedFailures:
    js:
        ref: "#5531"
        reason: "no warning at labels"
        fails:
            - 'after the load: no warning at "labels=\"1s 2s\""'
    cells:
        ref: "#5531"
        reason: "no warning at labels"
        fails:
            - 'after the load: no warning at "labels=\"1s 2s\""'
```

### orbitalDiagram.not-a-box: an entry that is no box is an empty one, with a warning

**Statement.** An entry that isn't one of those orbitalDiagram.content lists, such as `x`, `uu` or
`ue`, can't be read: it is an empty box, with a warning at the diagram (DIAGNOSTICS-2.1).

```yaml case
principle: DIAGNOSTICS-2.1
name: a letter that is no arrow
doenetML: <orbitalDiagram name="o">(x, u)</orbitalDiagram>
expect:
    renders:
        o: { orbitals: [{ label: "", boxes: ["", U] }] }
    diagnostics:
        - { level: warning, marks: '<orbitalDiagram name="o">(x, u)</orbitalDiagram>' }
expectedFailures:
    js:
        ref: "#5531"
        reason: "no warning at the entry that is no box"
        fails:
            - 'after the load: no warning at "<orbitalDiagram name=\"o\">'
    cells:
        ref: "#5531"
        reason: "no warning at the entry that is no box"
        fails:
            - 'after the load: no warning at "<orbitalDiagram name=\"o\">'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: two arrows the same way, and an arrow with an e
doenetML: <orbitalDiagram name="o">(uu, u)</orbitalDiagram><orbitalDiagram name="b">(ue, d)</orbitalDiagram>
expect:
    renders:
        o: { orbitals: [{ label: "", boxes: ["", U] }] }
        b: { orbitals: [{ label: "", boxes: ["", D] }] }
    diagnostics:
        - { level: warning, marks: '<orbitalDiagram name="o">(uu, u)</orbitalDiagram>' }
        - { level: warning, marks: '<orbitalDiagram name="b">(ue, d)</orbitalDiagram>' }
expectedFailures:
    js:
        ref: "#5531"
        reason: "uu is two arrows, and neither entry has a warning"
        fails:
            - "after the load: renders o: orbitals"
            - 'after the load: no warning at "<orbitalDiagram name=\"o\">'
            - 'after the load: no warning at "<orbitalDiagram name=\"b\">'
    cells:
        ref: "#5531"
        reason: "uu is two arrows, and neither entry has a warning"
        fails:
            - "after the load: renders o: orbitals"
            - 'after the load: no warning at "<orbitalDiagram name=\"o\">'
            - 'after the load: no warning at "<orbitalDiagram name=\"b\">'
```

### orbitalDiagram.of-another: a diagram made from another, or holding one, is that diagram

**Statement.** A diagram made from another with `extend`, or that holds a reference to one, is that
diagram: an atom's `orbitalDiagram`, or an `<orbitalDiagram>`. It follows its source.

```yaml case
name: an atom's diagram, by extend and as the content
doenetML: |
    <setup><atom name="n" symbol="N"/></setup>
    <orbitalDiagram name="a" extend="$n.orbitalDiagram"/><orbitalDiagram name="b">$n.orbitalDiagram</orbitalDiagram>
expect:
    renders:
        a:
            orbitals:
                - { label: 1s, boxes: [UD] }
                - { label: 2s, boxes: [UD] }
                - { label: 2p, boxes: [U, U, U] }
        b:
            orbitals:
                - { label: 1s, boxes: [UD] }
                - { label: 2s, boxes: [UD] }
                - { label: 2p, boxes: [U, U, U] }
expectedFailures:
    cells:
        ref: "#5532"
        reason: "a diagram that holds an atom's is refused"
        fails:
            - "after the load: renders b: it"
            - 'after the load: unexpected error cells-unsupported at "<orbitalDiagram name=\"b\">'
```

```yaml case
name: another diagram, by extend and as the content
doenetML: <orbitalDiagram name="o" labels="1s">(ud)</orbitalDiagram><orbitalDiagram name="a" extend="$o"/><orbitalDiagram name="b">$o</orbitalDiagram>
expect:
    renders:
        a: { orbitals: [{ label: 1s, boxes: [UD] }] }
        b: { orbitals: [{ label: 1s, boxes: [UD] }] }
```

```yaml case
name: it follows the atom it is made from
doenetML: |
    <textInput name="ti" prefill="H"/><setup><atom name="n" symbol="$ti"/></setup>
    <orbitalDiagram name="a" extend="$n.orbitalDiagram"/>
expect:
    renders:
        a: { orbitals: [{ label: 1s, boxes: [U] }] }
    diagnostics: [{ level: info, marks: 'symbol="$ti"' }]
steps:
    - do: typeText
      name: ti
      value: Li
      expect:
          renders:
              a: { orbitals: [{ label: 1s, boxes: [UD] }, { label: 2s, boxes: [U] }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
```

### orbitalDiagram.compare: two diagrams are equal when their rows, labels and boxes are

**Statement.** `=` compares two diagrams whole: they are equal when they have the same rows in the
same order, each with the same label and the same boxes. One written with the labels and boxes of an
atom's equals the atom's.

```yaml case
name: a diagram written as nitrogen's, and three that differ
doenetML: |
    <setup><atom name="n" symbol="N"/><orbitalDiagram name="a" labels="1s 2s 2p">(ud) (ud) (u,u,u)</orbitalDiagram><orbitalDiagram name="b" labels="1s 2s 2p">(ud) (ud) (u,u,d)</orbitalDiagram><orbitalDiagram name="c" labels="1s 2s 3s">(ud) (ud) (u,u,u)</orbitalDiagram><orbitalDiagram name="d" labels="1s 2s">(ud) (ud)</orbitalDiagram></setup>
    <p name="p"><boolean>$a = $n.orbitalDiagram</boolean> <boolean>$a = $b</boolean> <boolean>$a = $c</boolean> <boolean>$a = $d</boolean></p>
expect:
    showsOf:
        - { name: p, shows: "true false false false" }
```

### orbitalDiagram.no-value: its rows aren't a property

**Statement.** An `<orbitalDiagram>` has no public property `value`: a reference to it names nothing,
an error at the reference (DIAGNOSTICS-2.7).

```yaml case
principle: DIAGNOSTICS-2.7
name: a value is read of a diagram, and of an atom's
doenetML: |
    <orbitalDiagram name="o" labels="1s">(u)</orbitalDiagram><atom name="n" symbol="H"/>
    <p name="p">[<text>$o.value</text>] [<text>$n.orbitalDiagram.value</text>]</p>
expect:
    diagnostics: [{ level: error, marks: $o.value }, { level: error, marks: $n.orbitalDiagram.value }]
expectedFailures:
    js:
        ref: "#5588"
        reason: "value is a property"
        fails:
            - 'after the load: no error at "$o.value"'
            - 'after the load: no error at "$n.orbitalDiagram.value"'
            - 'after the load: unexpected warning doenet-w0107 at "<text>'
    cells:
        ref: "#5588"
        reason: "value is a property"
        fails:
            - 'after the load: no error at "$o.value"'
            - 'after the load: no error at "$n.orbitalDiagram.value"'
```

### orbitalDiagram.in-paragraph: a diagram in a `<p>` is drawn, with a warning

**Statement.** An `<orbitalDiagram>` is a block of its own: in a `<p>` it is drawn where it is, with
a warning at it (DIAGNOSTICS-2.1), as a graph there is (graph.in-paragraph). One a reference puts
there, as `$n.orbitalDiagram`, has the warning at the reference.

```yaml case
principle: DIAGNOSTICS-2.1
name: one written in a paragraph
doenetML: <p>a <orbitalDiagram name="o">(u)</orbitalDiagram> b</p>
expect:
    renders: { o: { orbitals: [{ label: "", boxes: [U] }] } }
    diagnostics: [{ level: warning, marks: '<orbitalDiagram name="o">(u)</orbitalDiagram>' }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<orbitalDiagram name=\"o\">'
            - 'after the load: unexpected warning doenet-w0107 at "<p>'
    cells:
        ref: "#5587"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<orbitalDiagram name=\"o\">'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: an atom's, by reference
doenetML: <atom name="n" symbol="H"/><p>a $n.orbitalDiagram b</p>
expect:
    diagnostics: [{ level: warning, marks: $n.orbitalDiagram }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "$n.orbitalDiagram"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>'
    cells:
        ref: "#5587"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "$n.orbitalDiagram"'
```
