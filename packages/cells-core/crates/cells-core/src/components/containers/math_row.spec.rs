//! `<mrow>`: one line of an `<md>` or an `<mdn>`, LaTeX as an `<m>` is.
//! A case checks that a value it holds computes as anywhere else; the rest
//! how it is numbered (ADR 0044, amended).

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
            "a.numbered" = 1, "a.equationTag" = "1", "b.numbered" = 0, "b.equationTag" = crate::program::MISSING,
            "c.equationTag" = "2", "d.numbered" = 0, "d.equationNumber" = f64::NAN, "e.equationTag" = "3",
        }
    }

    // ATTRIBUTES-1.2, 1.3: a value may decide it, and what follows it
    // counts on or not. While it is not numbered it has no tag (VALUES-2.3).
    case "a number a value gives is followed, by its tag and by the equations after it" {
        doenet r#"<booleanInput name="b" prefill="true"><label>b</label></booleanInput>
                  <mdn name="d"><mrow name="r" number="$b">x</mrow><mrow name="s" number="not $b">y</mrow><mrow name="t">z</mrow></mdn>
                  <men name="e">w</men><p>$d.latex</p>"#;
        expect {
            "r.equationTag" = "1", "s.equationTag" = crate::program::MISSING, "t.equationTag" = "2", "e.equationTag" = "3",
            "d.latex" = "\\tag{1}x\\\\\\notag y\\\\\\tag{2}z",
        }
        request { "b.value" = 0 }
        expect {
            "r.equationTag" = crate::program::MISSING, "s.equationTag" = "1", "t.equationTag" = "2", "e.equationTag" = "3",
            "d.latex" = "\\notag x\\\\\\tag{1}y\\\\\\tag{2}z",
        }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<md><mrow simplify>x</mrow></md><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-e0004"]
    }
}
