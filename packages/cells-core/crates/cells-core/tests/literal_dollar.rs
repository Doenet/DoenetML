//! A dollar sign written as `&dollar;` or `&#36;` before what would read as
//! a reference is the `$` alone (`text.content`, CORE-REQUESTS row 210):
//! the parser's zero-width space, which keeps it text, is no part of it.

use cells_core::testing::test_utils::load;

#[test]
fn a_literal_dollar_before_a_reference_or_a_name_has_no_space_after_it() {
    let doc = load(
        r#"<number name="x">5</number><p name="p">a charge of &dollar;$x.</p><p name="q">&#36;(x) &dollar;x <text>&dollar;$x</text></p><p name="r"><textInput name="i" prefill="&dollar;(x)"/><textInput name="j" prefill="&#36;x"/>$i.value $j.value</p>"#,
    )
    .unwrap();
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("p"), "a charge of $5.");
    assert_eq!(text("q"), "$(x) $x $5");
    assert!(text("r").ends_with("$(x) $x"), "{:?}", text("r"));
}
