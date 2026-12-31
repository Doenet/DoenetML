//! In a `<text>`, a label is its text, its math written as text, by
//! reference, by its value or by what an input's `label` holds
//! (INHERITANCE-1.9, #5790); `$l.value` elsewhere keeps its math.

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_label_in_a_text_writes_its_math_as_text() {
    let doc = load(
        r#"<textInput name="ti"><label name="l">Area <m>x^2</m></label></textInput>
        <p name="p"><text>$ti.label</text>|<text>$l</text>|<text>$l.value</text>|$l.text|<text>A: $l</text></p><p name="q">$l.value</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "Area x²|Area x²|Area x²|Area x²|A: Area x²"
    );
    assert_eq!(common::text(&doc, "q"), "Area \\(x^2\\)");
}
