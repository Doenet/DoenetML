# `<orbitalDiagramInput>`

What an `<orbitalDiagramInput>` does: a reader builds an orbital diagram in it. This is a tag spec ([README](README.md)):
each statement has an id from what it says, and under it the cases that check it, run on the
JavaScript core and the cells core.

What a diagram is, and how one is written, is in [`orbitalDiagram.md`](orbitalDiagram.md). A `<label>` in the input, or one `for`
it, names it (INHERITANCE-1.9, label.for).

The buttons a reader builds a diagram with, and the row and the box now selected, have no step: a case reads what the input holds from the
load. An `<orbitalDiagram>` that extends the input shows it.

### orbitalDiagramInput.value: its value is the diagram it holds, one row with no box unless `prefill` is written

**Statement.** `prefill` is a diagram, written as an `<orbitalDiagram>`'s content is, or a reference to one, such as an atom's
`$a.orbitalDiagram`. `prefillLabel` is the rows' labels, from the first row on, in place of any the prefill has there. With
neither, the input holds one row, with no label and no box. `numRows` is how many rows it has. The input follows a `prefill`
that changes until the reader changes the diagram (INTERACTION-1.1). A label past the last row does nothing, with a warning
at `prefillLabel` (DIAGNOSTICS-2.1). A `prefill` with an entry that is no box (orbitalDiagram.not-a-box) is an error at it,
read as not written, and an empty one is read as not written with a warning (DIAGNOSTICS-2.8).

```yaml case
name: one empty row, or the prefill with its labels
doenetML: |
    <orbitalDiagramInput name="o"/><orbitalDiagramInput name="q" prefill="(ud) (u, , )" prefillLabel="1s 2p"/>
    <orbitalDiagram name="do" extend="$o"/><orbitalDiagram name="dq" extend="$q"/><p name="p">$o.numRows $q.numRows</p>
expect:
    showsOf: [{ name: p, shows: "1 2" }]
    renders:
        do: { orbitals: [{ label: "", boxes: [] }] }
        dq: { orbitals: [{ label: 1s, boxes: [UD] }, { label: 2p, boxes: [U, "", ""] }] }
```

```yaml case
name: a prefill from a diagram has its labels, but for those written
doenetML: |
    <setup><orbitalDiagram name="d" labels="1s 2p">(ud) (u, , )</orbitalDiagram></setup>
    <orbitalDiagramInput name="o" prefill="$d"/><orbitalDiagramInput name="q" prefill="$d" prefillLabel="a"/>
    <orbitalDiagram name="do" extend="$o"/><orbitalDiagram name="dq" extend="$q"/>
expect:
    renders:
        do: { orbitals: [{ label: 1s, boxes: [UD] }, { label: 2p, boxes: [U, "", ""] }] }
        dq: { orbitals: [{ label: a, boxes: [UD] }, { label: 2p, boxes: [U, "", ""] }] }
```

```yaml case
# Pinning: that `()` is a row of one empty box: no statement says so, and both cores do it.
name: a prefill from an atom, and rows of empty boxes
doenetML: |
    <setup><atom symbol="B" name="b"/></setup>
    <orbitalDiagramInput name="o" prefill="$b.orbitalDiagram"/><orbitalDiagramInput name="q" prefill="() (e) ( , )" prefillLabel="1s 2s"/>
    <orbitalDiagram name="do" extend="$o"/><orbitalDiagram name="dq" extend="$q"/>
expect:
    renders:
        do: { orbitals: [{ label: 1s, boxes: [UD] }, { label: 2s, boxes: [UD] }, { label: 2p, boxes: [U, "", ""] }] }
        dq: { orbitals: [{ label: 1s, boxes: [""] }, { label: 2s, boxes: [""] }, { label: "", boxes: ["", ""] }] }
```

```yaml case
name: a prefill from an atom a reader can change is followed
principle: INTERACTION-1.1
doenetML: |
    <textInput name="ti" prefill="H"/><setup><atom name="n" symbol="$ti"/></setup>
    <orbitalDiagramInput name="o" prefill="$n.orbitalDiagram"/><p name="p">$o.numRows</p>
expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: [{ level: info, marks: 'symbol="$ti"' }] }
steps:
    - { do: typeText, name: ti, value: Li, expect: { showsOf: [{ name: p, shows: "2" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
```

```yaml case
name: a label past the last row does nothing, with a warning
principle: DIAGNOSTICS-2.1
doenetML: <orbitalDiagramInput name="o" prefill="(ud)" prefillLabel="1s 2s"/><orbitalDiagram name="do" extend="$o"/>
expect:
    renders: { do: { orbitals: [{ label: 1s, boxes: [UD] }] } }
    diagnostics: [{ level: warning, marks: 'prefillLabel="1s 2s"' }]
expectedFailures:
    js:
        ref: "#5531"
        reason: "no warning at the labels"
        fails:
            - 'after the load: no warning at "prefillLabel=\"1s 2s\""'
```

