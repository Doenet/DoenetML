//! An index on a collect names the entry it finds for a reference to an
//! input, its value: the count the load knows doesn't leave it out
//! (REFERENCES-1.3, LISTS-1.4, #5038).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn an_index_names_the_entry_of_a_reference_to_an_input() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="y"/>
        <p name="p"><math>x+1</math> $mi</p>
        <collect name="c" componentType="math" from="$p"/>
        <p name="q">$c|$c.numItems|$c[2]</p><p name="s"><math copy="$c[2]"/></p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(common::text(&doc, "q"), "x + 1, y|2|y");
    assert_eq!(common::text(&doc, "s"), "y");
    common::type_into(&mut doc, "mi", "z");
    assert_eq!(common::text(&doc, "q"), "x + 1, z|2|z");
}
