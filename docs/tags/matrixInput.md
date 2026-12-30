# `<matrixInput>`

What a `<matrixInput>` does: what its boxes hold and the matrix they make, how a `prefill` and a
size fill them, how adding or removing a row or a column changes them, what it takes when it is
bound to a value, its properties, and what it gives an answer. This is a tag spec
([README](README.md)): each statement has an id from what it says, `matrixInput.value`, and under
it the cases that check it, run on the JavaScript core and the cells core. What every input shares
is stated by the principles; a statement here names the principle:

- an input shows the value it is bound to, by a reference child or `bindValueTo`, and what the
  reader enters asks that value to change (INTERACTION-1.1); a change travels back to what the
  author or reader set (INTERACTION-1.2);
- what is typed in a box is its `immediateValue`, and becomes its `value` when the reader enters
  it; `valueChanged` and `immediateValueChanged` say whether the reader entered or typed, and an
  `<updateValue>` marks neither (INTERACTION-1.8); an edit not entered is entered at a reload
  (SAVING-2.4);
- a bare reference to it is its value, and `<matrixInput extend="$mi"/>` is the input again
  (REFERENCES-1.3);
- an index reaches a row of its value, and a second index an entry, and an input bound to an entry
  changes that entry (NAMES-1.3);
- `disabled` and `fixed` take nothing the reader enters (INHERITANCE-1.4); its label is its
  `<label>` child (INHERITANCE-1.9); one with no label and no short description is reported
  (DIAGNOSTICS-1.3); each box is named on its own (`shortDescription.boxes`);
- a reload keeps what was entered (SAVING-2.1);
- in an answer, it makes a math answer (ANSWERS-1.3).

A step types into a box by its row and column (`box: [1, 2]`), and presses a size control (`addRow`, `removeRow`,
`addColumn`, `removeColumn`). Many cases fill the boxes by `prefill`, by what the input is bound to, or by
`numRows`, `numColumns` and `defaultEntry`, and resize it by an `<updateValue>` of `$mi.numRows`, which changes the
size as a size control does and, unlike it, doesn't mark `valueChanged` (matrixInput.properties).
A result reads as the principle cases do: `shows` is what the document shows, where a matrix input
is `[]`, since it draws nothing `shows` reads, and its value is shown as a matrix,
`\begin{bmatrix} a & b \end{bmatrix}`, a blank as `＿`.

## The value

### matrixInput.value: a grid of boxes, each a math, whose value is the matrix they make

**Statement.** A `<matrixInput>` is a grid of boxes, `numRows` rows of `numColumns`, each box
holding a math as a math input's box does. Its value is the matrix of what the boxes hold, row by
row, a blank in each empty box. Written with nothing else, it is one empty box: its value is the
1×1 matrix of a blank, and `numRows` and `numColumns` are `1`. With no rows, its value is the empty
matrix.

```yaml case
name: one empty box, and its value is the 1×1 matrix of a blank
doenetML: |
    <matrixInput name="mi"/>
    <p name="p">$mi|$mi.value|$mi.numRows $mi.numColumns|$mi.text</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} ＿ \\end{bmatrix}|\\begin{bmatrix} ＿ \\end{bmatrix}|1 1|[[＿]]",
                },
            ],
    }
steps:
    - {
          do: reload,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} ＿ \\end{bmatrix}|\\begin{bmatrix} ＿ \\end{bmatrix}|1 1|[[＿]]",
                          },
                      ],
              },
      }
```

```yaml case
name: a reader types into a box, which is an entry of the value once entered, in an extend too
doenetML: <matrixInput name="mi" numColumns="2"/><matrixInput name="e" extend="$mi"/><p name="p">$mi.text|$mi.immediateValue|$e.text</p>
expect: { showsOf: [{ name: p, shows: "[[＿, ＿]]|\\begin{bmatrix} ＿ & ＿ \\end{bmatrix}|[[＿, ＿]]" }] }
steps:
    - { do: editMath, name: mi, box: [1, 2], value: "x", expect: { showsOf: [{ name: p, shows: "[[＿, ＿]]|\\begin{bmatrix} ＿ & x \\end{bmatrix}|[[＿, ＿]]" }] } }
    - { do: typeMath, name: mi, box: [1, 2], value: "x", expect: { showsOf: [{ name: p, shows: "[[＿, x]]|\\begin{bmatrix} ＿ & x \\end{bmatrix}|[[＿, x]]" }] } }
    - { do: typeMath, name: e, box: [1, 1], value: "y+1", expect: { showsOf: [{ name: p, shows: "[[y + 1, x]]|\\begin{bmatrix} y + 1 & x \\end{bmatrix}|[[y + 1, x]]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[[y + 1, x]]|\\begin{bmatrix} y + 1 & x \\end{bmatrix}|[[y + 1, x]]" }] } }
expectedFailures:
    cells:
        ref: "#5820"
        reason: "what is typed isn't in the immediate value until it is entered"
        fails:
            - 'after step 1 (editMath): p shows'
```

```yaml case
name: an edit in a box whose value changes to it from elsewhere is gone, and doesn't come back when its case, withheld, is shown again
principle: SAVING-2.4
doenetML: |
    <booleanInput name="b" prefill="true"/><matrixInput name="x" prefill="1"/><conditionalContent condition="$b"><matrixInput name="w" bindValueTo="$x"/></conditionalContent><p name="p">$x.text</p>
expect: { showsOf: [{ name: p, shows: "[[1]]" }] }
steps:
    - { do: typeMath, name: w, box: [1, 1], value: "4", expect: { showsOf: [{ name: p, shows: "[[4]]" }] } }
    - { do: editMath, name: w, box: [1, 1], value: "6", expect: { showsOf: [{ name: p, shows: "[[4]]" }] } }
    - { do: typeMath, name: x, box: [1, 1], value: "6", expect: { showsOf: [{ name: p, shows: "[[6]]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[[6]]" }] } }
    - { do: typeMath, name: x, box: [1, 1], value: "4", expect: { showsOf: [{ name: p, shows: "[[4]]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[[4]]" }] } }
    - { do: setBoolean, name: b, value: true, expect: { references: [{ ref: $w.text, value: "[[4]]" }], showsOf: [{ name: p, shows: "[[4]]" }] } }
    - { do: reload, expect: { references: [{ ref: $w.text, value: "[[4]]" }], showsOf: [{ name: p, shows: "[[4]]" }] } }
expectedFailures:
    cells:
        ref: "#4938"
        reason: "a warning at the input bound to another"
        fails:
            - 'after the load: unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 1 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 2 (editMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 3 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 4 (setBoolean): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 5 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 6 (reload): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 7 (setBoolean): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
            - 'after step 8 (reload): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"w\" bindValueTo=\"$x\"/>"'
```

### matrixInput.prefill: bound to nothing, the boxes start from `prefill`, cut or filled out to `numRows` and `numColumns`

**Statement.** Bound to nothing, the boxes start from `prefill`, read as a `<math>` reads text, or
as LaTeX with `format="latex"`. A matrix fills the grid row by row; a tuple or a vector, `(a,b)` or
`⟨a,b⟩`, is a column; its transpose, `(a,b)^T` or `(a,b)'`, is a row; any other math is one box.
The grid is the prefill's size unless `numRows` or `numColumns` is written: a larger size adds boxes
holding `defaultEntry`, empty when it isn't written; a smaller one shows the first rows and columns
of the prefill. A prefill may be a reference to a value, as `prefill="$M"` of a `<matrix>`. One that can't
be read (`(1,2`) is an error at the attribute, read as not written (DIAGNOSTICS-2.8). A
reload keeps what the boxes hold (SAVING-2.1).

