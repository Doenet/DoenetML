# A spreadsheet owns a grid of places, sized when built

Status: implemented 2026-12-22 for `<spreadsheet>` (#3367, #2970;
CORE-REQUESTS row 31). Builds on ADR 0041 (a structural count), ADR 0045
(an element owns inner elements and plans them), ADR 0121 (typed text)
and the aggregates filled after expansion (`Flow::Aggregate`).

## Context

A `<spreadsheet>` was a container whose `<cell>`s the view placed when it
drew the grid. The core had no grid. As a result:

- `$s.cellB3`, `$s.cells`, `$s.row2`, `$s.columnC` and the other names
  for a place in the grid named nothing;
- `numRows` and `numColumns` were never computed;
- a reader couldn't type into it, because a place with no `<cell>` had
  no cell to hold what they typed, and a written cell's text was a
  constant.

Where a cell lands depends on what came before it: rows, columns, cell
blocks, `rowNum` and `colNum`, and what repeats and groups made. So the
grid is known only after the repeats are stamped. Its size can change
when a repeat's count does (a spreadsheet of `<repeat>`ed rows).

Two layouts were open. In the first, a fixed cap of slots is held for
every spreadsheet. In the second, a grid is sized when the document is
built, as `<matrixInput>`'s is. A cap would cost every spreadsheet the
cap's cells and still refuse a larger grid. The matrix input already
shows that a grid sized by a structural count keeps what was typed into
each place across rebuilds, by its row and column.

## Decision

1. A spreadsheet owns an inner `_spreadsheetGrid`. The grid is a
   structural repeat of `numRows` `_spreadsheetRow`s, and each row is a
   repeat of `numColumns` `_spreadsheetPlace`s (ADR 0041, ADR 0045).
    - `numRows` is the larger of `minNumRows` (4) and `placedRows`.
    - `numColumns` is the larger of `minNumColumns` (4) and
      `placedColumns`.
2. `placedRows` and `placedColumns` are aggregates over the cells placed
   (`AggOp::PlacedRows`, `AggOp::PlacedColumns` over
   `Collection::PlacedCells`). They are counted after expansion, by the
   current core's rule (`determineCellMapping`), in
   `components::containers::spreadsheet::placement`. The build
   (`build/expand/aggregate.rs`) and the template graph
   (`compile/graph/aggregate.rs`) both read that one rule. Neither names
   a type (ADR 0038): `placement::Sheet` gives them the grid's, the
   place's and the cell's types and props.
3. A place's `text` is an aggregate (`AggOp::PlaceText`):
    - an alias of the `<cell>` placed there, when there is one;
    - otherwise the place's own `typed` slot, a given text that starts
      empty.

    The graph models it as a choice between the place's slot and every
    cell's text in the spreadsheet. A place's `math` reads its text as
    math, and its `number` evaluates that math.

4. A reference past the spreadsheet's props is read as an address in its
   grid (`compile/read/refs.rs`, `GridAddress`):
    - `cells[i][j]`, `cellB3`, `rows[i][j]`, `row2[j]`, `rowB[j]`,
      `columns[j][i]`, `columnC[i]`, `column3[i]`;
    - each is a path through the grid's rows and places, so a dynamic
      index works as it does for any repeat.

    A whole row, column, range or grid (`row2`, `columnB`, `rangeB2C3`,
    `cells`) is copied as cells where a copy reads it so: extended by a
    `<cellBlock>`, `<row>` or `<column>`, or written as a `$ref` child of
    a spreadsheet. The reference then ends at the source's grid
    (`Arenas::whole_grid`), and outlining gives the copy a synthetic
    `<cell>` extending each place, in a `<row>` for each line of a block
    (`copy_grid_lines`, `make_grid_refs`). The copy extends nothing after
    that: it is planned from its own record and places its cells as
    written ones are. A range names its places. A row, column or grid
    needs the source's size, known at compile only when its DoenetML
    fixes it (a literal least size, cells every build places alike);
    for another source, and anywhere a whole address is read as one
    value, it is refused (`cells-unsupported`).

    A cell that holds a place's text takes no `fixed` from the place,
    which has none: what is typed into it reaches the place, through
    the place's alias, and is held where it lands (a fixed source
    cell refuses it).

