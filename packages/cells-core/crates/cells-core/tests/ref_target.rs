//! A `<ref>`'s target, resolved by the core where the ref is written
//! (#2947): the component its `to` names in its own instance's scope, the
//! same one its `linkText` reads, so the link goes where the text says.
//! A renderer reads it (`link_target`) and never resolves the name again.

use cells_core::testing::test_utils::load_unpruned;
use cells_core::{CompIdx, Document};

/// The text of `prop` of component `c`.
fn text(doc: &Document, c: CompIdx, prop: &str) -> String {
    let cells = doc
        .prop_cells(c, prop)
        .unwrap_or_else(|| panic!("no {prop}"));
    doc.text_value(cells[0])
}

fn at(doc: &Document, path: &str) -> CompIdx {
    doc.resolve_path(path)
        .unwrap_or_else(|| panic!("{path} names nothing"))
}

#[test]
fn a_ref_in_each_iteration_targets_that_iterations_section() {
    let doc = load_unpruned(
        r#"<repeatForSequence name="r" length="3" valueName="v">
  <section name="sec"><title>Part $v</title><p>Body $v</p></section>
  <p><ref name="link" to="$sec"/></p>
</repeatForSequence>"#,
    )
    .unwrap();
    let mut seen: Vec<CompIdx> = Vec::new();
    for k in 1..=3 {
        let link = at(&doc, &format!("r[{k}].link"));
        let sec = at(&doc, &format!("r[{k}].sec"));
        assert_eq!(doc.components.link_target(link), Some(sec), "iteration {k}");
        // The link goes to the section whose title it shows: each
        // iteration's title reads its own `$v`, so the titles differ.
        assert_eq!(text(&doc, link, "linkText"), format!("Part {k}"));
        assert_eq!(text(&doc, sec, "title"), format!("Part {k}"));
        assert!(!seen.contains(&sec), "iteration {k} has its own section");
        seen.push(sec);
    }
}

#[test]
fn a_ref_to_a_numbered_equation_targets_the_equation() {
    let doc = load_unpruned(
        r#"<men name="e1">x</men><mdn><mrow name="r1">y</mrow></mdn>
<p><ref to="$e1" name="a"/> <ref to="$r1" name="b"/></p>"#,
    )
    .unwrap();
    let (a, b) = (at(&doc, "a"), at(&doc, "b"));
    assert_eq!(doc.components.link_target(a), Some(at(&doc, "e1")));
    assert_eq!(doc.components.link_target(b), Some(at(&doc, "r1")));
    assert_eq!(text(&doc, a, "linkText"), "(1)");
    assert_eq!(text(&doc, b, "linkText"), "(2)");
}

#[test]
fn an_indexed_path_targets_the_iteration_it_names() {
    let doc = load_unpruned(
        r#"<repeatForSequence name="r" length="3" valueName="v">
  <section name="sec"><title>Part $v</title><p>Body $v</p></section>
</repeatForSequence>
<p><ref name="second" to="$r[2].sec"/></p>"#,
    )
    .unwrap();
    let second = at(&doc, "second");
    assert_eq!(
        doc.components.link_target(second),
        Some(at(&doc, "r[2].sec"))
    );
    assert_eq!(text(&doc, second, "linkText"), "Part 2");
}

#[test]
fn a_link_written_as_text_or_to_nothing_targets_nothing() {
    let doc = load_unpruned(
        r#"<section name="s"/>
<p><ref name="web" to="https://doenet.org"/> <ref name="bare"/> <ref name="up" to="$s"/></p>"#,
    )
    .unwrap();
    assert_eq!(doc.components.link_target(at(&doc, "web")), None);
    assert_eq!(doc.components.link_target(at(&doc, "bare")), None);
    assert_eq!(
        doc.components.link_target(at(&doc, "up")),
        Some(at(&doc, "s"))
    );
    // Only a `Link` attribute links: a section links to nothing.
    assert_eq!(doc.components.link_target(at(&doc, "s")), None);
}
