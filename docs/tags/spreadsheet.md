# `<spreadsheet>`

What a `<spreadsheet>` does, with `<cellBlock>`, the tag that places a block of its cells: the grid
it draws and its size, its headers, hidden and fixed rows and columns, where each `<cell>` goes
(loose, in a `<row>`, in a `<column>`, in a `<cellBlock>`, by `rowNum` and `colNum`), what it holds
and how its cells are reached (`cells`, `cellB3`, `rows`, `columns`, ranges), its formulas
(`evaluatedCells`), the points in its cells (`pointsInCells`), what a reader types into it, and
cells copied from one spreadsheet into another. This is a tag spec ([README](README.md)): each
statement has an id from what it says, `spreadsheet.cell-placement`, and under it the cases that
check it, run on the JavaScript core and the cells core. A `<cellBlock>` is used only in a
spreadsheet, so it is stated here, as `spreadsheet.cell-block`.

A spreadsheet's `<cell>`s, `<row>`s and `<column>`s are the tags a `<tabular>` is built from: what a
cell holds, its `text`, `math` and `number`, and its `prefill` are stated in the tables spec
(`tabular.cell-values`, `tabular.cell-prefill`), and hold of a cell in a spreadsheet too. Where a
cell, a row or a column goes is the spreadsheet's own, and is stated here: in a `<tabular>`, `rowNum`
and `colNum` are ignored (`tabular.row-col-num-ignored`).

What every tag does, a spreadsheet too, is stated by the principles, and checked there; a statement
here names the principle:

- a child a spreadsheet doesn't use, such as text or a `<p>` loose in it, is a warning at the
  spreadsheet (DIAGNOSTICS-2.1); a `<cell>` and a `<row>` are used in a spreadsheet without a
  `<tabular>` around them;
- a spreadsheet in a `<p>` is a warning at the `<p>`, and is still drawn (DIAGNOSTICS-2.1);
- a spreadsheet is indexed through `cells`: `$s.cells[1][2]` is a cell, and `$s[1]` names nothing,
  with a warning (NAMES-1.3);
- a cell's address past the grid's edge, `$s.cellC1` of a spreadsheet two columns wide, names
  nothing: an error at the reference when the DoenetML fixes the grid's size (DIAGNOSTICS-2.7), an
  info while a value decides it (DIAGNOSTICS-2.2);
- a property with an attribute's name is the attribute's value, written or default
  (PROPERTIES-2.1): `$s.minNumRows`, `$s.rowHeaders`, `$s.hiddenColumns`;
- a change written to a cell's `math` or `text`, by an input bound to it, changes what the cell
  holds, and the spreadsheet with it (PROPERTIES-1.2);
- `fixed` and `disabled` on a spreadsheet, or on a container around it, keep the reader from typing
  into its cells (INHERITANCE-1.1, INHERITANCE-1.4, INHERITANCE-1.5); on a `<cell>`, a `<row>`, a
  `<column>` or a `<cellBlock>`, they keep the reader from typing into the cells written inside that
  tag, and no others (`spreadsheet.reader-edits`);
- what a `<repeat>`, a `<group>` or a `<select>` makes in a spreadsheet or a row is cells or rows in
  their places (PLACEMENT-1.1, PLACEMENT-1.2);
- `<spreadsheet extend="$s"/>` is the spreadsheet again, its cells shared, and rows written inside
  it come after the source's (REFERENCES-1.9, REFERENCES-2.3); a `copy` adds its rows after the
  source's, unlinked; a reload keeps what the reader typed (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces,
and a reference check is a reference's exact `value`. `shows` doesn't read a spreadsheet's grid:
`renders` reads what a named spreadsheet draws (`kind: spreadsheet`), its size, the text drawn in
each cell, its headers, its hidden and fixed rows and columns, its width and height, and which
cells a reader can type into. The statements are checked both ways: through what is drawn, and
through the properties that hold it (`$s.numRows`, `$s.cellB3.text`). A cell is reached as a
`<cell>`, not as a value, so a reference check reads its `text`, `math` or `number`. A reader's
typing into a cell is the step `typeCell` (`docs/tags/README.md`).

## The grid

### spreadsheet.size: a spreadsheet has at least `minNumRows` rows and `minNumColumns` columns, and grows to hold its cells

**Statement.** A `<spreadsheet>` draws a grid of cells a reader can type into. It has at least
`minNumRows` rows and `minNumColumns` columns, 4 and 4 by default, and more when a cell is placed
past them (`spreadsheet.cell-placement`) or a `<column>` lands past them: it has as many rows as
reach the last row a cell is placed in, and as many columns as reach the last column a cell is
placed in or a `<column>` lands at, as in a tabular (`tabular.column-placement`: a `<column>` past
column 1000 lands nowhere). `numRows` and `numColumns` are how many rows and columns it has. They
follow `minNumRows` and `minNumColumns` as they change.

```yaml case
name: four rows and four columns by default, or the least written
doenetML: |
    <spreadsheet name="s"/>
    <spreadsheet name="t" minNumRows="2" minNumColumns="6"/>
    <spreadsheet name="u" minNumRows="0" minNumColumns="0"/>
expect:
    references:
        - { ref: $s.numRows, value: 4 }
        - { ref: $s.numColumns, value: 4 }
        - { ref: $t.numRows, value: 2 }
        - { ref: $t.numColumns, value: 6 }
        - { ref: $u.numRows, value: 0 }
        - { ref: $u.numColumns, value: 0 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has no numRows or numColumns property"
        fails:
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $t.numRows is"
            - "after the load: $t.numColumns is"
            - "after the load: $u.numRows is"
            - "after the load: $u.numColumns is"
```

```yaml case
name: the grid drawn is four rows by four columns by default, or the least written, and grows to hold a cell
doenetML: |
    <spreadsheet name="s"/>
    <spreadsheet name="t" minNumRows="2" minNumColumns="3"/>
    <spreadsheet name="u" minNumRows="1" minNumColumns="1"><cell rowNum="2" colNum="C">a</cell></spreadsheet>
expect:
    renders:
        s:
            kind: spreadsheet
            numRows: 4
            numColumns: 4
            rows: [["", "", "", ""], ["", "", "", ""], ["", "", "", ""], ["", "", "", ""]]
        t: { kind: spreadsheet, numRows: 2, numColumns: 3, rows: [["", "", ""], ["", "", ""]] }
        u: { kind: spreadsheet, numRows: 2, numColumns: 3, rows: [["", "", ""], ["", "", a]] }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: numRows"
            - "after the load: renders s: numColumns"
            - "after the load: renders s: rows"
            - "after the load: renders t: numRows"
            - "after the load: renders t: numColumns"
            - "after the load: renders t: rows"
            - "after the load: renders u: numRows"
            - "after the load: renders u: numColumns"
            - "after the load: renders u: rows"
```

```yaml case
name: a cell placed past the least size adds the rows and columns that reach it
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell rowNum="7" colNum="C">a</cell></spreadsheet>
expect:
    references:
        - { ref: $s.numRows, value: 7 }
        - { ref: $s.numColumns, value: 3 }
        - { ref: $s.cellC7.text, value: a }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.cellC7.text is"
```

```yaml case
name: a column lands past the least size, with or without cells, and one past column 1000 adds none
doenetML: |
    <spreadsheet name="a" minNumColumns="1"><cell>a</cell><column colNum="6"/></spreadsheet>
    <spreadsheet name="b" minNumColumns="1"><column width="40%"/><column width="60%"/><row><cell>x</cell></row></spreadsheet>
    <spreadsheet name="c" minNumColumns="2"><column colNum="2000000" width="40%"/><column width="20%"/></spreadsheet>
expect:
    references:
        - { ref: $a.numColumns, value: 6 }
        - { ref: $b.numColumns, value: 2 }
        - { ref: $c.numColumns, value: 2 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $a.numColumns is"
            - "after the load: $b.numColumns is"
            - "after the load: $c.numColumns is"
```

```yaml case
name: the size follows a least size that changes
doenetML: |
    <mathInput name="n" prefill="2"/>
    <spreadsheet name="s" minNumRows="$n" minNumColumns="1"/>
expect:
    shows: "[2]"
    references:
        - { ref: $s.numRows, value: 2 }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect:
          shows: "[5]"
          references:
              - { ref: $s.numRows, value: 5 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has no numRows property"
        fails:
            - "after the load: $s.numRows is"
            - "after step 1 (typeMath): $s.numRows is"
```

### spreadsheet.layout: headers, hidden rows and columns, and rows and columns that stay in view

**Statement.** A spreadsheet draws a header beside each row, its number from 1, and above each
column, its letters (`A`, `B`, … `Z`, `AA`, …), unless `rowHeaders` or `columnHeaders` is false;
both are true by default. `hiddenRows` and `hiddenColumns` are lists of the rows and columns, by
number from 1, that are not drawn, none by default; the others keep their headers. `fixedRowsTop`
and `fixedColumnsLeft` are how many rows at the top and columns at the left stay in view as the grid
scrolls, 0 by default. `width` is how wide it is drawn, the whole line by default, and `height` how
tall. The cells of a `<row header>` are drawn as headers (`tabular.header`). Each attribute is a
property with its name (PROPERTIES-2.1).

```yaml case
name: the defaults
doenetML: <spreadsheet name="s"/>
expect:
    references:
        - { ref: $s.rowHeaders, value: true }
        - { ref: $s.columnHeaders, value: true }
        - { ref: $s.fixedRowsTop, value: 0 }
        - { ref: $s.fixedColumnsLeft, value: 0 }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet's layout attributes are not properties"
        fails:
            - "after the load: $s.rowHeaders is"
            - "after the load: $s.columnHeaders is"
            - "after the load: $s.fixedRowsTop is"
            - "after the load: $s.fixedColumnsLeft is"
```

```yaml case
name: the values written
doenetML: |
    <spreadsheet name="s" rowHeaders="false" columnHeaders="false" fixedRowsTop="2" fixedColumnsLeft="1"
      hiddenRows="2 4" hiddenColumns="1"/>
expect:
    references:
        - { ref: $s.rowHeaders, value: false }
        - { ref: $s.columnHeaders, value: false }
        - { ref: $s.fixedRowsTop, value: 2 }
        - { ref: $s.fixedColumnsLeft, value: 1 }
        - { ref: "$s.hiddenRows[1]", value: 2 }
        - { ref: "$s.hiddenRows[2]", value: 4 }
        - { ref: "$s.hiddenColumns[1]", value: 1 }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet's layout attributes are not properties"
        fails:
            - "after the load: $s.rowHeaders is"
            - "after the load: $s.columnHeaders is"
            - "after the load: $s.fixedRowsTop is"
            - "after the load: $s.fixedColumnsLeft is"
            - "after the load: $s.hiddenRows[1] is"
            - "after the load: $s.hiddenRows[2] is"
            - "after the load: $s.hiddenColumns[1] is"
```

```yaml case
name: the headers drawn, by default numbers and letters, and none when turned off
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="3"/>
    <spreadsheet name="t" minNumRows="2" minNumColumns="2" rowHeaders="false" columnHeaders="false"/>
expect:
    renders:
        s: { kind: spreadsheet, rowHeaders: ["1", "2"], columnHeaders: [A, B, C] }
        t: { kind: spreadsheet, rowHeaders: null, columnHeaders: null }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: rowHeaders"
            - "after the load: renders s: columnHeaders"
```

```yaml case
name: hidden rows and columns aren't drawn, and the others keep their headers
doenetML: |
    <spreadsheet name="s" minNumRows="3" minNumColumns="3" hiddenRows="2" hiddenColumns="1">
      <row><cell>a</cell><cell>b</cell><cell>c</cell></row>
      <row><cell>d</cell><cell>e</cell><cell>f</cell></row>
      <row><cell>g</cell><cell>h</cell><cell>i</cell></row>
    </spreadsheet>
expect:
    renders:
        s:
            kind: spreadsheet
            numRows: 3
            numColumns: 3
            rows: [[b, c], [h, i]]
            rowHeaders: ["1", "3"]
            columnHeaders: [B, C]
            hiddenRows: [2]
            hiddenColumns: [1]
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: rows"
            - "after the load: renders s: rowHeaders"
            - "after the load: renders s: columnHeaders"
            - "after the load: renders s: hiddenRows"
            - "after the load: renders s: hiddenColumns"
```

