//! `<numberInput>`: a number a student types, starting at its `value`.

use crate::spec;

spec! {
    number_input;

    case "without a value it starts empty" {
        doenet r#"<numberInput name="ni"><label>n</label></numberInput>"#;
        expect { "ni.value" = f64::NAN }
        request { "ni.value" = 4 }
        expect { "ni.value" = 4 }
    }

    case "starts at its value, which typing replaces" {
        doenet r#"<numberInput name="ni" value="2"><label>n</label></numberInput>
                  <number name="d">2$ni</number>"#;
        expect { "ni.value" = 2, "d.value" = 4 }
        request { "ni.value" = 7.5 }
        expect { "ni.value" = 7.5, "d.value" = 15 }
    }
}
