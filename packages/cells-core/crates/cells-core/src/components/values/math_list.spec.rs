//! `<list>`: expressions from text pieces, references and element
//! children (ADR 0041). What the entries show is checked in
//! `tests/value_lists.rs`.

use crate::spec;

spec! {
    math_list;

    case "a piece of text per entry" {
        doenet r#"<list name="l">x y+1 3</list>"#;
        expect { "l.numComponents" = 3, "l.numValues" = 3 }
    }

    case "references and element children are entries, a list's spliced" {
        doenet r#"<math name="m">2z</math>
                  <number name="n">5</number>
                  <list name="a">a b</list>
                  <list name="l">$m $n <math>q</math> $a</list>"#;
        expect { "l.numComponents" = 5 }
    }

    case "maxNumber keeps the first entries" {
        doenet r#"<list name="l" maxNumber="2">x y z</list>"#;
        expect { "l.numComponents" = 2 }
    }
}
