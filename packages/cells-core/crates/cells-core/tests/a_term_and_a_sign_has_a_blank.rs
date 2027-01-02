//! One term and an operator after it, `1+` or `x-`, is a sum with a blank,
//! as `x+y+` is (`math.display-blanks`, #3490), wherever it is written or
//! typed, and a number computed from it is the blank (VALUES-2.3). An ion's
//! charge, `Fe^(2+)`, is no such operator (math.notation).

mod common;
use common::*;

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// Types `typed` into math input `mi` and leaves it.
fn type_math(doc: &mut Document, typed: &str) {
    let mi = doc.resolve_path("mi").unwrap();
    let value = doc.parse_math_for(mi, typed).unwrap();
    doc.act(mi, "updateImmediateValue", &[value]);
    doc.act(mi, "updateValue", &[]);
}

#[test]
fn a_term_and_a_sign_is_a_sum_with_a_blank() {
    for (written, shown) in [
        ("<math>1+</math>", "1 + ＿"),
        ("<math>x-</math>", "x - ＿"),
        ("<math>alpha+</math>", "α + ＿"),
        ("<math>1.50-</math>", "1.5 - ＿"),
        ("<math>x+-</math>", "x - ＿"),
        ("<math>x(1+)</math>", "x (1 + ＿)"),
        ("<math>sin(x+)</math>", "sin(x + ＿)"),
        ("<math>1+=2</math>", "1 + ＿ = 2"),
        ("<math splitSymbols=\"false\">xy+</math>", "xy + ＿"),
        ("<math>(1+, 2)</math>", "(1 + ＿, 2)"),
        ("<math>(x+y+, 2)</math>", "(x + y + ＿, 2)"),
        ("<point>(1+, 2)</point>", "(1 + ＿, 2)"),
        ("<point>(3, x+y+)</point>", "(3, x + y + ＿)"),
    ] {
        let doc = load(&format!("<p name=\"p\">{written}</p>")).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{written}");
        let codes: Vec<String> = (doc.diagnostics().iter())
            .map(|d| d.code.to_string())
            .collect();
        assert_eq!(codes, ["cells-missing-operand"], "{written}");
    }
}

#[test]
fn a_charge_keeps_its_sign() {
    for (written, shown) in [
        ("<math>Fe^(2+)</math>", "F e²⁺"),
        ("<math>x^+</math>", "x⁺"),
        ("<math>C_(2-)</math>", "C₂₋"),
        ("<math format=\"latex\">x^{2+}</math>", "x²⁺"),
    ] {
        let doc = load(&format!("<p name=\"p\">{written}</p>")).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{written}");
    }
}

/// What a reader types so far, and a number made from it.
#[test]
fn unfinished_math_typed_is_no_nan() {
    let mut doc = load(
        r#"<mathInput name="mi"><label>i</label></mathInput>
           <p name="p"><math>$mi</math>|<number>$mi</number>|<number>$mi+1</number></p>"#,
    )
    .unwrap();
    type_math(&mut doc, "1+");
    assert_eq!(text(&doc, "p"), "1 + ＿|＿|＿");
    type_math(&mut doc, "1+2");
    assert_eq!(text(&doc, "p"), "1 + 2|3|4");
}

/// LaTeX is read the same way.
#[test]
fn a_term_and_a_sign_in_latex_is_a_sum_with_a_blank() {
    let doc =
        load(r#"<p name="p"><math format="latex">1+</math>|<math format="latex">x-</math></p>"#)
            .unwrap();
    assert_eq!(text(&doc, "p"), "1 + ＿|x - ＿");
}

/// A side holding a blank is equal to nothing without `matchBlanks`
/// (boolean.written-blanks), so a letter grade is compared as text.
#[test]
fn a_letter_grade_is_no_math() {
    let doc = load(
        r#"<p name="p"><boolean>A+ = A+</boolean>|<boolean matchBlanks>A+ = A+</boolean>|<boolean matchBlanks>A+ = A-</boolean></p>
           <text name="t">A+</text><p name="q"><boolean>$t = A+</boolean>|<boolean>$t = A-</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false|true|false");
    assert_eq!(text(&doc, "q"), "true|false");
}
