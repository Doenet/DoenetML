//! A selection's count (#2866): `numItems` is the one name for how many a
//! selection or a sampler picks (LISTS-2.3), and a selection that picks
//! one is no collection, with no count (CHOICES-1.8). The older count
//! names (`numComponents`, `numValues`) name nothing.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn unknown(doc: &Document) -> bool {
    doc.diagnostics()
        .iter()
        .any(|d| d.code == "cells-unknown-prop")
}

#[test]
fn a_selection_of_several_counts_its_picks() {
    let doc = load(
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="3"/>
           <sampleRandomNumbers name="r" numSamples="4"/>
           <p name="p">$s.numItems $r.numItems</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "3 4");
}

#[test]
fn a_selection_that_picks_one_has_no_count() {
    for src in [
        r#"<selectFromSequence name="s" from="1" to="9"/><p>$s.numItems</p>"#,
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="1"/><p>$s.numItems</p>"#,
        r#"<selectRandomNumbers name="s"/><p>$s.numItems</p>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(unknown(&doc), "{src}: {:?}", doc.diagnostics());
    }
}

#[test]
fn the_older_count_names_name_nothing() {
    for src in [
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="3"/><p>$s.numComponents</p>"#,
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="3"/><p>$s.numValues</p>"#,
        r#"<sampleRandomNumbers name="s" numSamples="2"/><p>$s.numValues</p>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(unknown(&doc), "{src}: {:?}", doc.diagnostics());
    }
}
