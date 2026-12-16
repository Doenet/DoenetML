//! `$P.label` (ADR 0075): a reference to a component's `<label>` child,
//! which ADR 0024 makes a component of it, read as any reference to that
//! label is: in text, its text.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_label_reference_reads_the_label_child() {
    let mut doc = load(
        r#"<numberInput name="n" value="3"><label>count</label></numberInput>
           <graph><shortDescription>points</shortDescription>
             <point name="P1"><label>P</label>(5,6)</point>
             <point name="P2">(1,3)<label>$P1.label'</label></point>
             <point name="Q"><label>Q is $n</label>(1,1)</point>
           </graph>
           <p name="p1">Label: $P1.label</p>
           <p name="p2">Label: $P2.label</p>
           <p name="q">$Q.label</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p1"), "Label: P");
    assert_eq!(text(&doc, "p2"), "Label: P'");
    assert_eq!(text(&doc, "q"), "Q is 3");
    doc.request(&[req(&doc, "n", "value", 4.0)]);
    assert_eq!(text(&doc, "q"), "Q is 4");
}

fn plain(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// An object's label where it has no `<label>` child (INHERITANCE-1.9):
/// an extend's is its source's, `labelIsName` makes its name the label, a
/// copy shows what its source showed, and one with none is empty.
#[test]
fn a_label_without_a_child_follows_its_source_or_its_name() {
    let doc = load(
        r#"<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"/>
             <point name="Pt" labelIsName/><point name="R" copy="$Pt" labelIsName="false"/>
             <point name="myPoint" labelIsName/><point name="N"/></graph>
           <p name="q">$Q.label</p><p name="pt">$Pt.label</p><p name="r">$R.label</p>
           <p name="mp">$myPoint.label</p><p name="n">[$N.label]</p>"#,
    )
    .unwrap();
    let unknown = doc
        .diagnostics()
        .iter()
        .any(|d| d.code == "cells-unknown-prop");
    assert!(!unknown, "{:?}", doc.diagnostics());
    assert_eq!(plain(&doc, "q"), "A");
    assert_eq!(plain(&doc, "pt"), "Pt");
    assert_eq!(plain(&doc, "r"), "Pt");
    assert_eq!(plain(&doc, "mp"), "my point");
    assert_eq!(plain(&doc, "n"), "[]");
}

/// A label made from the name is a value a reader may change: an input
/// bound to it sets it (INHERITANCE-1.9, "a label the reader writes").
#[test]
fn a_label_from_the_name_takes_a_change() {
    let mut doc = load(
        r#"<graph><point name="P" labelIsName/></graph>
           <textInput name="ti">$P.label</textInput><p name="p">$P.label</p>"#,
    )
    .unwrap();
    assert_eq!(plain(&doc, "p"), "P");
    let cell = doc.cell("ti", "value").unwrap();
    let typed = doc.typed_text("Q");
    let out = doc.request(&[cells_core::Request { cell, value: typed }]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(plain(&doc, "p"), "Q");
}
