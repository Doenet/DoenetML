# `<tabular>`

What a `<tabular>` does, with the tags it is built from: its `<row>`s, each row's `<cell>`s, and its
`<column>`s, which set a column's width, alignment and borders. It covers which children each tag
uses, how the cells fill the columns (`colSpan`, `numColumns`), header rows, alignment and borders
and where a cell takes them from, a cell's `text`, `math` and `number`, and `prefill`. This is a tag
spec ([README](README.md)): each statement has an id from what it says, `tabular.cell-halign`, and
under it the cases that check it, run on the JavaScript core and the cells core. The four tags share
one spec, so every id starts `tabular.`, whichever of them it is about. A `<row>` and a `<column>`
in a `<spreadsheet>` or a `<matrix>`, and `<cellBlock>`, are those tags' specs, not this one; a
`<table>`, the numbered and titled float a tabular is usually written in, is [table.md](table.md).

What every tag does, a table tag too, is stated by the principles, and checked there; a statement
here names the principle:

- a child a tag doesn't use, such as text or a `<p>` loose in a `<tabular>` or a `<row>`, or a
  `<sequence>` in a `<row>`, is a warning at the tag, and so is a `<cell>` outside a row, a `<row>`
  outside a tabular, and a tabular in a `<p>` (DIAGNOSTICS-2.1);
- an alignment or a border may be written as a reference, which it reads and follows
  (ATTRIBUTES-1.2);
- what a `<repeat>`, a `<repeatForSequence>` or a `<select>` makes in a tabular or a row is rows or
  cells in their places, with no commas between them (LISTS-2.1, PLACEMENT-1.1);
- a property with an attribute's name is the attribute's value, written or default
  (PROPERTIES-2.1): `$t.hAlign`, `$r.bottomBorder`, `$c.colSpan`;
- a change written to a cell's `math` or `text`, by an input bound to it, changes what the cell
  holds (PROPERTIES-1.2); a `fixed` cell refuses it (INHERITANCE-1.1);
- `fixed` and `disabled` on a tabular, a row or a cell apply to the inputs inside, and `hide` hides
  a row or a cell (INHERITANCE-1.5, INHERITANCE-1.4, INHERITANCE-1.12);
- `$t`, `$r` and `$c` show the tabular, the row or the cell again, and an extend is the same tag
  again, children written inside it after the source's (REFERENCES-1.2, REFERENCES-1.9).

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces,
and a reference check is a reference's exact `value`. `shows` reads a tabular as the text of its
cells in order, row after row, so it can't tell which row or column a cell is drawn in, nor how it
is aligned or bordered: `renders` reads that, a named tabular's rows and cells as they are drawn
(each cell's text, column, span, header, alignment and borders; each row's alignment and start
border; the columns' widths and top borders; the tabular's size and top border). The statements
about layout are checked both ways: through what is drawn, and through the properties that hold it
(`$c.hAlign`, `$t.numColumns`).

## What a tabular draws

### tabular.rows-and-cells: a tabular draws its rows in order, and each row its cells in order

**Statement.** A `<tabular>` draws its `<row>`s one below the other, in the order written, and each
row draws its `<cell>`s one after the other from the start of the line, in the order written. A
cell draws what it holds as it would be drawn anywhere: text, values, lists separated by commas
(LISTS-1.1), and inputs that take what the reader enters. A tabular uses only `<row>`s and
`<column>`s as children, and a row only `<cell>`s; a `<group>`, a `<conditionalContent>`, a
`<select>`, a `<repeat>` or a `<collect>` written in their place may make them, and what it makes is
drawn where it is written (PLACEMENT-1.1, PLACEMENT-1.2). A tabular may be written on its own,
without a `<table>` around it. A `<cell>` is used only in a row, and a `<row>` only in a tabular (a
`<spreadsheet>` and a `<matrix>` aside): one written anywhere else, in a `<p>` or at the top of the
document, is a warning (DIAGNOSTICS-2.1). The error box that follows a row, a cell or a `<column>` with
an attribute in error (DIAGNOSTICS-1.2) is drawn after the tabular, not among its rows or columns or
a row's cells.

```yaml case
name: the cells show in order, row after row
doenetML: |
    <tabular>
      <row><cell>a</cell><cell>b</cell></row>
      <row><cell>c</cell><cell>d</cell></row>
    </tabular>
expect: { shows: "abcd" }
```

```yaml case
name: an input in a cell takes what the reader enters
doenetML: |
    <tabular>
      <row><cell><mathInput name="mi" prefill="x"/></cell><cell><math>2$mi</math></cell></row>
    </tabular>
expect: { shows: "[x] 2 x" }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { shows: "[y] 2 y" } }
```

```yaml case
name: a list in a cell shows separated by commas
principle: LISTS-1.1
doenetML: |
    <tabular><row><cell><sequence from="1" to="3"/></cell><cell>z</cell></row></tabular>
expect: { shows: "1, 2, 3 z" }
expectedFailures:
    cells:
        ref: "#4025"
        reason: "a cell holding a list is cells-bad-math, an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-math at "<cell><sequence'
```

```yaml case
name: a row made by a conditional content is drawn while it is shown
doenetML: |
    <booleanInput name="b"/>
    <tabular>
      <row><cell>a</cell></row>
      <conditionalContent condition="$b"><row><cell>b</cell><cell>c</cell></row></conditionalContent>
    </tabular>
expect: { shows: "[false] a" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] a b c" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] a" } }
```

```yaml case
name: rows from a group, and a cell from a select, in their places
doenetML: |
    <tabular>
      <row><cell>a</cell></row>
      <group><row><cell>b</cell></row><row><cell>c</cell></row></group>
      <row><cell>d</cell><select><option><cell>e</cell></option></select><cell>f</cell></row>
    </tabular>
expect: { shows: "a b c d e f" }
```

```yaml case
name: rows and cells a collect gathers
doenetML: |
    <setup>
      <group name="rows"><row><cell>a</cell></row><row><cell>b</cell></row></group>
      <group name="cells"><cell>c</cell><cell>d</cell></group>
    </setup>
    <tabular>
      <collect from="$rows" componentType="row"/>
      <row><collect from="$cells" componentType="cell"/></row>
    </tabular>
expect: { shows: "a b c d" }
expectedFailures:
    cells:
        ref: "#3846"
        reason: "componentType row or cell is cells-bad-collect-type, an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-collect-type at "<collect from=\"$rows\"'
            - 'after the load: unexpected error cells-bad-collect-type at "<collect from=\"$cells\"'
```

```yaml case
name: a column with an attribute in error has its error box drawn after the tabular, not among its columns or rows
principle: DIAGNOSTICS-1.2
doenetML: |
    <tabular name="t">
      <row><cell>A</cell><cell>B</cell></row>
      <column/>
      <column colNum="-2" width="20%"/>
      <row><cell>C</cell><cell>D</cell></row>
    </tabular>
expect:
    shows: "ABCD ⟦⟧"
    renders:
        t:
            numColumns: 2
            columns: [{ width: null }, { width: "20%" }]
            rows: [{ cells: [{ text: A }, { text: B }] }, { cells: [{ text: C }, { text: D }] }]
    diagnostics:
        - { level: error, marks: colNum="-2" }
expectedFailures:
    js:
        ref: "#4088"
        reason: "no diagnostic, and a colNum below 1 places the column nowhere; no box"
        fails:
            - "after the load: shows"
            - "after the load: renders t: columns[2].width is"
            - 'after the load: no error at "colNum=\"-2\""'
    cells:
        ref: "#4054"
        reason: "a column's colNum is ignored, with no diagnostic and no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "colNum=\"-2\""'
```

```yaml case
name: the rows are drawn one below the other, and each row's cells from its first column
doenetML: |
    <tabular name="t">
      <row><cell>a</cell><cell>b</cell><cell>c</cell></row>
      <row><cell>d</cell><cell>e</cell><cell>f</cell></row>
    </tabular>
expect:
    renders:
        t:
            numColumns: 3
            rows:
                - cells: [{ text: a, col: 1 }, { text: b, col: 2 }, { text: c, col: 3 }]
                - cells: [{ text: d, col: 1 }, { text: e, col: 2 }, { text: f, col: 3 }]
```

