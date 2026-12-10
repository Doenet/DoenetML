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
}
