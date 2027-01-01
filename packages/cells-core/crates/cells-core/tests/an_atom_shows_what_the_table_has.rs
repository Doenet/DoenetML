//! What the periodic table has nothing for is a blank, not NaN or an
//! empty text (VALUES-2.3, #5523); a written atomic number or charge is a
//! whole number, rounded as `Math.round` rounds (ATTRIBUTES-1.1, #5524),
//! and an atomic number that names no element is a blank; an atom's
//! electron configuration's text and LaTeX are a configuration's, not a
//! plain math's (PROPERTIES-1.3, #5527).

use cells_core::testing::test_utils::load;

fn shows(src: &str, name: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn what_the_table_lacks_is_a_blank() {
    let src = r#"<setup><atom name="he" symbol="He"/><atom name="h" symbol="H"/><atom name="te" symbol="Te"/></setup>
        <p name="p">[$he.meltingPoint] [$he.chargeOfCommonIon] [$he.electronegativity] [$te.chargeOfCommonIon]</p>
        <p name="q">[$h.groupName] [$te.groupName]</p>"#;
    assert_eq!(shows(src, "p"), "[＿] [＿] [＿] [＿]");
    assert_eq!(shows(src, "q"), "[＿] [＿]");
}

#[test]
fn an_ion_of_no_common_charge_has_none() {
    assert_eq!(
        shows(
            r#"<setup><ion name="i" symbol="He"/></setup><p name="p">$i $i.charge</p>"#,
            "p"
        ),
        "\\text{He} 0"
    );
}

#[test]
fn a_written_number_is_rounded() {
    assert_eq!(
        shows(r#"<p name="p"><atom atomicNumber="1.5"/></p>"#, "p"),
        "\\text{He}"
    );
    assert_eq!(
        shows(
            r#"<setup><ion name="a" symbol="Fe" charge="1.7"/></setup><p name="p">$a $a.charge</p>"#,
            "p"
        ),
        "\\text{Fe}^{2+} 2"
    );
    assert_eq!(
        shows(
            r#"<setup><ion name="a" atomicNumber="25.6" charge="-1.5"/></setup><p name="p">$a.symbol $a.charge</p>"#,
            "p"
        ),
        "Fe -1"
    );
}

#[test]
fn a_number_naming_no_element_is_a_blank() {
    let src = r#"<mathInput name="n" prefill="200"/><setup><atom name="a" atomicNumber="$n"/></setup>
        <p name="q">$a.name $a.atomicNumber $a.atomicMass</p>"#;
    assert_eq!(shows(src, "q"), "＿ ＿ ＿");
    assert_eq!(
        shows(
            r#"<setup><atom name="a" atomicNumber="8"/></setup><p name="q">$a.atomicNumber</p>"#,
            "q"
        ),
        "8"
    );
}

#[test]
fn a_configuration_text_and_latex_are_its_own() {
    let src = r#"<setup><atom name="a" symbol="Mg"/></setup><p name="p">$a.electronConfiguration.text</p><p name="q">$a.electronConfiguration.latex</p>"#;
    assert_eq!(shows(src, "p"), "1s² 2s² 2p⁶ 3s²");
    assert_eq!(
        shows(src, "q").replace(' ', ""),
        "1s^{2}~2s^{2}~2p^{6}~3s^{2}"
    );
}

#[test]
fn a_written_number_that_rounds_to_an_element_is_no_error() {
    let doc = load(r#"<p name="p"><atom atomicNumber="1.5"/></p>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-no-element"),
        "{:?}",
        doc.diagnostics()
    );
    let doc = load(r#"<p name="p"><atom atomicNumber="118.6"/></p>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-no-element")
    );
}