```yaml case
name: a prefill fills the grid, a vector as a column and its transpose as a row, cut or filled out to the size written
doenetML: |
    <matrixInput name="a" prefill="(a,b)"/><matrixInput name="b" prefill="⟨a,b⟩"/><matrixInput name="c" prefill="(a,b)^T"/><matrixInput name="d" prefill="(a,b)'"/>
    <matrixInput name="e" format="latex" prefill="\begin{matrix}a & b\\c & d\end{matrix}"/><matrixInput name="k" prefill="x+y"/>
    <matrixInput name="g" prefill="(a,b)" numRows="3" numColumns="2"/><matrixInput name="h" prefill="(a,b)" numRows="3" numColumns="2" defaultEntry="0"/>
    <matrixInput name="j" numRows="2" numColumns="3" defaultEntry="1"/><matrixInput name="i" format="latex" prefill="\begin{matrix}a & b\\c & d\end{matrix}" numRows="1" numColumns="1"/>
    <p name="p">$a|$b|$c|$d</p><p name="q">$e|$k|$g|$h</p><p name="r">$j|$i|$a.numRows $a.numColumns|$c.numRows $c.numColumns|$i.numRows $i.numColumns</p>
expect:
    showsOf:
        - {
              name: p,
              shows: "\\begin{bmatrix} a \\ b \\end{bmatrix}|\\begin{bmatrix} a \\ b \\end{bmatrix}|\\begin{bmatrix} a & b \\end{bmatrix}|\\begin{bmatrix} a & b \\end{bmatrix}",
          }
        - {
              name: q,
              shows: "\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} x + y \\end{bmatrix}|\\begin{bmatrix} a & ＿ \\ b & ＿ \\ ＿ & ＿ \\end{bmatrix}|\\begin{bmatrix} a & 0 \\ b & 0 \\ 0 & 0 \\end{bmatrix}",
          }
        - {
              name: r,
              shows: "\\begin{bmatrix} 1 & 1 & 1 \\ 1 & 1 & 1 \\end{bmatrix}|\\begin{bmatrix} a \\end{bmatrix}|2 1|1 2|1 1",
          }
steps:
    - do: reload
      expect:
          showsOf:
              - {
                    name: p,
                    shows: "\\begin{bmatrix} a \\ b \\end{bmatrix}|\\begin{bmatrix} a \\ b \\end{bmatrix}|\\begin{bmatrix} a & b \\end{bmatrix}|\\begin{bmatrix} a & b \\end{bmatrix}",
                }
              - {
                    name: r,
                    shows: "\\begin{bmatrix} 1 & 1 & 1 \\ 1 & 1 & 1 \\end{bmatrix}|\\begin{bmatrix} a \\end{bmatrix}|2 1|1 2|1 1",
                }
```

```yaml case
name: a prefill may be a reference to a matrix
doenetML: |
    <matrix name="M"><row>1 2 3</row><row>4 5 6</row></matrix>
    <matrixInput name="f" prefill="$M"/><matrixInput name="i" prefill="$M" numRows="1" numColumns="2"/>
    <p name="p">$f|$i|$f.numRows $f.numColumns</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} 1 & 2 & 3 \\ 4 & 5 & 6 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\end{bmatrix}|2 3",
                },
            ],
    }
```

```yaml case
name: a prefill that can't be read is an error at the attribute
principle: DIAGNOSTICS-2.8
doenetML: |
    <matrixInput name="m" prefill="(1,2"/><p name="p">$m</p>
expect: { showsOf: [{ name: p, shows: '\begin{bmatrix} ＿ \end{bmatrix}' }], diagnostics: [{ level: error, marks: 'prefill="(1,2"' }] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "no error at the attribute"
        fails:
            - 'after the load: no error at "prefill=\"(1,2\""'
    cells:
        ref: "#5234"
        reason: "a warning at the attribute, with no error box"
        fails:
            - 'after the load: no error at "prefill=\"(1,2\""'
            - 'after the load: unexpected warning cells-bad-math at "prefill=\"(1,2\""'
```

## Its size

### matrixInput.size: adding or removing a row or a column keeps what each box holds, and a box removed comes back with what it held

**Statement.** Setting `numRows` or `numColumns`, as the size controls do, adds rows at the bottom
and columns at the right, or removes them from there; the controls stop at one row and one
column. A box that stays keeps what it holds. A box
added holds `defaultEntry`, empty when it isn't written, unless it was there before: a box removed
and added again holds what it held, also a box of the prefill that the size written cut off. A
size may be `0`, and the value is then the empty matrix. A reload keeps the size and what each box
holds (SAVING-2.1).

```yaml case
name: a row or a column removed and added again holds what it held, and a reload keeps the size
doenetML: |
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}a & b\\c & d\end{matrix}"/>
    <matrixInput name="mc" format="latex" prefill="\begin{matrix}a & b\\c & d\end{matrix}" numRows="1" numColumns="1" defaultEntry="0"/>
    <updateValue name="r1" target="$mi.numRows" newValue="1"/>
    <updateValue name="r3" target="$mi.numRows" newValue="3"/>
    <updateValue name="c1" target="$mi.numColumns" newValue="1"/>
    <updateValue name="c3" target="$mi.numColumns" newValue="3"/>
    <updateValue name="r0" target="$mi.numRows" newValue="0"/>
    <updateValue name="g" target="$mc.numRows" newValue="3"/>
    <p name="p">$mi|$mi.numRows $mi.numColumns</p><p name="q">$mc</p>
expect:
    showsOf:
        - {
              name: p,
              shows: "\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|2 2",
          }
        - { name: q, shows: "\\begin{bmatrix} a \\end{bmatrix}" }
steps:
    - {
          do: click,
          name: r1,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a & b \\end{bmatrix}|1 2",
                          },
                      ],
              },
      }
    - {
          do: click,
          name: c1,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a \\end{bmatrix}|1 1",
                          },
                      ],
              },
      }
    - {
          do: click,
          name: r3,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a \\ c \\ ＿ \\end{bmatrix}|3 1",
                          },
                      ],
              },
      }
    - do: click
      name: c3
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a & b & ＿ \\ c & d & ＿ \\ ＿ & ＿ & ＿ \\end{bmatrix}|3 3",
                      },
                  ],
          }
    - do: reload
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a & b & ＿ \\ c & d & ＿ \\ ＿ & ＿ & ＿ \\end{bmatrix}|3 3",
                      },
                  ],
          }
    - {
          do: click,
          name: r0,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} \\end{bmatrix}|0 3",
                          },
                      ],
              },
      }
    - do: click
      name: r3
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a & b & ＿ \\ c & d & ＿ \\ ＿ & ＿ & ＿ \\end{bmatrix}|3 3",
                      },
                  ],
          }
    - {
          do: click,
          name: g,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: q,
                              shows: "\\begin{bmatrix} a \\ c \\ 0 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: reload,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: q,
                              shows: "\\begin{bmatrix} a \\ c \\ 0 \\end{bmatrix}",
                          },
                      ],
              },
      }
```

```yaml case
name: what a reader types in a box is kept as the reader adds and removes rows and columns
doenetML: <matrixInput name="mi" prefill="(a,b)"/><matrixInput name="d" defaultEntry="0"/><p name="p">$mi.text $d.text</p>
expect: { showsOf: [{ name: p, shows: "[[a], [b]] [[0]]" }] }
steps:
    - { do: addColumn, name: mi, expect: { showsOf: [{ name: p, shows: "[[a, ＿], [b, ＿]] [[0]]" }] } }
    - { do: typeMath, name: mi, box: [2, 2], value: "d", expect: { showsOf: [{ name: p, shows: "[[a, ＿], [b, d]] [[0]]" }] } }
    - { do: removeRow, name: mi, expect: { showsOf: [{ name: p, shows: "[[a, ＿]] [[0]]" }] } }
    - { do: typeMath, name: mi, box: [1, 1], value: "e", expect: { showsOf: [{ name: p, shows: "[[e, ＿]] [[0]]" }] } }
    - { do: addRow, name: mi, expect: { showsOf: [{ name: p, shows: "[[e, ＿], [b, d]] [[0]]" }] } }
    - { do: addRow, name: d, expect: { showsOf: [{ name: p, shows: "[[e, ＿], [b, d]] [[0], [0]]" }] } }
    - { do: typeMath, name: d, box: [1, 1], value: "7", expect: { showsOf: [{ name: p, shows: "[[e, ＿], [b, d]] [[7], [0]]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[[e, ＿], [b, d]] [[7], [0]]" }] } }
expectedFailures:
    js:
        ref: "#5819"
        reason: "a prefilled entry whose row was removed is lost at the reload"
        fails:
            - 'after step 8 (reload): p shows'
```

