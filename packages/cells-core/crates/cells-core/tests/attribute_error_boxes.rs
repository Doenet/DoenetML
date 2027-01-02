//! Every error is shown as a box (DIAGNOSTICS-1.2, #2825): one at an
//! attribute the tag is made without (an answer's `type` that disagrees
//! with its input, `styleNumber="0"`, an input's size that can't be read)
//! has its box after the tag, or before the `<setup>` that isn't shown.
//!
//! Why it earns CI time: an error with no box is one a reader never sees,
//! which DIAGNOSTICS-1.2 rules out; the exceptions this replaced crept in
//! one kind at a time.

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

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

/// Two errors on one tag are two boxes, each saying its own, where the tag
/// isn't made too (DIAGNOSTICS-1.2, #3075).
#[test]
fn a_tag_not_made_for_two_errors_has_two_boxes() {
    let module = r#"<module name="m"><moduleAttributes><text name="a">1</text><text name="b">2</text></moduleAttributes><p>$a $b</p></module>"#;
    for (d, n) in [
        (format!(r#"{module}<module extend="$m" a="3"/>"#), 1),
        (format!(r#"{module}<module extend="$m" a="3" b="4"/>"#), 2),
        (
            r#"<p><selectFromSequence name="s" numToSelect="2" exclude="$s[2]" to="$s[1]"/></p>"#
                .into(),
            2,
        ),
        (
            r#"<mathInput name="n"/><p><selectFromSequence length="$n" numToSelect="$n"/></p>"#
                .into(),
            2,
        ),
    ] {
        let doc = load(&d).unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let mut boxes: Vec<String> = (view.tree(&doc).elements.into_values())
            .filter_map(|e| match e {
                Element::Error { message, .. } => Some(message),
                _ => None,
            })
            .collect();
        let mut errors: Vec<String> = (doc.diagnostics().iter())
            .filter(|x| x.kind == cells_core::DiagnosticKind::Error)
            .map(|x| x.message.clone())
            .collect();
        boxes.sort();
        errors.sort();
        assert_eq!(errors.len(), n, "{d}");
        assert_eq!(boxes, errors, "{d}");
    }
}

/// Each thing written in an extend that would change what it makes is an
/// error of its own, with its box (REFERENCES-1.9, #5968).
#[test]
fn an_extend_that_changes_what_it_makes_has_a_box_for_each_error() {
    for (extend, n) in [
        (r#"<repeat extend="$r" for="3"/>"#, 1),
        (r#"<repeat extend="$r" for="3" valueName="w"/>"#, 2),
        (
            r#"<repeat extend="$r" for="3" valueName="w"><text>b</text></repeat>"#,
            3,
        ),
        (
            r#"<repeat extend="$r" for="3" valueName="w"><text>$w</text></repeat>"#,
            4,
        ),
        (
            r#"<sampleRandomNumbers extend="$s" numSamples="3" from="5"/>"#,
            2,
        ),
    ] {
        let doc = load(&format!(
            r#"<sampleRandomNumbers name="s" numSamples="2"/><p><repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat> {extend}</p>"#
        ))
        .unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let boxes = (view.tree(&doc).elements.into_values())
            .filter(|e| matches!(e, Element::Error { .. }))
            .count();
        assert_eq!(boxes, n, "{extend}: {:?}", doc.diagnostics());
    }
}
