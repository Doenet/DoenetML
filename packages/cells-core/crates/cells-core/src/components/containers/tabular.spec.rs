//! `<tabular>`: a table of `<row>`s, after its `<column>`s. Its size,
//! alignment and borders are presentation, as written (ADR 0089), so a
//! reference in one is refused; what its cells hold computes as anywhere
//! else.

use crate::spec;

spec! {
    tabular;

    case "its layout attributes are presentation" {
        doenet r#"<tabular width="80%" height="200" hAlign="end" vAlign="top" topBorder="minor" startBorder="major" bottomBorder="medium" endBorder="minor">
                    <row><cell><numberInput name="k" value="2"><label>k</label></numberInput></cell><cell><number name="d">$k^2</number></cell></row>
                  </tabular>"#;
        expect { "d.value" = 4 }
        request { "k.value" = 3 }
        expect { "d.value" = 9 }
    }

    // ATTRIBUTES-1.2, #4032: one that is no word it takes is read as not
    // written.
    case "a reference in its alignment is read, and followed" {
        doenet r#"<textInput name="a" prefill="end"><label>a</label></textInput><tabular name="s" hAlign="$a"><row><cell name="c">B</cell></row></tabular><p>$s.hAlign $c.hAlign</p>"#;
        // A cell in it falls back on it (`tabular.cell-halign`).
        expect { "s.hAlign" = "end", "c.hAlign" = "end" }
        request { "a.value" = " Center " }
        expect { "s.hAlign" = "center", "c.hAlign" = "center" }
        request { "a.value" = "left" }
        expect { "s.hAlign" = "start", "c.hAlign" = "start" }
        diagnostics["cells-setting-default"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular caption="x"><row><cell>B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-e0004"]
    }

    case "its settings are properties: a cell's from itself, its row, its column, then the tabular" {
        doenet r#"<tabular name="t" hAlign="justify">
                    <column hAlign="center"/>
                    <row><cell name="c1">A</cell><cell name="c4">D</cell></row>
                    <row name="r2" hAlign="End"><cell name="c2">B</cell><cell name="c3" hAlign="start">C</cell></row>
                  </tabular>
                  <p>$t.hAlign $t.vAlign $t.topBorder</p>"#;
        expect {
            "c1.hAlign" = "center", "c2.hAlign" = "end", "c3.hAlign" = "start",
            "c4.hAlign" = "justify", "r2.hAlign" = "end", "t.hAlign" = "justify",
            "t.vAlign" = "middle", "t.topBorder" = "none",
        }
    }

    case "a cell takes the column it starts in, and its end border from the last it covers" {
        doenet r#"<tabular endBorder="medium">
                    <column hAlign="center" endBorder="minor"/>
                    <column colNum="B" hAlign="end" endBorder="major"/>
                    <column/>
                    <row><cell name="wide" colSpan="2.2">A</cell><cell name="tail">B</cell></row>
                  </tabular>
                  <p>$wide.hAlign $wide.endBorder $wide.colSpan</p>"#;
        expect {
            "wide.hAlign" = "center", "wide.endBorder" = "major", "wide.colSpan" = 2,
            "tail.hAlign" = "start", "tail.endBorder" = "medium",
        }
    }

    case "numColumns is the widest row or the furthest column" {
        doenet r#"<tabular name="t"><row><cell>a</cell></row><row><cell>b</cell><cell colSpan="2">c</cell></row></tabular>
                  <tabular name="u"><column/><column colNum="5"/><row><cell>a</cell></row></tabular>
                  <tabular name="v"/><p>$v.numColumns</p>"#;
        expect { "t.numColumns" = 3, "u.numColumns" = 5, "v.numColumns" = 0 }
    }

    case "numColumns follows a row a conditional content adds" {
        doenet r#"<booleanInput name="b"/>
                  <tabular name="t">
                    <row><cell>a</cell></row>
                    <conditionalContent condition="$b"><row><cell>b</cell><cell>c</cell></row></conditionalContent>
                  </tabular><p>$t.numColumns</p>"#;
        expect { "t.numColumns" = 1 }
        request { "b.value" = 1 }
        expect { "t.numColumns" = 2 }
    }

    case "numColumns counts the rows and cells a repeat makes" {
        doenet r#"<tabular name="t">
                    <repeat for="1 2" valueName="v"><row><repeat for="5 6 7" valueName="w"><cell>$w</cell></repeat></row></repeat>
                  </tabular><p>$t.numColumns</p>"#;
        expect { "t.numColumns" = 3 }
    }

    case "a setting it does not take is an error at it, read as not written" {
        doenet r#"<tabular name="t" vAlign="top"><row name="r" vAlign="sideways" bottomBorder="dotted"><cell name="c">A</cell></row></tabular>
                  <p>$r.vAlign $c.bottomBorder</p>"#;
        expect { "r.vAlign" = "top", "c.bottomBorder" = "none" }
        diagnostics["cells-bad-keyword", "cells-bad-keyword"]
    }

    case "a colNum below 1 is an error at it, the column landing one past the one before it" {
        doenet r#"<tabular name="t">
                    <column/><column colNum="0" hAlign="end"/><column colNum="-2" hAlign="center"/>
                    <row><cell name="a">A</cell><cell name="b">B</cell><cell name="c">C</cell></row>
                  </tabular><p>$a.hAlign $b.hAlign $c.hAlign $t.numColumns</p>"#;
        expect { "a.hAlign" = "start", "b.hAlign" = "end", "c.hAlign" = "center", "t.numColumns" = 3 }
        diagnostics["cells-bad-attribute-value", "cells-bad-attribute-value"]
    }

    // Its height as the current core writes a size, blank when not
    // written; its width, 100% unless written.
    case "a tabular's height and width read back as written" {
        doenet r#"<tabular name="a" height="50%" width="80%"><row><cell>x</cell></row></tabular>
                  <tabular name="b"><row><cell>y</cell></row></tabular>
                  <text name="t">$a.height|$a.width|$b.height|$b.width</text>"#;
        expect { "t.value" = "50%|80%||100%" }
    }

    // A column's place, alignment and borders, and a cell block's place,
    // read back as written; a word not of the setting's, blank.
    case "a column's and a cell block's attributes read back as written" {
        doenet r#"<tabular><column name="c" colNum="2" hAlign="Center" topBorder="major" endBorder="wide"/><column name="d"/>
                    <row><cell>a</cell></row></tabular>
                  <spreadsheet><cellBlock name="b" rowNum="2" colNum="C"><cell>x</cell></cellBlock></spreadsheet>
                  <text name="x">[$c.colNum $c.hAlign $c.topBorder $c.endBorder] [$d.colNum $d.hAlign] [$b.rowNum $b.colNum]</text>"#;
        expect { "x.value" = "[2 center major ] [ ] [2 C]" }
        diagnostics []
    }
}