```yaml case
name: each row a repeat or a select makes is drawn as a row, and each cell a repeat makes as a cell
principle: PLACEMENT-1.1
doenetML: |
    <tabular name="t">
      <row><cell>H</cell><cell>V</cell></row>
      <repeat for="5 7" valueName="v" indexName="i"><row><cell>$i</cell><cell>$v</cell></row></repeat>
      <select numToSelect="2"><option><row><cell>x</cell></row></option><option><row><cell>x</cell></row></option></select>
    </tabular>
    <tabular name="u"><row><cell>N</cell><repeat for="5 7" valueName="v"><cell>$v</cell></repeat><cell>end</cell></row></tabular>
expect:
    renders:
        t:
            rows:
                - cells: [{ text: H }, { text: V, col: 2 }]
                - cells: [{ text: "1" }, { text: "5", col: 2 }]
                - cells: [{ text: "2" }, { text: "7", col: 2 }]
                - cells: [{ text: x }]
                - cells: [{ text: x }]
        u:
            rows:
                - cells: [{ text: N, col: 1 }, { text: "5", col: 2 }, { text: "7", col: 3 }, { text: end, col: 4 }]
expectedFailures:
    cells:
        ref: "#3977"
        reason: "a comma is drawn between the rows and between the cells a repeat or a select makes, as a list"
        fails:
            - "after the load: renders t: rows:"
            - "after the load: renders u: rows[1].cells:"
```

## Columns

### tabular.num-columns: cells fill a row from its first column, a cell taking `colSpan` columns; `numColumns` is the widest row or the last column a `<column>` sets

**Statement.** A row's first cell is in column 1, and each cell after it starts in the column after
the last one the cell before it covers. A cell covers `colSpan` columns, 1 by default: a whole
number from 1 up, and at most 1000, which a larger one is read as. A `colSpan` that isn't a whole
number is rounded to the nearest one, a half up, as a computed index is (NAMES-1.3) and as a
`numSamples` is (`sampleRandomNumbers.num-samples`): `2.2` covers two columns, `2.5` three. One
below 1 once rounded (`0`, `-2`, `0.4`) or a word covers one column. Rows need not reach the same column: a shorter row
leaves the columns after its last cell empty. A tabular's `numColumns` is the number of columns it
draws: the furthest column any of its rows reaches, or any of its `<column>`s lands at
(`tabular.column-placement`), whichever is larger, and 0 when it has neither. It follows the rows
as they change.

```yaml case
name: the widest row decides, a spanning cell counting its columns
doenetML: |
    <tabular name="t">
      <row><cell>a</cell></row>
      <row><cell>b</cell><cell colSpan="2">c</cell></row>
    </tabular>
expect:
    shows: "a b c"
    references:
        - { ref: $t.numColumns, value: 3 }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular has no numColumns property: cells-unknown-prop"
        fails:
            - "after the load: $t.numColumns is"
```

```yaml case
name: a colSpan below 1, or a word, covers one column
doenetML: |
    <tabular name="t">
      <row><cell colSpan="0">A</cell><cell colSpan="-2">B</cell><cell colSpan="x">C</cell><cell>D</cell></row>
    </tabular>
expect:
    shows: "ABCD"
    references:
        - { ref: $t.numColumns, value: 4 }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular has no numColumns property: cells-unknown-prop"
        fails:
            - "after the load: $t.numColumns is"
```

```yaml case
name: a colSpan that isn't a whole number is rounded to the nearest whole number
doenetML: |
    <tabular name="t">
      <column/><column/><column hAlign="end"/>
      <row><cell name="a" colSpan="2.2">A</cell><cell name="b">B</cell></row>
    </tabular>
    <tabular name="u"><row><cell name="c" colSpan="2.5">C</cell><cell>D</cell></row></tabular>
expect:
    shows: "ABCD"
    references:
        - { ref: $t.numColumns, value: 3 }
        - { ref: $a.colSpan, value: 2 }
        - { ref: $b.hAlign, value: end }
        - { ref: $u.numColumns, value: 4 }
        - { ref: $c.colSpan, value: 3 }
expectedFailures:
    cells:
        ref: "#4023, #4038"
        reason: "a tabular and a cell have no numColumns, colSpan or hAlign property; a colSpan that isn't whole covers one column"
        fails:
            - "after the load: $t.numColumns is"
            - "after the load: $a.colSpan is"
            - "after the load: $b.hAlign is"
            - "after the load: $u.numColumns is"
            - "after the load: $c.colSpan is"
```

```yaml case
name: a colSpan past 1000 covers 1000 columns
doenetML: |
    <tabular name="t"><row><cell colSpan="2000000">A</cell><cell>B</cell></row></tabular>
expect:
    shows: "AB"
    references:
        - { ref: $t.numColumns, value: 1001 }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular has no numColumns property: cells-unknown-prop"
        fails:
            - "after the load: $t.numColumns is"
```

```yaml case
name: columns set past the rows count, and an empty tabular has none
doenetML: |
    <tabular name="t">
      <column/><column/><column/><column/><column/>
      <row><cell>a</cell><cell>b</cell></row>
    </tabular>
    <tabular name="u"/>
expect:
    shows: "ab"
    references:
        - { ref: $t.numColumns, value: 5 }
        - { ref: $u.numColumns, value: 0 }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular has no numColumns property: cells-unknown-prop"
        fails:
            - "after the load: $t.numColumns is"
            - "after the load: $u.numColumns is"
```

```yaml case
name: numColumns follows a row a conditional content adds
doenetML: |
    <booleanInput name="b"/>
    <tabular name="t">
      <row><cell>a</cell></row>
      <conditionalContent condition="$b"><row><cell>b</cell><cell>c</cell></row></conditionalContent>
    </tabular>
expect:
    shows: "[false] a"
    references:
        - { ref: $t.numColumns, value: 1 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] a b c"
          references:
              - { ref: $t.numColumns, value: 2 }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular has no numColumns property: cells-unknown-prop"
        fails:
            - "after the load: $t.numColumns is"
            - "after step 1 (setBoolean): $t.numColumns is"
```

```yaml case
name: a spanning cell is drawn across its columns, and a shorter row leaves the columns after it empty
doenetML: |
    <tabular name="t">
      <row><cell colSpan="2">A</cell><cell>B</cell></row>
      <row><cell>C</cell></row>
    </tabular>
expect:
    renders:
        t:
            numColumns: 3
            rows:
                - cells: [{ text: A, col: 1, span: 2 }, { text: B, col: 3, span: 1 }]
                - cells: [{ text: C, col: 1, span: 1 }]
```

```yaml case
name: a colSpan that isn't whole is drawn across the nearest whole number of columns, and one below 1 or a word across one
doenetML: |
    <tabular name="t">
      <row><cell colSpan="2.5">A</cell><cell colSpan="0">B</cell><cell colSpan="x">C</cell><cell>D</cell></row>
      <row><cell colSpan="2.2">E</cell><cell>F</cell></row>
    </tabular>
expect:
    renders:
        t:
            numColumns: 6
            rows:
                - cells: [{ col: 1, span: 3 }, { col: 4, span: 1 }, { col: 5, span: 1 }, { col: 6 }]
                - cells: [{ col: 1, span: 2 }, { col: 3 }]
expectedFailures:
    cells:
        ref: "#4038"
        reason: "a colSpan that isn't a whole number is drawn across one column"
        fails:
            - "after the load: renders t: numColumns is"
            - "after the load: renders t: rows[1].cells[1].span is"
            - "after the load: renders t: rows[1].cells[2].col is"
            - "after the load: renders t: rows[1].cells[3].col is"
            - "after the load: renders t: rows[1].cells[4].col is"
            - "after the load: renders t: rows[2].cells[1].span is"
            - "after the load: renders t: rows[2].cells[2].col is"
```

```yaml case
name: the columns drawn are those the columns set past the rows, and an empty tabular draws none
doenetML: |
    <tabular name="t">
      <column/><column/><column/><column/><column/>
      <row><cell>a</cell><cell>b</cell></row>
    </tabular>
    <tabular name="u"/>
expect:
    renders:
        t: { numColumns: 5 }
        u: { numColumns: 0, rows: [] }
```

```yaml case
name: the columns drawn follow a row a conditional content adds
doenetML: |
    <booleanInput name="b"/>
    <tabular name="t">
      <row><cell>a</cell></row>
      <conditionalContent condition="$b"><row><cell>b</cell><cell>c</cell></row></conditionalContent>
    </tabular>
expect:
    renders:
        t: { numColumns: 1, rows: [{ cells: [{ text: a }] }] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              t:
                  numColumns: 2
                  rows: [{ cells: [{ text: a }] }, { cells: [{ text: b }, { text: c, col: 2 }] }]
```

### tabular.column-placement: a `<column>` lands at its `colNum`, or one past the `<column>` before it, and two at one column merge