```yaml case
name: the rows and columns that stay in view, and the size drawn
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2" fixedRowsTop="1" fixedColumnsLeft="1" width="300px" height="200px"/>
    <spreadsheet name="t" minNumRows="2" minNumColumns="2"/>
expect:
    renders:
        s: { kind: spreadsheet, fixedRowsTop: 1, fixedColumnsLeft: 1, width: 300px, height: 200px }
        t: { kind: spreadsheet, fixedRowsTop: 0, fixedColumnsLeft: 0, width: "100%" }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: fixedRowsTop"
            - "after the load: renders s: fixedColumnsLeft"
            - "after the load: renders s: width"
            - "after the load: renders s: height"
            - "after the load: renders t: width"
```

```yaml case
name: the cells of a header row are drawn as headers
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="3">
      <row header><cell>name</cell><cell>value</cell></row>
      <row><cell>a</cell><cell>1</cell></row>
    </spreadsheet>
expect:
    renders:
        s: { kind: spreadsheet, rows: [[name, value, ""], [a, "1", ""]], headerCells: [A1, B1] }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: rows[1]"
            - "after the load: renders s: rows[2]"
```

### spreadsheet.size-number: a least size or a number of fixed rows or columns that isn't whole is rounded; one below 0 is an error

**Statement.** `minNumRows`, `minNumColumns`, `fixedRowsTop` and `fixedColumnsLeft` written as a
number that isn't whole are rounded to the nearest whole number, a half up, as a `rowNum` is
(`spreadsheet.place-number`): `2.5` is 3, `1.4` is 1, `-0.4` is 0. One that is below 0 once
rounded is an error at the attribute (DIAGNOSTICS-2.8), and the spreadsheet is made as if the
attribute weren't written: 4 rows or 4 columns, or none fixed.

```yaml case
name: a least size or a number of fixed rows or columns that isn't whole is rounded, a half up
doenetML: |
    <spreadsheet name="s" minNumRows="2.5" minNumColumns="1.4" fixedRowsTop="1.6" fixedColumnsLeft="0.5"/>
    <spreadsheet name="u" minNumRows="-0.4" minNumColumns="1"/>
expect:
    references:
        - { ref: $s.numRows, value: 3 }
        - { ref: $s.numColumns, value: 1 }
        - { ref: $s.minNumRows, value: 3 }
        - { ref: $s.fixedRowsTop, value: 2 }
        - { ref: $s.fixedColumnsLeft, value: 1 }
        - { ref: $u.numRows, value: 0 }
    renders:
        s: { kind: spreadsheet, numRows: 3, numColumns: 1, fixedRowsTop: 2, fixedColumnsLeft: 1 }
expectedFailures:
    js:
        ref: "#4145"
        reason: "a least size that isn't whole is kept as is, and no cells are drawn"
        fails:
            - "after the load: renders s: numRows"
            - "after the load: renders s: numColumns"
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.minNumRows is"
    cells:
        ref: "#3367, #2970"
        reason: "a spreadsheet is drawn as a plain table of its cells, and has none of its grid's properties"
        fails:
            - "after the load: renders s: numRows"
            - "after the load: renders s: numColumns"
            - "after the load: renders s: fixedRowsTop"
            - "after the load: renders s: fixedColumnsLeft"
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.minNumRows is"
            - "after the load: $s.fixedRowsTop is"
            - "after the load: $s.fixedColumnsLeft is"
            - "after the load: $u.numRows is"
```

```yaml case
name: a least size or a number of fixed rows or columns below 0 is an error at it, read as not written
doenetML: |
    <spreadsheet name="t" minNumRows="-1" minNumColumns="-2" fixedRowsTop="-1" fixedColumnsLeft="-3"/>
    <spreadsheet name="f" minNumRows="2" minNumColumns="2" fixedRowsTop="1"/>
expect:
    diagnostics:
        - { level: error, marks: 'minNumRows="-1"' }
        - { level: error, marks: 'minNumColumns="-2"' }
        - { level: error, marks: 'fixedRowsTop="-1"' }
        - { level: error, marks: 'fixedColumnsLeft="-3"' }
    references:
        - { ref: $t.numRows, value: 4 }
        - { ref: $t.numColumns, value: 4 }
        - { ref: $t.fixedRowsTop, value: 0 }
        - { ref: $t.fixedColumnsLeft, value: 0 }
        - { ref: $f.fixedRowsTop, value: 1 }
    renders:
        t: { kind: spreadsheet, numRows: 4, numColumns: 4, fixedRowsTop: 0, fixedColumnsLeft: 0 }
expectedFailures:
    js:
        ref: "#4145"
        reason: "no diagnostic, and a least size below 0 is 0"
        fails:
            - "after the load: renders t: numRows"
            - "after the load: renders t: numColumns"
            - "after the load: $t.numRows is"
            - "after the load: $t.numColumns is"
            - 'after the load: no error at "minNumRows=\"-1\""'
            - 'after the load: no error at "minNumColumns=\"-2\""'
            - 'after the load: no error at "fixedRowsTop=\"-1\""'
            - 'after the load: no error at "fixedColumnsLeft=\"-3\""'
    cells:
        ref: "#3367, #2970"
        reason: "no diagnostic, and a spreadsheet is drawn as a plain table of its cells, with none of its grid's properties"
        fails:
            - "after the load: renders t: numRows"
            - "after the load: renders t: numColumns"
            - "after the load: $t.numRows is"
            - "after the load: $t.numColumns is"
            - "after the load: $t.fixedRowsTop is"
            - "after the load: $t.fixedColumnsLeft is"
            - "after the load: $f.fixedRowsTop is"
            - 'after the load: no error at "minNumRows=\"-1\""'
            - 'after the load: no error at "minNumColumns=\"-2\""'
            - 'after the load: no error at "fixedRowsTop=\"-1\""'
            - 'after the load: no error at "fixedColumnsLeft=\"-3\""'
```

## Where cells go

### spreadsheet.cell-placement: a cell goes where its `rowNum` and `colNum` say, else after the cell before it

**Statement.** A `<cell>` written loose in a spreadsheet is placed at the row its `rowNum` names and
the column its `colNum` names. Each is a number counted from 1 or letters, in either case (`B` and
`b` are 2, `AA` is 27). The first cell without them is at row 1, column 1 (`A1`). A cell with
neither goes in the row of the cell before it, one column to its right. A cell with only `colNum`
goes in the row of the cell before it, and one with only `rowNum` in the column of the cell before
it.

```yaml case
name: cells after the one before, or at their row and column
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <cell>first</cell>
      <cell>second</cell>
      <cell colNum="C" rowNum="3">hello</cell>
      <cell>bye</cell>
      <cell colNum="B">before</cell>
      <cell rowNum="2">above</cell>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellA1.text, value: first }
        - { ref: $s.cellB1.text, value: second }
        - { ref: $s.cellC3.text, value: hello }
        - { ref: $s.cellD3.text, value: bye }
        - { ref: $s.cellB3.text, value: before }
        - { ref: $s.cellB2.text, value: above }
        - { ref: $s.cellA2.text, value: "" }
        - { ref: $s.numRows, value: 3 }
        - { ref: $s.numColumns, value: 4 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellC3.text is"
            - "after the load: $s.cellD3.text is"
            - "after the load: $s.cellB3.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellA2.text is"
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
```

```yaml case
name: the cells drawn where they are placed
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <cell>first</cell>
      <cell colNum="C" rowNum="3">hello</cell>
      <cell>bye</cell>
      <cell colNum="b">before</cell>
      <cell rowNum="2">above</cell>
    </spreadsheet>
expect:
    renders:
        s:
            kind: spreadsheet
            rows: [[first, "", "", ""], ["", above, "", ""], ["", before, hello, bye]]
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: rows"
```

```yaml case
name: a row or column by letters, in either case
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell rowNum="b" colNum="aa">x</cell></spreadsheet>
expect:
    references:
        - { ref: $s.numRows, value: 2 }
        - { ref: $s.numColumns, value: 27 }
        - { ref: $s.cellAA2.text, value: x }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.cellAA2.text is"
```

### spreadsheet.place-number: a `rowNum` or `colNum` that isn't whole is rounded; one below 1 is an error

**Statement.** A cell's, a row's, a column's or a cell block's `rowNum` or `colNum` written as a
number that isn't whole is rounded to the nearest whole number, a half up, as a `<column>`'s
`colNum` in a tabular is (`tabular.column-placement`, NAMES-1.3): `1.6` and `1.5` are 2, `0.6` is 1.
One that is below 1 once rounded is an error at the attribute (DIAGNOSTICS-2.8), and the tag is
placed as if the attribute weren't written.

```yaml case
name: a rowNum or colNum that isn't whole is rounded, a half up, and the next cell follows it
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="3">
      <cell rowNum="1.5" colNum="1">h</cell><cell>next</cell><cell rowNum="1" colNum="2.6">c</cell><cell rowNum="0.6" colNum="1">a</cell>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellA2.text, value: h }
        - { ref: $s.cellB2.text, value: next }
        - { ref: $s.cellC1.text, value: c }
        - { ref: $s.cellA1.text, value: a }
        - { ref: $s.numRows, value: 2 }
expectedFailures:
    js:
        ref: "#4136"
        reason: "a rowNum or colNum that isn't whole places the cell nowhere, and the cell after it"
        fails:
            - "after the load: $s.cellA2.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellC1.text is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.numRows is"
    cells:
        ref: "#3367"
        reason: "a spreadsheet's cells are not placed, and it has no cell properties"
        fails:
            - "after the load: $s.cellA2.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellC1.text is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.numRows is"
```

```yaml case
name: a rowNum or colNum below 1 is an error at it, and the cell is placed without it
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2">
      <cell>a</cell><cell rowNum="0" colNum="2">b</cell><cell rowNum="2" colNum="-1">c</cell>
    </spreadsheet>
expect:
    diagnostics:
        - { level: error, marks: rowNum="0" }
        - { level: error, marks: colNum="-1" }
    references:
        - { ref: $s.cellA1.text, value: a }
        - { ref: $s.cellB1.text, value: b }
        - { ref: $s.cellB2.text, value: c }
expectedFailures:
    js:
        ref: "#4136"
        reason: "no diagnostic, and a rowNum or colNum below 1 places the cell nowhere"
        fails:
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellB2.text is"
            - 'after the load: no error at "rowNum=\"0\""'
            - 'after the load: no error at "colNum=\"-1\""'
    cells:
        ref: "#3367"
        reason: "no diagnostic, and a spreadsheet has no cell properties"
        fails:
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellB2.text is"
            - 'after the load: no error at "rowNum=\"0\""'
            - 'after the load: no error at "colNum=\"-1\""'
```

```yaml case
name: a row's, a column's and a block's rowNum or colNum that isn't whole is rounded too
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <row rowNum="1.6"><cell>r</cell></row>
      <column colNum="2.5"><cell rowNum="4">c</cell></column>
      <cellBlock rowNum="4.4" colNum="0.6"><cell>b</cell></cellBlock>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellA2.text, value: r }
        - { ref: $s.cellC4.text, value: c }
        - { ref: $s.cellA4.text, value: b }
expectedFailures:
    js:
        ref: "#4136"
        reason: "a row's, a column's or a block's rowNum or colNum that isn't whole places its cells nowhere"
        fails:
            - "after the load: $s.cellA2.text is"
            - "after the load: $s.cellC4.text is"
            - "after the load: $s.cellA4.text is"
    cells:
        ref: "#3367"
        reason: "a spreadsheet's cells are not placed, and it has no cell properties"
        fails:
            - "after the load: $s.cellA2.text is"
            - "after the load: $s.cellC4.text is"
            - "after the load: $s.cellA4.text is"
```

### spreadsheet.cell-twice: a cell placed where another already is replaces it, with a warning at the one replaced

**Statement.** When two cells are placed at the same row and column, loose, in a `<row>`, a
`<column>` or a `<cellBlock>`, the one written later is the cell there, and the earlier one is
ignored: it isn't in the grid, so it does nothing, and is a warning at it, the one ignored
(DIAGNOSTICS-2.1). The cells that follow each are placed as if both were
(`spreadsheet.cell-placement`).

```yaml case
name: the later of two cells at one place is the cell there, with a warning at the earlier
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="2">
      <cell>a</cell><cell colNum="1">b</cell><cell colNum="2">c</cell><row rowNum="1"><cell colNum="2">d</cell></row>
    </spreadsheet>
expect:
    diagnostics:
        - { level: warning, marks: "<cell>a</cell>" }
        - { level: warning, marks: '<cell colNum="2">c</cell>' }
    references:
        - { ref: $s.cellA1.text, value: b }
        - { ref: $s.cellB1.text, value: d }
        - { ref: $s.numRows, value: 1 }
    renders:
        s: { kind: spreadsheet, rows: [[b, d]] }
expectedFailures:
    js:
        ref: "#4144"
        reason: "the later cell is used, with no warning"
        fails:
            - 'after the load: no warning at "<cell>a</cell>"'
            - 'after the load: no warning at "<cell colNum=\"2\">c</cell>"'
    cells:
        ref: "#3367"
        reason: "cells are not placed by rowNum and colNum, with no warning, and a spreadsheet has no cell properties"
        fails:
            - "after the load: renders s: rows"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.numRows is"
            - 'after the load: no warning at "<cell>a</cell>"'
            - 'after the load: no warning at "<cell colNum=\"2\">c</cell>"'
```

