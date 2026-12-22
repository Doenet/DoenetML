//! `<me>` and `<md>`: displayed math notation, one line per `<mrow>` of an
//! `<md>`. Its props are `hide`, planned as a display setting is (ADR
//! 0071), and where a graph draws it, its anchor.

use crate::spec;

spec! {
    display_math;

    case "hide is a flag, and follows a reference" {
        doenet r#"<booleanInput name="h"><label>hide</label></booleanInput>
                  <me name="a">x^2</me><me name="b" hide>y</me>
                  <md name="c" hide="$h"><mrow>a = b</mrow><mrow>b = c</mrow></md>"#;
        expect { "a.hide" = f64::NAN, "b.hide" = 1, "c.hide" = 0 }
        request { "h.value" = 1 }
        expect { "c.hide" = 1 }
    }

    case "in a graph, its anchor is given or the origin" {
        doenet r#"<graph><me name="a" anchor="(1,3)">y</me><md name="b"><mrow>x</mrow></md></graph>"#;
        expect { "a.anchorX" = 1, "a.anchorY" = 3, "b.anchorX" = 0, "b.anchorY" = 0 }
        request { "a.anchorX" = -2, "a.anchorY" = 5 }
        expect { "a.anchorX" = -2, "a.anchorY" = 5 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<me simplify>x+x</me><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
