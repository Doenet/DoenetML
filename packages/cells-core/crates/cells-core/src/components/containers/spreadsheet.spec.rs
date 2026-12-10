//! `<spreadsheet>`: a grid of `<row>`s whose cells it shows, without
//! editing them. Its `height` is presentation.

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

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<spreadsheet minNumRows="4"><row><cell>1</cell></row></spreadsheet><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