```yaml case
name: a cell after the one ignored is placed after it, as if it were placed
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <cell colNum="3">a</cell><cell>x</cell><cell colNum="3">b</cell>
    </spreadsheet>
expect:
    diagnostics:
        - { level: warning, marks: '<cell colNum="3">a</cell>' }
    references:
        - { ref: $s.cellC1.text, value: b }
        - { ref: $s.cellD1.text, value: x }
        - { ref: $s.cellA1.text, value: "" }
    renders:
        s: { kind: spreadsheet, rows: [["", "", b, x]] }
expectedFailures:
    js:
        ref: "#4144"
        reason: "the later cell is used, with no warning"
        fails:
            - 'after the load: no warning at "<cell colNum=\"3\">a</cell>"'
    cells:
        ref: "#3367"
        reason: "cells are not placed by rowNum and colNum, with no warning, and a spreadsheet has no cell properties"
        fails:
            - "after the load: renders s: rows[1]"
            - "after the load: $s.cellC1.text is"
            - "after the load: $s.cellD1.text is"
            - "after the load: $s.cellA1.text is"
            - 'after the load: no warning at "<cell colNum=\"3\">a</cell>"'
```

### spreadsheet.rows-and-columns: a `<row>` places its cells along one row, and a `<column>` down one column

**Statement.** A `<row>` in a spreadsheet places its cells in the row its `rowNum` names, or, without
one, in the row after the lowest row on the grid that holds a cell placed before it, loose cells
included, the first row when no cell is placed before it: after rows placed out of order, that is
the lowest of them, not the one written last. Its cells go from column 1, each in the column after
the one before it, or in the column its `colNum` names. A cell written after a `<row>` goes in the
next row, from column 1. A `<column>` places its cells the same way down one column: it lands as in
a tabular (`tabular.column-placement`), at its `colNum` or one column past the `<column>` before it,
and its cells go from row 1, each in the row after the one before it, or in the row its `rowNum`
names; two `<column>`s at one column both place their cells there. A cell written after a
`<column>` goes in the next column, at row 1.

```yaml case
name: rows place their cells along a row, and a loose cell after them starts the next row
doenetML: |
    <spreadsheet name="s">
      <row><cell>A1</cell><cell>B1</cell><cell colNum="D">D1</cell></row>
      <row><cell colNum="2">B2</cell><cell>C2</cell></row>
      <row rowNum="5"><cell>A5</cell><cell colNum="F">F5</cell></row>
      <row><cell colNum="3">C6</cell><cell>D6</cell></row>
      <cell>A7</cell>
    </spreadsheet>
expect:
    references:
        - { ref: $s.numRows, value: 7 }
        - { ref: $s.numColumns, value: 6 }
        - { ref: $s.cellA1.text, value: A1 }
        - { ref: $s.cellB1.text, value: B1 }
        - { ref: $s.cellD1.text, value: D1 }
        - { ref: $s.cellB2.text, value: B2 }
        - { ref: $s.cellC2.text, value: C2 }
        - { ref: $s.cellA5.text, value: A5 }
        - { ref: $s.cellF5.text, value: F5 }
        - { ref: $s.cellC6.text, value: C6 }
        - { ref: $s.cellD6.text, value: D6 }
        - { ref: $s.cellA7.text, value: A7 }
        - { ref: $s.cellC1.text, value: "" }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellD1.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellC2.text is"
            - "after the load: $s.cellA5.text is"
            - "after the load: $s.cellF5.text is"
            - "after the load: $s.cellC6.text is"
            - "after the load: $s.cellD6.text is"
            - "after the load: $s.cellA7.text is"
            - "after the load: $s.cellC1.text is"
```

```yaml case
name: a row without a rowNum goes after the lowest row that has a cell, a loose cell's too
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell rowNum="3">x</cell><row><cell>r</cell></row></spreadsheet>
    <spreadsheet name="t" minNumRows="1" minNumColumns="1"><row><cell>a</cell></row><cell>b</cell><row><cell>c</cell></row></spreadsheet>
expect:
    references:
        - { ref: $s.cellA4.text, value: r }
        - { ref: $s.cellA1.text, value: "" }
        - { ref: $t.cellA2.text, value: b }
        - { ref: $t.cellA3.text, value: c }
    renders:
        s: { kind: spreadsheet, rows: [[""], [""], [x], [r]] }
        t: { kind: spreadsheet, rows: [[a], [b], [c]] }
expectedFailures:
    js:
        ref: "#4146"
        reason: "a row goes after the last row written, ignoring the loose cells before it"
        fails:
            - "after the load: renders s: rows"
            - "after the load: renders t: rows"
            - "after the load: $s.cellA4.text is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $t.cellA2.text is"
            - "after the load: $t.cellA3.text is"
    cells:
        ref: "#3367"
        reason: "cells are not placed by rowNum, and a spreadsheet has no cell properties"
        fails:
            - "after the load: renders s: rows"
            - "after the load: $s.cellA4.text is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $t.cellA2.text is"
            - "after the load: $t.cellA3.text is"
```

```yaml case
name: after rows placed out of order, a row without a rowNum goes after the lowest of them
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <row rowNum="5"><cell>e</cell></row><row rowNum="2"><cell>b</cell></row><row><cell>f</cell></row>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellA6.text, value: f }
        - { ref: $s.cellA3.text, value: "" }
        - { ref: $s.numRows, value: 6 }
    renders:
        s: { kind: spreadsheet, rows: [[""], [b], [""], [""], [e], [f]] }
expectedFailures:
    js:
        ref: "#4146"
        reason: "a row goes after the row written last, not the lowest row that has a cell"
        fails:
            - "after the load: renders s: rows"
            - "after the load: $s.cellA6.text is"
            - "after the load: $s.cellA3.text is"
            - "after the load: $s.numRows is"
    cells:
        ref: "#3367"
        reason: "cells are not placed by rowNum, and a spreadsheet has no cell properties"
        fails:
            - "after the load: renders s: rows"
            - "after the load: $s.cellA6.text is"
            - "after the load: $s.cellA3.text is"
            - "after the load: $s.numRows is"
```

```yaml case
name: columns place their cells down a column, and a loose cell after them starts the next column
doenetML: |
    <spreadsheet name="s">
      <column><cell>A1</cell><cell>A2</cell><cell rowNum="D">A4</cell></column>
      <column><cell rowNum="2">B2</cell><cell>B3</cell></column>
      <column colNum="5"><cell>E1</cell><cell rowNum="F">E6</cell></column>
      <column><cell rowNum="3">F3</cell><cell>F4</cell></column>
      <cell>G1</cell>
    </spreadsheet>
expect:
    references:
        - { ref: $s.numRows, value: 6 }
        - { ref: $s.numColumns, value: 7 }
        - { ref: $s.cellA1.text, value: A1 }
        - { ref: $s.cellA2.text, value: A2 }
        - { ref: $s.cellA4.text, value: A4 }
        - { ref: $s.cellB2.text, value: B2 }
        - { ref: $s.cellB3.text, value: B3 }
        - { ref: $s.cellE1.text, value: E1 }
        - { ref: $s.cellE6.text, value: E6 }
        - { ref: $s.cellF3.text, value: F3 }
        - { ref: $s.cellF4.text, value: F4 }
        - { ref: $s.cellG1.text, value: G1 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellA2.text is"
            - "after the load: $s.cellA4.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellB3.text is"
            - "after the load: $s.cellE1.text is"
            - "after the load: $s.cellE6.text is"
            - "after the load: $s.cellF3.text is"
            - "after the load: $s.cellF4.text is"
            - "after the load: $s.cellG1.text is"
```

```yaml case
name: a column without a colNum lands one past the column before it, a placeholder too, and two at one column both place their cells
doenetML: |
    <spreadsheet name="s" minNumColumns="2">
      <column width="10%"/>
      <column><cell>p</cell></column>
      <column colNum="D"><cell>q</cell></column>
      <column><cell>s</cell></column>
      <column colNum="B"><cell rowNum="2">r</cell></column>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellB1.text, value: p }
        - { ref: $s.cellD1.text, value: q }
        - { ref: $s.cellE1.text, value: s }
        - { ref: $s.cellB2.text, value: r }
        - { ref: $s.cellA1.text, value: "" }
        - { ref: $s.numColumns, value: 5 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellD1.text is"
            - "after the load: $s.cellE1.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.numColumns is"
```

```yaml case
name: cells a repeat makes in a row are placed one after the other
principle: PLACEMENT-1.1
doenetML: |
    <setup><sequence name="q" from="1" to="2"/></setup>
    <spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row><repeat for="$q" valueName="v"><cell>h$v</cell></repeat></row>
      <row><repeat for="$q" valueName="v"><cell>$v</cell></repeat><cell>z</cell></row>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellA1.text, value: h1 }
        - { ref: $s.cellB1.text, value: h2 }
        - { ref: $s.cellC1.text, value: "" }
        - { ref: $s.cellB2.text, value: "2" }
        - { ref: $s.cellC2.text, value: z }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellC1.text is"
            - "after the load: $s.cellB2.text is"
            - "after the load: $s.cellC2.text is"
```

```yaml case
name: a grid of rows, columns, blocks and loose cells, each placed after the one before it
principle: [spreadsheet.cell-block, spreadsheet.cell-placement]
doenetML: |
    <spreadsheet name="s">
      <row><cell>A1</cell><cell>B1</cell><cell>C1</cell></row>
      <column><cell rowNum="2">A2</cell><cell>A3</cell><cell>A4</cell></column>
      <cellBlock rowNum="2"><cell>B2</cell><cell>C2</cell><cell>D2</cell><row rowNum="2"><cell>B3</cell><cell>C3</cell><cell>D3</cell></row></cellBlock>
      <cell rowNum="4">B4</cell><cell>C4</cell><cell>D4</cell>
      <cell rowNum="1">D1</cell>
    </spreadsheet>
    <spreadsheet name="b" minNumRows="2" minNumColumns="2"><column/><column/><row><cell>x</cell></row></spreadsheet>
expect:
    renders:
        s: { kind: spreadsheet, rows: [[A1, B1, C1, D1], [A2, B2, C2, D2], [A3, B3, C3, D3], [A4, B4, C4, D4]] }
        b: { kind: spreadsheet, rows: [[x, ""], ["", ""]] }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "cells are drawn row by row, with no grid"
        fails:
            - 'after the load: renders s: rows[1]: 3 cells drawn (["A1","B1","C1"]), expected 4'
            - 'after the load: renders s: rows[2]: 3 cells drawn (["B2","C2","D2"]), expected 4'
            - 'after the load: renders s: rows[3]: 3 cells drawn (["B3","C3","D3"]), expected 4'
            - "after the load: renders s: rows[4][1]"
            - "after the load: renders s: rows[4][2]"
            - "after the load: renders s: rows[4][3]"
            - "after the load: renders s: rows[4][4]"
            - "after the load: renders b: rows: 1 drawn, expected 2"
```

```yaml case
name: the width written on a column is its property
principle: PROPERTIES-2.1
doenetML: <spreadsheet><column name="c" width="35%"><cell>x</cell></column></spreadsheet><p name="p">$c.width</p>
expect: { showsOf: [{ name: p, shows: "35%" }] }
expectedFailures:
    js:
        ref: "#4006"
        reason: "a size property shows nothing"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#2970"
        reason: "a column has no width property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$c.width"'
```

### spreadsheet.cell-block: a `<cellBlock>` places its cells, rows and columns from its own corner

**Statement.** A `<cellBlock>` in a spreadsheet holds cells, rows, columns and other cell blocks,
placed as they would be in a spreadsheet of their own whose first row and column are the block's
corner: a `rowNum` or `colNum` inside the block counts from that corner, so `rowNum="2"` in a block
at row 3 is row 4. The block's corner is placed as a loose cell is (`spreadsheet.cell-placement`):
at its `rowNum` and `colNum`, the row or column it leaves out from the cell or block before it, and
with neither, one column past the last column the block before it reaches, or the cell before it.
A cell written after a block goes in the block's first row, one column past the last column the
block reaches.

