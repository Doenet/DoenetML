//! An index on a collect names the entry it finds for a reference to an
//! input, its value: the count the load knows doesn't leave it out
//! (REFERENCES-1.3, LISTS-1.4, #5038).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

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

/// Its settings are a math's defaults, and it is shown whatever the input's
/// `hide` is (INHERITANCE-1.5, #5038).
#[test]
fn the_entry_has_a_maths_default_settings() {
    let doc = load(
        r#"<mathInput name="mi" prefill="y" hide/><p name="p"><math renderMode="display" hide>x</math> $mi</p><collect name="c" componentType="math" from="$p"/>
<textInput name="ti" prefill="a"/><p name="o">$ti</p><collect name="d" componentType="text" from="$o"/>
<p name="q">$c[2].renderMode $c[2].hide $c[2].simplify $c[2].expand|$c[1].renderMode $c[1].hide|$d[1].hide</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "q"),
        "inline false none false|display true|false"
    );
}
