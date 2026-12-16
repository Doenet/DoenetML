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

    case "a reference in a layout attribute is refused" {
        doenet r#"<text name="a">end</text><tabular hAlign="$a"><row><cell>B</cell></row></tabular>
                  <number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-banned"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular caption="x"><row><cell>B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