```yaml case
name: blocks place their cells from their corners, and what follows a block goes beside it
doenetML: |
    <spreadsheet name="s">
      <cellBlock rowNum="2" colNum="3">
        <row rowNum="2"><cell>C3</cell><cell>D3</cell></row>
        <column colNum="3"><cell>E2</cell><cell>E3</cell></column>
      </cellBlock>
      <cell>F2</cell>
      <cellBlock><cell>G2</cell><cell rowNum="3">G4</cell></cellBlock>
      <cellBlock rowNum="5"><cell>G5</cell><cell>H5</cell></cellBlock>
      <cellBlock colNum="A"><cell>A5</cell><cell rowNum="2" colNum="2">B6</cell></cellBlock>
      <cell>C5</cell>
    </spreadsheet>
expect:
    references:
        - { ref: $s.numRows, value: 6 }
        - { ref: $s.numColumns, value: 8 }
        - { ref: $s.cellC3.text, value: C3 }
        - { ref: $s.cellD3.text, value: D3 }
        - { ref: $s.cellE2.text, value: E2 }
        - { ref: $s.cellE3.text, value: E3 }
        - { ref: $s.cellF2.text, value: F2 }
        - { ref: $s.cellG2.text, value: G2 }
        - { ref: $s.cellG4.text, value: G4 }
        - { ref: $s.cellG5.text, value: G5 }
        - { ref: $s.cellH5.text, value: H5 }
        - { ref: $s.cellA5.text, value: A5 }
        - { ref: $s.cellB6.text, value: B6 }
        - { ref: $s.cellC5.text, value: C5 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.numRows is"
            - "after the load: $s.numColumns is"
            - "after the load: $s.cellC3.text is"
            - "after the load: $s.cellD3.text is"
            - "after the load: $s.cellE2.text is"
            - "after the load: $s.cellE3.text is"
            - "after the load: $s.cellF2.text is"
            - "after the load: $s.cellG2.text is"
            - "after the load: $s.cellG4.text is"
            - "after the load: $s.cellG5.text is"
            - "after the load: $s.cellH5.text is"
            - "after the load: $s.cellA5.text is"
            - "after the load: $s.cellB6.text is"
            - "after the load: $s.cellC5.text is"
```

```yaml case
name: a block, its rows and columns drawn from its corner
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <cellBlock rowNum="2" colNum="B">
        <row><cell>x</cell><cell>y</cell></row>
        <column colNum="3"><cell rowNum="2">z</cell></column>
      </cellBlock>
      <cell>w</cell>
    </spreadsheet>
expect:
    renders:
        s:
            kind: spreadsheet
            rows: [["", "", "", "", ""], ["", x, y, "", w], ["", "", "", z, ""]]
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: rows"
```

## What it holds

### spreadsheet.cells: `cells` are its cells row by row, reached by address, by index, by row, by column or by range

**Statement.** A spreadsheet's `cells` are its cells, row by row, every row as long as the grid is
wide: the `<cell>` placed there, or, at a place no cell fills, an empty cell, whose text is the empty
text. Each is a cell, with its `text`, `math` and `number` (`tabular.cell-values`), and is read as
one of them where a value is read: `<text>$s.cellA1</text>` reads its text, `<math>$s.cellA1+1</math>`
its math, `<number>$s.cellA1+1</number>` its number. A cell is reached by its address,
`$s.cellB3` (column letters, in either case, then row number), or by index, `$s.cells[3][2]` (row,
then column). `rows` are the same cells, `$s.rows[3]` the third row; `columns` are the cells column
by column, `$s.columns[2][3]` the third cell of the second column. A row is also reached as
`$s.row3` or `$s.rowC`, a column as `$s.column2` or `$s.columnB`, each indexed by the place in it
(`$s.row3[2]`), and a block as `$s.rangeB2C3`, from one corner to the other, in either order. Each
follows what its cells hold. An address past the grid's edge names nothing (DIAGNOSTICS-2.7,
DIAGNOSTICS-2.2).

```yaml case
name: a cell by address, by index, by row and by column
doenetML: |
    <spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell></row>
    </spreadsheet>
expect:
    references:
        - { ref: $s.cellC2.text, value: F }
        - { ref: $s.cellb2.text, value: E }
        - { ref: "$s.cells[2][3].text", value: F }
        - { ref: "$s.rows[2][3].text", value: F }
        - { ref: "$s.columns[2][3].text", value: H }
        - { ref: "$s.row2[3].text", value: F }
        - { ref: "$s.rowB[3].text", value: F }
        - { ref: "$s.column2[3].text", value: H }
        - { ref: "$s.columnC[1].text", value: C }
        - { ref: $s.cellC3.text, value: "" }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.cellC2.text is"
            - "after the load: $s.cellb2.text is"
            - "after the load: $s.cells[2][3].text is"
            - "after the load: $s.rows[2][3].text is"
            - "after the load: $s.columns[2][3].text is"
            - "after the load: $s.row2[3].text is"
            - "after the load: $s.rowB[3].text is"
            - "after the load: $s.column2[3].text is"
            - "after the load: $s.columnC[1].text is"
            - "after the load: $s.cellC3.text is"
```

```yaml case
name: a cell where a value is read is read as its text, math or number
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>7</cell><cell>x</cell></spreadsheet>
    <p><text>$s.cellA1 B</text> <math simplify>$s.cellA1+1</math> <number>$s.cellA1+1</number> <math>$s.cellB1^2</math></p>
expect:
    shows: "7 B 8 8 x^{2}"
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellB1"'
```

### spreadsheet.evaluated-cells: a cell whose text starts with `=` is a formula, and `evaluatedCells` holds its result

**Statement.** A cell whose text starts with `=` holds a formula, written as in a spreadsheet
program: addresses (`A1`), ranges (`A1:B2`), arithmetic and the usual spreadsheet functions
(`SUM`). The spreadsheet draws a formula's result in its place. `evaluatedCells` are the cells with
each formula replaced by its result, a number for a number, and every other cell as it is; a
formula that can't be computed gives its error, as text: `#DIV/0!` for a division by zero,
`#VALUE!` for arithmetic on a word, `#NAME?` for a function that doesn't exist, `#ERROR!` for a
formula that can't be read. `evaluatedCells` is reached as `cells` is, each name with `evaluated`
before it: `$s.evaluatedCellC1`, `$s.evaluatedCells[1][3]`, `evaluatedRows`, `evaluatedColumns`,
`$s.evaluatedRow1`, `$s.evaluatedColumnC`, `$s.evaluatedRangeA1B2`. Its entries are cells: a result's
`text` is the result written as text. `cells` keep the formula as written.

```yaml case
name: formulas, their errors, and the cells that aren't formulas
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <row><cell>2</cell><cell>3</cell><cell>= A1 + B1</cell><cell>=A1/0</cell><cell>=SUM(A1:B1)</cell><cell>x</cell><cell>=A1*F1</cell><cell>=FOO(1)</cell><cell>=A1+</cell></row>
    </spreadsheet>
    <p><number>$s.evaluatedCellC1</number> <text>$s.evaluatedCellD1</text> <number>$s.evaluatedCells[1][5]</number> <text>$s.evaluatedCellF1</text> <text>$s.evaluatedCellG1</text> <text>$s.evaluatedCellH1</text> <text>$s.evaluatedCellI1</text> <text>$s.evaluatedCellA1</text></p>
expect:
    shows: "5 #DIV/0! 5 x #VALUE! #NAME? #ERROR! 2"
    references:
        - { ref: $s.cellC1.text, value: "= A1 + B1" }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet has no evaluatedCells: cells-unknown-prop"
        fails:
            - "after the load: shows"
            - "after the load: $s.cellC1.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellC1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellD1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCells[1][5]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellF1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellG1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellH1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellI1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.evaluatedCellA1"'
```

```yaml case
name: a formula is drawn as its result
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="3">
      <row><cell>2</cell><cell>3</cell><cell>= A1 + B1</cell></row>
      <row><cell>=A1/0</cell><cell>=SUM(A1:C1)</cell><cell>x</cell></row>
    </spreadsheet>
expect:
    renders:
        s: { kind: spreadsheet, rows: [["2", "3", "5"], ["#DIV/0!", "10", x]] }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells, formulas as written"
        fails:
            - "after the load: renders s: rows[1][3]"
            - "after the load: renders s: rows[2][1]"
            - "after the load: renders s: rows[2][2]"
```

```yaml case
name: a result's text is the result written as text
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell>2</cell><cell>=A1*3</cell></spreadsheet>
expect:
    references:
        - { ref: $s.evaluatedCellB1.text, value: "6" }
        - { ref: $s.evaluatedCellB1.number, value: 6 }
expectedFailures:
    js:
        ref: "#1295"
        reason: "a result's text is a number, so its number is NaN"
        fails:
            - "after the load: $s.evaluatedCellB1.number is"
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $s.evaluatedCellB1.text is"
            - "after the load: $s.evaluatedCellB1.number is"
```

```yaml case
name: results reached by row and by column
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>2</cell><cell>=A1*3</cell><cell rowNum="2" colNum="1">=B1+1</cell></spreadsheet>
expect:
    references:
        - { ref: "$s.evaluatedRows[1][2].text", value: "6" }
        - { ref: "$s.evaluatedColumns[1][2].text", value: "7" }
        - { ref: "$s.evaluatedRow1[2].text", value: "6" }
        - { ref: "$s.evaluatedColumnA[2].text", value: "7" }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet has no evaluatedCells: cells-unknown-prop"
        fails:
            - "after the load: $s.evaluatedRows[1][2].text is"
            - "after the load: $s.evaluatedColumns[1][2].text is"
            - "after the load: $s.evaluatedRow1[2].text is"
            - "after the load: $s.evaluatedColumnA[2].text is"
```

### spreadsheet.points-in-cells: `pointsInCells` reads each cell as a point

**Statement.** `pointsInCells` are the spreadsheet's cells, each read as a point: a cell whose text
reads as coordinates, `(1,2)`, is that point, and any other a point with no coordinates (`＿`). It is
reached as `cells` is, each name with `pointsIn` before it: `$s.pointsInCellA1`,
`$s.pointsInCells[2][1]`, `pointsInRows`, `pointsInColumns`, `$s.pointsInColumn1`. A point in a
cell may be drawn in a graph.

```yaml case
name: the cells read as points
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1">
      <row><cell>(1,2)</cell><cell>3</cell></row>
      <row><cell>(3,4)</cell></row>
    </spreadsheet>
    <graph>$s.pointsInCellA1</graph>
    <p>$s.pointsInCellB1</p>
expect:
    shows: "[graph: point] ＿"
    references:
        - { ref: $s.pointsInCellA1, value: "(1,2)" }
        - { ref: "$s.pointsInCells[2][1]", value: "(3,4)" }
        - { ref: "$s.pointsInRows[1][1]", value: "(1,2)" }
        - { ref: "$s.pointsInColumns[1][2]", value: "(3,4)" }
        - { ref: "$s.pointsInColumn1[2]", value: "(3,4)" }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet has no pointsInCells: cells-unknown-prop, and the graph draws a number"
        fails:
            - "after the load: shows"
            - "after the load: $s.pointsInCellA1 is"
            - "after the load: $s.pointsInCells[2][1] is"
            - "after the load: $s.pointsInRows[1][1] is"
            - "after the load: $s.pointsInColumns[1][2] is"
            - "after the load: $s.pointsInColumn1[2] is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.pointsInCellA1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.pointsInCellB1"'
```

### spreadsheet.prefill-reference: a cell's `prefill` may be a reference, and the cell holds its text

**Statement.** A cell's `prefill` (`tabular.cell-prefill`) may be written as a reference, to a
text, a number, a boolean or a math: an empty cell holds the text of what it references, and follows
it as it changes until the reader types into the cell. What the reader types doesn't change what the
prefill references.

```yaml case
name: a prefill from a text, a number and a boolean
doenetML: |
    <text name="t1">hello</text> <number name="n1">5</number> <boolean name="b1">true</boolean>
    <spreadsheet name="s" minNumRows="2" minNumColumns="3">
      <row><cell prefill="$t1"/><cell prefill="$n1"/><cell prefill="$b1"/></row>
    </spreadsheet>
expect:
    shows: "hello 5 true"
    references:
        - { ref: $s.cellA1.text, value: hello }
        - { ref: $s.cellB1.text, value: "5" }
        - { ref: $s.cellC1.text, value: "true" }
expectedFailures:
    cells:
        ref: "#4032, #3367"
        reason: "a reference in a cell's prefill is refused (cells-banned), and a spreadsheet has no cell properties"
        fails:
            - "after the load: shows"
            - "after the load: $s.cellA1.text is"
            - "after the load: $s.cellB1.text is"
            - "after the load: $s.cellC1.text is"
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$t1\"/>"'
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$n1\"/>"'
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$b1\"/>"'
```

