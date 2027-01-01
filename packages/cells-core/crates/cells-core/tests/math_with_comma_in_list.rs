//! A `<math>` with a comma outside brackets in a list is an error at that
//! math, a blank entry, and the list shows the rest (LISTS-1.7, #4280).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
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

/// The view draws the blank in the entry's place, and the math's error box
/// after the list (DIAGNOSTICS-2.5, #4280); and so the box of an unknown tag
/// inside the math (#5255).
#[test]
fn its_box_follows_the_list() {
    for (item, refused) in [("1,2", true), ("<bogus/>", true), ("x", false)] {
        let doc = load(&format!(
            r#"<p name="p"><list><math>{item}</math><math>3</math></list></p>"#
        ))
        .unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let tree = serde_json::to_value(view.tree(&doc)).unwrap();
        let elements = &tree["elements"];
        let p = elements
            .as_object()
            .unwrap()
            .values()
            .find(|e| e["htmlId"] == "p")
            .unwrap();
        let children = p["children"].as_array().unwrap();
        let boxes: Vec<usize> = (children.iter().enumerate())
            .filter(|(_, c)| elements[c.to_string()]["kind"] == "error")
            .map(|(i, _)| i)
            .collect();
        let expected: &[usize] = if refused { &[children.len() - 1] } else { &[] };
        assert_eq!(boxes, expected, "{item}: {elements}");
    }
}
