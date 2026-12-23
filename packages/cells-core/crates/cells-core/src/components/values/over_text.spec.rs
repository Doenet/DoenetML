//! A list of texts or booleans written as a whole (#4107): a write of
//! another count changes its count.

use crate::spec;

spec! {
    over_text;

    case "a text list written as a whole takes a text of any count" {
        doenet r#"<list name="tl" type="text"/>
                  <updateValue name="u" target="$tl" newValue="hello, there friend"/>"#;
        expect { "tl.numItems" = 0 }
        act ("u", "updateValue")
        expect { "tl.numItems" = 2 }
    }

    case "a boolean list written as a whole takes three" {
        doenet r#"<list name="bl" type="boolean"/>
                  <updateValue name="u" target="$bl" newValue="true false true"/>"#;
        act ("u", "updateValue")
        expect { "bl.numItems" = 3 }
    }
}
