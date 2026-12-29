//! `<choice>`: one option of a `<choiceInput>`, its `text` its content,
//! its `credit` held from 0 to 1, `selected` while its input has it
//! chosen.

use crate::spec;

spec! {
    choice;

    case "its text, its credit held from 0 to 1, selected while chosen" {
        doenet r#"<choiceInput name="ci"><label>c</label>
                    <choice name="a" credit="2">cat</choice>
                    <choice name="b" credit="0.5">dog</choice>
                    <choice name="c" credit="-1">mouse</choice>
                    <choice name="d">bird</choice>
                  </choiceInput>"#;
        expect {
            "a.text" = "cat", "a.credit" = 1, "b.credit" = 0.5, "c.credit" = 0, "d.credit" = 0,
            "a.selected" = 0, "b.selected" = 0,
        }
        request { "ci.selectedIndex" = 2 }
        expect { "a.selected" = 0, "b.selected" = 1 }
        request { "ci.selectedIndex" = 1 }
        expect { "a.selected" = 1, "b.selected" = 0 }
        diagnostics["doenet-e0111", "doenet-e0111"]
    }

    case "its text follows what it shows" {
        doenet r#"<textInput name="ti" prefill="cat"><label>t</label></textInput>
                  <choiceInput name="ci"><label>c</label><choice name="a">$ti</choice><choice>dog</choice></choiceInput>"#;
        expect { "a.text" = "cat" }
        request { "ti.value" = "lion" }
        expect { "a.text" = "lion" }
        request { "ci.selectedIndex" = 1 }
        expect { "ci.selectedValue" = "lion" }
    }

    case "its selected read inside it is no cycle" {
        doenet r#"<choiceInput name="ci"><choice name="c1">cat $c1.selected</choice><choice>dog</choice></choiceInput>"#;
        request { "ci.selectedIndex" = 1 }
        expect { "c1.selected" = 1 }
    }

    case "a boolean in its text shows as true or false" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice name="c1">cat $c1.selected</choice><choice name="c2">dog <boolean>$c2.selected</boolean></choice></choiceInput>"#;
        expect { "c1.text" = "cat false", "c2.text" = "dog false" }
        request { "ci.selectedIndex" = 1 }
        expect { "c1.text" = "cat true", "ci.selectedValue" = "cat true", "c2.text" = "dog false" }
        request { "ci.selectedIndex" = 2 }
        expect { "c1.text" = "cat false", "ci.selectedValue" = "dog true" }
    }

    // A choice's `math`: its one child's value where that is a math or a
    // number, else a blank math, as the current core reads it.
    case "a choice's math" {
        doenet r#"<math name="y">y^2</math>
                  <choiceInput name="ci">
                    <choice name="c1"><math>x+1</math></choice>
                    <choice name="c2"><number>3</number></choice>
                    <choice name="c3">$y</choice>
                    <choice name="c4">x+1</choice>
                    <choice name="c5"><text>hi</text></choice>
                    <choice name="c6"><math>x</math> and more</choice>
                  </choiceInput>
                  <p><math name="m1">$c1.math</math> <math name="m2">$c2.math</math> <math name="m3">$c3.math</math>
                  <math name="m4">$c4.math</math> <math name="m5">$c5.math</math> <math name="m6">$c6.math</math></p>"#;
        expect {
            "m1.expr" = "x + 1",
            "m2.expr" = "3",
            "m3.expr" = "y^2",
            "m4.expr" = "",
            "m5.expr" = "",
            "m6.expr" = ""
        }
        diagnostics []
    }

    // The reference page's example (reference/choice.mdx): a choice an
    // answer's choices are sugar for.
    case "the math of an answer's choice" {
        doenet r#"<answer><label>Pick the correct choice</label>
                    <choice name="c1" credit="1"><math>pi/2</math></choice>
                    <choice><math>pi</math></choice>
                  </answer>
                  <p>First choice, <c>math</c> = <math name="m">$c1.math</math></p>"#;
        expect { "m.expr" = "π/2" }
        diagnostics []
    }

    // A `<conditionalContent>` in it adds the text of the case it shows,
    // and follows it (#3745).
    case "a conditional in its text is the case it shows" {
        doenet r#"<choiceInput name="cj"><choice name="d1">The expression <conditionalContent><case condition="$d1.selected">factors</case><else>stays</else></conditionalContent></choice><choice>other</choice></choiceInput>"#;
        expect { "d1.text" = "The expression stays" }
        request { "cj.selectedIndex" = 1 }
        expect { "d1.text" = "The expression factors" }
    }
}
