//! An evaluation shows its value as its function says (ADR 0095): its
//! `displayDigits` and `displayDecimals`, or its own, what a paragraph
//! shows. The numbers themselves are in `src/components/values/`'s
//! `number.spec.rs`, `evaluate.spec.rs` and `curve.spec.rs`.

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn an_evaluation_shows_its_value_as_its_function_says() {
    let doc = load(
        r#"<function displayDigits="5" name="f1" symbolic="false">100sin(x)</function>
           <function displayDecimals="4" name="f2" symbolic="false">100sin(x)</function>
           <function name="f4" symbolic="false">100sin(x)</function>
           <p name="p1"><evaluate function="$f1" input="1" /></p>
           <p name="p2"><evaluate function="$f2" input="1" /></p>
           <p name="p4"><evaluate function="$f4" input="1" /></p>
           <p name="p6"><evaluate function="$f1" input="1" displayDigits="6" /></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "84.147");
    assert_eq!(text(&doc, "p2"), "84.1471");
    assert_eq!(text(&doc, "p4"), "84.15");
    assert_eq!(text(&doc, "p6"), "84.1471");
    assert_eq!(reference::check(&doc), None);
}
