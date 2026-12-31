//! What an atom, an ion or an ionic compound reports where it is written
//! (atom.md, ion.md, ionicCompound.md; #5521, #5525, #5529).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect()
}

#[test]
fn text_an_atom_ion_or_compound_does_not_use_is_a_warning() {
    for src in [
        r#"<atom symbol="He">Li</atom>"#,
        r#"<ion symbol="Na">Cl</ion>"#,
        r#"<ionicCompound><ion symbol="Li"/> and <ion symbol="O"/></ionicCompound>"#,
    ] {
        assert_eq!(codes(src), vec!["doenet-w0107"], "{src}");
    }
}

#[test]
fn two_ions_of_charges_that_make_no_compound_are_a_warning() {
    for src in [
        r#"<setup><atom name="Li" symbol="Li"/><atom name="Ca" symbol="Ca"/></setup><ionicCompound>$Li$Ca</ionicCompound>"#,
        r#"<ionicCompound><atom symbol="Li"/><ion symbol="He"/></ionicCompound>"#,
    ] {
        assert_eq!(codes(src), vec!["cells-no-ionic-compound"], "{src}");
    }
    let src =
        r#"<ionicCompound><ion symbol="Mg" charge="2"/><ion atomicNumber="17"/></ionicCompound>"#;
    assert!(codes(src).is_empty(), "{src}");
}

#[test]
fn an_atom_of_no_element_is_an_error() {
    assert_eq!(codes(r#"<atom/>"#), vec!["cells-missing-attribute"]);
    assert_eq!(
        codes(r#"<atom atomicNumber="119"/>"#),
        vec!["cells-no-element"]
    );
}

#[test]
fn of_two_atoms_in_an_ion_the_last_is_used_with_an_info_at_the_first() {
    let src = r#"<ion name="i"><atom symbol="Na"/><atom symbol="Cl"/></ion>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("i").unwrap()),
        r"\text{Cl}^-"
    );
    assert_eq!(codes(src), vec!["cells-atom-passed-over"]);
}

#[test]
fn an_atom_written_in_a_math_is_its_symbol_and_in_a_text_its_name() {
    let src = r#"<math name="m"><atom symbol="Cl"/>+1</math><text name="t"><atom symbol="Cl"/> gas</text>"#;
    let doc = load(src).unwrap();
    assert!(codes(src).is_empty(), "{:?}", codes(src));
    assert_eq!(doc.rendered_text(doc.resolve_path("m").unwrap()), "Cl + 1");
    assert_eq!(
        doc.rendered_text(doc.resolve_path("t").unwrap()),
        "Chlorine gas"
    );
}

#[test]
fn an_ion_written_in_an_answer_is_no_refusal() {
    let src = r#"<setup><atom name="P" symbol="P"/></setup><answer name="a" splitSymbols="false"><ion>$P</ion></answer>"#;
    assert!(codes(src).is_empty(), "{:?}", codes(src));
}
