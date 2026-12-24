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
        doenet r#"<text name="a">end</text><tabular><row hAlign="$a"><cell>B</cell></row></tabular>
                  <number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-banned"]
    }

    // But its `header` follows a reference, which its cells' inHeader
    // reads (CORE-REQUESTS row 135).
    case "a row's header follows a reference" {
        doenet r#"<booleanInput name="h"/><tabular><row header="$h"><cell name="c">B</cell></row></tabular>"#;
        expect { "c.inHeader" = 0 }
        request { "h.value" = 1 }
        expect { "c.inHeader" = 1 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular><row height="2"><cell>B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
