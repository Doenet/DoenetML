//! A `<label for="$a">` naming an answer that makes its own choice input
//! names that input (#5885): its `for` names a component, so the bare
//! reference isn't read as the answer's response, and the choice input is
//! sent the label as its accessible name (CORE-REQUESTS row 258).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn a_label_for_a_choice_answer_names_its_choice_input() {
    let doc = load(
        r#"<p><label for="$a8">Favorite fruit:</label></p><p><answer name="a8" inline><choice credit="1">apple</choice><choice>banana</choice></answer></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let choice = root
        .elements
        .values()
        .find_map(|e| match e {
            Element::Component {
                component_type,
                properties,
                ..
            } if component_type == "choiceInput" => Some(properties),
            _ => None,
        })
        .expect("a choice input");
    assert_eq!(choice["externalLabel"], "Favorite fruit:");
    assert!(choice.contains_key("externalLabelElementId"), "{choice:?}");
}
