//! A `<functionIterates>` written in a `<piecewiseFunction>` is no function:
//! a warning at it, once, and the others make the function
//! (piecewiseFunction.not-a-piece).

use cells_core::testing::test_utils::load;

#[test]
fn is_a_warning_at_it_and_the_other_pieces_stand() {
    let doc = load(
        r#"<function name="f">2x</function><piecewiseFunction name="g">
        <functionIterates function="$f" initialValue="3" numIterates="4"/>
        <function domain="[0,10]">x^2</function></piecewiseFunction>
        <p name="p">$$g(3)</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "9");
    let told = doc.diagnostics();
    let told: Vec<_> = told.iter().filter(|d| d.code == "doenet-w0107").collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].message.contains("`<functionIterates>`"));
}
