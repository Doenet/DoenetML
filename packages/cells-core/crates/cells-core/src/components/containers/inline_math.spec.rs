//! `<m>`: inline math notation, LaTeX. Its props are `hide`, planned as a
//! display setting is (ADR 0071), and where a graph draws it, its anchor:
//! given by `anchor`, the origin without it, moved by a drag.

use crate::spec;

spec! {
    inline_math;

    case "hide is a flag, and follows a reference" {
        doenet r#"<booleanInput name="h"><label>hide</label></booleanInput>
                  <p><m name="a">x^2</m> <m name="b" hide>y</m> <m name="c" hide="$h">z</m></p>"#;
        expect { "a.hide" = f64::NAN, "b.hide" = 1, "c.hide" = 0 }
        request { "h.value" = 1 }
        expect { "c.hide" = 1 }
    }

    case "in a graph, its anchor is given or the origin, and a drag moves it" {
        doenet r#"<graph><m name="a" anchor="(2,-1)">y</m><m name="b">x</m></graph>"#;
        expect { "a.anchorX" = 2, "a.anchorY" = -1, "b.anchorX" = 0, "b.anchorY" = 0 }
        request { "a.anchorX" = 3, "a.anchorY" = 4 }
        expect { "a.anchorX" = 3, "a.anchorY" = 4 }
    }

    case "an anchor given by a point follows it" {
        doenet r#"<graph><point name="P">(4,5)</point><m name="a" anchor="$P">y</m></graph>"#;
        expect { "a.anchorX" = 4, "a.anchorY" = 5 }
        request { "P.x" = 1, "P.y" = 2 }
        expect { "a.anchorX" = 1, "a.anchorY" = 2 }
    }

    case "outside a graph it has no anchor" {
        doenet r#"<p><m name="a" anchor="(1,2)">y</m></p>"#;
        expect { "a.anchorX" = f64::NAN, "a.anchorY" = f64::NAN }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<p><m simplify>x+x</m></p><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
