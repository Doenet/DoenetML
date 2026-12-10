//! `<p>`: a paragraph, whose one prop is `hide`, planned as a display
//! setting is (ADR 0071).

use crate::spec;

spec! {
    p;

    case "hide is a flag, not given unless written" {
        doenet r#"<p name="a">shown</p><p name="b" hide>hidden</p><p name="c" hide="false">shown</p>"#;
        expect { "a.hide" = f64::NAN, "b.hide" = 1, "c.hide" = 0 }
    }

    case "hide given by a reference follows it" {
        doenet r#"<booleanInput name="h"><label>hide</label></booleanInput>
                  <p name="p" hide="$h">Now you see me.</p>"#;
        expect { "p.hide" = 0 }
        request { "h.value" = 1 }
        expect { "p.hide" = 1 }
        request { "h.value" = 0 }
        expect { "p.hide" = 0 }
    }

    case "a value in a paragraph follows its source" {
        doenet r#"<p><numberInput name="k" value="2"><label>k</label></numberInput></p>
                  <p name="p">Twice k is <number name="d">2$k</number>.</p>"#;
        expect { "d.value" = 4 }
        request { "k.value" = 5 }
        expect { "d.value" = 10 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<p name="p" disabled><number name="b">2</number></p><number name="c">3</number>"#;
        expect { "c.value" = 3, "b.value" = 2 }
        diagnostics["cells-unsupported-attribute"]
    }
}