### matrixInput.size-reference: a size written as a reference follows it, and a resize writes it back

**Statement.** `numRows` and `numColumns` written as references follow them: a change to the value
referenced resizes the grid, as above. A size that is no number, as a blank, is `0`. Adding or
removing a row or a column writes the new size back to what the size is written from, as any
change travels back (INTERACTION-1.2).

```yaml case
name: a size from an input follows it, and a resize writes the input
principle: INTERACTION-1.2
doenetML: |
    <mathInput name="n"/><mathInput name="m" prefill="2"/>
    <matrixInput name="mi" prefill="(a,b)" numRows="$n" numColumns="$m"/>
    <updateValue name="r3" target="$mi.numRows" newValue="3"/>
    <p name="p">$mi|$mi.numRows $mi.numColumns|$n $m</p>
expect:
    {
        showsOf:
            [{ name: p, shows: "\\begin{bmatrix} \\end{bmatrix}|0 2|＿ 2" }],
    }
steps:
    - {
          do: typeMath,
          name: n,
          value: "2",
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a & ＿ \\ b & ＿ \\end{bmatrix}|2 2|2 2",
                          },
                      ],
              },
      }
    - do: click
      name: r3
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a & ＿ \\ b & ＿ \\ ＿ & ＿ \\end{bmatrix}|3 2|3 2",
                      },
                  ],
          }
    - {
          do: typeMath,
          name: m,
          value: "1",
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a \\ b \\ ＿ \\end{bmatrix}|3 1|3 1",
                          },
                      ],
              },
      }
    - {
          do: reload,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a \\ b \\ ＿ \\end{bmatrix}|3 1|3 1",
                          },
                      ],
              },
      }
```

## Bound to a value

### matrixInput.bound: bound to a math, its boxes are the math's entries, and a resize changes the math's size

**Statement.** A matrix input bound to a math (INTERACTION-1.1), by `bindValueTo` or a reference
child, shows the math's entries as a prefill would be shown: a matrix as it is, a tuple or a
vector as a column, its transpose as a row, anything else in one box. Its size is the math's:
`numRows`, `numColumns` and `prefill` aren't used. It follows the math as it changes. Adding or
removing a row or a column changes the math's size, as a math takes a value of another size
(INTERACTION-1.6): a tuple stays a tuple while it has one column, its transpose while it has one
row, and becomes a matrix otherwise, a new entry holding `defaultEntry`, a blank when it isn't
written. A matrix
input bound to another one resizes that one.

```yaml case
name: bound to a math input, its boxes are the tuple's entries, and a resize makes the tuple longer or a matrix
doenetML: |
    <mathInput name="y" prefill="(a,b)"/><mathInput name="x" prefill="(a,b)^T"/>
    <matrixInput name="my" bindValueTo="$y" numRows="7" numColumns="5"/><matrixInput name="mx" bindValueTo="$x"/>
    <updateValue name="u" target="$my.numRows" newValue="3"/><updateValue name="v" target="$my.numColumns" newValue="2"/>
    <updateValue name="w" target="$mx.numColumns" newValue="3"/>
    <p name="p">$my|$y|$my.numRows $my.numColumns</p><p name="q">$mx|$x</p>
expect:
    showsOf:
        - {
              name: p,
              shows: "\\begin{bmatrix} a \\ b \\end{bmatrix}|( a, b )|2 1",
          }
        - {
              name: q,
              shows: "\\begin{bmatrix} a & b \\end{bmatrix}|( a, b )^{T}",
          }
steps:
    - {
          do: click,
          name: u,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a \\ b \\ ＿ \\end{bmatrix}|( a, b, ＿ )|3 1",
                          },
                      ],
              },
      }
    - do: click
      name: v
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a & ＿ \\ b & ＿ \\ ＿ & ＿ \\end{bmatrix}|\\begin{bmatrix} a & ＿ \\ b & ＿ \\ ＿ & ＿ \\end{bmatrix}|3 2",
                      },
                  ],
          }
    - {
          do: click,
          name: w,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: q,
                              shows: "\\begin{bmatrix} a & b & ＿ \\end{bmatrix}|( a, b, ＿ )^{T}",
                          },
                      ],
              },
      }
    - {
          do: typeMath,
          name: y,
          value: "(c,d)",
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} c \\ d \\end{bmatrix}|( c, d )|2 1",
                          },
                      ],
              },
      }
    - do: reload
      expect:
          showsOf:
              - {
                    name: p,
                    shows: "\\begin{bmatrix} c \\ d \\end{bmatrix}|( c, d )|2 1",
                }
              - {
                    name: q,
                    shows: "\\begin{bmatrix} a & b & ＿ \\end{bmatrix}|( a, b, ＿ )^{T}",
                }
```

```yaml case
name: bound to a math holding a matrix, a resize changes the math's size
doenetML: |
    <math name="m0" format="latex">\begin{matrix}a &amp; b\\c &amp; d\end{matrix}</math>
    <matrixInput name="mi" bindValueTo="$m0"/>
    <updateValue name="r3" target="$mi.numRows" newValue="3"/><updateValue name="c1" target="$mi.numColumns" newValue="1"/>
    <p name="p">$mi|$m0|$mi.numRows $mi.numColumns</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|2 2",
                },
            ],
    }
steps:
    - do: click
      name: r3
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a & b \\ c & d \\ ＿ & ＿ \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\ ＿ & ＿ \\end{bmatrix}|3 2",
                      },
                  ],
          }
    - do: click
      name: c1
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a \\ c \\ ＿ \\end{bmatrix}|\\begin{bmatrix} a \\ c \\ ＿ \\end{bmatrix}|3 1",
                      },
                  ],
          }
    - do: reload
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} a \\ c \\ ＿ \\end{bmatrix}|\\begin{bmatrix} a \\ c \\ ＿ \\end{bmatrix}|3 1",
                      },
                  ],
          }
```

```yaml case
name: bound to a math holding a tuple, a resize makes the tuple longer
principle: INTERACTION-1.6
doenetML: |
    <math name="t">(a,b)</math><matrixInput name="mt" bindValueTo="$t"/>
    <updateValue name="u" target="$mt.numRows" newValue="3"/>
    <p name="p">$mt|$t</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} a \\ b \\end{bmatrix}|( a, b )",
                },
            ],
    }
steps:
    - {
          do: click,
          name: u,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} a \\ b \\ ＿ \\end{bmatrix}|( a, b, ＿ )",
                          },
                      ],
              },
      }
```

```yaml case
name: bound by a reference child, its boxes are the math's entries and its size the math's
doenetML: |
    <mathInput name="x" prefill="(a,b)"/><mathInput name="n" prefill="7"/>
    <matrixInput name="m" numRows="$n">$x</matrixInput><matrixInput name="k"><math>(c,d)^T</math></matrixInput>
    <p name="p">$m|$m.numRows $m.numColumns|$k</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} a \\ b \\end{bmatrix}|2 1|\\begin{bmatrix} c & d \\end{bmatrix}",
                },
            ],
    }
steps:
    - {
          do: typeMath,
          name: x,
          value: "(e,f,g)",
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} e \\ f \\ g \\end{bmatrix}|3 1|\\begin{bmatrix} c & d \\end{bmatrix}",
                          },
                      ],
              },
      }
expectedFailures:
    cells:
        ref: "#4937"
        reason: "a reference child binds nothing: the boxes are empty, sized by numRows"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: bound to another matrix input, a resize resizes that one
doenetML: |
    <matrixInput name="a" prefill="(1,2)"/><matrixInput name="b" bindValueTo="$a"/>
    <updateValue name="v" target="$b.numColumns" newValue="2"/>
    <p name="p">$a|$b</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} 1 \\ 2 \\end{bmatrix}|\\begin{bmatrix} 1 \\ 2 \\end{bmatrix}",
                },
            ],
    }
steps:
    - do: click
      name: v
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} 1 & ＿ \\ 2 & ＿ \\end{bmatrix}|\\begin{bmatrix} 1 & ＿ \\ 2 & ＿ \\end{bmatrix}",
                      },
                  ],
          }
    - do: reload
      expect:
          {
              showsOf:
                  [
                      {
                          name: p,
                          shows: "\\begin{bmatrix} 1 & ＿ \\ 2 & ＿ \\end{bmatrix}|\\begin{bmatrix} 1 & ＿ \\ 2 & ＿ \\end{bmatrix}",
                      },
                  ],
          }
expectedFailures:
    cells:
        ref: "#4938"
        reason: "a resize of a matrix input bound to another one changes nothing"
        fails:
            - 'after the load: unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"v\" target=\"$b.numColumns\" newValue=\"2\"/>"'
            - "after step 2 (reload): p shows"
            - 'after step 2 (reload): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
```