**Statement.** A `<column>` in a tabular sets the settings of one column: its `width`, `hAlign`,
`topBorder` and `endBorder`. It lands at the column its `colNum` names, a number counted from 1 or
letters (`B` is 2), and without a `colNum` at the column after the one the `<column>` before it
lands at, the first at column 1, so an empty `<column/>` holds a column's place. Where it is
written among the rows changes nothing. A `colNum` is first rounded to the nearest whole
number, a half up, as a `colSpan` is (`tabular.num-columns`, NAMES-1.3): `2.4` is column 2, `2.5`
column 3, `0.6` column 1. One that rounds to 0 or less (`0.4`, `0`, `-2`) is an error at the
attribute, and the `<column>` is read as if the attribute weren't written (DIAGNOSTICS-2.8): it lands one column past the one before
it. A `colNum` past column 1000 places that `<column>` nowhere, and the one after it still lands
one column past it. Two `<column>`s that land at the same column both apply: a setting both write
is the later one's. A setting no `<column>` writes is left to the cell, its row and the tabular
(`tabular.cell-halign`, `tabular.borders`). A `<column>` is not drawn itself: it draws the
dividing lines of its column, and its cells take their settings from it.

```yaml case
name: a column lands at its colNum, with no placeholders before it
doenetML: |
    <tabular name="t">
      <column colNum="3" hAlign="end"/>
      <row><cell name="a">A</cell><cell name="b">B</cell><cell name="c">C</cell></row>
    </tabular>
expect:
    shows: "ABC"
    references:
        - { ref: $a.hAlign, value: start }
        - { ref: $b.hAlign, value: start }
        - { ref: $c.hAlign, value: end }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $a.hAlign is"
            - "after the load: $b.hAlign is"
            - "after the load: $c.hAlign is"
```

```yaml case
name: columns after the rows, one by letters and the next one past it
doenetML: |
    <tabular name="t">
      <row><cell name="a">A</cell><cell name="b">B</cell><cell name="c">C</cell></row>
      <column colNum="B" hAlign="center"/>
      <column hAlign="end"/>
    </tabular>
expect:
    shows: "ABC"
    references:
        - { ref: $a.hAlign, value: start }
        - { ref: $b.hAlign, value: center }
        - { ref: $c.hAlign, value: end }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $a.hAlign is"
            - "after the load: $b.hAlign is"
            - "after the load: $c.hAlign is"
```

```yaml case
name: a colNum that isn't whole is rounded to the nearest column, a half up, and the next lands one past it
doenetML: |
    <tabular name="t">
      <column colNum="2.4" hAlign="end"/>
      <column hAlign="center"/>
      <row><cell name="a">A</cell><cell name="b">B</cell><cell name="c">C</cell></row>
    </tabular>
    <tabular name="u">
      <column colNum="2.5" hAlign="end"/>
      <row><cell name="d">A</cell><cell name="e">B</cell><cell name="f">C</cell></row>
    </tabular>
expect:
    shows: "ABC ABC"
    references:
        - { ref: $a.hAlign, value: start }
        - { ref: $b.hAlign, value: end }
        - { ref: $c.hAlign, value: center }
        - { ref: $e.hAlign, value: start }
        - { ref: $f.hAlign, value: end }
        - { ref: $t.numColumns, value: 3 }
expectedFailures:
    js:
        ref: "#4088"
        reason: "a colNum that isn't whole places the column nowhere, and the next lands one past it, nowhere too"
        fails:
            - "after the load: $b.hAlign is"
            - "after the load: $c.hAlign is"
            - "after the load: $f.hAlign is"
    cells:
        ref: "#4023"
        reason: "a tabular and a cell have no numColumns or hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $a.hAlign is"
            - "after the load: $b.hAlign is"
            - "after the load: $c.hAlign is"
            - "after the load: $e.hAlign is"
            - "after the load: $f.hAlign is"
            - "after the load: $t.numColumns is"
```

```yaml case
name: a colNum below 1 is an error at it, and the column lands one past the one before it; one past 1000 places nothing
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t">
      <column/>
      <column colNum="0" hAlign="end"/>
      <column colNum="-2" hAlign="center"/>
      <column colNum="2000000" hAlign="end"/>
      <row><cell name="a">A</cell><cell name="b">B</cell><cell name="c">C</cell></row>
    </tabular>
expect:
    references:
        - { ref: $a.hAlign, value: start }
        - { ref: $b.hAlign, value: end }
        - { ref: $c.hAlign, value: center }
        - { ref: $t.numColumns, value: 3 }
    diagnostics:
        - { level: error, marks: colNum="0" }
        - { level: error, marks: colNum="-2" }
expectedFailures:
    js:
        ref: "#4088"
        reason: "no diagnostic, and a colNum below 1 places the column nowhere"
        fails:
            - "after the load: $b.hAlign is"
            - "after the load: $c.hAlign is"
            - 'after the load: no error at "colNum=\"0\""'
            - 'after the load: no error at "colNum=\"-2\""'
    cells:
        ref: "#4054, #4023"
        reason: "no diagnostic, and a tabular and a cell have no numColumns or hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $a.hAlign is"
            - "after the load: $b.hAlign is"
            - "after the load: $c.hAlign is"
            - "after the load: $t.numColumns is"
            - 'after the load: no error at "colNum=\"0\""'
            - 'after the load: no error at "colNum=\"-2\""'
```

```yaml case
name: a colNum that rounds to 1 lands at column 1, and one that rounds to 0 is an error at it, the column landing one past the one before it
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t">
      <column/>
      <column/>
      <column colNum="0.6" hAlign="end"/>
      <column hAlign="center"/>
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
    </tabular>
    <tabular name="u">
      <column/>
      <column colNum="0.4" hAlign="end"/>
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
    </tabular>
expect:
    renders:
        t: { numColumns: 3, rows: [{ cells: [{ hAlign: end }, { hAlign: center }, { hAlign: start }] }] }
        u: { numColumns: 3, rows: [{ cells: [{ hAlign: start }, { hAlign: end }, { hAlign: start }] }] }
    diagnostics:
        - { level: error, marks: colNum="0.4" }
expectedFailures:
    js:
        ref: "#4088"
        reason: "no diagnostic, and a colNum that isn't whole places the column nowhere, and the next one past it, nowhere too"
        fails:
            - "after the load: renders t: rows[1].cells[1].hAlign is"
            - "after the load: renders t: rows[1].cells[2].hAlign is"
            - "after the load: renders u: rows[1].cells[2].hAlign is"
            - 'after the load: no error at "colNum=\"0.4\""'
    cells:
        ref: "#4054"
        reason: "a column's colNum is ignored, with no diagnostic: each column lands one past the one before it, the first at column 1"
        fails:
            - "after the load: renders t: numColumns is"
            - "after the load: renders t: rows[1].cells[1].hAlign is"
            - "after the load: renders t: rows[1].cells[2].hAlign is"
            - "after the load: renders t: rows[1].cells[3].hAlign is"
            - 'after the load: no error at "colNum=\"0.4\""'
```

```yaml case
name: a column at column 1000 is placed, and one past it isn't
doenetML: |
    <tabular name="t">
      <column colNum="1000" hAlign="end"/>
      <column hAlign="center"/>
      <row><cell name="a">A</cell></row>
    </tabular>
expect:
    shows: "A"
    references:
        - { ref: $t.numColumns, value: 1000 }
        - { ref: $a.hAlign, value: start }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular and a cell have no numColumns or hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $t.numColumns is"
            - "after the load: $a.hAlign is"
```

```yaml case
name: two columns at one column merge, the later winning a setting both write
doenetML: |
    <tabular name="t">
      <column hAlign="center"/>
      <column colNum="1" hAlign="end"/>
      <column colNum="1" endBorder="minor"/>
      <row><cell name="a">A</cell><cell name="b">B</cell></row>
    </tabular>
expect:
    shows: "AB"
    references:
        - { ref: $a.hAlign, value: end }
        - { ref: $a.endBorder, value: minor }
        - { ref: $b.hAlign, value: start }
        - { ref: $t.numColumns, value: 2 }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular and a cell have no numColumns, hAlign or endBorder property: cells-unknown-prop"
        fails:
            - "after the load: $a.hAlign is"
            - "after the load: $a.endBorder is"
            - "after the load: $b.hAlign is"
            - "after the load: $t.numColumns is"
```

```yaml case
name: each column's width is drawn at the column it lands at, one past the column before it
doenetML: |
    <tabular name="t"><column width="30%"/><column/><column width="50px"/><row><cell>A</cell><cell>B</cell></row></tabular>
expect:
    renders:
        t:
            numColumns: 3
            columns: [{ width: "30%" }, { width: null }, { width: "50px" }]
```

