//! Read as numbers, an iterate with a symbol left in it is NaN, and so is
//! each after it (evaluate.symbolic, #5841); one of a value the function
//! isn't defined at is a blank, and so is each after it (VALUES-1.2).

use cells_core::testing::test_utils::load;

fn iterates(function: &str, initial: &str, n: usize) -> String {
    let doc = load(&format!(
        r#"<setup>{function}</setup><p name="p"><functionIterates function="$f" initialValue="{initial}" numIterates="{n}"/></p>"#
    ))
    .unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_symbol_is_nan() {
    let twice = r#"<function name="f" symbolic="false">2x</function>"#;
    assert_eq!(iterates(twice, "a", 2), "NaN, NaN");
    let within = r#"<function name="f" symbolic="false" domain="[0,10]">2x</function>"#;
    assert_eq!(iterates(within, "a", 2), "NaN, NaN");
    let left = r#"<function name="f" symbolic="false">x+a</function>"#;
    assert_eq!(iterates(left, "1", 2), "NaN, NaN");
}

#[test]
fn a_value_outside_the_domain_is_a_blank() {
    let f = r#"<function name="f" symbolic="false" domain="[0,10]">2x</function>"#;
    assert_eq!(iterates(f, "3", 4), "6, 12, ＿, ＿");
    let pieces = r#"<piecewiseFunction name="f" symbolic="false"><function domain="[0,1]">x+a</function><function domain="(1,5]">x+1</function></piecewiseFunction>"#;
    assert_eq!(iterates(pieces, "4", 4), "5, 6, ＿, ＿");
    assert_eq!(iterates(pieces, "0", 2), "NaN, NaN");
}

#[test]
fn several_inputs_outside_the_domain_are_blanks() {
    let f = r#"<function name="f" variables="x y" symbolic="false" domain="[0,10] [0,10]">(x+y,x)</function>"#;
    assert_eq!(iterates(f, "(10,7)", 3), "(17, 10), (＿, ＿), (＿, ＿)");
    assert_eq!(iterates(f, "(a,7)", 2), "(NaN, NaN), (NaN, NaN)");
}
