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
        // An argument number a reader enters is an info at load (#5180).
        diagnostics ["cells-setting-default"]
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

    // `simplify`, `expand` and the shapes are done to the part extracted,
    // as the current core's (#2866): the count of operands is after.
    case "simplify, expand and the shapes are done after" {
        doenet r#"<extractMath name="o" type="operand" operandNumber="1" simplify>(x+x)*y</extractMath>
                  <extractMath name="n" type="numOperands" simplify>x+x+y</extractMath>
                  <extractMath name="e" type="numOperands" expand>(x+1)^2</extractMath>
                  <extractMath name="i" type="operand" operandNumber="2" createIntervals>x+(1,2)</extractMath>
                  <number name="d" extend="$i.numDimensions"/>"#;
        expect { "o.expr" = "2 x", "n.value" = 3, "e.value" = 2, "i.expr" = "(1, 2)", "d.value" = 1 }
    }

    // A full simplify of its value assumes what `assumptions` says, as a
    // `<math>`'s (ADR 0102), as the current core's.
    case "it simplifies under its assumptions" {
        doenet r#"<extractMath name="a" type="operand" operandNumber="1" simplify="full" assumptions="x>0">sqrt(x^2)+y</extractMath>
                  <extractMath name="b" type="operand" operandNumber="1" simplify="full">sqrt(x^2)+y</extractMath>
                  <math name="r">$a.assumptions</math>"#;
        diagnostics []
        expect { "a.expr" = "x", "b.expr" = "sqrt(x^2)", "r.expr" = "x > 0" }
    }
}