```yaml case
name: a column at its colNum, by number or by letters, aligns the cells drawn in that column
doenetML: |
    <tabular name="t">
      <column colNum="3" hAlign="end" width="40%"/>
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
    </tabular>
    <tabular name="u">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <column colNum="B" hAlign="center"/>
      <column hAlign="end"/>
    </tabular>
expect:
    renders:
        t:
            numColumns: 3
            columns: [{ width: null }, { width: null }, { width: "40%" }]
            rows: [{ cells: [{ hAlign: start }, { hAlign: start }, { hAlign: end }] }]
        u:
            rows: [{ cells: [{ hAlign: start }, { hAlign: center }, { hAlign: end }] }]
expectedFailures:
    cells:
        ref: "#4054"
        reason: "a column's colNum is ignored: each column lands one past the one before it, the first at column 1"
        fails:
            - "after the load: renders t: columns[1].width is"
            - "after the load: renders t: columns[3].width is"
            - "after the load: renders t: rows[1].cells[1].hAlign is"
            - "after the load: renders t: rows[1].cells[3].hAlign is"
            - "after the load: renders u: rows[1].cells[1].hAlign is"
            - "after the load: renders u: rows[1].cells[2].hAlign is"
            - "after the load: renders u: rows[1].cells[3].hAlign is"
```

```yaml case
name: a colNum that isn't whole is drawn at the nearest column, and one below 1 one past the column before it
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t">
      <column colNum="2.4" hAlign="end"/>
      <column hAlign="center"/>
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
    </tabular>
    <tabular name="u">
      <column colNum="2.5" hAlign="end"/>
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
    </tabular>
    <tabular name="v">
      <column/>
      <column colNum="0" width="20%"/>
      <column colNum="-2" width="30%"/>
      <row><cell>A</cell></row>
    </tabular>
expect:
    renders:
        t: { numColumns: 3, rows: [{ cells: [{ hAlign: start }, { hAlign: end }, { hAlign: center }] }] }
        u: { rows: [{ cells: [{ hAlign: start }, { hAlign: start }, { hAlign: end }] }] }
        v: { numColumns: 3, columns: [{ width: null }, { width: "20%" }, { width: "30%" }] }
    diagnostics:
        - { level: error, marks: colNum="0" }
        - { level: error, marks: colNum="-2" }
expectedFailures:
    js:
        ref: "#4088"
        reason: "no diagnostic, and a colNum that isn't whole or is below 1 places the column nowhere"
        fails:
            - "after the load: renders t: rows[1].cells[2].hAlign is"
            - "after the load: renders t: rows[1].cells[3].hAlign is"
            - "after the load: renders u: rows[1].cells[3].hAlign is"
            - "after the load: renders v: numColumns is"
            - "after the load: renders v: columns:"
            - 'after the load: no error at "colNum=\"0\""'
            - 'after the load: no error at "colNum=\"-2\""'
    cells:
        ref: "#4054"
        reason: "a column's colNum is ignored, with no diagnostic: each column lands one past the one before it, the first at column 1"
        fails:
            - "after the load: renders t: rows[1].cells[1].hAlign is"
            - "after the load: renders t: rows[1].cells[2].hAlign is"
            - "after the load: renders t: rows[1].cells[3].hAlign is"
            - "after the load: renders u: rows[1].cells[1].hAlign is"
            - "after the load: renders u: rows[1].cells[3].hAlign is"
            - 'after the load: no error at "colNum=\"0\""'
            - 'after the load: no error at "colNum=\"-2\""'
```

```yaml case
name: a colNum past column 1000 draws nothing, and two columns at one column are drawn merged
doenetML: |
    <tabular name="t">
      <column/>
      <column colNum="2000000" hAlign="end"/>
      <column hAlign="center"/>
      <row><cell>A</cell><cell>B</cell></row>
    </tabular>
    <tabular name="u">
      <column hAlign="center"/>
      <column colNum="1" hAlign="end"/>
      <column colNum="1" endBorder="minor"/>
      <row><cell>A</cell><cell>B</cell></row>
    </tabular>
expect:
    renders:
        t: { numColumns: 2, rows: [{ cells: [{ hAlign: start }, { hAlign: start }] }] }
        u: { numColumns: 2, rows: [{ cells: [{ hAlign: end, endBorder: minor }, { hAlign: start }] }] }
expectedFailures:
    cells:
        ref: "#4054"
        reason: "a column's colNum is ignored: each column lands one past the one before it, the first at column 1"
        fails:
            - "after the load: renders t: numColumns is"
            - "after the load: renders t: rows[1].cells[2].hAlign is"
            - "after the load: renders u: numColumns is"
            - "after the load: renders u: rows[1].cells[1].hAlign is"
            - "after the load: renders u: rows[1].cells[1].endBorder is"
            - "after the load: renders u: rows[1].cells[2].hAlign is"
```

```yaml case
name: merged columns keep the width one writes and the top border another writes
doenetML: <tabular name="t"><column width="20%" hAlign="center"/><column colNum="1" hAlign="end" topBorder="major"/><column colNum="1" endBorder="minor"/><row><cell>A</cell></row></tabular>
expect: { renders: { t: { numColumns: 1, columns: [{ width: "20%", topBorder: major }], rows: [{ cells: [{ hAlign: end, endBorder: minor }] }] } } }
expectedFailures:
    cells:
        ref: "#4054"
        reason: "each column lands one past the one before it"
        fails:
            - "after the load: renders t: numColumns"
            - "after the load: renders t: columns: 3 drawn (a column, a column, a column), expected 1"
            - "after the load: renders t: rows[1].cells[1].hAlign"
            - "after the load: renders t: rows[1].cells[1].endBorder"
```

### tabular.column-cells: the cells of a `<column>` in a tabular are not drawn, with a warning at the column

**Statement.** A tabular is built row by row: a `<cell>` written in a `<column>` of a tabular is
not drawn, and the `<column>` is a warning, at the `<column>`. Cells a `<conditionalContent>` or
another tag whose content can change makes in a `<column>` are an info instead, there while the
cells are and gone when they go (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9). Its settings still apply to the
column's cells. (In a `<spreadsheet>` a `<column>`'s cells fill its column; that is the
spreadsheet's spec.) `<col>` is not a tag: a column is written `<column>`, and `<col>` is an error,
an error box in its place (DIAGNOSTICS-1.2).

```yaml case
name: the cells of a column aren't drawn, a warning at the column; its settings apply
principle: DIAGNOSTICS-2.4
doenetML: |
    <tabular name="t">
      <column hAlign="end"><cell>X</cell></column>
      <row><cell name="a">A</cell></row>
    </tabular>
expect:
    shows: "A"
    references:
        - { ref: $a.hAlign, value: end }
        - { ref: $t.numColumns, value: 1 }
    diagnostics:
        - { level: warning, marks: '<column hAlign="end"><cell>X</cell></column>', code: doenet-w0266 }
expectedFailures:
    cells:
        ref: "#4024, #4023"
        reason: "no warning at the column, and a tabular and a cell have no numColumns or hAlign property"
        fails:
            - 'after the load: no warning at "<column hAlign=\"end\"><cell>X</cell></column>"'
            - "after the load: $a.hAlign is"
            - "after the load: $t.numColumns is"
```

```yaml case
name: the cells a conditional content makes in a column are an info while they are there
principle: DIAGNOSTICS-2.9
doenetML: |
    <booleanInput name="b"/>
    <tabular>
      <column><conditionalContent condition="$b"><cell>X</cell></conditionalContent></column>
      <row><cell>A</cell></row>
    </tabular>
expect:
    shows: "[false] A"
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] A"
          diagnostics:
              - level: info
                marks: '<column><conditionalContent condition="$b"><cell>X</cell></conditionalContent></column>'
                code: doenet-w0266
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] A" } }
expectedFailures:
    js:
        ref: "#4033"
        reason: "a warning while the cells are there, where the cells come from a value that can change"
        fails:
            - 'after step 1 (setBoolean): no info at "<column><conditionalContent'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0266 at "<column><conditionalContent'
    cells:
        ref: "#4024"
        reason: "no diagnostic for the cells of a column"
        fails:
            - 'after step 1 (setBoolean): no info at "<column><conditionalContent'
```

```yaml case
name: col is not a tag
doenetML: |
    <tabular><col hAlign="end"/><row><cell>A</cell></row></tabular>
expect:
    shows: "⟦⟧ A"
    diagnostics:
        - { level: error, marks: '<col hAlign="end"/>', code: doenet-e0002 }
```

### tabular.row-col-num-ignored: in a tabular, a `rowNum` or a `colNum` on a row or a cell is ignored, with a warning

