//! The places chosen in a choice input, whole, as an action's target: they
//! take no change, as in the current core, and the document loads.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn the_places_chosen_take_no_change() {
    let doc = load(
        r#"<choiceInput name="ci" selectMultiple><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
           <updateValue name="u" target="$ci.selectedIndices" newValue="1 2"/><p name="p">$ci.numSelectedIndices</p>"#,
    )
    .unwrap();
    let codes: Vec<String> = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, Vec::<String>::new());
    assert_eq!(common::text(&doc, "p"), "0");
}
