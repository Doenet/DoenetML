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

/// What a math or a number holds in a group or a case is part of its value,
/// which draws no children: the box follows the math (VALUES-1.4, #3311).
#[test]
fn an_error_in_a_group_in_a_math_has_a_box_after_the_math() {
    for (d, tag) in [
        (
            "<p><math><group><boolean>true</boolean> <math>x</math></group></math></p>",
            "math",
        ),
        (
            "<p><math><group><group><boolean>true</boolean></group></group> + 1</math></p>",
            "math",
        ),
        (
            r#"<p><number><conditionalContent><case condition="true"><line/></case></conditionalContent></number></p>"#,
            "number",
        ),
    ] {
        let doc = load(d).unwrap();
        let boxes = doc.error_boxes();
        assert_eq!(boxes.len(), 1, "{d}: {:?}", doc.diagnostics());
        assert_eq!(boxes[0].place, cells_core::BoxPlace::After, "{d}");
        assert_eq!(doc.component_type(boxes[0].at).tag(), tag, "{d}");
    }
}
