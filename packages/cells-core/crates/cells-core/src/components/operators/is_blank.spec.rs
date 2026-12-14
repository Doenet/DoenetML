//! `<isBlank>`: whether its children are wholly blank (VALUES-2.5).

use crate::spec;

spec! {
    is_blank;

    case "a blank math, a math holding a blank part, and a value" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <isBlank name="a">$mi</isBlank>
                  <isBlank name="b">$mi + 1</isBlank>
                  <isBlank name="c">2</isBlank>
                  <isBlank name="d"/>"#;
        expect { "a.value" = 1, "b.value" = 0, "c.value" = 0, "d.value" = 1 }
        request { "mi.expr" = "x+" }
        expect { "a.value" = 0 }
        request { "mi.expr" = "3" }
        expect { "a.value" = 0 }
    }

    case "an empty text is blank" {
        doenet r#"<textInput name="ti"><label>t</label></textInput>
                  <isBlank name="a">$ti</isBlank>"#;
        expect { "a.value" = 1 }
        request { "ti.value" = "rain" }
        expect { "a.value" = 0 }
    }
}