```yaml case
name: a row added to one bound to a math holds defaultEntry
doenetML: |
    <mathInput name="y" prefill="(a,b)"/><matrixInput name="m" bindValueTo="$y" defaultEntry="0"/><updateValue name="u" target="$m.numRows" newValue="3"/><p name="p">$y</p>
    <mathInput name="y2" prefill="(a,b)"/><matrixInput name="m2" bindValueTo="$y2"/><updateValue name="u2" target="$m2.numRows" newValue="3"/><p name="p2">$y2</p>
expect: { showsOf: [{ name: p, shows: "(a,b)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(a,b,0)" }] } }
    - { do: click, name: u2, expect: { showsOf: [{ name: p2, shows: "(a,b,＿)" }] } }
expectedFailures:
    cells:
        ref: "#5249"
        reason: "the new entry is a blank"
        fails:
            - "after step 1 (click): p shows"
```

```yaml case
name: what a reader types in a box of an input bound to a math goes back to the math
doenetML: |
    <math name="m" format="latex">\begin{matrix}a & b\\c & d\end{matrix}</math><math name="t">(a,b)</math><math name="v">(a,b)^T</math>
    <matrixInput name="mm" bindValueTo="$m" numRows="7"/><matrixInput name="mt" bindValueTo="$t"/><matrixInput name="mv" bindValueTo="$v"/><p name="p">$m.text $t.text $v.text</p>
expect: { showsOf: [{ name: p, shows: "[[a, b], [c, d]] ( a, b ) ( a, b )^T" }] }
steps:
    - { do: typeMath, name: mm, box: [2, 1], value: "x", expect: { showsOf: [{ name: p, shows: "[[a, b], [x, d]] ( a, b ) ( a, b )^T" }] } }
    - { do: typeMath, name: mt, box: [1, 1], value: "x", expect: { showsOf: [{ name: p, shows: "[[a, b], [x, d]] ( x, b ) ( a, b )^T" }] } }
    - { do: typeMath, name: mv, box: [1, 2], value: "x", expect: { showsOf: [{ name: p, shows: "[[a, b], [x, d]] ( x, b ) ( a, x )^T" }] } }
    - { do: addRow, name: mt, expect: { showsOf: [{ name: p, shows: "[[a, b], [x, d]] ( x, b, ＿ ) ( a, x )^T" }] } }
    - { do: typeMath, name: mt, box: [3, 1], value: "c", expect: { showsOf: [{ name: p, shows: "[[a, b], [x, d]] ( x, b, c ) ( a, x )^T" }] } }
    - { do: addColumn, name: mt, expect: { showsOf: [{ name: p, shows: "[[a, b], [x, d]] [[x, ＿], [b, ＿], [c, ＿]] ( a, x )^T" }] } }
```

```yaml case
name: what a reader types in a box of an input bound to a matrix goes to the matrix, to the last of several maths in it, and what is bound to an entry follows
principle: [INTERACTION-1.2, NAMES-1.3, REFERENCES-1.7]
doenetML: |
    <matrix name="M"><row>a b</row><row>c d</row></matrix><matrixInput name="mi" bindValueTo="$M"/><matrix name="N"><math name="x">1</math><math name="y">2</math></matrix><matrixInput name="ni" bindValueTo="$N"/>
    <matrixInput name="f" numRows="2"/><mathInput name="e" bindValueTo="$f[2][1]"/><p name="p">$M|$x $y|$e</p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|1 2|＿" }], diagnostics: [{ level: warning, marks: '<matrix name="N"><math name="x">1</math><math name="y">2</math></matrix>' }, { level: info, marks: '$f[2][1]' }] }
steps:
    - { do: typeMath, name: mi, box: [1, 1], value: "1", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & b \\ c & d \\end{bmatrix}|1 2|＿" }] } }
    - { do: typeMath, name: mi, box: [2, 2], value: "5", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & b \\ c & 5 \\end{bmatrix}|1 2|＿" }] } }
    - { do: typeMath, name: ni, box: [1, 1], value: "7", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & b \\ c & 5 \\end{bmatrix}|1 7|＿" }] } }
    - { do: typeMath, name: f, box: [2, 1], value: "9", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & b \\ c & 5 \\end{bmatrix}|1 7|9" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$f[2][1]"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$f[2][1]"'
```

```yaml case
name: bound to a math, a box removed and added again holds what it held, down to no rows
principle: matrixInput.size
doenetML: |
    <math name="t">(a,b)</math><math name="m" format="latex">\begin{matrix}a &amp; b\\c &amp; d\end{matrix}</math><matrixInput name="mt" bindValueTo="$t"/><matrixInput name="mm" bindValueTo="$m"/>
    <updateValue name="r0" target="$mm.numRows" newValue="0"/><updateValue name="r2" target="$mm.numRows" newValue="2"/><p name="p">$t.text $mm.text</p>
expect: { showsOf: [{ name: p, shows: "( a, b ) [[a, b], [c, d]]" }] }
steps:
    - { do: addRow, name: mt, expect: { showsOf: [{ name: p, shows: "( a, b, ＿ ) [[a, b], [c, d]]" }] } }
    - { do: typeMath, name: mt, box: [3, 1], value: "q", expect: { showsOf: [{ name: p, shows: "( a, b, q ) [[a, b], [c, d]]" }] } }
    - { do: removeRow, name: mt, expect: { showsOf: [{ name: p, shows: "( a, b ) [[a, b], [c, d]]" }] } }
    - { do: addRow, name: mt, expect: { showsOf: [{ name: p, shows: "( a, b, q ) [[a, b], [c, d]]" }] } }
    - { do: click, name: r0, expect: { references: [{ ref: $mm.numRows, value: 0 }] } }
    - { do: click, name: r2, expect: { showsOf: [{ name: p, shows: "( a, b, q ) [[a, b], [c, d]]" }] } }
```

```yaml case
name: a vector, an angle-bracket vector or a transposed tuple stays one as it grows and is typed in, and becomes a matrix with a second row and column
doenetML: |
    <math name="v" createVectors>(a,b)</math><math name="w">⟨a,b⟩</math><math name="x">(a,b)'</math><math name="y">(a,b)^T</math>
    <matrixInput name="iv" bindValueTo="$v"/><matrixInput name="iw" bindValueTo="$w"/><matrixInput name="ix" bindValueTo="$x"/><matrixInput name="iy" bindValueTo="$y"/><p name="p">$v.text|$w.text|$x.text|$y.text</p>
expect: { showsOf: [{ name: p, shows: "( a, b )|⟨ a, b ⟩|( a, b )'|( a, b )^T" }] }
steps:
    - { do: addRow, name: iv, expect: { showsOf: [{ name: p, shows: "( a, b, ＿ )|⟨ a, b ⟩|( a, b )'|( a, b )^T" }] } }
    - { do: addRow, name: iw, expect: {} }
    - { do: typeMath, name: iw, box: [3, 1], value: "q", expect: { showsOf: [{ name: p, shows: "( a, b, ＿ )|⟨ a, b, q ⟩|( a, b )'|( a, b )^T" }] } }
    - { do: addColumn, name: ix, expect: {} }
    - { do: typeMath, name: ix, box: [1, 3], value: "q", expect: { showsOf: [{ name: p, shows: "( a, b, ＿ )|⟨ a, b, q ⟩|( a, b, q )'|( a, b )^T" }] } }
    - { do: removeColumn, name: ix, expect: { showsOf: [{ name: p, shows: "( a, b, ＿ )|⟨ a, b, q ⟩|( a, b )'|( a, b )^T" }] } }
    - { do: addRow, name: iy, expect: { showsOf: [{ name: p, shows: "( a, b, ＿ )|⟨ a, b, q ⟩|( a, b )'|[[a, b], [＿, ＿]]" }] } }
```

