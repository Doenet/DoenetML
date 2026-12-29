//! A reference to an ion or an atom in a text's content is its name, the
//! text it stands in as (REFERENCES-2.2, #4512).

use cells_core::testing::test_utils::load;

#[test]
fn an_ion_or_an_atom_in_a_text_is_its_name() {
    let doc = load(
        r#"<setup><ion name="i" symbol="Na"/><atom name="a" symbol="H"/></setup><p name="p"><text extend="$i"/>|<text>$i</text>|<text>$i and $a</text></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "Sodium|Sodium|Sodium and Hydrogen"
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
