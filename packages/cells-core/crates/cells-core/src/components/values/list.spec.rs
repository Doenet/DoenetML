//! `<list>`: settled at load as the typed list of its entry type (D46
//! part 1); what each typed list does is in its own spec, and the
//! diagnostics in `tests/list.rs`.

use crate::spec;

spec! {
    list;

    case "text alone is a list of maths, split at its commas" {
        doenet r#"<list name="l">x + 1, y, 3</list><number name="n">$l[3]</number>"#;
        expect { "l.numItems" = 3, "n.value" = 3 }
    }

    case "a literal type names the entry type" {
        doenet r#"<list name="l" type="number">1 2 3</list><number name="s">$l[1] + $l[3]</number>"#;
        expect { "l.numItems" = 3, "s.value" = 4 }
    }

    case "points written in it make a list of points" {
        doenet r#"<point name="P">(1,2)</point><list name="l">$P <point>(3,4)</point></list>"#;
        expect { "l.numItems" = 2, "l.x2" = 3 }
    }

    // ADR 0041 decision 5: a string made in the tick (ADR 0053).
    case "its text is its entries joined" {
        doenet r#"<list type="text" name="tl">apple banana</list>
                  <list type="number" name="nl">1 2.5 3</list>
                  <p>Text: $tl.text</p>
                  <p>$nl.text</p>"#;
        expect { "tl.text" = "apple, banana", "nl.text" = "1, 2.5, 3" }
    }
}
