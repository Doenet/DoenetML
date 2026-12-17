//! `<cell>` of a row: its alignment, borders and span are presentation, as
//! written (ADR 0089), so a reference in one is refused; what it holds
//! computes and inverts as anywhere else. Its content reads as text, math
//! and a number, its `prefill` when it holds nothing, and `inHeader` says
//! whether its row is a header.

use crate::spec;

spec! {
    cell;

    case "its layout attributes are presentation" {
        doenet r#"<tabular>
                    <row><cell hAlign="center" bottomBorder="minor" endBorder="major" colSpan="2"><number name="a">1</number></cell></row>
                    <row><cell><number name="b">$a+1</number></cell><cell><number name="c">$b+1</number></cell></row>
                  </tabular>"#;
        expect { "a.value" = 1, "b.value" = 2, "c.value" = 3 }
    }

    case "an input in a cell" {
        doenet r#"<tabular><row>
                    <cell><mathInput name="m" prefill="x"><label>m</label></mathInput></cell>
                    <cell><math name="d">2$m</math></cell>
                  </row></tabular>"#;
        expect { "d.expr" = "2 x" }
        request { "m.expr" = "y" }
        expect { "d.expr" = "2 y" }
    }

    case "a reference in a layout attribute is refused" {
        doenet r#"<text name="a">end</text><tabular><row><cell name="s" hAlign="$a">B</cell></row></tabular>
                  <number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-banned"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular><row><cell rowSpan="2">B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }

    case "its content as text, and whether its row is a header" {
        doenet r#"<tabular>
                    <row header><cell name="c1">A</cell></row>
                    <row><cell name="c3">B</cell></row>
                  </tabular>
                  <text name="t">$c1.text</text>
                  <boolean name="h1">$c1.inHeader</boolean>
                  <boolean name="h3">$c3.inHeader</boolean>"#;
        expect { "t.value" = "A", "h1.value" = 1, "h3.value" = 0 }
    }

    case "its one element child's value as math and as a number" {
        doenet r#"<tabular><row><cell name="c1"><math>pi/4</math></cell></row></tabular>
                  <number name="n">$c1.number</number>"#;
        expect { "n.value" = std::f64::consts::FRAC_PI_4 }
    }

    case "its text read as math" {
        doenet r#"<tabular><row><cell name="c1">3/4</cell></row></tabular>
                  <number name="n">$c1.number</number>"#;
        expect { "n.value" = 0.75 }
    }

    case "an empty cell reads its prefill" {
        doenet r#"<spreadsheet><row><cell name="c1" prefill="7"/></row></spreadsheet>
                  <text name="t">$c1.text</text><number name="n">$c1.number</number>"#;
        expect { "t.value" = "7", "n.value" = 7 }
    }
}
