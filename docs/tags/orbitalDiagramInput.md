# `<orbitalDiagramInput>`

What an `<orbitalDiagramInput>` does: a reader builds an orbital diagram in it. This is a tag spec ([README](README.md)):
each statement has an id from what it says, and under it the cases that check it, run on the
JavaScript core and the cells core.

What a diagram is, and how one is written, is in [`orbitalDiagram.md`](orbitalDiagram.md). A `<label>` in the input, or one `for`
it, names it (INHERITANCE-1.9).

The buttons a reader builds a diagram with, and the row and the box now selected, have no step: a case reads what the input holds from the
load. An `<orbitalDiagram>` that extends the input shows it.

### orbitalDiagramInput.value: its value is the diagram it holds, one row with no box unless `prefill` is written

**Statement.** `prefill` is a diagram, written as an `<orbitalDiagram>`'s content is, or a reference to one, such as an atom's
`$a.orbitalDiagram`. `prefillLabel` is the rows' labels, from the first row on, in place of any the prefill has. With no
`prefill` the input holds one row, with no label and no box. `numRows` is how many rows it has.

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
expectedFailures:
    cells:
        ref: "#5742"
        reason: "prefillLabel is ignored beside a prefill by reference"
        fails:
            - 'after the load: renders dq: orbitals: "1s [UD], 2p [U][][]", expected "a [UD], 2p [U][][]"'
```

```yaml case
name: a label written in it is its label, and one for it is drawn where it is
principle: [INHERITANCE-1.9, label.for]
doenetML: |
    <orbitalDiagramInput name="o"><label>Boron</label></orbitalDiagramInput><p name="q"><label for="$q1">Carbon</label></p><orbitalDiagramInput name="q1"/>
    <p name="p">$o.label</p>
expect: { showsOf: [{ name: p, shows: Boron }, { name: q, shows: Carbon }] }
expectedFailures:
    js:
        ref: "#5743"
        reason: "a warning at the label"
        fails:
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$q1\">Carbon</label>"'
    cells:
        ref: "#5743"
        reason: "a warning at the label"
        fails:
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$q1\">Carbon</label>"'
```

### orbitalDiagramInput.compare: it equals a diagram with the same rows, labels and boxes

**Statement.** `=` compares the diagram an orbitalDiagramInput holds with another whole: the labels, the boxes and the arrows in them.
An award's condition is earned so.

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

**Statement.** An extend of an orbitalDiagramInput holds the same diagram. A copy starts from the source's, or from a `prefill` written on it
(REFERENCES-1.9, COPIES-1.1).

```yaml case
name: an extend, and a copy with a prefill of its own
principle: [REFERENCES-1.9, COPIES-1.1]
doenetML: |
    <orbitalDiagramInput name="o" prefill="(ud)"/><orbitalDiagramInput name="e" extend="$o"/><orbitalDiagramInput name="c" copy="$o"/><orbitalDiagramInput name="k" copy="$o" prefill="(u) (d)"/>
    <p name="p">$o.numRows $e.numRows $c.numRows $k.numRows</p>
expect: { showsOf: [{ name: p, shows: "1 1 1 2" }] }
```
