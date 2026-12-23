//! `<spreadsheet>`: its cells placed when built, and the grid of places it
//! owns (ADR 0134).

use crate::spec;

spec! {
    spreadsheet;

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
        diagnostics["cells-unsupported-attribute"]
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

    case "a column's width in another unit is refused where it is read" {
        doenet r#"<spreadsheet><column name="c" width="3in"/></spreadsheet><text name="t">$c.width</text>"#;
        diagnostics ["cells-unsupported"]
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
}
