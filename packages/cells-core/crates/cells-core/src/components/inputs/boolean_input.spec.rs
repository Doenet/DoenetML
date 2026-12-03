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
}
