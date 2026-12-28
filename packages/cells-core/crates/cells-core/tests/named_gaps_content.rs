//! Sweep 6's content and display gaps: what each one builds, where that is
//! a load that once failed, rendered text or a diagnostic's wording. A
//! `<ref>`'s address and text are its spec,
//! `src/components/containers/reference.spec.rs`.

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[allow(dead_code)]
/// A reference boxed when the compile runs again (here a copy of a
/// `<graph>`, which cannot be copied) is outlined as a box: it has no
/// attributes, and reading them read its path parts as attributes,
/// past the end of the table (a wasm "unreachable" at load).
#[test]
fn a_reference_boxed_on_a_later_compile_loads() {
    let doc = load(
        r#"
<number name="a">2</number>
<point name="P0">(0.6, 0.8)</point>
<graph>
  <polygon name="pg" vertices="($a, 1) (3, $a) ($P0.x, $P0.y)" />
  <vector name="v">($a, $P0.y)</vector>
</graph>
<repeatForSequence name="r" from="1" to="$a" valueName="i">
  <graph><polygon vertices="($i, 0) (0, $i) (1, 1)" /></graph>
</repeatForSequence>
<p name="p">$pg.vertices $v $r[1] $r[2] $a</p>
"#,
    )
    .unwrap();
    let codes: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(
        codes.iter().any(|c| c == "cells-uncopyable-type"),
        "{codes:?}"
    );
}

/// An element among a `<text>`'s children is built and joined (ADR 0053,
/// amended); one that shows in no text a join makes is refused.
#[test]
fn a_text_holding_an_element_joins_it() {
    let doc = load(r#"<text name="t">a <number>1</number></text>"#).unwrap();
    assert_eq!(text(&doc, "t"), "a 1");
    let doc = load(r#"<text name="t">a <group displayWithCommas>x</group></text>"#).unwrap();
    assert_eq!(text(&doc, "t"), "a x");
    let doc = load(r#"<text name="t">a <repeatForSequence length="2" valueName="v"><repeatForSequence length="2" valueName="w">$v$w</repeatForSequence></repeatForSequence></text>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("<text> whose content holds an element")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A `<ref>` shows its text, and a reference to its address or text shows
/// it; what its address and text are is its spec
/// (`src/components/containers/reference.spec.rs`).
#[test]
fn a_ref_renders_its_text() {
    let doc = load_unpruned(
        r#"
<section name="sec"><p name="p">A paragraph</p></section>
<p name="p1"><ref name="r1" to="$p">See paragraph</ref></p>
<p name="p2"><ref name="r2" to="$sec" /></p>
<p name="p3">A ref to <ref name="r3" to="https://doenet.org" />.</p>
<p name="p4"><ref name="r4" to="doenet:abc?cid=def">link</ref></p>
<p name="p5">$r3.url and $r1.linkText</p>
<p name="p6"><ref name="r6" extend="$r3" /></p>
"#,
    )
    .unwrap();
    assert_eq!(doc.warnings(), Vec::<String>::new());
    assert_eq!(text(&doc, "p3"), "A ref to https://doenet.org.");
    assert_eq!(text(&doc, "p5"), "https://doenet.org and See paragraph");
    assert_eq!(text(&doc, "p6"), "https://doenet.org");
}

/// A point with an element among its coordinates, in a repeat, reads the
/// element as its value (ADR 0113); an extend of it by an entry from
/// outside the repeat is that point. It was boxed, and the extend a type
/// mismatch, while an element there was refused.
#[test]
fn an_extend_of_an_entry_of_a_repeat_with_an_element_inside_loads() {
    let doc = load(
        r#"
<repeatForSequence name="mp" length="2" valueName="i">
  <point>(1, <number copy="$i" />)</point>
</repeatForSequence>
<point extend="$mp[2]" name="P" />
"#,
    )
    .unwrap();
    assert_eq!(doc.value("P", "x"), Some(1.0));
    assert_eq!(doc.value("P", "y"), Some(2.0));
}
