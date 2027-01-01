//! `<convertSetToList>` (`mathoperators.test.ts`): a set's distinct
//! entries as a list.

use crate::spec;

spec! {
    convert_set_to_list;

    case "a set's distinct entries, anything else as it is" {
        doenet r#"<convertSetToList name="s">{1, 2, 3, 2, 1}</convertSetToList>
                  <convertSetToList name="t">(1, 2, 3, 2, 1)</convertSetToList>
                  <convertSetToList name="x">{x, y, x}</convertSetToList>"#;
        expect { "s.expr" = "1, 2, 3", "t.expr" = "(1, 2, 3, 2, 1)", "x.expr" = "x, y", "s.unordered" = 1 }
    }

    // A list is a column, as the current core's: a matrix input alone
    // holds one as a single entry.
    case "its matrix is a column" {
        doenet r#"<convertSetToList name="s">{a, b, a}</convertSetToList>
                  <convertSetToList name="e">{}</convertSetToList>
                  <math name="m">$s.matrix</math><number name="r">$s.numRows</number><number name="k">$s.numColumns</number>
                  <math name="b">$s.matrix[2][1]</math><number name="n">$e.numRows</number>"#;
        expect { "m.expr" = "[[a], [b]]", "r.value" = 2, "k.value" = 1, "b.expr" = "b", "n.value" = 0 }
    }

    case "a set that follows a value" {
        doenet r#"<mathInput name="mi" prefill="{a, b, a}"/>
                  <convertSetToList name="s">$mi</convertSetToList>"#;
        expect { "s.expr" = "a, b" }
        request { "mi.expr" = "{c, c}" }
        expect { "s.expr" = "c" }
    }

    // Read as a `<math>`'s text, as the current core's (#2866): by its
    // `format`, `splitSymbols`, `functionSymbols` and
    // `parseScientificNotation`.
    case "its text is read as a math's" {
        doenet r#"<convertSetToList name="l" format="latex">\{1,2\}</convertSetToList>
                  <convertSetToList name="s" splitSymbols="false">{ab, c}</convertSetToList>
                  <convertSetToList name="f" functionSymbols="h">{h(x), c}</convertSetToList>
                  <convertSetToList name="e" parseScientificNotation>{1E2, c}</convertSetToList>"#;
        expect { "l.expr" = "1, 2", "s.expr" = "ab, c", "f.expr" = "h(x), c", "e.expr" = "100, c" }
    }

    // `simplify`, `expand` and the shapes are done to the list, after the
    // set's distinct entries are taken, as the current core's (#2866).
    case "simplify, expand and the shapes are done after" {
        doenet r#"<convertSetToList name="s" simplify>{x+x, 2x}</convertSetToList>
                  <convertSetToList name="e" expand>{(x+1)^2, x^2+2x+1}</convertSetToList>
                  <convertSetToList name="n" simplify="numbers">{1+1+x, c}</convertSetToList>"#;
        expect { "s.expr" = "2 x, 2 x", "e.expr" = "x^2 + 2 x + 1, x^2 + 2 x + 1", "n.expr" = "x + 2, c" }
    }

    // It compares as a `<list unordered>` does (#4722).
    case "it compares in any order, as an award too" {
        doenet r#"<convertSetToList name="c">{1,2,3}</convertSetToList>
                  <convertSetToList name="d" extend="$c"/>
                  <boolean name="t">$d = <list>3 2 1</list></boolean>
                  <boolean name="f">$c = <list>3 2</list></boolean>
                  <answer name="a"><mathInput list prefill="3,2,1"/><award>$c</award></answer>
                  <answer name="o"><mathInput list prefill="3,2,1"/><award unorderedCompare="false">$c</award></answer>"#;
        act("a", "submitAnswer")
        act("o", "submitAnswer")
        expect { "t.value" = 1, "f.value" = 0, "a.creditAchieved" = 1, "o.creditAchieved" = 0 }
    }

    // A full simplify of its value assumes what `assumptions` says, as a
    // `<math>`'s (ADR 0102), as the current core's; with no full simplify
    // they change nothing, and they read back as written.
    case "it simplifies under its assumptions" {
        doenet r#"<convertSetToList name="a" simplify="full" assumptions="x>0">{sqrt(x^2), 2}</convertSetToList>
                  <convertSetToList name="b" simplify="full">{sqrt(x^2), 2}</convertSetToList>
                  <convertSetToList name="c" assumptions="x>0">{sqrt(x^2), 2}</convertSetToList>
                  <math name="r">$a.assumptions</math>"#;
        diagnostics []
        expect { "a.expr" = "x, 2", "b.expr" = "sqrt(x^2), 2", "c.expr" = "sqrt(x^2), 2", "r.expr" = "x > 0" }
    }
}
