//! Every error is shown as a box (DIAGNOSTICS-1.2, #2825): one at an
//! attribute the tag is made without (an answer's `type` that disagrees
//! with its input, `styleNumber="0"`, an input's size that can't be read)
//! has its box after the tag, or before the `<setup>` that isn't shown.
//!
//! Why it earns CI time: an error with no box is one a reader never sees,
//! which DIAGNOSTICS-1.2 rules out; the exceptions this replaced crept in
//! one kind at a time.

use cells_core::testing::test_utils::load;

#[test]
fn an_error_at_an_attribute_has_a_box() {
    for d in [
        r#"<answer type="math"><textInput/>hello</answer>"#,
        r#"<setup><styleDefinition styleNumber="0" textColor="red"/></setup><text>a</text>"#,
        r#"<graph><point styleNumber="0"/></graph>"#,
        r#"<mathInput minWidth="abc"/>"#,
        r#"<textInput width="-20px"/>"#,
    ] {
        let doc = load(d).unwrap();
        assert_eq!(doc.error_boxes().len(), 1, "{d}: {:?}", doc.diagnostics());
    }
}