**Statement.** A `<row>`'s `rowNum` and a `<cell>`'s `rowNum` and `colNum` place it in a
`<spreadsheet>`. In a tabular they move nothing: its rows are drawn in the order written, and a
row's cells fill it from its first column (`tabular.num-columns`). Each is a warning that the
attribute is ignored, at the attribute (DIAGNOSTICS-2.8). A `<column>`'s `colNum` is not one of
these: it places the column (`tabular.column-placement`).

```yaml case
name: a row's rowNum and a cell's rowNum and colNum move nothing, with a warning at each
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular>
      <column colNum="3" hAlign="end"/>
      <row rowNum="5"><cell name="a" colNum="3">A</cell><cell name="b" rowNum="2">B</cell></row>
    </tabular>
expect:
    shows: "AB"
    references:
        - { ref: $a.hAlign, value: start }
        - { ref: $b.hAlign, value: start }
    diagnostics:
        - { level: warning, marks: rowNum="5" }
        - { level: warning, marks: colNum="3" }
        - { level: warning, marks: rowNum="2" }
expectedFailures:
    js:
        ref: "#4037"
        reason: "no warning at an ignored rowNum or colNum"
        fails:
            - 'after the load: no warning at "rowNum=\"5\""'
            - 'after the load: no warning at "colNum=\"3\""'
            - 'after the load: no warning at "rowNum=\"2\""'
    cells:
        ref: "#4037, #4023"
        reason: "no warning at an ignored rowNum or colNum, and a cell has no hAlign property"
        fails:
            - "after the load: $a.hAlign is"
            - "after the load: $b.hAlign is"
            - 'after the load: no warning at "rowNum=\"5\""'
            - 'after the load: no warning at "colNum=\"3\""'
            - 'after the load: no warning at "rowNum=\"2\""'
```

```yaml case
name: a row with a rowNum, and cells with a rowNum or a colNum, are drawn where they are written
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t">
      <row><cell>R1</cell></row>
      <row rowNum="1"><cell colNum="3">A</cell><cell rowNum="2">B</cell></row>
    </tabular>
expect:
    renders:
        t:
            numColumns: 2
            rows:
                - cells: [{ text: R1, col: 1 }]
                - cells: [{ text: A, col: 1 }, { text: B, col: 2 }]
    diagnostics:
        - { level: warning, marks: rowNum="1" }
        - { level: warning, marks: colNum="3" }
        - { level: warning, marks: rowNum="2" }
expectedFailures:
    js:
        ref: "#4037"
        reason: "no warning at an ignored rowNum or colNum"
        fails:
            - 'after the load: no warning at "rowNum=\"1\""'
            - 'after the load: no warning at "colNum=\"3\""'
            - 'after the load: no warning at "rowNum=\"2\""'
    cells:
        ref: "#4037"
        reason: "no warning at an ignored rowNum or colNum"
        fails:
            - 'after the load: no warning at "rowNum=\"1\""'
            - 'after the load: no warning at "colNum=\"3\""'
            - 'after the load: no warning at "rowNum=\"2\""'
```

## Size

### tabular.size: a tabular is drawn as wide as its `width`, the whole line by default, and as tall as its `height`

**Statement.** A tabular's `width` is how wide it is drawn: a percent of the line it is in, or a
size in pixels (`300px`, or `300`, a number with no unit read as pixels). It is `100%`, the whole
line, when it isn't written. Its `height` is how tall it is drawn, written the same way; when it
isn't written, the tabular is as tall as its rows. A `<column>`'s `width` is drawn the same way, for its
column (`tabular.column-placement`).

```yaml case
name: a tabular is drawn the whole line wide by default, and at the width and height written
doenetML: |
    <tabular name="t"><row><cell>A</cell></row></tabular>
    <tabular name="u" width="300" height="200px"><row><cell>C</cell></row></tabular>
    <tabular name="v" width="50%"><row><cell>D</cell></row></tabular>
expect:
    renders:
        t: { width: "100%", height: null }
        u: { width: "300px", height: "200px" }
        v: { width: "50%", height: null }
```

## Headers

### tabular.header: the cells of a `<row header>` are header cells, and `inHeader` says so

**Statement.** A `<row>` with `header` (or `header="true"`) is a header row: its cells are drawn as
the table's header cells. A cell's `inHeader` is whether its row is a header row: `true` in one,
`false` otherwise, `header="false"` included. A row's `header` is its attribute's value
(PROPERTIES-2.1), `false` by default.

```yaml case
name: a header row's cells are in the header, the others aren't
doenetML: |
    <tabular>
      <row header><cell name="c1">A</cell><cell>B</cell></row>
      <row><cell name="c3">C</cell><cell>D</cell></row>
      <row header="false"><cell name="c5">E</cell></row>
    </tabular>
    <p>$c1.inHeader $c3.inHeader $c5.inHeader</p>
expect: { shows: "ABCDE true false false" }
```

```yaml case
name: header is a row's property
doenetML: |
    <tabular><row name="r1" header><cell>A</cell></row><row name="r2"><cell>B</cell></row></tabular>
expect:
    shows: "AB"
    references:
        - { ref: $r1.header, value: true }
        - { ref: $r2.header, value: false }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a row has no header property: cells-unknown-prop"
        fails:
            - "after the load: $r1.header is"
            - "after the load: $r2.header is"
```

```yaml case
name: a header row's cells are drawn as header cells, and the others as plain cells
doenetML: |
    <tabular name="t">
      <row header><cell>A</cell><cell>B</cell></row>
      <row><cell>C</cell><cell>D</cell></row>
      <row header="false"><cell>E</cell></row>
    </tabular>
expect:
    renders:
        t:
            rows:
                - cells: [{ text: A, header: true }, { text: B, header: true }]
                - cells: [{ text: C, header: false }, { text: D, header: false }]
                - cells: [{ text: E, header: false }]
```

## Alignment and borders

### tabular.cell-halign: a cell aligns by its own `hAlign`, else its row's, else its column's, else the tabular's

**Statement.** A cell's content is aligned across the cell by its `hAlign`: `start` (the default),
`center`, `end` or `justify`, written in any case; `start` and `end` follow the writing direction.
A cell that writes none takes its row's, then the one the `<column>` at the column it starts in
sets, then the tabular's, then `start`. So a `<column>`'s `hAlign` reaches every cell that starts in
its column, in every row, and a cell that spans several columns aligns as the first one it covers.
A row's `hAlign` is the one it writes, else the tabular's; a cell's, a row's and a tabular's
`hAlign` are properties (PROPERTIES-2.1), which give the alignment found so. A value that isn't one
of these words (`hAlign="middle"`) is an error at the attribute, and the tag is read as if the
attribute weren't written (DIAGNOSTICS-2.8): it takes its row's, column's or tabular's alignment,
not `start`.

```yaml case
name: the cell beats the row, the row the column, the column the tabular
doenetML: |
    <tabular name="t" hAlign="justify">
      <column hAlign="center"/>
      <row><cell name="c1">A</cell><cell name="c4">D</cell></row>
      <row name="r2" hAlign="end"><cell name="c2">B</cell><cell name="c3" hAlign="start">C</cell></row>
    </tabular>
expect:
    shows: "ADBC"
    references:
        - { ref: $c1.hAlign, value: center }
        - { ref: $c2.hAlign, value: end }
        - { ref: $c3.hAlign, value: start }
        - { ref: $c4.hAlign, value: justify }
        - { ref: $r2.hAlign, value: end }
        - { ref: $t.hAlign, value: justify }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular, a row and a cell have no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $c1.hAlign is"
            - "after the load: $c2.hAlign is"
            - "after the load: $c3.hAlign is"
            - "after the load: $c4.hAlign is"
            - "after the load: $r2.hAlign is"
            - "after the load: $t.hAlign is"
```

```yaml case
name: with nothing written, everything is start, and a row takes the tabular's
doenetML: |
    <tabular name="t"><row name="r"><cell name="c">A</cell></row></tabular>
    <tabular hAlign="center"><row name="r2"><cell name="d">B</cell></row></tabular>
expect:
    shows: "AB"
    references:
        - { ref: $t.hAlign, value: start }
        - { ref: $r.hAlign, value: start }
        - { ref: $c.hAlign, value: start }
        - { ref: $r2.hAlign, value: center }
        - { ref: $d.hAlign, value: center }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular, a row and a cell have no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $t.hAlign is"
            - "after the load: $r.hAlign is"
            - "after the load: $c.hAlign is"
            - "after the load: $r2.hAlign is"
            - "after the load: $d.hAlign is"
```

