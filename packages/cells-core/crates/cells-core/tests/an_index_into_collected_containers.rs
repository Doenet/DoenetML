//! An index into a collect of containers is the container gathered, and a
//! reference by it shows that one again (REFERENCES-1.3, #5547).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_reference_an_extend_and_a_copy_by_index_show_the_one_gathered() {
    let mut doc = load(
        r#"<section name="w"><p>a <mathInput name="mi" prefill="1"/></p><p>b</p><div>d</div></section>
        <setup><collect name="c" from="$w" componentType="p"/><collect name="d" from="$w" componentType="div"/></setup>
        <div name="r">$c[1]</div><div name="s">$d[1]</div><p name="e" extend="$c[1]"/><p name="k" copy="$c[2]"/>"#,
    )
    .unwrap();
    for (name, shown) in [("r", "a 1"), ("s", "d"), ("e", "a 1"), ("k", "b")] {
        assert_eq!(text(&doc, name), shown, "{name}");
    }
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-"))
    );
    type_into(&mut doc, "mi", "2");
    assert_eq!(text(&doc, "r"), "a 2");
    assert_eq!(text(&doc, "e"), "a 2");
}

/// One an iteration of a repeat of a written count makes, as the one a path
/// into the repeat names (#5547). It could not be copied.
#[test]
fn one_from_a_repeat() {
    let doc = load(
        r#"<section name="w"><p>y</p><repeatForSequence from="1" to="2" valueName="v"><p>a$v</p></repeatForSequence>
        <repeat for="u v" valueName="x"><repeatForSequence from="1" to="2" valueName="k"><p>$x$k</p></repeatForSequence></repeat><p>z</p></section>
        <collect name="c" from="$w" componentType="p"/>
        <div name="d">$c[1]|$c[3]|$c[5]|$c[6]|$c[8]</div><p name="q" extend="$c[2]"/>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "d"), "y|a2|u2|v1|z");
    assert_eq!(common::text(&doc, "q"), "a1");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-uncopyable-type")
    );
}

/// So where a copy of a section holds them, whose clones are made later: the
/// paragraph written beside the copy was counted first (#5547).
#[test]
fn from_a_copy_of_a_section() {
    for (w2, shown) in [
        (
            r#"<section name="w2" extend="$w"><p>c</p></section>"#,
            ["a", "b", "c"],
        ),
        (
            r#"<section name="w2"><p>c</p>$w</section>"#,
            ["c", "a", "b"],
        ),
    ] {
        let doc = load(&format!(
            r#"<section name="w"><p>a</p><p>b</p></section>{w2}
            <collect name="c" from="$w2" componentType="p"/>
            <div name="d1">$c[1]</div><div name="d2">$c[2]</div><div name="d3">$c[3]</div><p name="e" extend="$c[3]"/>"#
        ))
        .unwrap();
        let read = ["d1", "d2", "d3"].map(|d| common::text(&doc, d));
        assert_eq!(read, shown, "{w2}");
        assert_eq!(common::text(&doc, "e"), shown[2], "{w2}");
    }
}

/// By an index a value or an iteration gives: the one it names, or nothing
/// while it names none (#5547). It was refused.
#[test]
fn by_an_index_that_changes() {
    let mut doc = load(
        r#"<section name="w"><p>a <mathInput name="mi" prefill="1"/></p><repeat for="1 2" valueName="v"><p>b$v</p></repeat><div>d</div></section>
        <setup><collect name="c" from="$w" componentType="p"/></setup><mathInput name="n" prefill="2"/>
        <div name="r">$c[$n]</div><p name="e" extend="$c[$n]">!</p>
        <div name="i"><repeat for="1 3" valueName="k">$c[$k]</repeat></div><div name="j"><repeat for="1 2" indexName="k">$c[$k]</repeat></div>"#,
    )
    .unwrap();
    let all = |doc: &cells_core::Document| ["r", "e", "i", "j"].map(|n| text(doc, n));
    assert_eq!(all(&doc), ["b1", "b1!", "a 1b2", "a 1b1"]);
    type_into(&mut doc, "n", "1");
    type_into(&mut doc, "mi", "5");
    assert_eq!(all(&doc), ["a 5", "a 5!", "a 5b2", "a 5b1"]);
    type_into(&mut doc, "n", "7");
    assert_eq!(text(&doc, "r"), "");
}
