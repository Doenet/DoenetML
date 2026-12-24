//! `<me>` and `<md>`: displayed math notation, one line per `<mrow>` of an
//! `<md>`. Its props are `hide`, planned as a display setting is (ADR
//! 0071), and where a graph draws it, its anchor.

use crate::spec;

spec! {
    display_math;

    // A numbered equation's and a row's LaTeX read as math, as an `<m>`'s.
    case "a numbered equation's and a row's math" {
        doenet r#"<men name="e">y=3</men><md><mrow name="r">a+b</mrow><mrow name="r2">\frac{1}{2}</mrow></md>
                  <text name="o">[$e.math][$r.math][$r2.math]</text><math name="m">$r.math + 1</math><text name="t">$m</text>"#;
        expect { "o.value" = "[y = 3][a + b][1/2]", "t.value" = "a + b + 1" }
    }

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

    case "its latex is its rows', each tagged, and its text theirs with their numbers (#4266)" {
        doenet r#"<me name="e">x^2 + \frac{1}{2}</me>
                  <md name="d"><mrow name="r">x &= 1</mrow><mrow number>y &= 2</mrow></md>
                  <p>$e.latex $e.text $d.latex $d.text $r.latex</p>"#;
        expect {
            "e.latex" = "x^2 + \\frac{1}{2}",
            "e.text" = "x² + 1/2",
            "d.latex" = "\\notag x &= 1\\\\\\tag{1}y &= 2",
            "d.text" = "x = 1\\\\\ny = 2 (1)",
            "r.latex" = "x &= 1",
        }
    }
}
