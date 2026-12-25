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

    // A boolean operator's text, the word its value shows as, as a
    // `<boolean>`'s.
    case "a boolean operator's text" {
        doenet r#"<not name="n">false</not><isInteger name="i">2.5</isInteger>
                  <isBetween name="b" limits="1 3">2</isBetween>
                  <answer name="a"><mathInput name="m"/><award><when name="w">$m = 1</when></award></answer>
                  <text name="t">$n.text $i.text $b.text $w.text</text>"#;
        expect { "t.value" = "true false true false" }
    }

    // A list is not one value, nor a number true or false: a type mix, so
    // not true (LISTS-1.7, VALUES-1.4).
    case "of a list or a number, which is not true" {
        doenet r#"<setup><list name="l" type="boolean">true true</list><number name="k">2</number>
                  <repeatForSequence name="r" from="1" to="2" valueName="v"><boolean>true</boolean></repeatForSequence></setup>
                  <not name="a">$l</not><not name="b">$k</not><not name="c">$r</not><not name="d">$l[1]</not>"#;
        diagnostics ["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "a.value" = 1, "b.value" = 1, "c.value" = 1, "d.value" = 0 }
    }
}
