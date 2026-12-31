//! A `<math>` with a comma outside brackets in a list is an error at that
//! math, a blank entry, and the list shows the rest (LISTS-1.7, #4280).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_math_with_a_comma_in_a_list_is_an_error_at_it() {
    let doc = load(
        r#"<p name="l3p"><list name="l3"><math>1, 2</math> 3</list></p><p name="r3"><repeat for="$l3" valueName="v"><math>$v</math></repeat></p><p name="n">$l3.numItems</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-e0098")
        .collect();
    assert_eq!(errors.len(), 1);
    // Node 4 is the `<math>` (the `<list>` holding it is a later one).
    assert_eq!(format!("{:?}", errors[0].node), "Some(4)", "at the <math>");
    assert_eq!(common::text(&doc, "l3p"), "＿, 3");
    assert_eq!(common::text(&doc, "r3"), "＿, 3");
    assert_eq!(common::text(&doc, "n"), "2");
}
