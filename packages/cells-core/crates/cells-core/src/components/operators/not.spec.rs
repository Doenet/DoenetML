//! `<not>`: the negation of its content read as a `<boolean>`'s.

use crate::spec;

spec! {
    not;

    case "of literals" {
        doenet r#"<not name="t">true</not><not name="f">false</not><not name="b"/>"#;
        expect { "t.value" = 0, "f.value" = 1, "b.value" = 1 }
    }

    // #3208: `not $b` runs backward, its operand set to the negation.
    case "of a boolean input, which a request on it writes, negated" {
        doenet r#"<booleanInput name="bi"><label>b</label></booleanInput>
                  <not name="n">$bi</not>
                  <booleanInput name="bn" bindValueTo="$n"><label>n</label></booleanInput>"#;
        expect { "n.value" = 1 }
        request { "bi.value" = 1 }
        expect { "n.value" = 0 }
        request { "bn.value" = 1 }
        expect { "n.value" = 1, "bi.value" = 0 }
    }

    case "of a condition" {
        doenet r#"<mathInput name="mi" prefill="0"><label>m</label></mathInput>
                  <not name="n">$mi > 1</not>"#;
        expect { "n.value" = 1 }
        request { "mi.value" = 3 }
        expect { "n.value" = 0 }
    }
}
