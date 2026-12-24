//! `<list>`: expressions from text pieces, references and element
//! children (ADR 0041), each entry the expression it holds.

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

    case "each entry holds its expression, a list's spliced" {
        doenet r#"<math name="m">2z</math>
                  <number name="n">5</number>
                  <list name="a">a b</list>
                  <list name="l">x y+1 $m $n <math>q</math> $a</list>
                  <math name="e">$l[5]</math><math name="f">$a[2]</math>"#;
        expect {
            "l.numComponents" = 7, "l.math1" = "x", "l.math2" = "y + 1", "l.math3" = "2 z",
            "l.math5" = "q", "l.math7" = "b", "e.expr" = "q", "f.expr" = "b",
        }
    }

    case "an entry is math inside math" {
        doenet r#"<list name="l">x y</list>
                  <math name="m">$l[1] + $l[2]</math>"#;
        expect { "m.expr" = "x + y" }
    }

    // LISTS-1.7: a math is one value; one in brackets (a tuple) is one entry,
    // and so is a reference to a math.
    case "a tuple, written or referenced, is one entry" {
        doenet r#"<math name="m">(x, y)</math>
                  <list name="l"><math>(1,2)</math> $m</list>"#;
        expect { "l.numComponents" = 2, "l.math1" = "(1, 2)", "l.math2" = "(x, y)" }
    }

    // ADR 0041, decisions 2 and 3: a projection inside its handle, as of a
    // math.
    case "an entry inside the value an entry holds" {
        doenet r#"<list name="l">(1,2) 5 (3,4,7) x</list>
                  <number name="a">$l[1][1]</number>
                  <number name="b">$l[3][2]</number>
                  <number name="c">$l[2][1]</number>"#;
        // One number has no entries (NAMES-1.3, #3816).
        diagnostics["cells-no-entry"]
        expect { "a.value" = 1, "b.value" = 4 }
    }

    // LISTS-1.7: `mergeMathLists` is gone.
    case "mergeMathLists is an error, and the list is made without it" {
        doenet r#"<list mergeMathLists="true">a</list>"#;
        diagnostics["cells-unsupported-attribute"]
    }
}