```yaml case
name: a prefill with an entry that is no box is an error, and is read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <orbitalDiagramInput name="o" prefill="(x, u) (d)"/><orbitalDiagram name="do" extend="$o"/>
expect:
    renders: { do: { orbitals: [{ label: "", boxes: [] }] } }
    diagnostics: [{ level: error, marks: 'prefill="(x, u) (d)"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "the entry is an empty box, with no error"
        fails:
            - 'after the load: renders do: orbitals'
            - 'after the load: no error at "prefill=\"(x, u) (d)\""'
```

```yaml case
name: a prefill written empty is read as not written, with a warning
principle: DIAGNOSTICS-2.8
doenetML: <orbitalDiagramInput name="o" prefill=""/><orbitalDiagram name="do" extend="$o"/>
expect:
    renders: { do: { orbitals: [{ label: "", boxes: [] }] } }
    diagnostics: [{ level: warning, marks: 'prefill=""' }]
expectedFailures:
    js:
        ref: "#5755"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "prefill=\"\""'
```

```yaml case
name: a label written in it is its label, and one for it is drawn where it is
principle: [INHERITANCE-1.9, label.for]
doenetML: |
    <orbitalDiagramInput name="o"><label>Boron</label></orbitalDiagramInput><p name="q"><label for="$q1">Carbon</label></p><orbitalDiagramInput name="q1"/>
    <orbitalDiagramInput name="mine" labelIsName/><p name="p">$o.label $mine.label</p>
expect: { showsOf: [{ name: p, shows: Boron mine }, { name: q, shows: Carbon }] }
expectedFailures:
    js:
        ref: "#5743"
        reason: "a warning at the label"
        fails:
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$q1\">Carbon</label>"'
```

### orbitalDiagramInput.bound: bound to a diagram, it holds that diagram

**Statement.** With `bindValueTo` an `<orbitalDiagram>` or another `<orbitalDiagramInput>`, the input holds its diagram, and what
changes either changes both (INTERACTION-1.1). A reference to one written as its child binds it the same way. `prefill` is then
not used.

```yaml case
name: bound to a diagram or to another input, by bindValueTo or by its child, it holds the diagram, and its prefill isn't used
principle: INTERACTION-1.1
doenetML: |
    <setup><orbitalDiagram name="d">(ud) (u)</orbitalDiagram></setup><orbitalDiagramInput name="s" prefill="(ud) (u) (d)"/>
    <orbitalDiagramInput name="o" bindValueTo="$d" prefill="(u)"/><orbitalDiagramInput name="q">$d</orbitalDiagramInput><orbitalDiagramInput name="r" bindValueTo="$s"/>
    <p name="p">$o.numRows $q.numRows $r.numRows <boolean>$o = $d</boolean> <boolean>$q = $d</boolean> <boolean>$r = $s</boolean></p>
expect: { showsOf: [{ name: p, shows: "2 2 3 true true true" }] }
expectedFailures:
    cells:
        ref: "#5984"
        reason: "it has no bindValueTo, and its child is ignored"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0004 at "bindValueTo=\"$d\""'
            - 'after the load: unexpected error doenet-e0004 at "bindValueTo=\"$s\""'
    js:
        ref: "#5984"
        reason: "it has no bindValueTo, and its child is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0004 at "bindValueTo=\"$d\""'
            - 'after the load: unexpected error doenet-e0004 at "bindValueTo=\"$s\""'
            - 'after the load: unexpected warning doenet-w0107 at "<orbitalDiagramInput name=\"q\">$d</orbitalDiagramInput>"'
```

### orbitalDiagramInput.properties: its diagram, its rows in reverse, and what is selected

**Statement.** `value` is the diagram the input holds, as a reference to the input is, and `rows` is the same diagram with
its rows in the opposite order, the last one first. `selectedRowIndex` and `selectedBoxIndex` are 0 while no row or box is
selected.

```yaml case
name: the properties of an input no one has changed
doenetML: |
    <orbitalDiagramInput name="o" prefill="(ud) (u, )" prefillLabel="1s 2p"/>
    <orbitalDiagram name="v" extend="$o.value"/><orbitalDiagram name="r" extend="$o.rows"/><p name="p">$o.selectedRowIndex $o.selectedBoxIndex</p>
expect:
    showsOf: [{ name: p, shows: "0 0" }]
    renders:
        v: { orbitals: [{ label: 1s, boxes: [UD] }, { label: 2p, boxes: [U, ""] }] }
        r: { orbitals: [{ label: 2p, boxes: [U, ""] }, { label: 1s, boxes: [UD] }] }
```

### orbitalDiagramInput.compare: it equals a diagram with the same rows, labels and boxes

**Statement.** `=` compares the diagram an orbitalDiagramInput holds with another whole, as it does two diagrams
(orbitalDiagram.compare): the labels, the boxes and the arrows in them.
An `<award>` whose `<when>` compares them is earned when they are equal.