```yaml case
name: a column's alignment goes down the column, and a cell's own outranks it
doenetML: |
    <tabular>
      <column/>
      <column hAlign="end"/>
      <row><cell name="c1">A</cell><cell name="c2">1</cell></row>
      <row><cell name="c3">B</cell><cell name="c4" hAlign="center">2</cell></row>
      <row><cell name="c5">C</cell><cell name="c6">3</cell></row>
    </tabular>
expect:
    shows: "A1B2C3"
    references:
        - { ref: $c1.hAlign, value: start }
        - { ref: $c2.hAlign, value: end }
        - { ref: $c3.hAlign, value: start }
        - { ref: $c4.hAlign, value: center }
        - { ref: $c6.hAlign, value: end }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $c1.hAlign is"
            - "after the load: $c2.hAlign is"
            - "after the load: $c3.hAlign is"
            - "after the load: $c4.hAlign is"
            - "after the load: $c6.hAlign is"
```

```yaml case
name: a cell after a spanning cell takes the column it starts in
doenetML: |
    <tabular>
      <column hAlign="center"/>
      <column hAlign="justify"/>
      <column hAlign="end"/>
      <row><cell name="wide" colSpan="2">A</cell><cell name="after">B</cell></row>
    </tabular>
expect:
    shows: "AB"
    references:
        - { ref: $wide.hAlign, value: center }
        - { ref: $after.hAlign, value: end }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $wide.hAlign is"
            - "after the load: $after.hAlign is"
```

```yaml case
name: an alignment is read in any case
doenetML: |
    <tabular name="t" hAlign="End"><row name="r" hAlign="Justify"><cell name="c" hAlign="Center">A</cell></row></tabular>
expect:
    shows: "A"
    references:
        - { ref: $t.hAlign, value: end }
        - { ref: $r.hAlign, value: justify }
        - { ref: $c.hAlign, value: center }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular, a row and a cell have no hAlign property: cells-unknown-prop"
        fails:
            - "after the load: $t.hAlign is"
            - "after the load: $r.hAlign is"
            - "after the load: $c.hAlign is"
```

```yaml case
name: an alignment a cell can't take is an error at it, and the cell aligns as its row does
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t"><row hAlign="end"><cell name="c" hAlign="middle">A</cell></row></tabular>
expect:
    shows: "A ⟦⟧"
    renders:
        t: { rows: [{ cells: [{ hAlign: end }] }] }
    references:
        - { ref: $c.hAlign, value: end }
    diagnostics:
        - { level: error, marks: hAlign="middle" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "no diagnostic, and the cell reads the value as start, not as not written; no box"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].cells[1].hAlign is"
            - "after the load: $c.hAlign is"
            - 'after the load: no error at "hAlign=\"middle\""'
    cells:
        ref: "#4031, #4023"
        reason: "no diagnostic, and a cell has no hAlign property"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].cells[1].hAlign is"
            - "after the load: $c.hAlign is"
            - 'after the load: no error at "hAlign=\"middle\""'
```

```yaml case
name: each cell is drawn aligned by its own hAlign, else its row's, else its column's, else the tabular's
doenetML: |
    <tabular name="t" hAlign="justify">
      <column hAlign="center"/>
      <row><cell>A</cell><cell>D</cell></row>
      <row hAlign="end"><cell>B</cell><cell hAlign="start">C</cell></row>
    </tabular>
    <tabular name="u">
      <column hAlign="center"/><column hAlign="justify"/><column hAlign="end"/>
      <row><cell colSpan="2">W</cell><cell>X</cell></row>
    </tabular>
    <tabular name="v" hAlign="End"><row hAlign="Justify"><cell hAlign="Center">Y</cell><cell>Z</cell></row></tabular>
    <tabular name="w"><row><cell>Q</cell></row></tabular>
expect:
    renders:
        t:
            rows:
                - cells: [{ hAlign: center }, { hAlign: justify }]
                - cells: [{ hAlign: end }, { hAlign: start }]
        u:
            rows: [{ cells: [{ col: 1, span: 2, hAlign: center }, { col: 3, hAlign: end }] }]
        v:
            rows: [{ cells: [{ hAlign: center }, { hAlign: justify }] }]
        w:
            rows: [{ cells: [{ hAlign: start }] }]
```

### tabular.row-valign: a row aligns its cells vertically by its own `vAlign`, else the tabular's

**Statement.** The content of a row's cells is aligned up and down the row by the row's `vAlign`:
`top`, `middle` (the default) or `bottom`, written in any case. A row that writes none takes the
tabular's. A cell has no `vAlign` of its own. A row's and a tabular's `vAlign` are properties
(PROPERTIES-2.1), which give the alignment found so. A value that isn't one of these words
(`vAlign="sideways"`) is an error at the attribute, and the row is read as if the attribute weren't
written (DIAGNOSTICS-2.8): it takes the tabular's alignment, not `middle`.

```yaml case
name: a row's own vAlign, else the tabular's, else middle
doenetML: |
    <tabular name="t" vAlign="bottom"><row name="r1" vAlign="Top"><cell>A</cell></row><row name="r2"><cell>B</cell></row></tabular>
    <tabular name="u"><row name="r3"><cell>C</cell></row></tabular>
expect:
    shows: "ABC"
    references:
        - { ref: $t.vAlign, value: bottom }
        - { ref: $r1.vAlign, value: top }
        - { ref: $r2.vAlign, value: bottom }
        - { ref: $u.vAlign, value: middle }
        - { ref: $r3.vAlign, value: middle }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular and a row have no vAlign property: cells-unknown-prop"
        fails:
            - "after the load: $t.vAlign is"
            - "after the load: $r1.vAlign is"
            - "after the load: $r2.vAlign is"
            - "after the load: $u.vAlign is"
            - "after the load: $r3.vAlign is"
```

```yaml case
name: an alignment a row can't take is an error at it, and the row aligns as its tabular does
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t" vAlign="top"><row name="r" vAlign="sideways"><cell>A</cell></row></tabular>
expect:
    shows: "A ⟦⟧"
    renders:
        t: { rows: [{ vAlign: top }] }
    references:
        - { ref: $r.vAlign, value: top }
    diagnostics:
        - { level: error, marks: vAlign="sideways" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "no diagnostic, and the row reads the value as middle, not as not written; no box"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].vAlign is"
            - "after the load: $r.vAlign is"
            - 'after the load: no error at "vAlign=\"sideways\""'
    cells:
        ref: "#4031, #4023"
        reason: "no diagnostic, and a row has no vAlign property"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].vAlign is"
            - "after the load: $r.vAlign is"
            - 'after the load: no error at "vAlign=\"sideways\""'
```

```yaml case
name: each row is drawn aligned by its own vAlign, else the tabular's, else middle
doenetML: |
    <tabular name="t" vAlign="bottom"><row vAlign="Top"><cell>A</cell></row><row><cell>B</cell></row></tabular>
    <tabular name="u"><row><cell>C</cell></row><row vAlign="bottom"><cell>D</cell></row></tabular>
expect:
    renders:
        t: { rows: [{ vAlign: top }, { vAlign: bottom }] }
        u: { rows: [{ vAlign: middle }, { vAlign: bottom }] }
```

### tabular.borders: a border is `none`, `minor`, `medium` or `major`, and each edge has its own place to come from

**Statement.** A border is drawn at one of four weights: `none` (the default, no line), `minor`,
`medium` or `major`, written in any case. Each edge of a cell takes its weight from its own place:

- the bottom edge: the cell's `bottomBorder`, else its row's, else the tabular's;
- the trailing edge (the right one in a left-to-right document): the cell's `endBorder`, else the
  `endBorder` of the `<column>` at the last column the cell covers, else the tabular's; a cell that
  spans several columns draws no line inside the span;
- the leading edge of a row (the left one in a left-to-right document): the row's `startBorder`,
  else the tabular's;
- the top edge of the table: the tabular's `topBorder`, and over a column, that `<column>`'s
  `topBorder`.

A cell's own value wins, `none` included, which leaves a gap in a line its row, column or tabular
draws. Each of these attributes is a property (PROPERTIES-2.1) that gives the weight found so: a
cell's `bottomBorder` and `endBorder`, a row's `startBorder` and `bottomBorder`, a tabular's four. A
weight that isn't one of these words (`topBorder="thick"`) is an error at the attribute, and the tag
is read as if the attribute weren't written (DIAGNOSTICS-2.8): it takes the weight from where it
would with none written, not `none`.

