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

    case "a blank written on purpose is blank, with no warning" {
        doenet r#"<isBlank name="a">＿</isBlank><isBlank name="b">( )</isBlank>"#;
        expect { "a.value" = 1, "b.value" = 1 }
    }

    case "an empty text is blank" {
        doenet r#"<textInput name="ti"><label>t</label></textInput>
                  <isBlank name="a">$ti</isBlank>"#;
        expect { "a.value" = 1 }
        request { "ti.value" = "rain" }
        expect { "a.value" = 0 }
    }

    case "true or false is not blank, with no warning" {
        doenet r#"<boolean name="b">true</boolean><booleanInput name="bi"><label>b</label></booleanInput><boolean name="be"/>
                  <isBlank name="a">$b</isBlank><isBlank name="c">$bi</isBlank><isBlank name="d">$be</isBlank>
                  <isBlank name="e"><boolean/></isBlank><isBlank name="f">$bi.value</isBlank><isBlank name="g">$a</isBlank>"#;
        diagnostics[]
        expect { "a.value" = 0, "c.value" = 0, "d.value" = 0, "e.value" = 0, "f.value" = 0, "g.value" = 0 }
        request { "bi.value" = 1 }
        expect { "a.value" = 0, "c.value" = 0 }
    }
}
