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
        diagnostics["doenet-e0004"]
    }

    case "its latex is the LaTeX it draws, and its text that LaTeX's text (#4266)" {
        doenet r#"<math name="b">beta</math><number name="n">3</number>
                  <m name="a">\frac{1}{2} \cdot 50\%</m><m name="c">x^2+y</m><m name="d">$b$n</m>
                  <p>$a.latex $c.latex $c.text $d.latex</p>"#;
        expect {
            "a.latex" = "\\frac{1}{2} \\cdot 50\\%",
            "c.latex" = "x^2+y",
            "c.text" = "x² + y",
            "d.latex" = "\\beta 3",
        }
    }

    case "an input written in it is a blank until filled, then its value (#4266)" {
        doenet r#"<m name="a">x = <mathInput name="mi"/></m><m name="b">y = <textInput name="ti"/></m>
                  <p>$a.latex $a.text $b.latex</p>"#;
        expect {
            "a.latex" = "x = \\underline{\\hspace{2em}}",
            "a.text" = "x = ＿",
            "b.latex" = "y = \\underline{\\hspace{2em}}",
        }
        request { "mi.expr" = "5", "ti.value" = "abc" }
        expect { "a.latex" = "x = 5", "a.text" = "x = 5", "b.latex" = "y = abc" }
    }

    // Only what LaTeX writes is drawn in it: a block isn't, with a
    // warning at it (DIAGNOSTICS-2.1, #4304).
    case "with a block in it, the block is no part of it, with a warning" {
        doenet r#"<m name="a">x <p>y</p></m><text name="t">$a.latex</text>"#;
        expect { "t.value" = "x" }
        diagnostics["doenet-w0107"]
    }
}
