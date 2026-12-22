//! `<row>` of a tabular or spreadsheet: its alignment and borders, and
//! whether it is a header, are presentation, as written (ADR 0089), so a
//! reference in one is refused.

use crate::spec;

spec! {
    row;

    case "its layout attributes are presentation" {
        doenet r#"<tabular>
                    <row header hAlign="start" vAlign="bottom" startBorder="minor" bottomBorder="major"><cell>x</cell><cell>2x</cell></row>
                    <row><cell><number name="x">3</number></cell><cell><number name="y">2$x</number></cell></row>
                  </tabular>"#;
        expect { "y.value" = 6 }
    }

    case "a reference in a layout attribute is refused" {
        doenet r#"<boolean name="h">true</boolean><tabular><row header="$h"><cell>B</cell></row></tabular>
                  <number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-banned"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular><row height="2"><cell>B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
