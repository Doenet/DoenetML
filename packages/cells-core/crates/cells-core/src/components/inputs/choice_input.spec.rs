//! `<choiceInput>`: `selectedIndex` the 1-based position of the chosen
//! `<choice>` as shown, missing for none; a request lands only when it
//! names a choice, and any other chooses none (ADR 0088).

use crate::spec;

spec! {
    choice_input;

    case "none chosen at first; a request naming a choice lands" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        expect {
            "ci.selectedIndex" = crate::program::MISSING, "ci.selectedChoice" = 0,
            "ci.selectedValue" = "",
        }
        request { "ci.selectedIndex" = 2 }
        expect {
            "ci.selectedIndex" = 2, "ci.preliminaryIndex" = 2, "ci.selectedChoice" = 2,
            "ci.selectedValue" = "b",
        }
        request { "ci.selectedIndex" = 3 }
        expect { "ci.selectedIndex" = 3, "ci.selectedValue" = "c" }
        request { "ci.selectedIndex" = 1 }
        expect { "ci.selectedIndex" = 1, "ci.preliminaryIndex" = 1 }
    }

    case "a request naming no choice chooses none" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = 2.5 }
        expect { "ci.selectedIndex" = crate::program::MISSING, "ci.preliminaryIndex" = crate::program::MISSING }
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = 7 }
        expect { "ci.selectedIndex" = crate::program::MISSING, "ci.preliminaryIndex" = crate::program::MISSING }
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = -1 }
        expect { "ci.selectedIndex" = crate::program::MISSING }
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = f64::NAN }
        expect { "ci.selectedIndex" = crate::program::MISSING }
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = 0 }
        expect { "ci.selectedIndex" = crate::program::MISSING, "ci.selectedChoice" = 0 }
    }

    case "an infinite request is dropped" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = f64::INFINITY }
        dropped(1)
        expect { "ci.selectedIndex" = 2 }
    }

    case "an input bound to the index is held to the choices too" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
                  <mathInput name="i" bindValueTo="$ci.selectedIndex"><label>i</label></mathInput>"#;
        request { "i.value" = 3 }
        expect { "ci.selectedIndex" = 3 }
        request { "i.value" = 2.5 }
        expect { "ci.selectedIndex" = crate::program::MISSING, "i.value" = crate::program::MISSING }
    }

    case "selectedIndex chooses at first, when it names a choice" {
        doenet r#"<choiceInput name="ci" selectedIndex="7"><label>c</label><choice>a</choice><choice>b</choice></choiceInput>
                  <choiceInput name="cj" selectedIndex="2"><label>c</label><choice>a</choice><choice>b</choice></choiceInput>"#;
        expect { "ci.selectedIndex" = crate::program::MISSING, "cj.selectedIndex" = 2, "cj.selectedValue" = "b" }
    }

    case "the choices are shown in document order" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>"#;
        expect { "ci.choiceOrder" = [1, 2, 3] }
    }

    case "shuffled, a choice is chosen where it is shown" {
        doenet r#"<choiceInput name="ci" shuffleOrder preserveLastChoice><label>c</label><choice>a</choice><choice>b</choice></choiceInput>"#;
        // With two choices and the last kept last, the order is fixed.
        expect { "ci.choiceOrder" = [1, 2] }
        request { "ci.selectedIndex" = 2 }
        expect { "ci.selectedChoice" = 2, "ci.selectedValue" = "b" }
    }

    case "selectMultiple is refused" {
        doenet r#"<choiceInput name="ci" selectMultiple><label>c</label><choice>a</choice><choice>b</choice></choiceInput>"#;
        diagnostics["cells-unsupported"]
    }
}