5. A `<cell>` in a spreadsheet whose content is one literal text, or
   nothing (its `prefill`; white space alone is nothing), holds that text
   as given state. A request may write it. Its `math` is read from its
   text, as the current core's is. A cell with other content keeps a
   computed text, which a write can't take. A cell outside a spreadsheet
   (a `<tabular>`'s) is never typed into and keeps its constant text and
   its math as written (`PlanCtx::within`).
6. The spreadsheet's action `onChange(row, column, text, …)` takes each
   change as a place, from 0, and a typed text (ADR 0121). It requests
   that place's `text`. The bridge builds the arguments from
   Handsontable's `[row, column, before, after]` changes, with a null
   after taken as the empty text. Each write lands where the alias
   leads:
    - on the `<cell>` placed there;
    - or on the place's own slot.

    `fixed` on the cell, or on what holds it, refuses the write as it
    refuses any other (INHERITANCE-1.1). `disabled` holds nothing but
    stops a reader working an element (INHERITANCE-1.4), so `onChange`
    places the cells as the build does (`placement::place` over the
    document) and skips a place whose cell is disabled. A fixed
    spreadsheet's `onChange` requests nothing, a place no cell fills
    included. A spreadsheet's `fixed` and `disabled`, and a cell's
    `disabled`, are kept from pruning for it (`sheet_hold`). A change past the grid's edge is ignored.
    What was typed is essential state, so it is saved and restored
    (SAVING-2.1). The grid's repeats are keyed in the saved state under
    the spreadsheet's name, as any owned repeat is (`seal/keys.rs`), so
    what was typed returns to its place after a reload.

7. The view sends a `spreadsheet` element, as the current core does:
    - `cells` from the places' texts;
    - the spreadsheet's `numRows` by `numColumns`;
    - `cellsFixed` (a cell `fixed` or `disabled`, or written in a row,
      column or block that is) and `cellsInHeader`;
    - its headers and fixed counts, from its props;
    - `fixed` and `disabled`;
    - its width, height, hidden rows and columns, and column widths.

    The prototype and the PreTeXt exporter both draw a `spreadsheet`.

8. An extend of a spreadsheet that writes no element of its own is its
   source again: it makes no grid (`outline/inner.rs`). Its addresses,
   its view and its `onChange` follow its referent to the source's grid,
   so what is typed into either is in both. An extend that writes rows
   of its own has a grid of its own. A `<cell>` that extends a place by
   its address (`<cell extend="$s.cellB3"/>`, `$s.cells[$i][2]`) holds
   that place's text, as the current core's `cells` are texts: it is
   planned from its own record, its content a reference to the place's
   `text`, so it follows what is typed there. Such a container copy waits
   for the grids, which are made after the container copies, and is
   expanded once they are (`outline/copies.rs`). An extend of a place by
   any other type is refused (`cells-unsupported`): a place has a cell's
   text but none of what else a `<cell>` holds.

## Consequences

- Every spreadsheet holds the cells of a grid of at least 4 by 4 places.
  A spreadsheet with no `<cell>`s costs about 40 cells more than before.
- A repeat that adds rows grows the grid in a rebuild. What was typed at
  a place is kept by its row and column (ADR 0045).
- The grid's repeats are keyed by their owner (`repeat_node`), so two
  spreadsheets in one scope don't share a count.
- `evaluatedCells` and `pointsInCells` are not planned yet. They stay
  marked on their cases. A whole row, column or grid of a spreadsheet
  whose size a value or a repeat decides is refused, not sized when
  built.
- Every literal cell of a spreadsheet is now a given text a reader may
  write: `sir.doenet`'s table counts its 808 places and its literal cells
  as reader-written state (`tests/writable.rs`).
- A typed place is saved under its spreadsheet's scope. A test that
  loads one document in several sessions carries the scope table across
  them (`tests/load_check_is_sound.rs`, `stamp`).
