//! A `<division>` whose `type` names none is an error that names the tag
//! as written: with the `type` it has, or none (DIAGNOSTICS-1.2).

use cells_core::testing::test_utils::load;

#[test]
fn with_its_type_or_none() {
    let doc = load(r#"<division/><division type=""/><division type="foo"/>"#).unwrap();
    let said: Vec<_> = doc.diagnostics().iter().map(|d| &d.message[..]).collect();
    for (message, tag) in said.iter().zip([
        "<division>",
        r#"<division type="">"#,
        r#"<division type="foo">"#,
    ]) {
        assert!(message.ends_with(&format!("`{tag}`")), "{message}");
    }
    assert_eq!(said.len(), 3);
}
