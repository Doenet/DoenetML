//! The chemistry components in a document: an orbital diagram input named
//! by a student, and ions and compounds as answers, as the current core's
//! `ion.test.ts` and `ionicCompound.test.ts`. The rest is each component's
//! spec, `src/components/chemistry/*.spec.rs`.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

/// `updateRowText` names the active row by the text the caller passes as a
/// typed text (ADR 0120), as a renderer's typing does; `selectRow` picks
/// the row.
#[test]
fn a_row_is_named_by_the_text_the_student_types() {
    let mut doc = load(
        r#"<orbitalDiagramInput name="o" prefill="(u) (d)"><label>o</label></orbitalDiagramInput>"#,
    )
    .unwrap();
    let o = doc.resolve_path("o").unwrap();
    let id = doc.typed_text("2s");
    doc.act(o, "updateRowText", &[id]);
    doc.act(o, "selectRow", &[1.0]);
    // Made just before the act that writes it: a tick drops a typed text
    // it did not write.
    let id = doc.typed_text("1s");
    doc.act(o, "updateRowText", &[id]);
    let value = doc.text_value(doc.cell("o", "value").unwrap());
    assert_eq!(
        value,
        r#"[{"orbitalText":"1s","boxes":["U"]},{"orbitalText":"2s","boxes":["D"]}]"#
    );
    assert_eq!(reference::check(&doc), None);
}

/// An ion, and an ionic compound, as what an answer compares a response
/// with: the math it is.
#[test]
fn ions_and_compounds_are_answers() {
    // An element written in math read with `splitSymbols="false"` is not
    // read by this core yet (`<answer splitSymbols="false"><ion>$S</ion>
    // </answer>`), so the ions are named and referred to. An ion made
    // into a text is its name (D69), so its math is named (`$s.math`); a
    // compound's bare reference is its math.
    let src = r#"<atom name="Cl" symbol="Cl"/><atom name="Mg" symbol="Mg"/><atom name="S" symbol="S"/>
        <atom name="Li" symbol="Li"/><atom name="O" symbol="O"/>
        <setup><ion name="clIon">$Cl</ion><ion name="mgIon" extend="$Mg"/><ion name="sIon" extend="$S"/>
        <ionicCompound name="liO">$Li$O</ionicCompound></setup>
        <answer name="ansCl" splitSymbols="false">$clIon.math</answer>
        <answer name="ansMg" splitSymbols="false">$mgIon.math</answer>
        <answer name="ansS" splitSymbols="false">$sIon.math</answer>
        <answer name="ansLiO" splitSymbols="false">$liO</answer>"#;
    let mut doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    for (answer, response, credit) in [
        ("ansCl", "Cl", 0.0),
        ("ansCl", "Cl^-", 1.0),
        ("ansMg", "Mg", 0.0),
        ("ansMg", "Mg^(2+)", 1.0),
        ("ansS", "S^(2-)", 1.0),
        ("ansLiO", "Li O", 0.0),
        ("ansLiO", "Li_2 O", 1.0),
    ] {
        let a = doc.resolve_path(answer).unwrap();
        let input = doc.answer_inputs(a)[0];
        let h = doc.parse_math_for(input, response).unwrap();
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        doc.request(&[cells_core::Request { cell, value: h }]);
        doc.submit(a);
        assert_eq!(
            doc.value(answer, "creditAchieved"),
            Some(credit),
            "{answer}: {response}"
        );
    }
}
