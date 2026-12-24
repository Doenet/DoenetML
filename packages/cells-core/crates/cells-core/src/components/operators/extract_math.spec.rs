//! `<extractMath>` (ADR 0104, `mathoperators.test.ts`): a part of a math,
//! as the current core reads its tree.

use crate::spec;

spec! {
    extract_math;

    case "an operand, the operands through nested operations, their number" {
        doenet r#"<extractMath name="o" type="operand" operandNumber="2">a+b/c</extractMath>
                  <extractMath name="r" type="recursiveOperands">a+b/c</extractMath>
                  <extractMath name="n" type="numOperands">a+b/c</extractMath>
                  <extractMath name="none" type="operand" operandNumber="3">a+b/c</extractMath>"#;
        expect { "o.expr" = "b/c", "r.expr" = "a, b, c", "n.value" = 2, "none.expr" = "＿" }
    }

    case "a call's function and arguments, the one of a number that follows a value" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <extractMath name="f" type="function">g(y, z)</extractMath>
                  <extractMath name="a" type="functionArgument">g(y, z)</extractMath>
                  <extractMath name="ak" type="functionArgument" argumentNumber="$k">g(y, z)</extractMath>"#;
        expect { "f.expr" = "g", "a.expr" = "(y, z)", "ak.expr" = "z" }
        request { "k.value" = 1 }
        expect { "ak.expr" = "y" }
    }

    // Read as a `<math>`'s text, as the current core's (#2866): by its
    // `format`, `splitSymbols` and `functionSymbols`.
    case "its text is read as a math's" {
        doenet r#"<extractMath name="l" type="numOperands" format="latex">\frac{1}{x}+y</extractMath>
                  <extractMath name="f" type="function" functionSymbols="h">h(x)</extractMath>
                  <extractMath name="s" type="numOperands" splitSymbols="false">xyz</extractMath>"#;
        expect { "l.value" = 2, "f.expr" = "h", "s.value" = 1 }
    }
}
