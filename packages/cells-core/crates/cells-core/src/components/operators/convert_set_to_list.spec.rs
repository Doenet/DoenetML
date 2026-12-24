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
}
