//! `<extractMathOperator>` (ADR 0104): its value is a string id, so what
//! it shows is checked by `tests/extract_math.rs`; here, that it loads
//! over math and over a number.

use crate::spec;

spec! {
    extract_math_operator;

    case "over math and over a number" {
        doenet r#"<extractMathOperator name="a">x+y</extractMathOperator>
                  <extractMathOperator name="b">5</extractMathOperator>
                  <extractMathOperator name="c"/>"#;
        expect { "c.value" = f64::NAN }
    }

    // Its text and its counts, as a `<text>`'s (#2988).
    case "its text and counts read back as a text's" {
        doenet r#"<extractMathOperator name="e"><math>x+y</math></extractMathOperator>
                  <text name="t">$e.text</text><number name="c" extend="$e.numCharacters"/>
                  <number name="w" extend="$e.numWords"/><number name="l" extend="$e.numListItems"/>"#;
        expect { "t.value" = "+", "c.value" = 1, "w.value" = 1, "l.value" = 1 }
    }

    // Its text's pieces, and its text read as math and that math's number,
    // as a `<text>`'s (#2866).
    case "its pieces, math and number" {
        doenet r#"<extractMathOperator name="e"><math>a+b</math></extractMathOperator>
                  <text name="t">[$e.characters][$e.math][$e.number]</text>"#;
        expect { "t.value" = "[+][+][NaN]" }
        diagnostics []
    }
}
