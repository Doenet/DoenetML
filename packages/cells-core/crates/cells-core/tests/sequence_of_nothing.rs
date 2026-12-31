//! A sequence made from a reference that names nothing is the blank, as a
//! math made from it is, and the error is at the reference
//! (DIAGNOSTICS-2.7, #4900).

use cells_core::testing::test_utils::load;

#[test]
fn a_sequence_copied_from_what_names_nothing_is_the_blank() {
    let doc = load(
        r#"<setup><sequence name="s" from="1" to="3"/></setup><p name="p"><sequence copy="$s.value"/>|<sequence extend="$nope"/>|<math copy="$s.value"/>|after</p><p name="q"><sequence name="t" copy="$s"/></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "＿|＿|＿|after"
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "1, 2, 3");
    let codes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    // `$s.value`, a prop of the sequence's items, is the error after a
    // collection that suggests an index (LISTS-2.3, #5139).
    assert_eq!(codes, ["doenet-w0200", "doenet-e0104", "doenet-w0200"]);
}
