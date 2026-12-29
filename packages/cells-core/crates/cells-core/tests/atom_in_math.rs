//! An atom or an ion written in a math is its symbol, its `math`
//! (REFERENCES-2.2, #4654).

use cells_core::testing::test_utils::load;

fn shown(doenet: &str, name: &str) -> String {
    let doc = load(doenet).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{doenet}: {errors:?}");
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

const SETUP: &str =
    r#"<setup><atom name="a" symbol="H"/><ion name="i" symbol="Na" charge="1"/></setup>"#;

#[test]
fn an_atom_or_an_ion_in_a_math_is_its_symbol() {
    let doc = format!(
        r#"{SETUP}<p name="p"><math name="m1">$a</math>|<math name="m2">$i</math></p><p name="q">$m1.text|$m2.text</p>"#
    );
    assert_eq!(shown(&doc, "q"), "H|Na⁺");
}

#[test]
fn a_math_made_from_an_atom_or_an_ion_is_its_symbol() {
    let doc = format!(
        r#"{SETUP}<setup><list name="as"><atom symbol="H"/><atom symbol="C"/></list></setup><p name="p"><math name="m3" extend="$a"/>|<math name="m4" extend="$i"/>|<math name="m5" extend="$as[1]"/></p><p name="q">$m3.text|$m4.text|$m5.text</p>"#
    );
    assert_eq!(shown(&doc, "q"), "H|Na⁺|H");
}