```yaml case
name: the labels count, and an award is earned by the whole diagram
doenetML: |
    <setup><atom symbol="B" name="b"/></setup>
    <orbitalDiagramInput name="o" prefill="(ud) (ud) (u, , )" prefillLabel="1s 2s 2p"/><orbitalDiagramInput name="q" prefill="(ud) (ud) (u, , )"/><orbitalDiagramInput name="r" prefill="(ud) (ud) (d, , )" prefillLabel="1s 2s 2p"/>
    <p name="p"><boolean>$o = $b.orbitalDiagram</boolean> <boolean>$q = $b.orbitalDiagram</boolean> <boolean>$r = $b.orbitalDiagram</boolean></p>
    <answer name="ans"><award referencesAreResponses="$o"><when>$o = $b.orbitalDiagram</when></award></answer><p name="c">$ans.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "true false false" }, { name: c, shows: "0" }] }
steps:
    - { do: submit, name: ans, expect: { showsOf: [{ name: c, shows: "1" }] } }
```

### orbitalDiagramInput.references: an extend is the input again, a copy a new one with its own prefill

**Statement.** An extend of an orbitalDiagramInput holds the same diagram, and a `prefill` or a `prefillLabel` on it is
ignored, with a warning (REFERENCES-1.9). A copy starts from the source's `prefill`, or from
one written on it (COPIES-1.1, COPIES-1.9).

```yaml case
name: an extend, and a copy with a prefill of its own
principle: [REFERENCES-1.9, COPIES-1.1, COPIES-1.9]
doenetML: |
    <orbitalDiagramInput name="o" prefill="(ud)"/><orbitalDiagramInput name="e" extend="$o"/><orbitalDiagramInput name="c" copy="$o"/><orbitalDiagramInput name="k" copy="$o" prefill="(u) (d)"/>
    <p name="p">$o.numRows $e.numRows $c.numRows $k.numRows</p>
expect: { showsOf: [{ name: p, shows: "1 1 1 2" }] }
```

```yaml case
name: a starting value on an extend is ignored, with a warning
principle: REFERENCES-1.9
doenetML: |
    <orbitalDiagramInput name="o" prefill="(ud)" prefillLabel="1s"/><orbitalDiagramInput name="e" extend="$o" prefill="(u) (d)"/><orbitalDiagramInput name="f" extend="$o" prefillLabel="a"/>
    <p name="p">$e.numRows <boolean>$f = $o</boolean></p>
expect:
    showsOf: [{ name: p, shows: "1 true" }]
    diagnostics:
        - { level: warning, marks: 'prefill="(u) (d)"' }
        - { level: warning, marks: 'prefillLabel="a"' }
expectedFailures:
    js:
        ref: "#4827"
        reason: "a starting value on an extend is taken, with no warning"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "prefill=\"(u) (d)\""'
            - 'after the load: no warning at "prefillLabel=\"a\""'
    cells:
        ref: "#4827"
        reason: "ignored, but with no warning"
        fails:
            - 'after the load: no warning at "prefill=\"(u) (d)\""'
            - 'after the load: no warning at "prefillLabel=\"a\""'
```

### orbitalDiagramInput.placement: one in a `<p>` is drawn, with a warning, and one where a value is read is an error

**Statement.** An orbitalDiagramInput is a block of its own: in a `<p>` it is drawn where it is, with a warning at it
(DIAGNOSTICS-2.1), as a diagram there is (orbitalDiagram.in-paragraph). One written in a tag that reads its children, such
as a `<math>`, is an error at it (REFERENCES-1.11).

```yaml case
name: one written in a paragraph
principle: DIAGNOSTICS-2.1
doenetML: <p name="p">a <orbitalDiagramInput name="o"/> b</p><orbitalDiagram name="d" extend="$o"/>
expect:
    renders: { d: { orbitals: [{ label: "", boxes: [] }] } }
    diagnostics: [{ level: warning, marks: <orbitalDiagramInput name="o"/> }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<orbitalDiagramInput name=\"o\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p\">'
```

```yaml case
name: one written in a math is an error
principle: REFERENCES-1.11
doenetML: <p name="p">[<math><orbitalDiagramInput/></math>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics: [{ level: error, marks: <orbitalDiagramInput/> }]
expectedFailures:
    cells:
        ref: "#5340"
        reason: "no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<orbitalDiagramInput/>"'
```

## Open items

- **A `prefillLabel` with no `prefill`**: whether it labels the one row isn't stated. Both cores leave that row with no label, and
  give no diagnostic. With `prefill=""`, which is read as not written, the JavaScript core labels it and the cells core doesn't.
- **One written in an `<answer>`**: ANSWERS-1.2 makes the inputs written in an answer its responses. The JavaScript core doesn't
  take this one: it warns that an `<award>` can't hold it, and the answer has no response. The cells core refuses the answer. Neither
  has `forAnswer` on it. It isn't decided, and has no hurry: the maintainer
  doesn't expect it to be used so.
- **What a reader does with the buttons**: how they add and remove rows, boxes and arrows isn't stated yet, and no step does them.
