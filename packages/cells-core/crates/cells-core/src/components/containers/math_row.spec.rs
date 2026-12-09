//! `<mrow>`: one line of an `<md>` or an `<mdn>`, LaTeX as an `<m>` is.
//! A case checks that a value it holds computes as anywhere else; the rest
//! how it is numbered (ADR 0044, amended), and what it refuses.

use crate::spec;

spec! {
    math_row;

    case "a value in a row follows its source" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <md><mrow>k = <number name="n">$k</number></mrow><mrow>2k = <number name="d">2$k</number></mrow></md>"#;
        expect { "n.value" = 2, "d.value" = 4 }
        request { "k.value" = 3 }
        expect { "n.value" = 3, "d.value" = 6 }
    }

    case "its own number decides whether it is numbered" {
        doenet r#"<md><mrow name="a" number>x</mrow><mrow name="b">y</mrow><mrow name="c" number="true">z</mrow></md>
                  <mdn><mrow name="d" number="false">x</mrow><mrow name="e">y</mrow></mdn>"#;
        expect {
            "a.numbered" = 1, "a.equationTag" = "1", "b.numbered" = 0, "b.equationTag" = "",
            "c.equationTag" = "2", "d.numbered" = 0, "d.equationNumber" = f64::NAN, "e.equationTag" = "3",
        }
    }

    case "refused: a number that is no literal" {
        doenet r#"<boolean name="b">true</boolean><mdn><mrow number="$b">x</mrow></mdn><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<md><mrow simplify>x</mrow></md><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
