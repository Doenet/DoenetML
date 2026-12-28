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

No step of a case types into a matrix input's box yet (the format feature
`a step for <matrixInput>`), so the cases fill its boxes by `prefill`, by what it is bound to, and
by `numRows`, `numColumns` and `defaultEntry`. The size controls, the buttons that add or remove a
row or a column, set `numRows` or `numColumns`, as an `<updateValue>` of `$mi.numRows` does
(whether they also mark `valueChanged` is an open item), and the cases resize the input that way.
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

### matrixInput.prefill: bound to nothing, the boxes start from `prefill`, cut or filled out to `numRows` and `numColumns`

**Statement.** Bound to nothing, the boxes start from `prefill`, read as a `<math>` reads text, or
as LaTeX with `format="latex"`. A matrix fills the grid row by row; a tuple or a vector, `(a,b)` or
`⟨a,b⟩`, is a column; its transpose, `(a,b)^T` or `(a,b)'`, is a row; any other math is one box.
The grid is the prefill's size unless `numRows` or `numColumns` is written: a larger size adds boxes
holding `defaultEntry`, empty when it isn't written; a smaller one shows the first rows and columns
of the prefill. A prefill may be a reference to a value, as `prefill="$M"` of a `<matrix>`. A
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
expectedFailures:
    cells:
        ref: "#4936"
        reason: "a prefill written as a reference is unsupported"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<matrixInput name=\"f\" prefill=\"$M\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<matrixInput name=\"i\" prefill=\"$M\" numRows=\"1\" numColumns=\"2\"/>"'
```

## Its size

### matrixInput.size: adding or removing a row or a column keeps what each box holds, and a box removed comes back with what it held

**Statement.** Setting `numRows` or `numColumns`, as the size controls do, adds rows at the bottom
and columns at the right, or removes them from there. A box that stays keeps what it holds. A box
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
row, and becomes a matrix otherwise, a new entry blank when `defaultEntry` isn't written. A matrix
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
expectedFailures:
    cells:
        ref: "#3480"
        reason: "a math holding a tuple takes no tuple of another size"
        fails:
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$mt.numRows\" newValue=\"3\"/>"'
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

### matrixInput.bound-fixed-size: bound to a vector or a matrix, a resize changes nothing

**Statement.** A `<vector>` keeps its dimension (INTERACTION-1.6) and a `<matrix>` its size: a
matrix input bound to one shows its entries, and adding or removing a row or a column leaves the
input and what it is bound to as they were. No case checks it yet: whether the resize is reported
is open (see "Open items").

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

## Properties

### matrixInput.properties: its size, its value as a matrix and as text, and its attributes as written

**Statement.** `$mi.numRows` and `$mi.numColumns` are its size, and `$mi.value` and `$mi.matrix`
its value (matrixInput.value). `$mi.immediateValue` is the value while nothing is being typed
(INTERACTION-1.8). `$mi.text` is the value as text, a list of rows (`[[1, 2], [3, 4]]`).
`$mi.prefill`, `$mi.format`, `$mi.showSizeControls` (`true` when not written), `$mi.splitSymbols`,
`$mi.functionSymbols` and `$mi.parseScientificNotation` are what those attributes say
(PROPERTIES-2.1), and `$mi.label` its label. `valueChanged` and `immediateValueChanged` are `false`
before the reader changes anything, and a change from elsewhere, an `<updateValue>` of its
size or what it is bound to, marks neither (INTERACTION-1.8).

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

## References to it

### matrixInput.references: `$mi` is its value; an extend is the input again, a copy a new one

**Statement.** A bare reference to a matrix input is its value, a matrix, which a `<math>`
computes with as any matrix (REFERENCES-1.3). `<matrixInput extend="$mi"/>` is the same input
again, with the same boxes and size (REFERENCES-1.3); a `copy` is a new one made from the same
DoenetML, unlinked (COPIES-1.1). An `<updateValue>` whose target is `$mi` and whose new value is a
matrix of its size sets the boxes (ACTIONS-1.2). One whose new value is a matrix of another size
resizes the input to that size and sets its boxes, unless its size controls are turned off
(`showSizeControls="false"`): then the change isn't made, with a warning at the `<updateValue>`
(DIAGNOSTICS-2.4), while an `<updateValue>` of `$mi.numRows` or `$mi.numColumns` still sets the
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
expectedFailures:
    cells:
        ref: "#4517"
        reason: "an extend or a copy of a matrix input is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-banned at "<matrixInput name=\"e\" extend=\"$mi\"/>"'
            - 'after the load: unexpected error cells-banned at "<matrixInput name=\"c\" copy=\"$mi\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected error cells-banned at "<matrixInput name=\"e\" extend=\"$mi\"/>"'
            - 'after step 1 (click): unexpected error cells-banned at "<matrixInput name=\"c\" copy=\"$mi\"/>"'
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
expectedFailures:
    cells:
        ref: "#4939"
        reason: "an updateValue of a matrix input changes nothing"
        fails:
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 2 (reload): p shows"
            - 'after step 2 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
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
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 2 (reload): p shows"
            - 'after step 2 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
```

