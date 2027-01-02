//! `<spreadsheet>`: its cells placed when built, and the grid of places it
//! owns (ADR 0134).

use crate::spec;

spec! {
    spreadsheet;

    // A size or count below 0 is read as not written, an error at it
    // (spreadsheet.size-number).
    case "a size below 0 is an error, read as not written" {
        doenet r#"<spreadsheet name="t" minNumRows="-1" minNumColumns="-2" fixedRowsTop="-1" fixedColumnsLeft="-3"/>
                  <spreadsheet name="f" minNumRows="2" fixedRowsTop="-0.4"/>"#;
        expect { "t.numRows" = 4, "t.numColumns" = 4, "t.fixedRowsTop" = 0, "f.numRows" = 2, "f.fixedRowsTop" = 0 }
        diagnostics ["cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value"]
    }

    // A rowNum or colNum below 1 places the cell as if not written, an
    // error at it; a later cell at a place displaces the earlier, a
    // warning at it (spreadsheet.cell-placement).
    case "a place below 1, and a cell displaced" {
        doenet r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
                    <cell>a</cell><cell rowNum="0" colNum="2">b</cell><cell rowNum="2" colNum="-1">c</cell>
                  </spreadsheet>
                  <spreadsheet name="t" minNumRows="1" minNumColumns="2">
                    <cell>a</cell><cell colNum="1">b</cell><cell colNum="2">c</cell><row rowNum="1"><cell colNum="2">d</cell></row>
                  </spreadsheet>
                  <text name="sa1">$s.cellA1</text><text name="sb1">$s.cellB1</text><text name="sb2">$s.cellB2</text>
                  <text name="ta1">$t.cellA1</text><text name="tb1">$t.cellB1</text>"#;
        expect { "sa1.value" = "a", "sb1.value" = "b", "sb2.value" = "c", "ta1.value" = "b", "tb1.value" = "d" }
        diagnostics ["cells-bad-attribute-value", "cells-bad-attribute-value", "cells-spreadsheet-cell-displaced", "cells-spreadsheet-cell-displaced"]
    }

    // A row without a rowNum goes after the lowest row that holds a cell
    // placed before it, loose cells included (spreadsheet.rows-and-columns).
    case "a row goes after the lowest row holding a cell" {
        doenet r#"<spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell rowNum="3">x</cell><row><cell>r</cell></row></spreadsheet>
                  <spreadsheet name="t" minNumRows="1" minNumColumns="1"><row><cell>a</cell></row><cell>b</cell><row><cell>c</cell></row></spreadsheet>
                  <spreadsheet name="u" minNumRows="1" minNumColumns="1"><row rowNum="5"><cell>e</cell></row><row rowNum="2"><cell>b</cell></row><row><cell>f</cell></row></spreadsheet>
                  <text name="s4">$s.cellA4</text><text name="t2">$t.cellA2</text><text name="t3">$t.cellA3</text><text name="u6">$u.cellA6</text>"#;
        expect { "s4.value" = "r", "s.numRows" = 4, "t2.value" = "b", "t3.value" = "c", "t.numRows" = 3, "u6.value" = "f", "u.numRows" = 6 }
    }

    // An address past an edge the DoenetML fixes names nothing in any
    // state: an error; past one a value decides, an info (DIAGNOSTICS-2.7,
    // DIAGNOSTICS-2.2).
    case "an address past the grid's edge" {
        doenet r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>a</cell></spreadsheet>
                  <p>$s.cellC1</p><p>$s.cellA3</p><text name="ok">$s.cellA1 $s.cellB2</text>"#;
        expect { "ok.value" = "a " }
        diagnostics ["cells-no-entry", "cells-no-entry"]
    }

    case "an address past an edge a value decides" {
        doenet r#"<mathInput name="n" prefill="2"/>
                  <spreadsheet name="s" minNumRows="2" minNumColumns="$n"><cell>a</cell></spreadsheet>
                  <p name="c">$s.cellC1</p><text name="b">$s.cellB2</text><text name="d">$s.cellD1</text>"#;
        expect { "b.value" = "" }
        // B2 too: past the cells while `$n` is below 2.
        diagnostics ["cells-setting-default", "doenet-i0054", "doenet-i0054", "doenet-i0054"]
    }

    // A spreadsheet is indexed through its cells: an index on it names
    // nothing, a warning (NAMES-1.3).
    case "an index on a spreadsheet" {
        doenet r#"<spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell>a</cell></spreadsheet>
                  <text name="t">$s[1]</text><text name="u">$s.cells[1][1]</text>"#;
        expect { "t.value" = "＿", "u.value" = "a" }
        diagnostics ["doenet-w0182"]
    }

    // In a repeat, where a cell lands is a build's: no warning.
    case "no warning where a repeat places the cells" {
        doenet r#"<spreadsheet name="s"><repeat for="1 2" valueName="v"><cell colNum="1">$v</cell></repeat></spreadsheet>
                  <text name="a1">$s.cellA1</text>"#;
        expect { "a1.value" = "2" }
        diagnostics []
    }

    case "a value in a cell follows its source" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <spreadsheet height="200">
                    <row><cell><number name="a">$k</number></cell><cell><number name="b">3$k</number></cell></row>
                  </spreadsheet>"#;
        expect { "a.value" = 2, "b.value" = 6 }
        request { "k.value" = 4 }
        expect { "a.value" = 4, "b.value" = 12 }
    }

    // Its size, headers, what stays in view and what is hidden are
    // presentation, read by the renderer as written (ADR 0089).
    case "its layout attributes are presentation" {
        doenet r#"<spreadsheet minNumRows="4" minNumColumns="3" width="400px" columnHeaders rowHeaders
                    fixedRowsTop="1" fixedColumnsLeft="1" hiddenColumns="2" hiddenRows="3">
                    <row><cell>1</cell></row>
                  </spreadsheet><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics []
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<spreadsheet colour="red"><row><cell>1</cell></row></spreadsheet><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-e0004"]
    }

    case "its size is at least the least written, and reaches its cells" {
        doenet r#"<spreadsheet name="s"/>
                  <spreadsheet name="t" minNumRows="2" minNumColumns="6"/>
                  <spreadsheet name="u" minNumRows="1" minNumColumns="1"><cell rowNum="2" colNum="C">a</cell></spreadsheet>"#;
        expect { "s.numRows" = 4, "s.numColumns" = 4, "t.numRows" = 2, "t.numColumns" = 6,
                 "u.numRows" = 2, "u.numColumns" = 3 }
    }

    case "rows a repeat makes are placed, and the grid grows with them" {
        doenet r#"<numberInput name="n" value="2"/><setup><sequence name="q" from="1" to="$n"/></setup>
                  <spreadsheet name="s" minNumRows="1" minNumColumns="2">
                    <row><cell>h</cell></row>
                    <repeat for="$q" valueName="v"><row><cell>$v</cell></row></repeat>
                  </spreadsheet>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "s.numRows" = 3, "s.numColumns" = 2 }
        request { "n.value" = 5 }
        expect { "s.numRows" = 6 }
    }

    // A column's width as the current core writes a size; blank unwritten.
    case "the width written on a column is its property" {
        doenet r#"<spreadsheet><column name="c" width="35%"><cell>x</cell></column><column name="d" width="40"/><column name="e"/></spreadsheet>
                  <text name="t">$c.width|$d.width|$e.width</text>"#;
        expect { "t.value" = "35%|40px|" }
    }

    // #4020: a size is read alike on every tag.
    case "a column's width in another unit is in pixels, or in em" {
        doenet r#"<spreadsheet><column name="c" width="3in"/><column name="d" width="2em"/></spreadsheet><text name="t">$c.width|$d.width</text>"#;
        expect { "t.value" = "288px|2em" }
        diagnostics []
    }

    // Its height as written, else the current core's default: 40 pixels
    // and 23 a row.
    case "a spreadsheet's height: as written, else from its rows" {
        doenet r#"<spreadsheet name="a" height="200px"/><spreadsheet name="b"/><spreadsheet name="c" minNumRows="10"/>
                  <text name="t">$a.height|$b.height|$c.height</text>"#;
        expect { "t.value" = "200px|132px|270px" }
    }

    // A cell's fixed and its row's header written as a reference follow it
    // (CORE-REQUESTS row 135).
    case "a cell's fixed and a row's header follow a reference" {
        doenet r#"<booleanInput name="bi"/><spreadsheet name="s"><row header="$bi"><cell name="c" fixed="$bi">m</cell></row></spreadsheet>"#;
        expect { "c.fixed" = 0, "c.inHeader" = 0 }
        request { "bi.value" = 1 }
        expect { "c.fixed" = 1, "c.inHeader" = 1 }
    }

    // An extend keeps the rowNum and colNum its source wrote unless it
    // writes its own (REFERENCES-1.5).
    case "an extended cell keeps its source's place but what it writes" {
        doenet r#"<spreadsheet name="s"><cell name="c1">first</cell><cell name="c" colNum="C" rowNum="3">h</cell></spreadsheet>
                  <spreadsheet name="t" minNumRows="4" minNumColumns="3"><cell extend="$c" colNum="A"/><cell extend="$c" rowNum="2"/><cell colNum="2" rowNum="4" extend="$c1"/></spreadsheet>
                  <text name="x">$t.cellA3 $t.cellC2 $t.cellB4</text>"#;
        expect { "x.value" = "h h first" }
        diagnostics []
    }

    // Its text is its source's, by a literal or by elements, and typing
    // into the copy changes the source (spreadsheet.reader-edits).
    case "an extend that writes its place holds its source's text" {
        doenet r#"<spreadsheet name="s"><cell name="c1">first</cell><cell name="c2"><math>x+1</math></cell></spreadsheet><spreadsheet name="t"><cell name="k" colNum="2" rowNum="4" extend="$c1"/><cell name="k2" rowNum="2" extend="$c2"/></spreadsheet>"#;
        expect { "k2.text" = "x + 1" }
        request { "k.text" = "new" }
        expect { "c1.text" = "new" }
    }

    // A spreadsheet's whole range, row, column or grid, extended by a
    // block, a row or a column or written in a spreadsheet: a cell for
    // each place, placed as written cells are (ADR 0134). A row without a
    // rowNum goes after the lowest row that has a cell (#4146).
    case "ranges, rows, columns and the grid copied into a spreadsheet" {
        doenet r#"<spreadsheet name="s">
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
                  <text name="x">$t.numRows $t.numColumns $t.cellA1 $t.cellB2 $t.cellC1 $t.cellD4 $t.cellA3 $t.cellB4</text>
                  <text name="y">$u.numColumns $u.cellA3 $u.cellA5 $u.cellE2 $u.cellF4 [$u.cellA1]</text>
                  <text name="z">$v.numRows $v.cellB3 $v.cellE6</text>
                  <spreadsheet name="w">$s.rowA</spreadsheet><spreadsheet name="w2"><row extend="$s.rowA"/></spreadsheet>
                  <text name="q">[$w.cellA1 $w.cellB1 $w.cellA2] [$w2.cellA1]</text>"#;
        expect { "x.value" = "4 4 C3 D4 A1 B4 C1 D2", "y.value" = "6 A2 A1 C2 B4 []", "z.value" = "6 A1 D4", "q.value" = "[A1 B1 ] [A1]" }
        diagnostics []
    }

    // Where nothing reads it as cells, a whole row is refused; so is a
    // row of a range of two rows, and a row of a spreadsheet whose size
    // a value decides.
    case "a whole row, column or range is refused where it isn't cells" {
        doenet r#"<spreadsheet name="s"><cell>a</cell></spreadsheet><number name="n">5</number>
                  <spreadsheet name="r" minNumColumns="$n"><cell>a</cell></spreadsheet>
                  <text>$s.row1</text>
                  <spreadsheet><row extend="$s.rangeA1B2"/><row extend="$r.row1"/></spreadsheet>"#;
        diagnostics ["cells-unsupported", "cells-unsupported", "cells-unsupported"]
    }

    // A formula is computed over the grid's texts (#2970): an evaluated
    // cell is its result, its error code, or the text as it is; `cells`
    // keep the formula as written.
    case "formulas, their errors, and the cells that aren't formulas" {
        doenet r#"<spreadsheet name="s" minNumRows="1" minNumColumns="1">
                    <row><cell>2</cell><cell>3</cell><cell>= A1 + B1</cell><cell>=A1/0</cell><cell>=SUM(A1:B1)</cell><cell>x</cell><cell>=A1*F1</cell><cell>=FOO(1)</cell><cell>=A1+</cell></row>
                  </spreadsheet>
                  <text name="x">$s.evaluatedCellC1 $s.evaluatedCellD1 $s.evaluatedCells[1][5] $s.evaluatedCellF1 $s.evaluatedCellG1 $s.evaluatedCellH1 $s.evaluatedCellI1 $s.evaluatedCellA1</text>
                  <text name="c">$s.cellC1</text>"#;
        expect { "x.value" = "5 #DIV/0! 5 x #VALUE! #NAME? #ERROR! 2", "c.value" = "= A1 + B1" }
        diagnostics []
    }

    case "results reached by row and by column, as text and as a number" {
        doenet r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>2</cell><cell>=A1*3</cell><cell rowNum="2" colNum="1">=B1+1</cell></spreadsheet>
                  <text name="x">$s.evaluatedRows[1][2].text $s.evaluatedColumns[1][2].text $s.evaluatedRow1[2] $s.evaluatedColumnA[2]</text>
                  <number name="n">$s.evaluatedCellB1.number</number>"#;
        expect { "x.value" = "6 7 6 7", "n.value" = 6 }
        diagnostics []
    }

    // The rows and columns hidden, read back as lists (PROPERTIES-2.1).
    case "the rows and columns hidden, read back" {
        doenet r#"<spreadsheet name="s" hiddenRows="2 4" hiddenColumns="1"/><spreadsheet name="t"/>
                  <number name="a">$s.hiddenRows[1]</number><number name="b">$s.hiddenRows[2]</number>
                  <number name="c">$s.hiddenColumns[1]</number><text name="d">[$t.hiddenRows]</text>"#;
        expect { "a.value" = 2, "b.value" = 4, "c.value" = 1, "d.value" = "[]" }
        diagnostics []
    }

    // One written with references to numbers follows them (ATTRIBUTES-1.2).
    case "the rows and columns hidden by references, read back" {
        doenet r#"<number name="n">2</number><text name="u">5</text>
                  <spreadsheet name="s" hiddenRows="$n $u, 7" hiddenColumns="$n"/>
                  <text name="a">$s.hiddenRows|$s.hiddenColumns</text>"#;
        expect { "a.value" = "2, 5, 7|2" }
        diagnostics []
    }

    // Not one part of an entry: refused, not read as two.
    case "a hidden row that is a sum with a reference is refused where it is read back" {
        doenet r#"<number name="n">2</number><spreadsheet name="s" hiddenRows="$n+1"/>
                  <text name="a">$s.hiddenRows</text>"#;
        diagnostics ["cells-unsupported"]
    }
}
