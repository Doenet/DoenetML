//! A section's `<title>` that holds a reference (`<title>Part
//! $v</title>`): its `title` is the title's text joined, read through a
//! `<ref>`'s text and through `extend="$sec.title"`, inside a repeat's
//! iterations and outside. It was the missing number, so a reader of it as
//! text tripped the compile's type check in a debug build and showed blank
//! text in a release one.

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{CompIdx, Document};

fn text(doc: &Document, path: &str, prop: &str) -> String {
    let c: CompIdx = doc
        .resolve_path(path)
        .unwrap_or_else(|| panic!("{path} names nothing"));
    let cells = doc
        .prop_cells(c, prop)
        .unwrap_or_else(|| panic!("{path} has no {prop}"));
    doc.text_value(cells[0])
}

#[test]
fn a_title_with_a_reference_reads_as_its_text() {
    let doc = load_unpruned(
        r#"<number name="v">7</number>
<section name="sec"><title>Part $v</title><p>body</p></section>
<p><ref name="link" to="$sec"/> <text name="t" extend="$sec.title"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "sec", "title"), "Part 7");
    assert_eq!(text(&doc, "link", "linkText"), "Part 7");
    assert_eq!(text(&doc, "t", "value"), "Part 7");
}

#[test]
fn in_a_repeat_each_iterations_title_reads_its_own_value() {
    let doc = load_unpruned(
        r#"<repeatForSequence name="r" length="3" valueName="v">
  <section name="sec"><title>Part $v</title><p>body</p></section>
  <p><ref name="link" to="$sec"/> <text name="t" extend="$sec.title"/></p>
</repeatForSequence>"#,
    )
    .unwrap();
    for k in 1..=3 {
        let want = format!("Part {k}");
        assert_eq!(text(&doc, &format!("r[{k}].sec"), "title"), want);
        assert_eq!(text(&doc, &format!("r[{k}].link"), "linkText"), want);
        assert_eq!(text(&doc, &format!("r[{k}].t"), "value"), want);
    }
}

#[test]
fn a_title_follows_what_it_references() {
    let doc = load_unpruned(
        r#"<textInput name="ti" prefill="one"/>
<section name="sec"><title>Topic: $ti</title></section>
<text name="t" extend="$sec.title"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t", "value"), "Topic: one");
}

/// `<m>` in a title reads as its text (docs/tags/section.md, "a title
/// holding math is read as text").
#[test]
fn a_title_of_notation_reads_as_its_text() {
    let doc = load_unpruned(
        r#"<section name="sec"><title><m>x^2</m></title></section>
<p><ref name="link" to="$sec"/> <text name="t" extend="$sec.title"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "sec", "title"), "x²");
    assert_eq!(text(&doc, "t", "value"), "x²");
}

/// A proof takes no number: its `ownNumber` and `sectionNumber` are the
/// missing value, in a paragraph and in a value tag (PROPERTIES, "a
/// component that shows no number has neither number").
#[test]
fn a_proof_has_neither_number() {
    let doc = load(
        r#"<section name="b"><proof name="pr">x</proof></section><p name="p">[$pr.ownNumber] [$pr.sectionNumber] <text>$pr.sectionNumber</text> <number>$pr.ownNumber</number></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "[＿] [＿] ＿ ＿");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
}

/// A text of an empty list's `text` is the missing value; the text is no
/// number for it (a debug check of the types once refused it).
#[test]
fn a_text_of_an_empty_lists_text_is_missing() {
    let doc =
        load(r#"<list name="l" type="text"></list><p name="p"><text>$l.text</text></p>"#).unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿");
}
