//! Sweep 6's content and display gaps: what each one builds.

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};

#[allow(dead_code)]
fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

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
<repeatForSequence name="r" from="1" to="2" valueName="i">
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

/// A `<text>` of text and references is their concatenation, joined in
/// the tick (ADR 0053): a number as shown, a math as it prints, a text
/// as itself; it follows what it reads.
#[test]
fn a_text_of_text_and_references_joins_them() {
    let mut doc = load(
        r#"
<mathInput name="mi" prefill="x+1" />
<textInput name="ti" prefill="there" />
<number name="n">3</number>
<boolean name="b">true</boolean>
<text name="t">Hello $ti, $n is $mi or $b.</text>
<text name="t2">$n$n</text>
<setup><list name="tl">a b</list><list name="nl">1 2</list></setup>
<text name="t3">[$tl] [$nl]</text>
<text name="verb">is</text><text name="animal">fox</text>
<text name="t4">$verb $animal</text>
<booleanInput name="bi" />
<text name="t5">You are hungry. $bi</text>
"#,
    )
    .unwrap();
    assert_eq!(doc.warnings(), Vec::<String>::new());
    assert_eq!(text(&doc, "t"), "Hello there, 3 is x + 1 or true.");
    assert_eq!(text(&doc, "t2"), "33");
    assert_eq!(text(&doc, "t3"), "[a, b] [1, 2]");
    assert_eq!(text(&doc, "t4"), "is fox");
    assert_eq!(text(&doc, "t5"), "You are hungry. false");
    let id = doc.intern("you");
    let c = doc.resolve_path("ti").unwrap();
    let cell = doc.prop_cells(c, "value").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value: id }]);
    assert_eq!(text(&doc, "t"), "Hello you, 3 is x + 1 or true.");
}

/// An element among a `<text>`'s children is built and joined (ADR 0053,
/// amended); one that shows in no text a join makes is refused.
#[test]
fn a_text_holding_an_element_joins_it() {
    let doc = load(r#"<text name="t">a <number>1</number></text>"#).unwrap();
    assert_eq!(text(&doc, "t"), "a 1");
    let doc = load(r#"<text name="t">a <asList>x</asList></text>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("<text> whose content holds an element")),
        "{:?}",
        doc.diagnostics()
    );
}

fn text_prop(doc: &Document, name: &str, prop: &str) -> String {
    doc.text_value(doc.cell(name, prop).unwrap())
}

/// A `<ref>`'s address and text, as the current core's: `#` and the
/// name of the component it names, else `to` as written; its children's
/// text, else what it names' title, else its address.
#[test]
fn a_ref_has_an_address_and_a_text() {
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
    assert_eq!(text_prop(&doc, "r1", "url"), "#p");
    assert_eq!(text_prop(&doc, "r1", "linkText"), "See paragraph");
    assert_eq!(text_prop(&doc, "r2", "url"), "#sec");
    assert_eq!(text_prop(&doc, "r2", "linkText"), "Section 1");
    assert_eq!(text_prop(&doc, "r3", "linkText"), "https://doenet.org");
    assert_eq!(text_prop(&doc, "r4", "activityId"), "abc");
    assert_eq!(text_prop(&doc, "r4", "activityUrlPostfix"), "?cid=def");
    assert_eq!(text(&doc, "p3"), "A ref to https://doenet.org.");
    assert_eq!(text(&doc, "p5"), "https://doenet.org and See paragraph");
    assert_eq!(text(&doc, "p6"), "https://doenet.org");
}

/// A point with an element among its coordinates, in a repeat, is boxed
/// on a later compile; an extend of it by an entry from outside the repeat
/// read props of the box, which has none (a wasm "unreachable" at load).
/// It loads, and the extend is a type mismatch, as one of the whole
/// repeat is.
#[test]
fn an_extend_of_a_boxed_entry_of_a_repeat_loads() {
    let doc = load(
        r#"
<repeatForSequence name="mp" length="2" valueName="i">
  <point>(1, <number copy="$i" />)</point>
</repeatForSequence>
<point extend="$mp[2]" name="P" />
"#,
    )
    .unwrap();
    let found: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(
        found.iter().any(|c| c == "cells-extend-type-mismatch"),
        "{found:?}"
    );
}
