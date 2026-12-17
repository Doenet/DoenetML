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

/// A hint's title is not read (#3307): what a hint holds is answer
/// information an exam's flags withhold, and a reference drawn outside the
/// hint would show it. `$h.title` stays an unknown prop until a reference
/// into withheld content is withheld too.
#[test]
fn a_hint_title_is_not_read() {
    let doc = load(r#"<hint name="h"><title>A</title><p>x</p></hint><p>$h.title</p>"#).unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"cells-unknown-prop"), "{codes:?}");
}

/// A title written inside an extend is copied as a label is: `$t2.title`
/// is no error (#2866, REFERENCES-1.7). What a table's title shows is
/// still empty, a gap of its own (#3163).
#[test]
fn a_title_inside_an_extend_is_no_error() {
    let doc = load(
        r#"<table name="t"><title>Old</title><tabular><row><cell>1</cell></row></tabular></table>
           <table name="t2" extend="$t"><title>New</title></table>
           <p>$t.title $t2.title</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// A label written as one literal text takes a change written through a
/// reference to it (INHERITANCE-2.1): an input bound to `$P.label` sets
/// it, as one bound to a `<text>` does.
#[test]
fn a_literal_label_takes_a_change_through_a_reference() {
    let mut doc = load(
        r#"<graph><point name="P"><label>A</label>(1,2)</point></graph>
           <textInput name="ti">$P.label</textInput><p name="q">$P.label</p>"#,
    )
    .unwrap();
    let cell = doc.cell("ti", "value").unwrap();
    let typed = doc.typed_text("B");
    let out = doc.request(&[cells_core::Request { cell, value: typed }]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(text(&doc, "q"), "B");
}