```yaml case
name: a cell's bottom border from the cell, else the row, else the tabular
doenetML: |
    <tabular name="t" bottomBorder="medium">
      <row name="r1" bottomBorder="Minor"><cell name="c1" bottomBorder="major">A</cell><cell name="c2">B</cell></row>
      <row name="r2"><cell name="c3">C</cell><cell name="c4" bottomBorder="none">D</cell></row>
    </tabular>
    <tabular><row name="r3"><cell name="c5">E</cell></row></tabular>
expect:
    shows: "ABCDE"
    references:
        - { ref: $c1.bottomBorder, value: major }
        - { ref: $c2.bottomBorder, value: minor }
        - { ref: $c3.bottomBorder, value: medium }
        - { ref: $c4.bottomBorder, value: none }
        - { ref: $c5.bottomBorder, value: none }
        - { ref: $r1.bottomBorder, value: minor }
        - { ref: $r2.bottomBorder, value: medium }
        - { ref: $r3.bottomBorder, value: none }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a row and a cell have no bottomBorder property: cells-unknown-prop"
        fails:
            - "after the load: $c1.bottomBorder is"
            - "after the load: $c2.bottomBorder is"
            - "after the load: $c3.bottomBorder is"
            - "after the load: $c4.bottomBorder is"
            - "after the load: $c5.bottomBorder is"
            - "after the load: $r1.bottomBorder is"
            - "after the load: $r2.bottomBorder is"
            - "after the load: $r3.bottomBorder is"
```

```yaml case
name: a cell's end border from the cell, else its column, else the tabular
doenetML: |
    <tabular endBorder="medium">
      <column/>
      <column endBorder="minor"/>
      <row><cell name="c1">A</cell><cell name="c2">1</cell><cell name="c3">x</cell></row>
      <row><cell name="c4" endBorder="Major">B</cell><cell name="c5" endBorder="none">2</cell><cell>y</cell></row>
    </tabular>
expect:
    shows: "A1xB2y"
    references:
        - { ref: $c1.endBorder, value: medium }
        - { ref: $c2.endBorder, value: minor }
        - { ref: $c3.endBorder, value: medium }
        - { ref: $c4.endBorder, value: major }
        - { ref: $c5.endBorder, value: none }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no endBorder property: cells-unknown-prop"
        fails:
            - "after the load: $c1.endBorder is"
            - "after the load: $c2.endBorder is"
            - "after the load: $c3.endBorder is"
            - "after the load: $c4.endBorder is"
            - "after the load: $c5.endBorder is"
```

```yaml case
name: a spanning cell takes its end border from the last column it covers
doenetML: |
    <tabular>
      <column hAlign="center" endBorder="minor"/>
      <column hAlign="end" endBorder="major"/>
      <column/>
      <row><cell name="wide" colSpan="2">A</cell><cell name="tail">B</cell></row>
    </tabular>
expect:
    shows: "AB"
    references:
        - { ref: $wide.hAlign, value: center }
        - { ref: $wide.endBorder, value: major }
        - { ref: $tail.endBorder, value: none }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no hAlign or endBorder property: cells-unknown-prop"
        fails:
            - "after the load: $wide.hAlign is"
            - "after the load: $wide.endBorder is"
            - "after the load: $tail.endBorder is"
```

```yaml case
name: a row's start border from the row, else the tabular, and the tabular's own borders
doenetML: |
    <tabular name="t" topBorder="Minor" startBorder="major" bottomBorder="medium" endBorder="minor">
      <row name="r1" startBorder="Minor"><cell>A</cell></row>
      <row name="r2"><cell>B</cell></row>
    </tabular>
    <tabular name="u"><row name="r3"><cell>C</cell></row></tabular>
expect:
    shows: "ABC"
    references:
        - { ref: $r1.startBorder, value: minor }
        - { ref: $r2.startBorder, value: major }
        - { ref: $r3.startBorder, value: none }
        - { ref: $t.topBorder, value: minor }
        - { ref: $t.startBorder, value: major }
        - { ref: $t.bottomBorder, value: medium }
        - { ref: $t.endBorder, value: minor }
        - { ref: $u.topBorder, value: none }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a tabular and a row have no border properties: cells-unknown-prop"
        fails:
            - "after the load: $r1.startBorder is"
            - "after the load: $r2.startBorder is"
            - "after the load: $r3.startBorder is"
            - "after the load: $t.topBorder is"
            - "after the load: $t.startBorder is"
            - "after the load: $t.bottomBorder is"
            - "after the load: $t.endBorder is"
            - "after the load: $u.topBorder is"
```

```yaml case
name: a border weight a tabular or a row can't take is an error at it, and is read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t" topBorder="thick" bottomBorder="major"><row name="r" bottomBorder="dotted"><cell name="c">A</cell></row></tabular>
expect:
    shows: "A ⟦⟧ ⟦⟧"
    renders:
        t: { topBorder: none, rows: [{ cells: [{ bottomBorder: major }] }] }
    references:
        - { ref: $t.topBorder, value: none }
        - { ref: $r.bottomBorder, value: major }
        - { ref: $c.bottomBorder, value: major }
    diagnostics:
        - { level: error, marks: topBorder="thick" }
        - { level: error, marks: bottomBorder="dotted" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "an info at the whole tabular, and nothing for the row, whose value reads as none, not as not written; no box"
        fails:
            - "after the load: shows"
            - "after the load: $r.bottomBorder is"
            - "after the load: renders t: rows[1].cells[1].bottomBorder is"
            - "after the load: $c.bottomBorder is"
            - 'after the load: no error at "topBorder=\"thick\""'
            - 'after the load: no error at "bottomBorder=\"dotted\""'
            - 'after the load: unexpected info doenet-i0048 at "<tabular name=\"t\" topBorder=\"thick\"'
    cells:
        ref: "#4031, #4023"
        reason: "no diagnostic, and a tabular, a row and a cell have no border properties"
        fails:
            - "after the load: shows"
            - "after the load: $t.topBorder is"
            - "after the load: $r.bottomBorder is"
            - "after the load: renders t: rows[1].cells[1].bottomBorder is"
            - "after the load: $c.bottomBorder is"
            - 'after the load: no error at "topBorder=\"thick\""'
            - 'after the load: no error at "bottomBorder=\"dotted\""'
```

```yaml case
name: a border weight a cell can't take is an error at it, and the cell takes its edge from the tabular
principle: DIAGNOSTICS-2.8
doenetML: |
    <tabular name="t" endBorder="minor"><row><cell name="c" endBorder="dashed">A</cell></row></tabular>
expect:
    shows: "A ⟦⟧"
    renders:
        t: { rows: [{ cells: [{ endBorder: minor }] }] }
    references:
        - { ref: $c.endBorder, value: minor }
    diagnostics:
        - { level: error, marks: endBorder="dashed" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "no diagnostic, and the cell reads the value as none, not as not written; no box"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].cells[1].endBorder is"
            - "after the load: $c.endBorder is"
            - 'after the load: no error at "endBorder=\"dashed\""'
    cells:
        ref: "#4031, #4023"
        reason: "no diagnostic, and a cell has no endBorder property"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].cells[1].endBorder is"
            - "after the load: $c.endBorder is"
            - 'after the load: no error at "endBorder=\"dashed\""'
```

```yaml case
name: each cell is drawn with the bottom border it takes from itself, its row or the tabular
doenetML: |
    <tabular name="t" bottomBorder="medium">
      <row bottomBorder="Minor"><cell bottomBorder="major">A</cell><cell>B</cell></row>
      <row><cell>C</cell><cell bottomBorder="none">D</cell></row>
    </tabular>
    <tabular name="u"><row><cell>E</cell></row></tabular>
expect:
    renders:
        t:
            rows:
                - cells: [{ bottomBorder: major }, { bottomBorder: minor }]
                - cells: [{ bottomBorder: medium }, { bottomBorder: none }]
        u: { rows: [{ cells: [{ bottomBorder: none }] }] }
```

```yaml case
name: each cell is drawn with the end border it takes from itself, its last column or the tabular, and none inside a span
doenetML: |
    <tabular name="t" endBorder="medium">
      <column/>
      <column endBorder="minor"/>
      <row><cell>A</cell><cell>1</cell><cell>x</cell></row>
      <row><cell endBorder="Major">B</cell><cell endBorder="none">2</cell><cell>y</cell></row>
    </tabular>
    <tabular name="u">
      <column endBorder="minor"/><column endBorder="major"/><column/>
      <row><cell colSpan="2">W</cell><cell>Z</cell></row>
    </tabular>
expect:
    renders:
        t:
            rows:
                - cells: [{ endBorder: medium }, { endBorder: minor }, { endBorder: medium }]
                - cells: [{ endBorder: major }, { endBorder: none }, { endBorder: medium }]
        u:
            numColumns: 3
            rows: [{ cells: [{ col: 1, span: 2, endBorder: major }, { col: 3, endBorder: none }] }]
```

