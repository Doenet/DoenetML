//! A reference to a `<group>` of written text, where a text, a boolean, a
//! number or a math reads it, is that text (REFERENCES-1.3, #5646).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_group_of_text_is_read_as_its_text() {
    let doc = load(
        r#"<setup><group name="h">hi there</group><group name="b">true</group><group name="c">1 &lt; 2</group><group name="o">4</group></setup>
<p name="p"><text>$h</text>|<text>$h!</text>|<text>$o</text>|<number>$o</number>|<math>$o</math>|<boolean>$b</boolean>|<boolean>$c</boolean>|<boolean>not $b</boolean></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        common::text(&doc, "p"),
        "hi there|hi there!|4|4|4|true|true|false"
    );
}
