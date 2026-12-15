//! A section's `<title>` that holds a reference (`<title>Part
//! $v</title>`): its `title` is the title's text joined, read through a
//! `<ref>`'s text and through `extend="$sec.title"`, inside a repeat's
//! iterations and outside. It was the missing number, so a reader of it as
//! text tripped the compile's type check in a debug build and showed blank
//! text in a release one.

use cells_core::testing::test_utils::load_unpruned;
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

#[test]
fn a_title_with_an_element_that_has_no_value_reads_as_blank_text() {
    let doc = load_unpruned(
        r#"<section name="sec"><title><m>x^2</m></title></section>
<p><ref name="link" to="$sec"/> <text name="t" extend="$sec.title"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "sec", "title"), "");
    assert_eq!(text(&doc, "t", "value"), "");
}
