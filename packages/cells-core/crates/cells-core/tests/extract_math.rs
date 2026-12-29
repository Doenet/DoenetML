//! `<extractMath>` and `<extractMathOperator>` (ADR 0104): a part of a
//! math and its top operator, as the current core's read its tree
//! (`mathoperators.test.ts`, "extract parts of math expression").

mod common;

use cells_core::testing::test_utils::load;
use common::type_into;

#[test]
fn parts_of_a_math_and_its_operator() {
    let mut doc = load(
        r#"<math name="expr" functionSymbols="f g">f(x)+g(y,z)+h(q)</math>
           <extractMathOperator name="operator">$expr</extractMathOperator>
           <extractMath type="numOperands" name="numOperands">$expr</extractMath>
           <extractMath type="Operand" name="operand1" operandNumber="1">$expr</extractMath>
           <extractMath type="Operand" name="operand2" operandNumber="2">$expr</extractMath>
           <extractMath type="Operand" name="blank1" operandNumber="4">$expr</extractMath>
           <extractMath type="recursiveOperands" name="recursive">$expr</extractMath>
           <extractMath type="function" name="g">$operand2</extractMath>
           <extractMath type="functionArgument" argumentNumber="2" name="garg2">$operand2</extractMath>
           <mathInput name="n" prefill="1"/>
           <extractMath type="operand" operandNumber="$n" name="operandN">$expr</extractMath>
           <extractMathOperator name="opN">$operandN</extractMathOperator>"#,
    )
    .unwrap();
    let math =
        |doc: &cells_core::Document, name: &str| doc.math_text(doc.cell(name, "expr").unwrap());
    let text =
        |doc: &cells_core::Document, name: &str| doc.text_value(doc.cell(name, "value").unwrap());
    assert_eq!(text(&doc, "operator"), "+");
    assert_eq!(doc.value("numOperands", "value"), Some(3.0));
    assert_eq!(math(&doc, "operand1"), "f(x)");
    assert_eq!(math(&doc, "operand2"), "g(y, z)");
    assert_eq!(math(&doc, "blank1"), "＿");
    assert_eq!(math(&doc, "recursive"), "f(x), g(y, z), h, q");
    assert_eq!(math(&doc, "g"), "g");
    assert_eq!(math(&doc, "garg2"), "z");
    assert_eq!(text(&doc, "opN"), "apply");
    type_into(&mut doc, "n", "3");
    assert_eq!(math(&doc, "operandN"), "h q");
    assert_eq!(text(&doc, "opN"), "*");
}