```yaml case
name: a reference to a matrix written in the input binds it too
principle: INTERACTION-1.1
doenetML: <matrix name="M"><row>a b</row></matrix><matrixInput name="mi">$M</matrixInput><matrixInput name="mj">$M.matrix</matrixInput><p name="p">$mi.text $mj.text</p>
expect: { showsOf: [{ name: p, shows: "[[a, b]] [[a, b]]" }] }
steps:
    - { do: typeMath, name: mj, box: [1, 1], value: "1", expect: { showsOf: [{ name: p, shows: "[[1, b]] [[1, b]]" }] } }
expectedFailures:
    cells:
        ref: "#4937"
        reason: "it has one blank box"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
```

### matrixInput.bound-fixed-size: bound to a vector or a matrix, it has no size controls

**Statement.** A `<vector>` keeps its dimension (INTERACTION-1.6) and a `<matrix>` its size, and
nothing bound to one can change it, so a matrix input bound to one shows its entries and doesn't
draw its size controls. Unless `showSizeControls="false"` is written, an info at the input, at load,
says why. An action that sets its size can never work: an error at load, at the action
(ACTIONS-1.4).

```yaml case
name: bound to a vector or a matrix, there is an info that its size controls aren't drawn, unless showSizeControls is written false, and an action that sets its size is an error at load
principle: ACTIONS-1.4
doenetML: |
    <vector name="v">(5,6)</vector><matrix name="M"><row>1 2</row></matrix>
    <matrixInput name="mv" bindValueTo="$v"/><matrixInput name="mm" bindValueTo="$M"/><matrixInput name="mq" bindValueTo="$v" showSizeControls="false"/><matrixInput name="free" prefill="1"/>
    <updateValue name="u" target="$mv.numRows" newValue="3"/><updateValue name="w" target="$free.numRows" newValue="3"/>
    <p name="p">$mv.numRows $free.numRows</p>
expect:
    showsOf: [{ name: p, shows: "2 1" }]
    diagnostics:
        - { level: info, marks: '<matrixInput name="mv" bindValueTo="$v"/>' }
        - { level: info, marks: '<matrixInput name="mm" bindValueTo="$M"/>' }
        - { level: error, marks: '<updateValue name="u" target="$mv.numRows" newValue="3"/>' }
steps:
    - { do: click, name: w, expect: { showsOf: [{ name: p, shows: "2 3" }] } }
expectedFailures:
    js:
        ref: "#5249"
        reason: "no diagnostic at load"
        fails:
            - 'no info at "<matrixInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'no info at "<matrixInput name=\"mm\" bindValueTo=\"$M\"/>"'
            - 'no error at "<updateValue name=\"u\" target=\"$mv.numRows\" newValue=\"3\"/>"'
    cells:
        ref: "#5249"
        reason: "no diagnostic at load"
        fails:
            - 'no info at "<matrixInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'no info at "<matrixInput name=\"mm\" bindValueTo=\"$M\"/>"'
            - 'no error at "<updateValue name=\"u\" target=\"$mv.numRows\" newValue=\"3\"/>"'
```

```yaml case
name: bound to a vector or a matrix, its size controls aren't drawn, and bound to a math they are
doenetML: |
    <vector name="v">(1,2)</vector><matrix name="M"><row>1 2</row></matrix><math name="m">(1,2)</math><matrixInput name="a">$v</matrixInput><matrixInput name="b" bindValueTo="$M"/><matrixInput name="c">$m</matrixInput><matrixInput name="d" bindValueTo="$m" showSizeControls="false"/>
expect:
    renders: { a: { sizeControls: false }, b: { sizeControls: false }, c: { sizeControls: true }, d: { sizeControls: false } }
    diagnostics:
        - { level: info, marks: '<matrixInput name="a">$v</matrixInput>' }
        - { level: info, marks: '<matrixInput name="b" bindValueTo="$M"/>' }
expectedFailures:
    js:
        ref: "#5249"
        reason: "they are drawn, and there is no info at load"
        fails:
            - 'after the load: renders a: sizeControls'
            - 'after the load: renders b: sizeControls'
            - 'after the load: no info at "<matrixInput name=\"a\">$v</matrixInput>"'
            - 'after the load: no info at "<matrixInput name=\"b\" bindValueTo=\"$M\"/>"'
    cells:
        ref: "#5249"
        reason: "they are drawn, and there is no info at load"
        fails:
            - 'after the load: renders a: sizeControls'
            - 'after the load: renders b: sizeControls'
            - 'after the load: no info at "<matrixInput name=\"a\">$v</matrixInput>"'
            - 'after the load: no info at "<matrixInput name=\"b\" bindValueTo=\"$M\"/>"'
```

## Reading what is typed

### matrixInput.reading-settings: `splitSymbols`, `functionSymbols` and `parseScientificNotation` read each box

