//! A `<collect>` made from another: it gathers as that one does, whichever
//! is written first, and is a blank that reports nothing more where that
//! one is in error (DIAGNOSTICS-2.4, #5012).

mod common;

use cells_core::testing::test_utils::load;

fn shown(doc: &str) -> (String, Vec<&'static str>) {
    let doc = load(doc).unwrap();
    let codes = doc.diagnostics().iter().map(|d| d.code).collect();
    (common::text(&doc, "q"), codes)
}

#[test]
fn one_made_from_a_collect_in_error_is_a_blank_and_reports_nothing_more() {
    let (text, codes) = shown(
        r#"<setup><boolean name="b">true</boolean></setup><p><collect name="bad" copy="$b"/></p>
        <p name="q">[<collect copy="$bad"/>][<collect extend="$bad" name="c"/>][<collect copy="$c"/>][$c]</p>"#,
    );
    assert_eq!(text, "[\u{ff3f}][\u{ff3f}][\u{ff3f}][\u{ff3f}]");
    assert_eq!(codes, ["cells-bad-collect"]);
}

#[test]
fn one_made_from_what_names_nothing_is_a_blank() {
    let (text, codes) = shown(r#"<p name="q">[<collect copy="$nothing"/>]</p>"#);
    assert_eq!(text, "[\u{ff3f}]");
    assert_eq!(codes, ["doenet-e0104"]);
}

#[test]
fn one_made_from_a_later_copy_of_a_collect_gathers_what_that_does() {
    let (text, codes) = shown(
        r#"<p name="p"><math>x</math> <math>y</math></p><p name="q">[<collect copy="$c2"/>][<collect name="c2" extend="$c1"/>][<collect name="c1" from="$p" componentType="math"/>]</p>"#,
    );
    assert_eq!(text, "[x, y][x, y][x, y]");
    assert!(codes.is_empty(), "{codes:?}");
}