```yaml case
name: typing into a cell prefilled from a reference leaves what it references as it was
doenetML: |
    <math name="m1">x^2</math> <text name="t1">hello</text> <number name="n1">5</number> <boolean name="b1">true</boolean>
    <spreadsheet name="s" minNumRows="2" minNumColumns="4">
      <row><cell prefill="$m1"/><cell prefill="$t1"/><cell prefill="$n1"/><cell prefill="$b1"/></row>
    </spreadsheet>
expect:
    shows: "x^{2} hello 5 true"
    renders:
        s: { kind: spreadsheet, rows: [[x², hello, "5", "true"], ["", "", "", ""]] }
steps:
    - do: typeCell
      name: s
      cell: A1
      value: "3(-"
      expect:
          shows: "x^{2} hello 5 true"
    - do: typeCell
      name: s
      cell: B1
      value: "bye"
      expect:
          shows: "x^{2} hello 5 true"
    - do: typeCell
      name: s
      cell: C1
      value: "ab"
      expect:
          shows: "x^{2} hello 5 true"
    - do: typeCell
      name: s
      cell: D1
      value: "1+q"
      expect:
          shows: "x^{2} hello 5 true"
          renders:
              s: { kind: spreadsheet, rows: [["3(-", bye, ab, "1+q"], ["", "", "", ""]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367, #4032"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused, and a reference in a cell's prefill is refused (cells-banned)"
        fails:
            - "after the load: shows"
            - "after the load: renders s"
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$m1\"/>"'
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$t1\"/>"'
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$n1\"/>"'
            - 'after the load: unexpected error cells-banned at "<cell prefill=\"$b1\"/>"'
            - 'after step 1 (typeCell)'
```

## What the reader types

### spreadsheet.reader-edits: a reader types into any cell, and what they type is the cell's text

