//! `<booleanInput>`: a checkbox, checked at first when `prefill` is true,
//! or bound by `bindValueTo` to the boolean it names.

use crate::spec;

spec! {
    boolean_input;

    case "unchecked at first, checked by a student" {
        doenet r#"<booleanInput name="bi"><label>b</label></booleanInput>"#;
        expect { "bi.value" = 0 }
        request { "bi.value" = 1 }
        expect { "bi.value" = 1 }
    }

    case "prefill checks it at first; a bound input ignores it" {
        doenet r#"<booleanInput name="on" prefill="true"><label>on</label></booleanInput>
                  <booleanInput name="off" prefill="false"><label>off</label></booleanInput>
                  <boolean name="b"/>
                  <booleanInput name="bound" prefill="true" bindValueTo="$b"><label>b</label></booleanInput>"#;
        expect { "on.value" = 1, "off.value" = 0, "bound.value" = 0 }
        request { "on.value" = 0 }
        expect { "on.value" = 0 }
    }

    case "bindValueTo writes the boolean it names" {
        doenet r#"<boolean name="b">true</boolean>
                  <booleanInput name="bi" bindValueTo="$b"><label>b</label></booleanInput>"#;
        expect { "bi.value" = 1 }
        request { "bi.value" = 0 }
        expect { "b.value" = 0, "bi.value" = 0 }
    }

    // INTERACTION-1.1, #3634: as a `<boolean>` holding it reads it.
    case "a value written in place is what it is bound to" {
        doenet r#"<numberInput name="n" value="3"/><boolean name="k">false</boolean>
                  <booleanInput name="bi" bindValueTo="$k"> TRUE </booleanInput><booleanInput name="x" extend="$bi"/>
                  <booleanInput name="c">$n > 2</booleanInput>"#;
        diagnostics["cells-request-lands-nowhere"]
        expect { "bi.value" = 1, "x.value" = 1, "c.value" = 1 }
        request { "x.value" = 0 }
        expect { "bi.value" = 0, "k.value" = 0 }
        request { "c.value" = 0 } dropped(1)
        expect { "c.value" = 1 }
        request { "n.value" = 1 }
        expect { "c.value" = 0 }
    }

    // As the current core reads them.
    case "a reference child binds it, and wins over bindValueTo and prefill" {
        doenet r#"<boolean name="b1">true</boolean><boolean name="ignored">false</boolean>
                  <booleanInput name="bi" prefill="false">$b1</booleanInput>
                  <booleanInput name="bj" bindValueTo="$ignored">$b1<label>j</label></booleanInput>"#;
        expect { "bi.value" = 1, "bj.value" = 1 }
        request { "bj.value" = 0 }
        expect { "b1.value" = 0, "bi.value" = 0, "ignored.value" = 0 }
        request { "bi.value" = 1 }
        expect { "b1.value" = 1, "bj.value" = 1 }
    }

    case "an element child binds nothing" {
        doenet r#"<booleanInput name="bd" prefill="true"><description>about</description></booleanInput>"#;
        expect { "bd.value" = 1 }
    }

    // ADR 0094: 0 until the bridge writes 1 with a student's write; a
    // bound input has its own.
    case "valueChanged is the input's own" {
        doenet r#"<booleanInput name="a"/><booleanInput name="b" bindValueTo="$a"/>
                  <boolean extend="$a.valueChanged" name="ac"/>
                  <boolean extend="$b.valueChanged" name="bc"/>"#;
        expect { "ac.value" = 0, "bc.value" = 0 }
        request { "a.value" = 1, "a.valueChanged" = 1 }
        expect { "ac.value" = 1, "bc.value" = 0 }
    }

    // `text` is the word its value shows, as a `<boolean>`'s; made where
    // a reference reads it (ADR 0127).
    case "its text is true or false" {
        doenet r#"<booleanInput name="bi"/><text name="t">$bi.text</text>"#;
        expect { "t.value" = "false" }
        request { "bi.value" = 1 }
        expect { "t.value" = "true" }
    }

    // Written bare, its prefill is true, as a flag is.
    case "a bare prefill is true" {
        doenet r#"<booleanInput name="a" prefill/><booleanInput name="b"/>"#;
        expect { "a.value" = 1, "b.value" = 0 }
    }

    // A condition is followed as one reference is (INTERACTION-1.2, #3649).
    case "a prefill written as a condition is followed until an entry" {
        doenet r#"<booleanInput name="a"/><booleanInput name="b" prefill="not $a"/>
                  <mathInput name="m" prefill="2"/><booleanInput name="d" prefill="$m > 1"/>"#;
        expect { "b.value" = 1, "d.value" = 1 }
        request { "a.value" = 1 }
        expect { "b.value" = 0 }
        request { "b.value" = 1 }
        expect { "a.value" = 1, "b.value" = 1 }
        request { "a.value" = 0 }
        request { "a.value" = 1 }
        expect { "b.value" = 1 }
    }

    // Holding what is not true or false, it is unchecked, with an error,
    // and a check changes nothing (VALUES-1.4, #3614); its `bindValueTo` one,
    // it is bound to nothing and keeps a check (INTERACTION-1.1, #3311).
    case "bound to a number, a text or a math is a type mix" {
        doenet r#"<number name="n">1</number><text name="t">true</text><math name="m">x</math>
                  <booleanInput name="a">$n</booleanInput><booleanInput name="b" bindValueTo="$t"/>
                  <booleanInput name="c">$m</booleanInput>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "a.value" = 0, "b.value" = 0, "c.value" = 0 }
        request { "a.value" = 1 }
        dropped(1)
        expect { "a.value" = 0, "n.value" = 1 }
        request { "b.value" = 1 }
        expect { "b.value" = 1, "t.value" = "true" }
    }

    // A toggle button an extend or a copy takes from its source ignores
    // the `labelPosition` written on it: a warning there (#5048).
    case "labelPosition on an extend or a copy of a toggle button is a warning" {
        doenet r#"<booleanInput name="b" asToggleButton><label>On</label></booleanInput>
                  <booleanInput name="e" extend="$b" labelPosition="start"/><booleanInput name="c" copy="$b" labelPosition="start"/>"#;
        diagnostics["doenet-w0217", "doenet-w0217"]
    }
}
