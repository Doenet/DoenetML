//! `<list type="boolean">`: entries from text pieces and references (ADR 0041).

use crate::spec;

spec! {
    boolean_list;

    // A word that is neither is an error at the list (VALUES-1.4, #5734).
    case "true is 1 whatever its case, and anything else false" {
        doenet r#"<list type="boolean" name="l">true False TRUE no</list>"#;
        diagnostics["doenet-w0203"]
        expect { "l.booleans" = [1, 0, 1, 0], "l.numComponents" = 4 }
    }

    case "a value of another type is false, with a warning, as in a <boolean> (VALUES-1.3)" {
        doenet r#"<setup><point name="P">(1,2)</point></setup><list type="boolean" name="l">$P true</list>"#;
        diagnostics["doenet-w0203"]
        expect { "l.booleans" = [0, 1] }
    }

    // An entry written as math text with references is a condition, as
    // in a <boolean> (`!$p.open`, the venn benchmark's).
    case "an entry written as a condition is its value" {
        doenet r#"<booleanInput name="o"/><booleanInput name="q" prefill="true"/>
                  <list type="boolean" name="b">!$o.value !$q</list>"#;
        expect { "b.boolean1" = 1, "b.boolean2" = 0 }
        request { "o.value" = 1 }
        expect { "b.boolean1" = 0 }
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