**Statement.** Each box reads what it holds as a math input with the same settings does
(mathInput.reading-settings): `splitSymbols="false"` keeps `xy` one symbol, `functionSymbols`
names the symbols applied to what follows in parentheses (`f` and `g` when it isn't written), and
`parseScientificNotation` reads `5E+1` as `50`. The prefill is read with them too.

```yaml case
name: the reading settings read the prefill and each box
doenetML: |
    <math name="vn">x2</math><math name="ns" splitSymbols="false">xyz</math>
    <matrixInput name="a" bindValueTo="$vn"/><matrixInput name="b" splitSymbols="false" bindValueTo="$ns"/>
    <matrixInput name="c" prefill="5E+1"/><matrixInput name="d" prefill="5E+1" parseScientificNotation/>
    <matrixInput name="f" prefill="xy" splitSymbols="false"/><matrixInput name="g" prefill="xy"/>
    <p name="p">$a|$b|$c|$d</p><p name="q">$f|$g|$c.text|$d.text</p>
expect:
    showsOf:
        - {
              name: p,
              shows: "\\begin{bmatrix} \\operatorname{x2} \\end{bmatrix}|\\begin{bmatrix} \\operatorname{xyz} \\end{bmatrix}|\\begin{bmatrix} 5 E + 1 \\end{bmatrix}|\\begin{bmatrix} 50 \\end{bmatrix}",
          }
        - {
              name: q,
              shows: "\\begin{bmatrix} \\operatorname{xy} \\end{bmatrix}|\\begin{bmatrix} x y \\end{bmatrix}|[[5 E + 1]]|[[50]]",
          }
```

```yaml case
name: the reading settings read what is typed in a box
doenetML: |
    <matrixInput name="a"/><matrixInput name="b" splitSymbols="false"/><matrixInput name="c"/><matrixInput name="d" parseScientificNotation/><p name="p">$a.text $b.text $c.text $d.text</p>
expect: { showsOf: [{ name: p, shows: "[[＿]] [[＿]] [[＿]] [[＿]]" }] }
steps:
    - { do: typeMath, name: a, box: [1, 1], value: "xy", expect: { showsOf: [{ name: p, shows: "[[x y]] [[＿]] [[＿]] [[＿]]" }] } }
    - { do: typeMath, name: b, box: [1, 1], value: "xy", expect: { showsOf: [{ name: p, shows: "[[x y]] [[xy]] [[＿]] [[＿]]" }] } }
    - { do: typeMath, name: c, box: [1, 1], value: "2x-3E+2", expect: { showsOf: [{ name: p, shows: "[[x y]] [[xy]] [[2 x - 3 E + 2]] [[＿]]" }] } }
    - { do: typeMath, name: d, box: [1, 1], value: "2x-3E+2", expect: { showsOf: [{ name: p, shows: "[[x y]] [[xy]] [[2 x - 3 E + 2]] [[2 x - 300]]" }] } }
```

## Properties

### matrixInput.properties: its size, its value as a matrix and as text, and its attributes as written

**Statement.** `$mi.numRows` and `$mi.numColumns` are its size, and `$mi.value` and `$mi.matrix`
its value (matrixInput.value). `$mi.immediateValue` is the value while nothing is being typed
(INTERACTION-1.8). `$mi.text` is the value as text, a list of rows (`[[1, 2], [3, 4]]`).
`$mi.prefill`, `$mi.format`, `$mi.showSizeControls` (`true` when not written), `$mi.splitSymbols`,
`$mi.functionSymbols` and `$mi.parseScientificNotation` are what those attributes say
(PROPERTIES-2.1), and `$mi.label` its label. `valueChanged` and `immediateValueChanged` are `false`
before the reader changes anything, and a change from elsewhere, an `<updateValue>` of its
size or what it is bound to, marks neither (INTERACTION-1.8). A resize by the reader, with the size
controls, counts as an entry, and marks both.

```yaml case
name: the properties of a matrix input
doenetML: |
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"><label>A</label></matrixInput>
    <matrixInput name="mj" prefill="(1,2)" showSizeControls="false" splitSymbols="false" functionSymbols="h" parseScientificNotation/>
    <p name="p">$mi.matrix|$mi.immediateValue|$mi.text|$mi.label|$mi.format|$mi.showSizeControls</p>
    <p name="q">$mj.prefill|$mj.showSizeControls|$mj.splitSymbols|$mj.functionSymbols|$mj.parseScientificNotation|$mi.splitSymbols|$mi.functionSymbols</p>
expect:
    showsOf:
        - {
              name: p,
              shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|[[1, 2], [3, 4]]|A|latex|true",
          }
        - { name: q, shows: "( 1, 2 )|false|false|h|true|true|f, g" }
```

```yaml case
name: a resize from elsewhere marks nothing
principle: INTERACTION-1.8
doenetML: |
    <matrixInput name="mi" prefill="(a,b)"/><mathInput name="x" prefill="(c,d)"/><matrixInput name="mb" bindValueTo="$x"/>
    <updateValue name="u" target="$mi.numRows" newValue="3"/><updateValue name="v" target="$mb.numColumns" newValue="2"/>
    <p name="p">$mi.valueChanged $mi.immediateValueChanged $mb.valueChanged $mb.immediateValueChanged</p>
expect: { showsOf: [{ name: p, shows: "false false false false" }] }
steps:
    - {
          do: click,
          name: u,
          expect: { showsOf: [{ name: p, shows: "false false false false" }] },
      }
    - {
          do: typeMath,
          name: x,
          value: "(e,f)",
          expect: { showsOf: [{ name: p, shows: "false false false false" }] },
      }
    - {
          do: click,
          name: v,
          expect: { showsOf: [{ name: p, shows: "false false false false" }] },
      }
expectedFailures:
    js:
        ref: "#3631"
        reason: "a resize from elsewhere marks the input changed"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (click): p shows"
```

```yaml case
name: what a reader types in a box marks the immediate value changed, and an entry or a resize by the reader the value too, of that input alone
principle: INTERACTION-1.8
doenetML: |
    <matrixInput name="a"/><matrixInput name="b" bindValueTo="$a"/><matrixInput name="c" prefill="(x,y)"/>
    <p name="p">$a.valueChanged $a.immediateValueChanged|$b.valueChanged $b.immediateValueChanged|$c.valueChanged $c.immediateValueChanged</p>
expect: { showsOf: [{ name: p, shows: "false false|false false|false false" }] }
steps:
    - { do: editMath, name: a, box: [1, 1], value: "z", expect: { showsOf: [{ name: p, shows: "false true|false false|false false" }] } }
    - { do: typeMath, name: a, box: [1, 1], value: "z", expect: { showsOf: [{ name: p, shows: "true true|false false|false false" }] } }
    - { do: addRow, name: c, expect: { showsOf: [{ name: p, shows: "true true|false false|true true" }] } }
    - { do: typeMath, name: b, box: [1, 1], value: "w", expect: { showsOf: [{ name: p, shows: "true true|true true|true true" }] } }
expectedFailures:
    cells:
        ref: "#5820, #4938"
        reason: "immediateValueChanged stays false while typing, and there is a warning at the input bound to another"
        fails:
            - 'after the load: unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 1 (editMath): p shows'
            - 'after step 1 (editMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 2 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 3 (addRow): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 4 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
```

```yaml case
name: what a reader types in an input bound to another marks that input alone, bound to the other's immediate value too
principle: INTERACTION-1.8
doenetML: |
    <matrixInput name="a"/><matrixInput name="b" bindValueTo="$a"/><matrixInput name="c" prefill="(x,y)"/><matrixInput name="d" bindValueTo="$c.immediateValue"/>
    <p name="p">$a.text $a.valueChanged $a.immediateValueChanged|$b.valueChanged $b.immediateValueChanged|$c.text $c.valueChanged $c.immediateValueChanged|$d.valueChanged $d.immediateValueChanged</p>
expect: { showsOf: [{ name: p, shows: "[[＿]] false false|false false|[[x], [y]] false false|false false" }] }
steps:
    - { do: typeMath, name: b, box: [1, 1], value: "z", expect: { showsOf: [{ name: p, shows: "[[z]] false false|true true|[[x], [y]] false false|false false" }] } }
    - { do: typeMath, name: d, box: [2, 1], value: "w", expect: { showsOf: [{ name: p, shows: "[[z]] false false|true true|[[x], [w]] false false|true true" }] } }
expectedFailures:
    js:
        ref: "#3631"
        reason: "an input a bound input writes to is marked changed"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
    cells:
        ref: "#4938"
        reason: "a warning at each input bound to another"
        fails:
            - 'after the load: unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after the load: unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"d\" bindValueTo=\"$c.immediateValue\"/>"'
            - 'after step 1 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 1 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"d\" bindValueTo=\"$c.immediateValue\"/>"'
            - 'after step 2 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"b\" bindValueTo=\"$a\"/>"'
            - 'after step 2 (typeMath): unexpected warning cells-repeat-count-reads-iterations at "<matrixInput name=\"d\" bindValueTo=\"$c.immediateValue\"/>"'
```

## In an answer

### matrixInput.answer: an answer compares its value, the matrix

**Statement.** A matrix input in an `<answer>` gives the answer its value, the matrix
(ANSWERS-1.3), compared at the submission as any math response is (ANSWERS-1.1): it is correct
when the matrices are equal, of the same size, and a resize after the submission changes the
credit only at the next submission.

```yaml case
name: an answer compares the matrix, and a resize counts at the next submission
doenetML: |
    <matrix name="M"><row>1 2</row><row>3 4</row></matrix>
    <answer name="a"><matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/><award>$M</award></answer>
    <answer name="b"><matrixInput name="mj" numRows="2" numColumns="2"/><award>$M</award></answer>
    <updateValue name="u" target="$mi.numRows" newValue="1"/><updateValue name="v" target="$mi.numRows" newValue="2"/>
    <p name="p">$a.creditAchieved $b.creditAchieved|$a.submittedResponse</p>
expect: { showsOf: [{ name: p, shows: "0 0|＿" }] }
steps:
    - {
          do: submit,
          name: a,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "1 0|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: submit,
          name: b,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "1 0|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: click,
          name: u,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "1 0|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: submit,
          name: a,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "0 0|\\begin{bmatrix} 1 & 2 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: click,
          name: v,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "0 0|\\begin{bmatrix} 1 & 2 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: submit,
          name: a,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "1 0|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: reload,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "1 0|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}",
                          },
                      ],
              },
      }
```

```yaml case
name: the matrix a reader types is the response, and counts when it is submitted
doenetML: <answer name="a"><matrixInput name="mi" numRows="2"/><award><matrix><row>a</row><row>b</row></matrix></award></answer><p name="p">$a.creditAchieved $a.currentResponse $a.submittedResponse</p>
expect: { showsOf: [{ name: p, shows: "0 \\begin{bmatrix} ＿ \\ ＿ \\end{bmatrix} ＿" }] }
steps:
    - { do: typeMath, name: mi, box: [1, 1], value: "a", expect: { showsOf: [{ name: p, shows: "0 \\begin{bmatrix} a \\ ＿ \\end{bmatrix} ＿" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0 \\begin{bmatrix} a \\ ＿ \\end{bmatrix} \\begin{bmatrix} a \\ ＿ \\end{bmatrix}" }] } }
    - { do: typeMath, name: a, box: [2, 1], value: "b", expect: { showsOf: [{ name: p, shows: "0 \\begin{bmatrix} a \\ b \\end{bmatrix} \\begin{bmatrix} a \\ ＿ \\end{bmatrix}" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 \\begin{bmatrix} a \\ b \\end{bmatrix} \\begin{bmatrix} a \\ b \\end{bmatrix}" }] } }
```

```yaml case
name: a hand-graded matrix is a response once one box is filled, so a cascade moves on
principle: [answer.hand-graded, cascade.steps]
doenetML: |
    <cascade><section><p><answer handGraded name="a"><matrixInput name="mi" numRows="2" numColumns="2"/></answer></p></section><section><p name="q">next</p></section></cascade>
expect: { shows: "[answer]" }
steps:
    - { do: submit, name: a, expect: { shows: "[answer]" } }
    - { do: typeMath, name: mi, box: [2, 1], value: "5", expect: { shows: "[answer]" } }
    - { do: submit, name: a, expect: { shows: "[answer] next" } }
expectedFailures:
    cells:
        ref: "#5825"
        reason: "a blank matrix completes the answer"
        fails:
            - 'after step 1 (submit): shows'
            - 'after step 2 (typeMath): shows'
```

## References to it

### matrixInput.references: `$mi` is its value; an extend is the input again, a copy a new one

**Statement.** A bare reference to a matrix input is its value, a matrix, which a `<math>`
computes with as any matrix (REFERENCES-1.3). `<matrixInput extend="$mi"/>` is the same input
again, with the same boxes and size (REFERENCES-1.3); a `copy` is a new one made from the same
DoenetML, unlinked (COPIES-1.1). An `<updateValue>` whose target is `$mi` and whose new value is a
matrix of its size sets the boxes (ACTIONS-1.2). One whose new value is a matrix of another size
resizes the input to that size and sets its boxes, a tuple being a column, as when the input is bound to
one; so does a matrix typed into a math input bound to the matrix input. With its size controls turned off
(`showSizeControls="false"`) neither is made, and the diagnostic is at load: an error at an action the
DoenetML shows can never work (ACTIONS-1.4), else an info at the action or the input
(DIAGNOSTICS-2.9), while an `<updateValue>` of `$mi.numRows` or `$mi.numColumns` still sets the
size (matrixInput.size). An input made from a math is an error at the tag: an input isn't its value
(REFERENCES-2.2).

```yaml case
name: a bare reference is the matrix, which a math computes with
doenetML: |
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <p name="p">$mi|<math simplify>2$mi</math>|<math simplify>$mi $mi</math>|<text>$mi</text></p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 2 & 4 \\ 6 & 8 \\end{bmatrix}|\\begin{bmatrix} 7 & 10 \\ 15 & 22 \\end{bmatrix}|[[1, 2], [3, 4]]",
                },
            ],
    }
```

```yaml case
name: an extend is the same input, a copy a new one
doenetML: |
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <matrixInput name="e" extend="$mi"/><matrixInput name="c" copy="$mi"/>
    <updateValue name="u" target="$mi.numRows" newValue="1"/>
    <p name="p">$e|$c|$e.numRows</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|2",
                },
            ],
    }
steps:
    - {
          do: click,
          name: u,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} 1 & 2 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|1",
                          },
                      ],
              },
      }
```

```yaml case
name: an updateValue of the input sets its boxes
principle: ACTIONS-1.2
doenetML: |
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <matrix name="N"><row>5 6</row><row>7 8</row></matrix><updateValue name="u" target="$mi" newValue="$N"/>
    <p name="p">$mi</p>
expect:
    {
        showsOf:
            [
                {
                    name: p,
                    shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}",
                },
            ],
    }
steps:
    - {
          do: click,
          name: u,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} 5 & 6 \\ 7 & 8 \\end{bmatrix}",
                          },
                      ],
              },
      }
    - {
          do: reload,
          expect:
              {
                  showsOf:
                      [
                          {
                              name: p,
                              shows: "\\begin{bmatrix} 5 & 6 \\ 7 & 8 \\end{bmatrix}",
                          },
                      ],
              },
      }
```

```yaml case
name: an updateValue of the input with a matrix of another size resizes it
doenetML: |
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <matrix name="N"><row>5 6 7</row></matrix><updateValue name="u" target="$mi" newValue="$N"/>
    <p name="p">$mi|$mi.numRows|$mi.numColumns</p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|2|2" }
steps:
    - do: click
      name: u
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 5 & 6 & 7 \\end{bmatrix}|1|3" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 5 & 6 & 7 \\end{bmatrix}|1|3" }
expectedFailures:
    cells:
        ref: "#4939"
        reason: "an updateValue of a matrix input changes nothing"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (reload): p shows"
            - "after step 1 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u\\\" target=\\\"$mi\\\" newValue=\\\"$N\\\"/>\""
```

```yaml case
# The updateValue of `$mi` with a matrix of another size isn't written here: when its warning comes
# isn't stated (Open items).
name: with its size controls off, an updateValue of its numRows or numColumns still sets its size
doenetML: |
    <matrixInput name="mi" format="latex" showSizeControls="false" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <updateValue name="r" target="$mi.numRows" newValue="3"/>
    <updateValue name="c" target="$mi.numColumns" newValue="1"/>
    <p name="p">$mi|$mi.numRows|$mi.numColumns</p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|2|2" }
steps:
    - do: click
      name: r
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\ ＿ & ＿ \\end{bmatrix}|3|2" }
    - do: click
      name: c
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 \\ 3 \\ ＿ \\end{bmatrix}|3|1" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 \\ 3 \\ ＿ \\end{bmatrix}|3|1" }
```

```yaml case
principle: REFERENCES-2.2
name: a matrix input made from a math is an error
doenetML: |
    <math name="m">1</math><p name="p">a|<matrixInput extend="$m"/></p>
expect:
    showsOf: [{ name: p, shows: "a|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <matrixInput extend="$m"/> }
```

```yaml case
name: a tuple as the newValue is a column
doenetML: |
    <matrixInput name="m" prefill="1"/><updateValue name="u" target="$m" newValue="(9,8,7)"/><p name="p">$m.numRows $m.numColumns</p>
expect: { showsOf: [{ name: p, shows: "1 1" }], diagnostics: [] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "3 1" }] } }
expectedFailures:
    js:
        ref: "#5249"
        reason: "the update changes nothing"
        fails:
            - "after step 1 (click): p shows"
    cells:
        ref: "#5249"
        reason: "the update changes nothing"
        fails:
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$m\" newValue=\"(9,8,7)\"/>"'
```

```yaml case
name: a matrix of another size typed into a math input bound to it resizes it
doenetML: |
    <matrixInput name="m" prefill="(1,2)"/><mathInput name="mi" bindValueTo="$m"/><p name="p">$m.numRows $m.numColumns</p>
expect: { showsOf: [{ name: p, shows: "2 1" }] }
steps:
    - { do: typeMath, name: mi, value: '\begin{bmatrix}3 & 4 & 5\end{bmatrix}', expect: { showsOf: [{ name: p, shows: "1 3" }] } }
expectedFailures:
    cells:
        ref: "#5249"
        reason: "the entry changes nothing"
        fails:
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: with showSizeControls false, a matrix of another size is refused, an error at load at an updateValue that can never work, and an info at one whose value an input gives and at an input bound to it
principle: ACTIONS-1.4
doenetML: |
    <matrixInput name="m" prefill="(1,2)" showSizeControls="false"/><updateValue name="u" target="$m" newValue="(9,9,9)"/>
    <matrixInput name="m2" prefill="(1,2)" showSizeControls="false"/><mathInput name="mi" bindValueTo="$m2"/><p name="p">$m2.numRows $m2.numColumns</p>
    <mathInput name="n"/><updateValue name="u2" target="$m2" newValue="$n"/>
expect: { showsOf: [{ name: p, shows: "2 1" }], diagnostics: [{ level: error, marks: '<updateValue name="u" target="$m" newValue="(9,9,9)"/>' }, { level: info, marks: '<mathInput name="mi" bindValueTo="$m2"/>' }, { level: info, marks: '<updateValue name="u2" target="$m2" newValue="$n"/>' }] }
steps:
    - { do: typeMath, name: mi, value: '\begin{bmatrix}3 & 4 & 5\end{bmatrix}', expect: { showsOf: [{ name: p, shows: "2 1" }] } }
    - { do: typeMath, name: mi, value: '(7,8)', expect: { showsOf: [{ name: p, shows: "2 1" }] } }
    - { do: typeMath, name: n, value: '\begin{bmatrix}3 & 4 & 5\end{bmatrix}', expect: {} }
    - { do: click, name: u2, expect: { showsOf: [{ name: p, shows: "2 1" }] } }
expectedFailures:
    js:
        ref: "#5249, #5122, #3949"
        reason: "the input is resized, with no diagnostic"
        fails:
            - 'no error at "<updateValue name=\"u\" target=\"$m\" newValue=\"(9,9,9)\"/>"'
            - 'no info at "<mathInput name=\"mi\" bindValueTo=\"$m2\"/>"'
            - "after step 1 (typeMath): p shows"
            - 'no info at "<updateValue name=\"u2\" target=\"$m2\" newValue=\"$n\"/>"'
            - "after step 2 (typeMath): p shows"
            - "after step 4 (click): p shows"
    cells:
        ref: "#5249, #4939, #5179"
        reason: "no error at the action that can never work, and no info at the other or at the input, at load"
        fails:
            - 'no error at "<updateValue name=\"u\" target=\"$m\" newValue=\"(9,9,9)\"/>"'
            - 'no info at "<mathInput name=\"mi\" bindValueTo=\"$m2\"/>"'
            - 'after the load: no info at "<updateValue name=\"u2\" target=\"$m2\" newValue=\"$n\"/>"'
            - 'after step 1 (typeMath): no info at "<updateValue name=\"u2\" target=\"$m2\" newValue=\"$n\"/>"'
            - 'after step 2 (typeMath): no info at "<updateValue name=\"u2\" target=\"$m2\" newValue=\"$n\"/>"'
            - 'after step 3 (typeMath): no info at "<updateValue name=\"u2\" target=\"$m2\" newValue=\"$n\"/>"'
```

## Errors

### matrixInput.size-attribute: a size that is no number, or negative, is an error at the attribute; one that isn't whole is rounded

**Statement.** `numRows` or `numColumns` written as text that isn't a number, or as a negative
number, is an error at the attribute: the input is made as if it weren't written, and an error box
follows it (DIAGNOSTICS-2.8). A size that isn't a whole number is rounded to the nearest one, with
no diagnostic: `numRows="2.5"` is `3`, and `numColumns="1.4"` is `1`.

```yaml case
name: a size that isn't whole is rounded to the nearest whole number
doenetML: |
    <matrixInput name="mi" numRows="2.5" numColumns="1.4"/>
    <p name="p">$mi.numRows $mi.numColumns</p>
expect:
    showsOf: [{ name: p, shows: "3 1" }]
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a size written as text is an error at the attribute
doenetML: |
    <p name="p">a|<matrixInput numRows="x"/></p>
expect:
    showsOf: [{ name: p, shows: "a|[]⟦⟧" }]
    diagnostics:
        - { level: error, marks: numRows="x" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a size written as text is ignored, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "numRows=\"x\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a negative size is an error at the attribute
doenetML: |
    <p name="p">a|<matrixInput name="mi" numRows="-1"/>$mi.numRows</p>
expect:
    showsOf: [{ name: p, shows: "a|[]⟦⟧1" }]
    diagnostics:
        - { level: error, marks: numRows="-1" }
expectedFailures:
    js:
        ref: "#4940"
        reason: "a negative size stops the load"
        fails:
            - "does not load: Error: Invalid array length"
```

### matrixInput.min-component-width: `minComponentWidth` is the least width of each box, a size

**Statement.** `minComponentWidth` works for each of its boxes as `minWidth` does for a
`<mathInput>` (`mathInput.min-width`), as decided on #3250: a box is never narrower, and grows wider
as what is typed needs. It is 20 pixels unless written, room for one or two characters, where a
`<mathInput>`'s `minWidth` is 50. It is a size, a number of pixels or a length with a unit, and one
that can't be read, or is negative, is an error at the attribute, and the input is made as if it
weren't written. `$mi.minComponentWidth` shows the size in its normal form (`120px`).

```yaml case
name: each box is drawn at least as wide as minComponentWidth, 20px unless written, a box added too
doenetML: <mathInput name="w" prefill="30"/><matrixInput name="a" minComponentWidth="$w"/><matrixInput name="b" minComponentWidth="120"/><matrixInput name="c"/>
expect: { renders: { a: { boxWidths: [30px] }, b: { boxWidths: [120px] }, c: { boxWidths: [20px] } } }
steps:
    - { do: typeMath, name: w, value: "100", expect: { renders: { a: { boxWidths: [100px] } } } }
    - { do: addColumn, name: a, expect: { renders: { a: { boxWidths: [100px, 100px] } } } }
expectedFailures:
    js:
        ref: "#5192"
        reason: "the least width is 0 unless written"
        fails:
            - 'after the load: renders c: boxWidths'
    cells:
        ref: "#5192"
        reason: "the least width is 0 unless written"
        fails:
            - 'after the load: renders c: boxWidths'
```

```yaml case
name: minComponentWidth is a size, shown in pixels, and 20px unless written
doenetML: |
    <matrixInput name="a" minComponentWidth="120"/><matrixInput name="b" minComponentWidth="80px"/><matrixInput name="c"/><p name="p">$a.minComponentWidth $b.minComponentWidth $c.minComponentWidth</p>
expect: { showsOf: [{ name: p, shows: "120px 80px 20px" }] }
expectedFailures:
    js:
        ref: "#5192"
        reason: "it is no property, and isn't read as a size"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0106 at "$a.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$b.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$c.minComponentWidth"'
    cells:
        ref: "#5192"
        reason: "it is no property, and isn't read as a size"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-i0051 at "minComponentWidth=\"80px\""'
            - 'after the load: unexpected error doenet-e0106 at "$a.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$b.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$c.minComponentWidth"'
```

```yaml case
name: a minComponentWidth that isn't a size, or is negative, is an error at the attribute
doenetML: |
    <matrixInput minComponentWidth="wide"/><matrixInput minComponentWidth="-5"/>
expect: { diagnostics: [{ level: error, marks: minComponentWidth="wide" }, { level: error, marks: minComponentWidth="-5" }] }
expectedFailures:
    js:
        ref: "#5192"
        reason: "no error for a value that is no size"
        fails:
            - 'after the load: no error at "minComponentWidth=\"wide\""'
            - 'after the load: no error at "minComponentWidth=\"-5\""'
    cells:
        ref: "#5192"
        reason: "no error for a negative size"
        fails:
            - 'after the load: no error at "minComponentWidth=\"-5\""'
```

## Open items

- **A prefill that follows a reference after a resize**: not stated. With
  `<matrixInput prefill="$x"/>` of a math input `x`, the JavaScript core follows `x` after a resize
  as before it; the cells core refuses a prefill written as a reference (#4936).
- **`$mi.defaultEntry`**: not stated. The cells core gives the attribute; the JavaScript core has
  no such property, an error at the reference.
- **`padZeros` and `avoidScientificNotation`** on its value: not stated. With both
  and `prefill="0.0000000007"`, each core shows `0.0000000007000000000`.
- **An entry in the one box of an input bound to a math that is no matrix or tuple**: not stated. With
  `<math name="m">x</math><matrixInput bindValueTo="$m"/>`, entering `y` makes `m` the 1×1 matrix of `y` on
  the JavaScript core, and `y` on the cells core (#2581).
- **A size written on a bound input**: a resize through its controls writes the new size back to the
  `n` of `numRows="$n"` on the JavaScript core, though the bound input doesn't use it, and leaves `n`
  alone on the cells core. Not stated.