```yaml case
name: with its size controls off, a matrix of another size isn't set, with a warning, but its size still is
doenetML: |
    <matrixInput name="mi" format="latex" showSizeControls="false" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <matrix name="N"><row>5 6 7</row></matrix><updateValue name="u" target="$mi" newValue="$N"/>
    <updateValue name="r" target="$mi.numRows" newValue="3"/>
    <updateValue name="c" target="$mi.numColumns" newValue="1"/>
    <p name="p">$mi|$mi.numRows|$mi.numColumns</p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|2|2" }
    diagnostics:
        - { level: warning, marks: '<updateValue name="u" target="$mi" newValue="$N"/>' }
steps:
    - do: click
      name: u
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|2|2" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="u" target="$mi" newValue="$N"/>' }
    - do: click
      name: r
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\ ＿ & ＿ \\end{bmatrix}|3|2" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="u" target="$mi" newValue="$N"/>' }
    - do: click
      name: c
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 \\ 3 \\ ＿ \\end{bmatrix}|3|1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="u" target="$mi" newValue="$N"/>' }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "\\begin{bmatrix} 1 \\ 3 \\ ＿ \\end{bmatrix}|3|1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="u" target="$mi" newValue="$N"/>' }
expectedFailures:
    js:
        ref: "#5122"
        reason: "the matrix of another size is set with the size controls off, with no warning"
        fails:
            - 'after the load: no warning at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): no warning at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): no warning at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 3 (click): p shows"
            - 'after step 3 (click): no warning at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
            - "after step 4 (reload): p shows"
            - 'after step 4 (reload): no warning at "<updateValue name=\"u\" target=\"$mi\" newValue=\"$N\"/>"'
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

## Open items

- **Typing into a box**, its `immediateValue` before the entry and `valueChanged` after it: not
  checked; no step types into a matrix input's box (`a step for <matrixInput>`).
- **Whether the reader's own resize marks `valueChanged`**: not stated. The size controls set
  `numRows` or `numColumns`, which is not typing in a box. Both cores mark `valueChanged` and
  `immediateValueChanged` when the size controls add a row or a column. At an `<updateValue>` of
  its size the JavaScript core marks both too, and the cells core neither, as
  matrixInput.properties states (#3631). No step of a case uses the size controls.
- **Whether a resize of a matrix input bound to a `<vector>` or a `<matrix>` is reported**: not
  stated. What it shows is stated (matrixInput.bound-fixed-size). With
  `<vector name="v">(5,6)</vector><matrixInput name="mv" bindValueTo="$v"/>`, setting
  `$mv.numRows` to `3` changes nothing on both cores; the cells core gives an info
  (`doenet-w0223`) at the `<updateValue>`, the JavaScript core nothing.
- **An `<updateValue>` of the input with a tuple**: not stated. Whether `newValue="(9,9,9)"` is a
  matrix, and of which shape, isn't said; on a 2×2 input the JavaScript core keeps the input as it
  was, with no diagnostic, and the cells core gives a warning at load at any `<updateValue>` of the
  input. A matrix of another size is decided (matrixInput.references).
- **A math input bound to the matrix input, given a matrix of another size**: not stated. Typing
  `\begin{bmatrix}3 & 4 & 5\end{bmatrix}` into `<mathInput bindValueTo="$mi"/>` of a 2×1 input
  makes the input 1×3 on the JavaScript core; the cells core changes nothing.
- **A prefill that follows a reference after a resize**: not stated. With
  `<matrixInput prefill="$x"/>` of a math input `x`, the JavaScript core follows `x` after a resize
  as before it; the cells core refuses a prefill written as a reference (#4936).
- **`defaultEntry` on a bound matrix input**: not stated. With
  `<matrixInput bindValueTo="$y" defaultEntry="0"/>` of a math input holding `(a,b)`, adding a row
  makes `y` `(a, b, 0)` on the JavaScript core and `(a, b, ＿)` on the cells core.
- **`$mi.defaultEntry`**: not stated. The cells core gives the attribute; the JavaScript core has
  no such property, an error at the reference.
- **A prefill that can't be read** (`prefill="(1,2"`): not stated. The JavaScript core gives one
  empty box with no diagnostic; the cells core an error at the tag.
- **`padZeros` and `avoidScientificNotation`** on its value: not stated. With
  `prefill="0.0000000007"`, the JavaScript core shows `0.0000000007000000000`, the cells core
  `0.000000000700`.
- **`minComponentWidth`**, the least width of each box: not stated.
