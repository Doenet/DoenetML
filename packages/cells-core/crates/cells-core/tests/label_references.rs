//! `$P.label` (ADR 0075): a reference to a component's `<label>` child,
//! which ADR 0024 makes a component of it, read as any reference to that
//! label is: in text, its text. A `<title>`, a `<caption>` and a
//! `<shortDescription>` child are read the same way (#2866).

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

/// `$s.title`, `$f.caption` and `$g.shortDescription` read the child of
/// that tag, the last of two, as `$P.label` reads a label (#2866).
#[test]
fn a_title_caption_or_short_description_reads_the_child() {
    let doc = load(
        r#"<section name="s"><title>A</title><title>B</title><p>x</p></section>
           <figure name="f"><caption>first</caption><caption>last</caption><p>y</p></figure>
           <graph name="g"><shortDescription>points</shortDescription></graph>
           <p name="t">$s.title</p>
           <p name="c">$f.caption</p>
           <p name="d">$g.shortDescription</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unknown-prop"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "t"), "B");
    assert_eq!(text(&doc, "c"), "last");
    assert_eq!(text(&doc, "d"), "points");
}

/// A point, a boolean or a number referenced in a label's or a short
/// description's text reads as a `<text>` shows it: a point as its
/// coordinates, not two cells a join of one refused (#2866: a docs graph's
/// `<shortDescription>A graph of the point $p</shortDescription>`).
#[test]
fn a_point_in_a_label_or_short_description_reads_as_text_shows_it() {
    let doc = load(
        r#"<graph name="g"><shortDescription>A graph of the point $p</shortDescription>
             <point name="p" x="1" y="2"/>
             <point name="q"><label>$p and $b and $n</label></point>
           </graph>
           <boolean name="b">true</boolean><number name="n">3</number>
           <p name="d">$g.shortDescription</p>
           <p name="l">$q.label</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "d"), "A graph of the point (1, 2)");
    assert_eq!(text(&doc, "l"), "(1, 2) and true and 3");
}
