//! The layout and presentation containers (`<table>`, `<sbsGroup>`,
//! `<latex>`, the axis labels and the PreTeXt wrappers): a table's props
//! are its number, its name and its title (#3001), and for the rest a case
//! checks that each loads with no diagnostic, that
//! what it holds computes and inverts as anywhere else, and where the
//! sections inside it are numbered (`sectioning.test.ts`, "figures and
//! tables are numbered in their own sequence"). What they show in text is
//! checked by the tests in `layout.rs`.

use crate::spec;

spec! {
    layout;

    case "a table takes no place among the divisions" {
        doenet r#"<section name="a"/>
                  <table suppressTableNameInTitle number="false">
                    <title>Values</title>
                    <tabular><row><cell><number name="n">2</number></cell></row></tabular>
                  </table>
                  <section name="b"/>"#;
        expect { "a.number" = 1, "b.number" = 2, "n.value" = 2 }
    }

    case "a section inside a table is numbered from 1" {
        doenet r#"<section name="a"/><section name="b"/>
                  <table><section name="c"/></table>"#;
        expect { "b.number" = 2, "c.number" = 1 }
    }

    case "an input in a side-by-side of a group" {
        doenet r#"<sbsGroup widths="30% 70%">
                    <sideBySide>
                      <p><numberInput name="k" value="2"><label>k</label></numberInput></p>
                      <p><number name="d">2$k</number></p>
                    </sideBySide>
                    <sideBySide widths="50% 50%"><p>a</p><p>b</p></sideBySide>
                  </sbsGroup>"#;
        expect { "d.value" = 4 }
        request { "k.value" = 5 }
        expect { "d.value" = 10 }
    }

    case "values in a group and a latex snippet" {
        doenet r#"<p><group displayWithCommas><number name="a">1</number><number name="b">$a+1</number></group></p>
                  <p><latex>\frac{<number name="c">$b+1</number>}{2}</latex></p>"#;
        expect { "a.value" = 1, "b.value" = 2, "c.value" = 3 }
    }

    case "the PreTeXt wrappers are looked through" {
        doenet r#"<section name="a"/>
                  <pretext><book><section name="b"/></book><article><section name="c"/></article></pretext>"#;
        expect { "a.number" = 1, "b.number" = 2, "c.number" = 3 }
    }

    case "a tabular's columns are presentation around its cells" {
        doenet r#"<tabular><column width="40%" hAlign="end"/><column/>
                    <row><cell><number name="n">2</number></cell><cell><number name="m">$n+1</number></cell></row>
                  </tabular>"#;
        expect { "n.value" = 2, "m.value" = 3 }
    }

    case "a graph's axis labels load" {
        doenet r#"<graph name="g" xMin="-3"><xLabel>x</xLabel><yLabel><m>y</m></yLabel>
                    <point name="P">(1,2)</point></graph>"#;
        expect { "g.xmin" = -3, "P.x" = 1 }
    }

    case "a table's title, number and name, after a figure" {
        doenet r#"<figure/><table name="t"><title>Data</title></table><table name="u" number="false"/>
                  <p>$t.title $t.tableName $t.tableEnumeration $u.title $u.tableName</p>"#;
        expect {
            "t.title" = "Data", "t.tableName" = "Table 2", "t.tableEnumeration" = "2",
            "u.tableName" = "Table",
        }
    }

    case "a table's number given by a reference counts it while on" {
        doenet r#"<booleanInput name="b"/><table name="t" number="$b"/><table name="u"/>
                  <p>$t.tableName $t.tableEnumeration $u.tableName</p>"#;
        expect { "t.tableName" = "Table", "u.tableName" = "Table 1" }
        request { "b.value" = 1 }
        expect { "t.tableName" = "Table 1", "t.tableEnumeration" = "1", "u.tableName" = "Table 2" }
        request { "b.value" = 0 }
        expect { "t.tableName" = "Table", "u.tableName" = "Table 1" }
    }

    // An extend of a table, even one that writes nothing, is a table of
    // its own in the count, as a copy is (#3001).
    case "an extend of a table takes a number of its own" {
        doenet r#"<table name="t"><title>Data</title><tabular><row><cell>1</cell></row></tabular></table>
                  <table name="u" extend="$t"/><table name="w" copy="$t"/>
                  <text name="a">$t.tableName|$u.tableName|$u.title|$w.tableName</text>"#;
        expect { "a.value" = "Table 1|Table 2|Data|Table 3" }
    }

    // A `<latex>`'s LaTeX read back, that read as math, and its number
    // (#2866).
    case "a latex's value, math and number" {
        doenet r#"<math name="x">y^2</math><latex name="l">\frac{1}{2} $x</latex><latex name="k">3+4</latex>
                  <text name="t">$l.value|$l.latex|$k.number|$k.numCharacters</text><math name="m">$k.math</math>"#;
        expect { "t.value" = "\\frac{1}{2} y^{2}|\\frac{1}{2} y^{2}|7|3", "m.value" = 7 }
        diagnostics []
    }

    // An sbsGroup's layout, that of a row of as many panels as its widest
    // (#2866).
    case "an sbsGroup's layout read back" {
        doenet r#"<sbsGroup name="g" widths="30% 40%" margins="5%" vAligns="top bottom"><sideBySide><p>a</p></sideBySide><sideBySide><p>a</p><p>b</p></sideBySide></sbsGroup>
                  <text name="t">$g.widths[1]|$g.margins[2]|$g.gapWidth|$g.vAligns[2]|$g.absoluteMeasurements|$g.widths[2]</text>"#;
        expect { "t.value" = "30|5|10|bottom|false|40" }
    }
}