**Statement.** A reader can type into any cell of a spreadsheet that isn't fixed or disabled
(INHERITANCE-1.1, INHERITANCE-1.4): a cell written in it, or a place no cell fills, past the cells
written too. What they type is the cell's text, so `cells`, `evaluatedCells`, `pointsInCells` and
every reference to the cell follow it (`$s.cellB3`, `<cell extend="$s.cellB3"/>`), and so does the
`<cell>` written at that place, with its references and extends (PROPERTIES-1.2, REFERENCES-1.4); a
formula typed is computed. Clearing a cell leaves the empty text. A cell copied into another
spreadsheet is the same cell, so typing into either changes both. What the reader typed is saved
and restored (SAVING-2.1). `fixed` or `disabled` on a `<cell>`, a `<row>`, a `<column>` or a
`<cellBlock>` keeps the reader from typing into the cells written inside that tag, as on the
spreadsheet itself, and into no others (#3250): a cell a `<row>` places in a fixed column isn't
inside the `<column>`, so it can still be typed into, and so can a cell placed in a block's rows
and columns from outside the block, and a place no cell is written in. A grid a reader can type
into is drawn as one, with each cell they can't type into drawn so; a fixed or disabled spreadsheet
is drawn as a grid they can't type into at all. A cell of a header row can still be typed into.

```yaml case
name: fixed cells, a fixed row's cells, and a fixed or disabled spreadsheet can't be typed into
principle: [INHERITANCE-1.1, INHERITANCE-1.4]
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2">
      <row header><cell fixed>locked</cell><cell>open</cell></row>
      <row fixed><cell>held</cell></row>
    </spreadsheet>
    <spreadsheet name="f" fixed minNumRows="1" minNumColumns="1"/>
    <spreadsheet name="d" disabled minNumRows="1" minNumColumns="1"/>
    <section fixed><spreadsheet name="i" minNumRows="1" minNumColumns="1"/></section>
expect:
    renders:
        s: { kind: spreadsheet, editable: true, fixedCells: [A1, A2], headerCells: [A1, B1] }
        f: { kind: spreadsheet, editable: false }
        d: { kind: spreadsheet, editable: false }
        i: { kind: spreadsheet, editable: false }
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders s: editable"
            - "after the load: renders s: fixedCells"
            - 'after the load: unexpected error cells-unsupported-attribute at "<spreadsheet name=\"d\" disabled minNumRows=\"1\" minNumColumns=\"1\"/>"'
```

```yaml case
name: fixed on a column or a block keeps typing out of the cells written inside it, not a cell a row places in the column or one placed in the block from outside
doenetML: |
    <spreadsheet name="c" minNumRows="3" minNumColumns="3">
      <column colNum="B" fixed><cell>c1</cell><cell>c2</cell></column>
      <row rowNum="3"><cell>r1</cell><cell>r2</cell></row>
      <cell rowNum="1" colNum="C">o</cell>
    </spreadsheet>
    <spreadsheet name="b" minNumRows="4" minNumColumns="4">
      <cellBlock rowNum="2" colNum="B" fixed>
        <row><cell>a</cell><cell>b</cell></row>
        <row><cell>c</cell></row>
      </cellBlock>
      <cell rowNum="3" colNum="C">out</cell>
      <row rowNum="4"><cell>r1</cell><cell>r2</cell></row>
    </spreadsheet>
expect:
    renders:
        c:
            kind: spreadsheet
            rows: [["", c1, o], ["", c2, ""], [r1, r2, ""]]
            editable: true
            fixedCells: [B1, B2]
        b:
            kind: spreadsheet
            rows: [["", "", "", ""], ["", a, b, ""], ["", c, out, ""], [r1, r2, "", ""]]
            editable: true
            fixedCells: [B2, C2, B3]
expectedFailures:
    cells:
        ref: "#2970"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with no headers, least size, hiding, fixed rows or typing"
        fails:
            - "after the load: renders c: rows"
            - "after the load: renders c: editable"
            - "after the load: renders c: fixedCells"
            - "after the load: renders b: rows[1]"
            - "after the load: renders b: rows[2]"
            - "after the load: renders b: rows[3]"
            - "after the load: renders b: rows[4]"
            - "after the load: renders b: editable"
            - "after the load: renders b: fixedCells"
```

```yaml case
name: disabled on a cell, a row, a column or a block keeps typing out of the cells written inside it, and no others
doenetML: |
    <spreadsheet name="l" minNumRows="2" minNumColumns="2">
      <cell disabled>x</cell><cell>y</cell>
    </spreadsheet>
    <spreadsheet name="r" minNumRows="2" minNumColumns="3">
      <row disabled><cell>x</cell><cell>x2</cell></row>
      <row><cell>y</cell></row>
    </spreadsheet>
    <spreadsheet name="c" minNumRows="3" minNumColumns="3">
      <column colNum="B" disabled><cell>c1</cell><cell>c2</cell></column>
      <row rowNum="3"><cell>r1</cell><cell>r2</cell></row>
      <cell rowNum="1" colNum="C">o</cell>
    </spreadsheet>
    <spreadsheet name="b" minNumRows="4" minNumColumns="4">
      <cellBlock rowNum="2" colNum="B" disabled>
        <row><cell>a</cell><cell>b</cell></row>
        <row><cell>c</cell></row>
      </cellBlock>
      <cell rowNum="3" colNum="C">out</cell>
      <row rowNum="4"><cell>r1</cell><cell>r2</cell></row>
    </spreadsheet>
expect:
    renders:
        l:
            kind: spreadsheet
            rows: [[x, y], ["", ""]]
            editable: true
            fixedCells: [A1]
        r:
            kind: spreadsheet
            rows: [[x, x2, ""], [y, "", ""]]
            editable: true
            fixedCells: [A1, B1]
        c:
            kind: spreadsheet
            rows: [["", c1, o], ["", c2, ""], [r1, r2, ""]]
            editable: true
            fixedCells: [B1, B2]
        b:
            kind: spreadsheet
            rows: [["", "", "", ""], ["", a, b, ""], ["", c, out, ""], [r1, r2, "", ""]]
            editable: true
            fixedCells: [B2, C2, B3]
expectedFailures:
    js:
        ref: "#4156"
        reason: "disabled on a cell, a row, a column or a block leaves its cells open to typing"
        fails:
            - "after the load: renders l: fixedCells"
            - "after the load: renders r: fixedCells"
            - "after the load: renders c: fixedCells"
            - "after the load: renders b: fixedCells"
    cells:
        ref: "#2982, #2970"
        reason: "disabled is unsupported on a cell, a row, a column and a block, and a spreadsheet is drawn as a plain table of its cells in written order, with no least size or typing"
        fails:
            - "after the load: renders l: rows"
            - "after the load: renders l: editable"
            - "after the load: renders l: fixedCells"
            - "after the load: renders r: rows"
            - "after the load: renders r: editable"
            - "after the load: renders r: fixedCells"
            - "after the load: renders c: rows[1]"
            - "after the load: renders c: rows[2]"
            - "after the load: renders c: rows[3]"
            - "after the load: renders c: editable"
            - "after the load: renders c: fixedCells"
            - "after the load: renders b: rows[1]"
            - "after the load: renders b: rows[2]"
            - "after the load: renders b: rows[3]"
            - "after the load: renders b: rows[4]"
            - "after the load: renders b: editable"
            - "after the load: renders b: fixedCells"
            - 'after the load: unexpected error cells-unsupported-attribute at "<cell disabled>x</cell>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<row disabled><cell>x</cell><cell>x2</cell></row>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<column colNum=\"B\" disabled><cell>c1</cell><cell>c2</cell></column>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<cellBlock rowNum=\"2\" colNum=\"B\" disabled>\n    <row><cell>a</cell><cell>b</cell></row>\n    <row><cell>c</cell></row>\n  </cellBlock>"'
```

```yaml case
name: a fixed cell and a header row's cells are drawn so wherever they are placed, made by a repeat, in a column or a block, and in an extend
doenetML: |
    <setup><sequence name="q" from="1" to="2"/></setup>
    <spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row header><repeat for="$q" valueName="v"><cell fixed>h$v</cell></repeat></row>
      <row><repeat for="$q" valueName="v"><cell>$v</cell></repeat></row>
    </spreadsheet>
    <spreadsheet name="t" extend="$s"/>
    <spreadsheet name="u" minNumRows="3" minNumColumns="3">
      <column colNum="2"><cell fixed>c</cell></column>
      <cellBlock rowNum="3" colNum="3"><row header><cell>b</cell></row></cellBlock>
    </spreadsheet>
expect:
    renders:
        s:
            kind: spreadsheet
            rows: [[h1, h2, ""], ["1", "2", ""], ["", "", ""]]
            editable: true
            fixedCells: [A1, B1]
            headerCells: [A1, B1]
        t:
            kind: spreadsheet
            rows: [[h1, h2, ""], ["1", "2", ""], ["", "", ""]]
            editable: true
            fixedCells: [A1, B1]
            headerCells: [A1, B1]
        u:
            kind: spreadsheet
            rows: [["", c, ""], ["", "", ""], ["", "", b]]
            editable: true
            fixedCells: [B1]
            headerCells: [C3]
expectedFailures:
    cells:
        ref: "#2970, #3868"
        reason: "a spreadsheet is drawn as a plain table of its cells in written order, with nothing fixed or typed into, and an extend of one holding a repeat is refused"
        fails:
            - "after the load: renders s: rows"
            - "after the load: renders s: editable"
            - "after the load: renders s: fixedCells"
            - "after the load: renders s: headerCells"
            - "after the load: renders t: it is not drawn"
            - "after the load: renders u: rows"
            - "after the load: renders u: editable"
            - "after the load: renders u: fixedCells"
            - "after the load: renders u: headerCells"
            - 'after the load: unexpected error cells-uncopyable-type at "<spreadsheet name=\"t\" extend=\"$s\"/>"'
```

```yaml case
name: a reader types into a cell written in it and into a place no cell fills, and the cell and its references follow
doenetML: |
    <spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row><cell>a</cell><cell name="b">2</cell></row>
    </spreadsheet>
    <cell name="e" extend="$s.cellB1"/>
    <p>[$b.text] [$e.text]</p>
expect:
    shows: "[2] [2]"
    renders:
        s: { kind: spreadsheet, rows: [[a, "2", ""], ["", "", ""], ["", "", ""]] }
steps:
    - do: typeCell
      name: s
      cell: B1
      value: "5"
      expect:
          shows: "[5] [5]"
          renders:
              s: { kind: spreadsheet, rows: [[a, "5", ""], ["", "", ""], ["", "", ""]] }
    - do: typeCell
      name: s
      cell: C3
      value: "x"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [[a, "5", ""], ["", "", ""], ["", "", x]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: shows"
            - 'after the load: renders s'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellB1"'
            - 'after step 1 (typeCell)'
```

```yaml case
name: a formula typed is computed, and clearing a cell leaves the empty text, through a reload
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2">
      <row><cell name="a">3</cell></row>
    </spreadsheet>
    <p>[$a.text]</p>
expect:
    shows: "[3]"
steps:
    - do: typeCell
      name: s
      cell: B1
      value: "=A1*2"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["3", "6"], ["", ""]] }
    - do: typeCell
      name: s
      cell: A1
      value: ""
      expect:
          shows: "[]"
          renders:
              s: { kind: spreadsheet, rows: [["", "0"], ["", ""]] }
    - do: reload
      expect:
          shows: "[]"
          renders:
              s: { kind: spreadsheet, rows: [["", "0"], ["", ""]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: shows"
            - 'after step 1 (typeCell)'
```

```yaml case
name: a cell copied into another spreadsheet is the same cell, so typing into either changes both
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell name="c">1</cell></spreadsheet>
    <spreadsheet name="t" minNumRows="1" minNumColumns="1"><cell extend="$c"/></spreadsheet>
    <p>[$c.text]</p>
expect:
    shows: "[1]"
steps:
    - do: typeCell
      name: t
      cell: A1
      value: "7"
      expect:
          shows: "[7]"
          renders:
              s: { kind: spreadsheet, rows: [["7"]] }
              t: { kind: spreadsheet, rows: [["7"]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: shows"
            - 'after step 1 (typeCell)'
```

```yaml case
name: what a reader types is read through the cell as its text, its math and its number
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>1</cell></spreadsheet>
    <p><text>$s.cellA1 B</text>; <math simplify>$s.cellA1+1</math>; <number>$s.cellA1+1</number>; <math simplify>$s.cellA1+$s.cellA2</math>; <number>$s.cellA1+$s.cellA2</number></p>
expect:
    shows: "1 B; 2; 2; 1+＿; NaN"
steps:
    - do: typeCell
      name: s
      cell: A1
      value: "5"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["5", ""], ["", ""]] }
    - do: typeCell
      name: s
      cell: A2
      value: "7"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["5", ""], ["7", ""]] }
          shows: "5 B; 6; 6; 12; 12"
    - do: typeCell
      name: s
      cell: A1
      value: "x"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["x", ""], ["7", ""]] }
    - do: typeCell
      name: s
      cell: A2
      value: "y"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["x", ""], ["y", ""]] }
          shows: "x B; x+1; NaN; x+y; NaN"
    - do: typeCell
      name: s
      cell: A1
      value: "q("
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["q(", ""], ["y", ""]] }
    - do: typeCell
      name: s
      cell: A2
      value: "sin(w)"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["q(", ""], ["sin(w)", ""]] }
          shows: "q( B; ＿+1; NaN; ＿+\\sin(w); NaN"
    - do: typeCell
      name: s
      cell: A1
      value: ""
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["", ""], ["sin(w)", ""]] }
    - do: typeCell
      name: s
      cell: A2
      value: "5"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["", ""], ["5", ""]] }
          shows: " B; ＿+1; NaN; ＿+5; NaN"
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA2"'
            - 'after step 1 (typeCell)'
```

```yaml case
name: a cell extended from a place no cell fills, into a tabular too, follows what is typed there
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>1</cell></spreadsheet>
    <cell name="e" extend="$s.cellB2"/>
    <tabular><row><cell extend="$s.cellA1" name="f"/><cell extend="$s.cellB2" name="g"/></row></tabular>
expect:
    references:
        - { ref: $e.text, value: "" }
        - { ref: $f.text, value: "1" }
        - { ref: $g.text, value: "" }
steps:
    - do: typeCell
      name: s
      cell: A1
      value: "A"
      expect:
          references:
              - { ref: $f.text, value: A }
    - do: typeCell
      name: s
      cell: B2
      value: "C"
      expect:
          references:
              - { ref: $e.text, value: C }
              - { ref: $f.text, value: A }
              - { ref: $g.text, value: C }
          renders:
              s: { kind: spreadsheet, rows: [[A, ""], ["", C]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: $f.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellB2"'
            - 'after step 1 (typeCell)'
```

```yaml case
name: an edit to a fixed cell, a fixed row's cell or a fixed spreadsheet is refused, and others are taken
principle: [INHERITANCE-1.1, INHERITANCE-1.4]
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2">
      <row><cell fixed>a</cell><cell>b</cell></row>
      <row fixed><cell>c</cell></row>
    </spreadsheet>
    <spreadsheet name="f" fixed minNumRows="1" minNumColumns="1"/>
expect:
    renders:
        s: { kind: spreadsheet, rows: [[a, b], [c, ""]] }
steps:
    - { do: typeCell, name: s, cell: A1, value: "1", expect: { renders: { s: { kind: spreadsheet, rows: [[a, b], [c, ""]] } } } }
    - { do: typeCell, name: s, cell: A2, value: "2", expect: { renders: { s: { kind: spreadsheet, rows: [[a, b], [c, ""]] } } } }
    - { do: typeCell, name: s, cell: B2, value: "3", expect: { renders: { s: { kind: spreadsheet, rows: [[a, b], [c, "3"]] } } } }
    - { do: typeCell, name: s, cell: B1, value: "4", expect: { renders: { s: { kind: spreadsheet, rows: [[a, "4"], [c, "3"]] } } } }
    - { do: typeCell, name: f, cell: A1, value: "5", expect: { renders: { f: { kind: spreadsheet, rows: [[""]] } } } }
expectedFailures:
    cells:
        ref: "#4286, #2970"
        reason: "a spreadsheet is drawn as a plain table, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: renders s"
            - "after step 1 (typeCell)"
```

```yaml case
name: an edit to a disabled cell is refused
principle: [INHERITANCE-1.1, INHERITANCE-1.4]
doenetML: <spreadsheet name="d" minNumRows="1" minNumColumns="2"><cell disabled>q</cell></spreadsheet>
expect:
    renders:
        d: { kind: spreadsheet, rows: [[q, ""]] }
steps:
    - { do: typeCell, name: d, cell: B1, value: "6", expect: { renders: { d: { kind: spreadsheet, rows: [[q, "6"]] } } } }
    - { do: typeCell, name: d, cell: A1, value: "5", expect: { renders: { d: { kind: spreadsheet, rows: [[q, "6"]] } } } }
expectedFailures:
    js:
        ref: "#4156"
        reason: "disabled on a cell doesn't keep the reader from typing into it"
        fails:
            - "after step 2 (typeCell): renders d"
    cells:
        ref: "#4286, #2970"
        reason: "disabled is refused on a cell, and the spreadsheet is drawn as a plain table with no action that takes an edit"
        fails:
            - "after the load: renders d"
            - 'after the load: unexpected error cells-unsupported-attribute at "<cell disabled>q</cell>"'
            - "after step 1 (typeCell)"
```

```yaml case
name: a reader types into a cell of a column, of a block, and into a spreadsheet with none, and empties it
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><column><cell name="a">1</cell></column><cellBlock rowNum="2" colNum="2"><cell name="b">2</cell></cellBlock></spreadsheet>
    <spreadsheet name="e" minNumRows="2" minNumColumns="2"/><p name="p">[$a.text] [$b.text]</p><p name="q">$s.cellA1 A</p>
expect: { showsOf: [{ name: p, shows: "[1] [2]" }, { name: q, shows: "1 A" }] }
steps:
    - { do: typeCell, name: s, cell: A1, value: x, expect: { showsOf: [{ name: p, shows: "[x] [2]" }, { name: q, shows: "x A" }], renders: { s: { kind: spreadsheet, rows: [[x, ""], ["", "2"]] } } } }
    - { do: typeCell, name: s, cell: B2, value: y, expect: { showsOf: [{ name: p, shows: "[x] [y]" }], renders: { s: { kind: spreadsheet, rows: [[x, ""], ["", y]] } } } }
    - { do: typeCell, name: e, cell: B2, value: hello, expect: { renders: { e: { kind: spreadsheet, rows: [["", ""], ["", hello]] } } } }
    - { do: typeCell, name: e, cell: B2, value: "", expect: { renders: { e: { kind: spreadsheet, rows: [["", ""], ["", ""]] } } } }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet's cells aren't properties, and no reader can type into it"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA1"'
            - "after step 1 (typeCell): Error"
```

## Copies

### spreadsheet.extend: `<spreadsheet extend="$s"/>` is the source's cells, shared, then its own rows; a copy's are unlinked

**Statement.** `<spreadsheet extend="$s"/>` is the spreadsheet again: the same cells in the same
places, shared, so what is typed into either is in both (REFERENCES-1.9, REFERENCES-2.3). Its size
and its layout attributes are the source's, unless written on the extend (REFERENCES-1.5). Rows,
cells and columns written inside an extend are its own, placed after the source's rows, or where
their `rowNum` and `colNum` say (`spreadsheet.rows-and-columns`); the source doesn't have them. A
shared cell is the source's, and its formula computes in the source: it sees the source's cells
only, so `=SUM(A1:A9)` there is the source's sum, in the extend too. A formula in the extend's own
cells sees the shared cells and its own. `<spreadsheet copy="$s">` with rows inside is a new
spreadsheet: the source's cells copied, unlinked, then its own rows after them, and every formula
in it sees its cells.

```yaml case
name: an extend has the same cells, made by a repeat too, and a change to its cell is in the source
doenetML: |
    <setup><sequence name="q" from="1" to="2"/></setup>
    <spreadsheet name="s" minNumRows="2" minNumColumns="3">
      <row><cell>a</cell><repeat for="$q" valueName="v"><cell>$v</cell></repeat></row>
      <cell rowNum="2">b</cell>
    </spreadsheet>
    <spreadsheet name="t" extend="$s"/>
    <textInput name="ti" bindValueTo="$t.cellA2.text"/>
expect:
    references:
        - { ref: $t.cellA1.text, value: a }
        - { ref: $t.cellC1.text, value: "2" }
        - { ref: $t.cellA2.text, value: b }
        - { ref: $t.numRows, value: 2 }
        - { ref: $t.numColumns, value: 3 }
steps:
    - do: typeText
      name: ti
      value: z
      expect:
          references:
              - { ref: $t.cellA2.text, value: z }
              - { ref: $s.cellA2.text, value: z }
expectedFailures:
    cells:
        ref: "#3868, #3367"
        reason: "an extend of a spreadsheet holding a repeat is refused, and a spreadsheet has no cell properties"
        fails:
            - "after the load: $t.cellA1.text is"
            - "after the load: $t.cellC1.text is"
            - "after the load: $t.cellA2.text is"
            - "after the load: $t.numRows is"
            - "after the load: $t.numColumns is"
            - 'after the load: unexpected error cells-uncopyable-type at "<spreadsheet name=\"t\" extend=\"$s\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "$t.cellA2.text"'
            - "after step 1 (typeText): $t.cellA2.text is"
            - "after step 1 (typeText): $s.cellA2.text is"
            - 'after step 1 (typeText): unexpected error cells-uncopyable-type at "<spreadsheet name=\"t\" extend=\"$s\"/>"'
            - 'after step 1 (typeText): unexpected error cells-path-too-deep at "$t.cellA2.text"'
```

```yaml case
name: an extend's own rows come after the source's, its shared cells follow the source, and their formulas compute in the source
principle: REFERENCES-1.9
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="2"><row><cell name="c">1</cell><cell>=SUM(A1:A9)</cell></row></spreadsheet>
    <spreadsheet name="t" extend="$s"><row><cell>10</cell><cell>=SUM(A1:A9)</cell></row></spreadsheet>
    <textInput name="ti" bindValueTo="$c.text"/>
expect:
    references:
        - { ref: $s.numRows, value: 1 }
        - { ref: $t.cellA1.text, value: "1" }
        - { ref: $t.cellA2.text, value: "10" }
        - { ref: $s.evaluatedCellB1.text, value: "1" }
        - { ref: $t.evaluatedCellB1.text, value: "1" }
        - { ref: $t.evaluatedCellB2.text, value: "11" }
    renders:
        s: { kind: spreadsheet, numRows: 1 }
        t: { kind: spreadsheet, numRows: 2, rows: [["1", "1"], ["10", "11"]] }
steps:
    - do: typeText
      name: ti
      value: "5"
      expect:
          references:
              - { ref: $s.cellA1.text, value: "5" }
              - { ref: $t.cellA1.text, value: "5" }
              - { ref: $t.evaluatedCellB1.text, value: "5" }
              - { ref: $t.evaluatedCellB2.text, value: "15" }
expectedFailures:
    js:
        ref: "#2701"
        reason: "rows written inside a spreadsheet's extend are error e0057"
        fails:
            - "after the load: renders t"
            - "after the load: $t.cellA1.text is"
            - "after the load: $t.cellA2.text is"
            - "after the load: $t.evaluatedCellB1.text is"
            - "after the load: $t.evaluatedCellB2.text is"
            - 'after the load: unexpected error doenet-e0057 at "<spreadsheet name=\"t\" extend=\"$s\">'
            - "after step 1 (typeText): $t.cellA1.text is"
            - "after step 1 (typeText): $t.evaluatedCellB1.text is"
            - "after step 1 (typeText): $t.evaluatedCellB2.text is"
            - 'after step 1 (typeText): unexpected error doenet-e0057 at "<spreadsheet name=\"t\" extend=\"$s\">'
    cells:
        ref: "#3367, #2970, #4026"
        reason: "the rows are added, but formulas are drawn as written, a spreadsheet has no cell properties or evaluatedCells, and a change written to a cell doesn't reach it"
        fails:
            - "after the load: renders t: rows[1][2]"
            - "after the load: renders t: rows[2][2]"
            - "after the load: $s.numRows is"
            - "after the load: $t.cellA1.text is"
            - "after the load: $t.cellA2.text is"
            - "after the load: $s.evaluatedCellB1.text is"
            - "after the load: $t.evaluatedCellB1.text is"
            - "after the load: $t.evaluatedCellB2.text is"
            - "after step 1 (typeText): $s.cellA1.text is"
            - "after step 1 (typeText): $t.cellA1.text is"
            - "after step 1 (typeText): $t.evaluatedCellB1.text is"
            - "after step 1 (typeText): $t.evaluatedCellB2.text is"
```

```yaml case
name: a copy's own rows come after the source's cells, copied and unlinked
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="2"><row><cell name="c">1</cell><cell>2</cell></row></spreadsheet>
    <spreadsheet name="u" copy="$s"><row><cell>20</cell><cell>=SUM(A1:A9)</cell></row></spreadsheet>
    <textInput name="ti" bindValueTo="$c.text"/>
expect:
    references:
        - { ref: $s.numRows, value: 1 }
        - { ref: $u.numRows, value: 2 }
        - { ref: $u.cellA1.text, value: "1" }
        - { ref: $u.cellA2.text, value: "20" }
        - { ref: $u.evaluatedCellB2.text, value: "21" }
    renders:
        s: { kind: spreadsheet, rows: [["1", "2"]] }
        u: { kind: spreadsheet, rows: [["1", "2"], ["20", "21"]] }
steps:
    - do: typeText
      name: ti
      value: "5"
      expect:
          references:
              - { ref: $s.cellA1.text, value: "5" }
              - { ref: $u.cellA1.text, value: "1" }
              - { ref: $u.evaluatedCellB2.text, value: "21" }
expectedFailures:
    js:
        ref: "#2701"
        reason: "a copy's rows replace its source's"
        fails:
            - "after the load: renders u: rows"
            - "after the load: $u.numRows is"
            - "after the load: $u.cellA1.text is"
            - "after the load: $u.cellA2.text is"
            - "after the load: $u.evaluatedCellB2.text is"
            - "after step 1 (typeText): $u.cellA1.text is"
            - "after step 1 (typeText): $u.evaluatedCellB2.text is"
    cells:
        ref: "#3367, #2970, #4026"
        reason: "the rows are added, but formulas are drawn as written, a spreadsheet has no cell properties, and a change written to a cell doesn't reach it"
        fails:
            - "after the load: renders u: rows[2][2]"
            - "after the load: $s.numRows is"
            - "after the load: $u.numRows is"
            - "after the load: $u.cellA1.text is"
            - "after the load: $u.cellA2.text is"
            - "after the load: $u.evaluatedCellB2.text is"
            - "after step 1 (typeText): $s.cellA1.text is"
            - "after step 1 (typeText): $u.cellA1.text is"
            - "after step 1 (typeText): $u.evaluatedCellB2.text is"
```

```yaml case
name: what is typed into a spreadsheet, its extend or an extend of that, at a written cell or a place no cell fills, is in all three
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell name="c">a</cell></spreadsheet>
    <spreadsheet name="t" extend="$s"/>
    <spreadsheet name="u" extend="$t"/>
    <p>[$c.text]</p>
expect:
    shows: "[a]"
    renders:
        s: { kind: spreadsheet, rows: [[a, ""], ["", ""]] }
        t: { kind: spreadsheet, rows: [[a, ""], ["", ""]] }
        u: { kind: spreadsheet, rows: [[a, ""], ["", ""]] }
steps:
    - do: typeCell
      name: t
      cell: A1
      value: "b"
      expect:
          shows: "[b]"
          renders:
              s: { kind: spreadsheet, rows: [[b, ""], ["", ""]] }
              t: { kind: spreadsheet, rows: [[b, ""], ["", ""]] }
              u: { kind: spreadsheet, rows: [[b, ""], ["", ""]] }
    - do: typeCell
      name: u
      cell: B2
      value: "c"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [[b, ""], ["", c]] }
              t: { kind: spreadsheet, rows: [[b, ""], ["", c]] }
              u: { kind: spreadsheet, rows: [[b, ""], ["", c]] }
    - do: typeCell
      name: s
      cell: B2
      value: "d"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [[b, ""], ["", d]] }
              t: { kind: spreadsheet, rows: [[b, ""], ["", d]] }
              u: { kind: spreadsheet, rows: [[b, ""], ["", d]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: shows"
            - "after the load: renders s"
            - "after the load: renders t"
            - "after the load: renders u"
            - 'after step 1 (typeCell)'
```

### spreadsheet.copied-cells: cells, rows, columns and ranges copied into a spreadsheet are placed there, and stay linked

**Statement.** A reference to cells of a spreadsheet, written in another spreadsheet, places them
there: `$s.row2` as a `<row>`, `$s.columnB` as a `<column>`, and `$s.rangeC3D4` or `$s.cells` as a
`<cellBlock>`, each where such a tag written there would go (`spreadsheet.rows-and-columns`,
`spreadsheet.cell-block`). A copied cell keeps its place in what is copied, not the `rowNum` or
`colNum` it was written with. An extend placed by its own attributes, `<row extend="$s.row2"
rowNum="3"/>`, `<column extend="$s.column3" colNum="5"/>`, `<cellBlock extend="$s.rangeD2C1"
rowNum="3" colNum="1"/>`, goes where they say. A `<cell extend="$c"/>` is the cell again, with the
`rowNum` and `colNum` of the cell it extends unless it writes its own (REFERENCES-1.5). Copied cells
stay linked to their sources (`spreadsheet.reader-edits`), and an index from a value that changes
follows it (`<cell extend="$s.row1[$n]"/>`).

```yaml case
name: ranges, rows and columns copied into a spreadsheet
doenetML: |
    <spreadsheet name="s">
      <row><cell>A1</cell><cell>B1</cell><cell>C1</cell><cell>D1</cell></row>
      <row><cell>A2</cell><cell>B2</cell><cell>C2</cell><cell>D2</cell></row>
      <row><cell>A3</cell><cell>B3</cell><cell>C3</cell><cell>D3</cell></row>
      <row><cell>A4</cell><cell>B4</cell><cell>C4</cell><cell>D4</cell></row>
    </spreadsheet>
    <spreadsheet name="t">
      $s.rangeC3D4
      $s.rangeA1B4
      <cellBlock rowNum="3" colNum="1" extend="$s.rangeD2C1"/>
    </spreadsheet>
    <spreadsheet name="u">
      <row extend="$s.row2" rowNum="3"/>
      <column extend="$s.column3" colNum="5"/>
      $s.rowA
      $s.columnB
    </spreadsheet>
    <spreadsheet name="v"><cellBlock extend="$s.cells" rowNum="3" colNum="2"/></spreadsheet>
expect:
    references:
        - { ref: $t.numRows, value: 4 }
        - { ref: $t.numColumns, value: 4 }
        - { ref: $t.cellA1.text, value: C3 }
        - { ref: $t.cellB2.text, value: D4 }
        - { ref: $t.cellC1.text, value: A1 }
        - { ref: $t.cellD4.text, value: B4 }
        - { ref: $t.cellA3.text, value: C1 }
        - { ref: $t.cellB4.text, value: D2 }
        - { ref: $u.numColumns, value: 6 }
        - { ref: $u.cellA3.text, value: A2 }
        - { ref: $u.cellA4.text, value: A1 }
        - { ref: $u.cellE2.text, value: C2 }
        - { ref: $u.cellF4.text, value: B4 }
        - { ref: $u.cellA1.text, value: "" }
        - { ref: $v.numRows, value: 6 }
        - { ref: $v.cellB3.text, value: A1 }
        - { ref: $v.cellE6.text, value: D4 }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $t.numRows is"
            - "after the load: $t.numColumns is"
            - "after the load: $t.cellA1.text is"
            - "after the load: $t.cellB2.text is"
            - "after the load: $t.cellC1.text is"
            - "after the load: $t.cellD4.text is"
            - "after the load: $t.cellA3.text is"
            - "after the load: $t.cellB4.text is"
            - "after the load: $u.numColumns is"
            - "after the load: $u.cellA3.text is"
            - "after the load: $u.cellA4.text is"
            - "after the load: $u.cellE2.text is"
            - "after the load: $u.cellF4.text is"
            - "after the load: $u.cellA1.text is"
            - "after the load: $v.numRows is"
            - "after the load: $v.cellB3.text is"
            - "after the load: $v.cellE6.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.rangeC3D4"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.rangeA1B4"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.rangeD2C1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.row2"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.column3"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.rowA"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.columnB"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cells"'
```

```yaml case
name: copied cells keep their place in the range, not the rowNum or colNum they were written with
doenetML: |
    <spreadsheet name="s"><cell colNum="5">alpha</cell><cell>beta</cell><cell rowNum="2">gamma</cell></spreadsheet>
    <spreadsheet name="t">
      $s.rangeE1F2
      <cellBlock extend="$s.rangeE1F2" colNum="4"/>
      <cellBlock extend="$s.rangeE1F2" rowNum="3"/>
    </spreadsheet>
expect:
    references:
        - { ref: $t.cellA1.text, value: alpha }
        - { ref: $t.cellB1.text, value: beta }
        - { ref: $t.cellB2.text, value: gamma }
        - { ref: $t.cellA2.text, value: "" }
        - { ref: $t.cellD1.text, value: alpha }
        - { ref: $t.cellE2.text, value: gamma }
        - { ref: $t.cellD3.text, value: alpha }
        - { ref: $t.cellE4.text, value: gamma }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $t.cellA1.text is"
            - "after the load: $t.cellB1.text is"
            - "after the load: $t.cellB2.text is"
            - "after the load: $t.cellA2.text is"
            - "after the load: $t.cellD1.text is"
            - "after the load: $t.cellE2.text is"
            - "after the load: $t.cellD3.text is"
            - "after the load: $t.cellE4.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.rangeE1F2"'
```

```yaml case
name: an extend of a cell takes its source's place unless it writes its own
doenetML: |
    <spreadsheet name="s"><cell name="c1">first</cell><cell name="c2" colNum="C" rowNum="3">hello</cell></spreadsheet>
    <spreadsheet name="t">
      <cell extend="$c2"/>
      <cell colNum="2" rowNum="4" extend="$c1"/>
      <cell extend="$s.cellA1" rowNum="2"/>
    </spreadsheet>
    <tabular><row><cell extend="$s.cellC3" name="out"/></row></tabular>
expect:
    references:
        - { ref: $t.cellC3.text, value: hello }
        - { ref: $t.cellB4.text, value: first }
        - { ref: $t.cellB2.text, value: first }
        - { ref: $t.cellA1.text, value: "" }
        - { ref: $out.text, value: hello }
expectedFailures:
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: $t.cellC3.text is"
            - "after the load: $t.cellB4.text is"
            - "after the load: $t.cellB2.text is"
            - "after the load: $t.cellA1.text is"
            - "after the load: $out.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA1"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellC3"'
```

```yaml case
name: a cell copied by an index from an input follows the input, and is missing while the index is past the end
principle: REFERENCES-1.1
doenetML: |
    <spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell><cell>I</cell></row>
    </spreadsheet>
    <mathInput name="n" prefill="1"/>
    <spreadsheet name="r" minNumRows="0" minNumColumns="0"><cell extend="$s.row1[$n]"/><cell extend="$s.rows[1][$n]"/><cell extend="$s.cells[$n][2]"/><cell extend="$s.columns[2][$n]"/><cell extend="$s.column2[$n]"/><cell extend="$s.cells[1][$n]"/></spreadsheet>
    <spreadsheet name="w" minNumRows="0" minNumColumns="0">$s.columns[$n]</spreadsheet>
    <spreadsheet name="v" minNumRows="0" minNumColumns="0">$s.rows[$n]</spreadsheet>
expect:
    shows: "[1]"
    references:
        - { ref: $r.cellA1.text, value: A }
        - { ref: $r.cellB1.text, value: A }
        - { ref: $r.cellC1.text, value: B }
        - { ref: $r.cellD1.text, value: B }
        - { ref: $r.cellE1.text, value: B }
        - { ref: $r.cellF1.text, value: A }
        - { ref: $w.cellA3.text, value: G }
        - { ref: $v.cellC1.text, value: C }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3]"
          references:
              - { ref: $r.cellA1.text, value: C }
              - { ref: $r.cellB1.text, value: C }
              - { ref: $r.cellC1.text, value: H }
              - { ref: $r.cellD1.text, value: H }
              - { ref: $r.cellE1.text, value: H }
              - { ref: $r.cellF1.text, value: C }
              - { ref: $w.cellA3.text, value: I }
              - { ref: $v.cellC1.text, value: I }
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4]"
          diagnostics:
              - { level: info, marks: '<cell extend="$s.row1[$n]"/>' }
              - { level: info, marks: '<cell extend="$s.rows[1][$n]"/>' }
              - { level: info, marks: '<cell extend="$s.cells[$n][2]"/>' }
              - { level: info, marks: '<cell extend="$s.columns[2][$n]"/>' }
              - { level: info, marks: '<cell extend="$s.column2[$n]"/>' }
              - { level: info, marks: '<cell extend="$s.cells[1][$n]"/>' }
              - { level: info, marks: "$s.columns[$n]" }
              - { level: info, marks: "$s.rows[$n]" }
          references:
              - { ref: $r.cellA1.text, value: "" }
              - { ref: $w.numRows, value: 0 }
              - { ref: $v.numRows, value: 0 }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info at an index past an end that can change"
        fails:
            - 'after step 2 (typeMath): no info at "$s.columns[$n]"'
            - 'after step 2 (typeMath): no info at "$s.rows[$n]"'
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties: cells-unknown-prop"
        fails:
            - "after the load: shows"
            - "after the load: $r.cellA1.text is"
            - "after the load: $r.cellB1.text is"
            - "after the load: $r.cellC1.text is"
            - "after the load: $r.cellD1.text is"
            - "after the load: $r.cellE1.text is"
            - "after the load: $r.cellF1.text is"
            - "after the load: $w.cellA3.text is"
            - "after the load: $v.cellC1.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.row1[$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.rows[1][$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cells[$n][2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.columns[2][$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.column2[$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cells[1][$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.columns[$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.rows[$n]"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $r.cellA1.text is"
            - "after step 1 (typeMath): $r.cellB1.text is"
            - "after step 1 (typeMath): $r.cellC1.text is"
            - "after step 1 (typeMath): $r.cellD1.text is"
            - "after step 1 (typeMath): $r.cellE1.text is"
            - "after step 1 (typeMath): $r.cellF1.text is"
            - "after step 1 (typeMath): $w.cellA3.text is"
            - "after step 1 (typeMath): $v.cellC1.text is"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.row1[$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.rows[1][$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.cells[$n][2]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.columns[2][$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.column2[$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.cells[1][$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.columns[$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.rows[$n]"'
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $r.cellA1.text is"
            - "after step 2 (typeMath): $w.numRows is"
            - "after step 2 (typeMath): $v.numRows is"
            - 'after step 2 (typeMath): no info at "<cell extend=\"$s.row1[$n]\"/>"'
            - 'after step 2 (typeMath): no info at "<cell extend=\"$s.rows[1][$n]\"/>"'
            - 'after step 2 (typeMath): no info at "<cell extend=\"$s.cells[$n][2]\"/>"'
            - 'after step 2 (typeMath): no info at "<cell extend=\"$s.columns[2][$n]\"/>"'
            - 'after step 2 (typeMath): no info at "<cell extend=\"$s.column2[$n]\"/>"'
            - 'after step 2 (typeMath): no info at "<cell extend=\"$s.cells[1][$n]\"/>"'
            - 'after step 2 (typeMath): no info at "$s.columns[$n]"'
            - 'after step 2 (typeMath): no info at "$s.rows[$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.row1[$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.rows[1][$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.cells[$n][2]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.columns[2][$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.column2[$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.cells[1][$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.columns[$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.rows[$n]"'
```

```yaml case
name: typing into a copied range, row, column or cell changes its source, a place no cell fills too, and typing into the source changes the copy
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2">
      <row><cell>a</cell><cell>b</cell></row>
      <row><cell>c</cell></row>
    </spreadsheet>
    <spreadsheet name="t" minNumRows="2" minNumColumns="2">$s.rangeA1B2</spreadsheet>
    <spreadsheet name="u" minNumRows="2" minNumColumns="2">
      <row extend="$s.row2"/>
      <column extend="$s.columnB" colNum="3"/>
      <cell extend="$s.cellA1" rowNum="2" colNum="1"/>
    </spreadsheet>
expect:
    renders:
        s: { kind: spreadsheet, rows: [[a, b], [c, ""]] }
        t: { kind: spreadsheet, rows: [[a, b], [c, ""]] }
        u: { kind: spreadsheet, rows: [[c, "", b], [a, "", ""]] }
steps:
    - do: typeCell
      name: t
      cell: A1
      value: "1"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["1", b], [c, ""]] }
              t: { kind: spreadsheet, rows: [["1", b], [c, ""]] }
              u: { kind: spreadsheet, rows: [[c, "", b], ["1", "", ""]] }
    - do: typeCell
      name: u
      cell: B1
      value: "2"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["1", b], [c, "2"]] }
              t: { kind: spreadsheet, rows: [["1", b], [c, "2"]] }
              u: { kind: spreadsheet, rows: [[c, "2", b], ["1", "", "2"]] }
    - do: typeCell
      name: s
      cell: B1
      value: "3"
      expect:
          renders:
              s: { kind: spreadsheet, rows: [["1", "3"], [c, "2"]] }
              t: { kind: spreadsheet, rows: [["1", "3"], [c, "2"]] }
              u: { kind: spreadsheet, rows: [[c, "2", "3"], ["1", "", "2"]] }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet is drawn as a plain table, one a reader can't type into, with no action that takes an edit: the step is refused"
        fails:
            - "after the load: renders s: rows[2]"
            - "after the load: renders t"
            - "after the load: renders u: rows[1]"
            - "after the load: renders u: rows[2][1]"
            - "after the load: renders u: rows[2][3]"
            - 'after the load: unexpected error cells-unknown-prop at "$s.rangeA1B2"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.row2"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.columnB"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellA1"'
            - 'after step 1 (typeCell)'
```

```yaml case
name: an extended cell's own rowNum or colNum replaces the one its source wrote, and keeps the other
principle: REFERENCES-1.5
doenetML: |
    <spreadsheet name="s"><cell name="c" colNum="C" rowNum="3">h</cell></spreadsheet>
    <spreadsheet name="t" minNumRows="4" minNumColumns="3"><cell extend="$c" colNum="A"/><cell extend="$c" rowNum="2"/><cell extend="$s.cellC3" colNum="B" rowNum="4"/></spreadsheet>
expect:
    renders: { t: { kind: spreadsheet, rows: [["", "", ""], ["", "", h], [h, "", ""], ["", h, ""]] } }
expectedFailures:
    cells:
        ref: "#3367, #2970"
        reason: "a spreadsheet has no cells by address, and is drawn with no grid"
        fails:
            - "after the load: renders t: rows: 1 drawn, expected 4"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cellC3"'
```

```yaml case
name: what is typed into a copied block or column lands on its source, and what is typed there shows in the copies
principle: spreadsheet.reader-edits
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><row><cell>a</cell><cell>b</cell></row></spreadsheet>
    <spreadsheet name="v" minNumRows="1" minNumColumns="1"><cellBlock extend="$s.cells" rowNum="2" colNum="2"/><cellBlock extend="$s.rangeB1A2" rowNum="4" colNum="1"/><column extend="$s.column2" colNum="5"/></spreadsheet>
expect: { renders: { s: { kind: spreadsheet, rows: [[a, b], ["", ""]] }, v: { kind: spreadsheet, rows: [["", "", "", "", b], ["", a, b, "", ""], ["", "", "", "", ""], [a, b, "", "", ""], ["", "", "", "", ""]] } } }
steps:
    - { do: typeCell, name: v, cell: B2, value: p, expect: { renders: { s: { kind: spreadsheet, rows: [[p, b], ["", ""]] }, v: { kind: spreadsheet, rows: [["", "", "", "", b], ["", p, b, "", ""], ["", "", "", "", ""], [p, b, "", "", ""], ["", "", "", "", ""]] } } } }
    - { do: typeCell, name: v, cell: B4, value: q, expect: { renders: { s: { kind: spreadsheet, rows: [[p, q], ["", ""]] } } } }
    - { do: typeCell, name: v, cell: E2, value: r, expect: { renders: { s: { kind: spreadsheet, rows: [[p, q], ["", r]] } } } }
    - { do: typeCell, name: s, cell: A2, value: w, expect: { renders: { v: { kind: spreadsheet, rows: [["", "", "", "", q], ["", p, q, "", r], ["", w, r, "", ""], [p, q, "", "", ""], [w, r, "", "", ""]] } } } }
expectedFailures:
    cells:
        ref: "#4286, #2970, #3367"
        reason: "a spreadsheet's cells, ranges and columns aren't properties, and no reader can type into it"
        fails:
            - "after the load: renders s: rows: 1 drawn, expected 2"
            - "after the load: renders v: rows: 1 drawn, expected 5"
            - 'after the load: unexpected error cells-unknown-prop at "$s.cells"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.rangeB1A2"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.column2"'
            - "after step 1 (typeCell): Error"
```

```yaml case
name: a cell extended from a place of a grid that empties is missing while the place isn't there, and back when it is
principle: DIAGNOSTICS-2.2
doenetML: |
    <spreadsheet name="s"><row><cell>A</cell><cell>B</cell></row><row><cell>D</cell><cell>E</cell></row></spreadsheet><mathInput name="n" prefill="1"/>
    <spreadsheet name="v" minNumRows="0" minNumColumns="0">$s.rows[$n]</spreadsheet>
    <tabular><row><cell name="e" extend="$v.cellB1"/></row></tabular><p name="p">[$e.text]</p>
expect: { showsOf: [{ name: p, shows: "[B]" }] }
steps:
    - do: typeMath
      name: n
      value: "9"
      expect: { showsOf: [{ name: p, shows: "[＿]" }], diagnostics: [{ level: info, marks: "$s.rows[$n]" }] }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "[E]" }] } }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info at an index past an end that can change"
        fails:
            - 'after step 1 (typeMath): no info at "$s.rows[$n]"'
    cells:
        ref: "#3367"
        reason: "a spreadsheet has none of its grid's properties"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s.rows[$n]"'
            - 'after the load: unexpected error cells-unknown-prop at "$v.cellB1"'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): no info at "$s.rows[$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$s.rows[$n]"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$v.cellB1"'
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$s.rows[$n]"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$v.cellB1"'
```

## Open items

- **A column's width** in a spreadsheet, as drawn, isn't read by `renders`: no statement yet.
- **Size properties.** `$s.width` and `$s.height` show nothing on the JavaScript core (#4006): no
  case reads them.
- **A word in `rowNum` or `colNum`** that isn't letters (`!`): no statement yet.
- **`copyWithState`** of a spreadsheet starts from what the reader typed into the source
  (COPIES-1.2): no case checks it with `typeCell` yet.
- **A copy's copied formula.** `spreadsheet.extend` has every formula in a copy see its cells; no
  case reads a formula copied from the source over the copy's own rows.
- **An index into a range** (`$s.rangeB2C3[1][2]`): no statement yet.
- **`addChildren` and `deleteChildren`**, the actions that add cells and rows to a spreadsheet, and
  to its extend: no statement yet (#2701).
- **A spreadsheet as content** (#2701): a list of spreadsheets is `type="content"`, and a
  `<shuffle>` mixes spreadsheets with `<p>`s: no case yet.
- **A `<dataFrame>`** in a spreadsheet supplies its cells: it isn't a tag of the schema, and has no
  statement.
- The meta properties every tag has (`hidden`, `disabled`, `fixed`, `fixLocation`, `styleNumber`,
  `isResponse`, `doenetML`), and `<cellBlock>`'s `rowNum` and `colNum` as properties, are the
  principles' (PROPERTIES-2.1).
