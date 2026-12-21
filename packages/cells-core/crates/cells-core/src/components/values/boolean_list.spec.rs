//! `<list type="boolean">`: entries from text pieces and references (ADR 0041).

use crate::spec;

spec! {
    boolean_list;

    case "true is 1 whatever its case, and anything else false" {
        doenet r#"<list type="boolean" name="l">true False TRUE no</list>"#;
        expect { "l.booleans" = [1, 0, 1, 0], "l.numComponents" = 4 }
    }

    case "an entry by a cell, and a reference as an entry" {
        doenet r#"<numberInput name="k" value="1"><label>k</label></numberInput>
                  <booleanInput name="b"><label>b</label></booleanInput>
                  <list type="boolean" name="l">true $b</list>
                  <boolean name="e">$l[$k]</boolean>"#;
        // An index from an input can name nothing: a permanent info (#3949).
        diagnostics["doenet-i0054"]
        expect { "e.value" = 1, "l.booleans" = [1, 0] }
        request { "k.value" = 2 }
        expect { "e.value" = 0 }
        request { "b.value" = 1 }
        expect { "e.value" = 1 }
    }
}
