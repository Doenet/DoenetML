//! `<cell>` of a row: its alignment, borders and span are presentation, as
//! written (ADR 0089), so a reference in one is refused; what it holds
//! computes and inverts as anywhere else.

use crate::spec;

spec! {
    cell;

    case "its layout attributes are presentation" {
        doenet r#"<tabular>
                    <row><cell halign="center" bottomBorder="minor" endBorder="major" colSpan="2"><number name="a">1</number></cell></row>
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
        doenet r#"<text name="a">end</text><tabular><row><cell name="s" halign="$a">B</cell></row></tabular>
                  <number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-banned"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular><row><cell rowSpan="2">B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
