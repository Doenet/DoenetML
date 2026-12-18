//! A bare reference to an award is whether it was awarded, and of two
//! `<when>`s in an award the last is used (REFERENCES).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn errors(doc: &Document) -> Vec<&str> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

/// `$aw` reads as a boolean: false before anything is submitted.
#[test]
fn a_bare_award_is_whether_it_was_awarded() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><p name="p">$aw</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "p"), "false");
}

/// An award of two `<when>`s loads, with no error: the last is used.
#[test]
fn of_two_whens_the_last_is_used() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p name="p">$a.creditAchieved</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "p"), "0");
}
