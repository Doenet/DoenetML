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
}