```yaml case
name: each row is drawn with its start border, the table with its top border, and a column's top border over that column only
doenetML: |
    <tabular name="t" topBorder="Minor" startBorder="major">
      <column/><column topBorder="major"/>
      <row startBorder="Minor"><cell>A</cell><cell>B</cell></row>
      <row><cell>C</cell><cell>D</cell></row>
    </tabular>
    <tabular name="u"><row><cell>E</cell></row></tabular>
expect:
    renders:
        t:
            topBorder: minor
            columns: [{ topBorder: none }, { topBorder: major }]
            rows: [{ startBorder: minor }, { startBorder: major }]
        u: { topBorder: none, columns: [], rows: [{ startBorder: none }] }
```

```yaml case
name: a colSpan past 1000 is drawn across 1000 columns, with the end border of column 1000
doenetML: |
    <tabular name="t" endBorder="minor">
      <column colNum="1000" endBorder="major"/>
      <row><cell colSpan="2000000">A</cell><cell>B</cell></row>
    </tabular>
expect:
    renders:
        t:
            numColumns: 1001
            rows: [{ cells: [{ col: 1, span: 1000, endBorder: major }, { col: 1001, endBorder: minor }] }]
expectedFailures:
    cells:
        ref: "#4054"
        reason: "a column's colNum is ignored, so the column with the end border lands at column 1"
        fails:
            - "after the load: renders t: rows[1].cells[1].endBorder is"
```

```yaml case
name: a row's startBorder that isn't a weight is an error at the attribute, and the row takes the tabular's
principle: DIAGNOSTICS-2.8
doenetML: <tabular name="t" startBorder="major"><row name="r" startBorder="dotted"><cell>A</cell></row></tabular>
expect:
    shows: A ⟦⟧
    renders: { t: { rows: [{ startBorder: major }] } }
    diagnostics: [{ level: error, marks: startBorder="dotted" }]
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "no diagnostic, and the row is read as none; no box"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].startBorder"
            - 'after the load: no error at "startBorder=\"dotted\""'
    cells:
        ref: "#4031, #4023"
        reason: "no diagnostic, and the row is read as none; no box"
        fails:
            - "after the load: shows"
            - "after the load: renders t: rows[1].startBorder"
            - 'after the load: no error at "startBorder=\"dotted\""'
```

## What a cell holds

### tabular.cell-values: a cell's `text` is its content's text, its `math` that read as math, its `number` that math's value

**Statement.** A cell's `text` is the text of what it holds, as a `<text>` around it would read it
(a `<math>` that is all it holds as the text it draws, VALUES-2.1), and the empty text when it
holds nothing. Its `math` is the value of the one `<math>` it holds when that is all it holds, and
otherwise its text read as math, a blank (`＿`) when the text can't be read so. Its `number` is the
numeric value of its `math`, `NaN` when it has none (a word, a blank, a complex number). The three
follow what the cell holds as it changes. Where a value is read, a cell is read as one of these:
`<text>$c</text>` reads its `text`, `<math>$c+1</math>` its `math`, and `<number>$c</number>` its
`number`.

```yaml case
name: text, math and number of a cell
doenetML: |
    <tabular>
      <row><cell name="a">q</cell><cell name="b"><math>x^2</math></cell><cell name="c">3/4</cell><cell name="d"></cell></row>
    </tabular>
    <p><text>$a.text</text> <math>$b.math</math> <math>$c.math</math> <number>$c.number</number></p>
    <p>|<text>$d.text</text>| <math>$d.math</math> $d.number $a.number</p>
expect: { shows: "q x^{2} 3/4 q x^{2} \\frac{3}{4} 0.75 || ＿ NaN NaN" }
```

```yaml case
name: a cell that holds only a math has that math's value, not its drawn text read again, and that text as its text
doenetML: |
    <tabular><row><cell name="c"><math displayDigits="2">3.14159</math></cell></row></tabular>
expect:
    shows: "3.1"
    references:
        - { ref: $c.text, value: "3.1" }
        - { ref: $c.number, value: 3.14159 }
expectedFailures:
    cells:
        ref: "#3582"
        reason: "a cell's text writes the math at full precision: 3.14159"
        fails:
            - "after the load: $c.text is"
```

```yaml case
name: a number with no real value is NaN
doenetML: |
    <tabular><row><cell name="c1">sqrt(-4)</cell><cell name="c2">7</cell><cell name="c3">pi/4</cell></row></tabular>
    <p>$c1.number</p>
expect:
    shows: "sqrt(-4) 7 pi/4 NaN"
    references:
        - { ref: $c2.number, value: 7 }
        - { ref: $c3.number, value: 0.7853981633974483 }
```

```yaml case
name: a cell's values follow an input it holds
doenetML: |
    <tabular><row><cell name="c"><mathInput name="mi" prefill="2"/></cell></row></tabular>
    <p>$c.text <number>$c.number</number></p>
expect: { shows: "[2] 2 2" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[5] 5 5" } }
```

```yaml case
name: a cell where a value is read is read as its text, math or number
doenetML: |
    <tabular><row><cell name="c">7</cell><cell name="d">x</cell></row></tabular>
    <p><text>$c</text> <math>$c+1</math> <number>$c+1</number> <math>$d^2</math></p>
expect: { shows: "7x 7 7+1 8 x^{2}" }
expectedFailures:
    cells:
        ref: "#4034"
        reason: "a cell has no value: a warning in a text, an error in a math or a number"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0203 at "$c"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>$c+1</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$c+1</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>$d^2</math>"'
```

### tabular.cell-prefill: a cell that holds nothing holds its `prefill`

**Statement.** A cell written with nothing inside it, or only white space (spaces, tabs, line
breaks), holds its `prefill`, a text, the empty text by default: it draws it, and its `text`,
`math` and `number` are read from it. A cell that holds something ignores its `prefill`. A cell's
`prefill` is a property (PROPERTIES-2.1).

```yaml case
name: an empty cell's values are its prefill; a cell with content ignores it
doenetML: |
    <tabular><row><cell name="c" prefill="7"/><cell name="d" prefill="x">y</cell></row></tabular>
    <p>$c.text <number>$c.number</number> $d.text</p>
expect: { shows: "y 7 7 y" }
```

```yaml case
name: a cell with only white space inside holds its prefill and draws it
doenetML: |
    <tabular name="t"><row><cell name="c" prefill="7"> </cell><cell name="d" prefill="x">
    </cell></row></tabular>
expect:
    renders:
        t: { rows: [{ cells: [{ text: "7" }, { text: x }] }] }
    references:
        - { ref: $c.text, value: "7" }
        - { ref: $c.number, value: 7 }
        - { ref: $d.text, value: x }
expectedFailures:
    js:
        ref: "#4089"
        reason: "a cell holding only white space holds that, not its prefill: its text is a space and its number NaN"
        fails:
            - "after the load: renders t: rows[1].cells[1].text is"
            - "after the load: renders t: rows[1].cells[2].text is"
            - "after the load: $c.text is"
            - "after the load: $c.number is"
            - "after the load: $d.text is"
    cells:
        ref: "#4055"
        reason: "the cell's values are its prefill, but the prefill is not sent to be drawn"
        fails:
            - "after the load: renders t: rows[1].cells[1].text is"
            - "after the load: renders t: rows[1].cells[2].text is"
```

```yaml case
name: prefill is a property
doenetML: |
    <tabular><row><cell name="c" prefill="7"/><cell name="d">y</cell></row></tabular>
expect:
    references:
        - { ref: $c.prefill, value: "7" }
        - { ref: $d.prefill, value: "" }
expectedFailures:
    cells:
        ref: "#4023"
        reason: "a cell has no prefill property: cells-unknown-prop"
        fails:
            - "after the load: $c.prefill is"
            - "after the load: $d.prefill is"
```

```yaml case
name: an empty cell draws its prefill, and a cell with content draws its content
doenetML: |
    <tabular name="t"><row><cell prefill="7"/><cell prefill="x">y</cell><cell/></row></tabular>
expect:
    renders:
        t: { rows: [{ cells: [{ text: "7" }, { text: y }, { text: "" }] }] }
expectedFailures:
    cells:
        ref: "#4055"
        reason: "an empty cell draws nothing: its prefill is read as its value but not sent to be drawn"
        fails:
            - "after the load: renders t: rows[1].cells[1].text is"
```

## Open items

- **Size properties.** A size property (`$t.width`) shows nothing on the JavaScript core (#4006),
  and is no property on the cells core (#4023); `tabular.size` is checked through what is drawn.
- **`addChildren` and `deleteChildren`**, the actions that add rows to a tabular and remove them:
  no statement yet.
- The meta properties every tag has (`hidden`, `disabled`, `fixed`, `fixLocation`, `styleNumber`,
  `isResponse`, `doenetML`) are the principles'.
