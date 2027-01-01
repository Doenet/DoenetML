//! An extend of an answer may write `disabled`, its own, and not what
//! decides the grade (answer.extend-copy, REFERENCES-1.9, #5965).

mod common;
use cells_core::{Request, testing::test_utils::load};
use common::text;

fn shows(source: &str, expected: &str) {
    let doc = load(source).unwrap();
    assert_eq!(text(&doc, "p"), expected, "{source}");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "doenet-e0083" && !d.code.starts_with("cells-")),
        "{source}"
    );
}

#[test]
fn a_disabled_written_on_an_extend_is_its_own() {
    for (source, written, expected) in [
        ("", "disabled", "false true"),
        ("", r#"disabled="false""#, "false false"),
        ("disabled", "", "true true"),
        ("disabled", r#"disabled="false""#, "true false"),
        // Out of attempts, which the two share.
        (r#"maxNumAttempts="0""#, r#"disabled="false""#, "true true"),
    ] {
        shows(
            &format!(
                r#"<answer name="a" {source}><mathInput name="i"/>x</answer><answer name="b" extend="$a" {written}/><p name="p">$a.i.disabled $b.i.disabled</p>"#
            ),
            expected,
        );
        shows(
            &format!(
                r#"<answer name="a" {source}>x</answer><answer name="b" extend="$a" {written}/><p name="p">$a.disabled $b.disabled</p>"#
            ),
            expected,
        );
    }
}

/// Written as a reference, on it or on what holds it, it follows that.
#[test]
fn a_disabled_read_from_a_value_follows_it() {
    for extend in [
        r#"<answer name="b" extend="$a" disabled="$k"/>"#,
        r#"<section disabled="$k"><answer name="b" extend="$a"/></section>"#,
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="k"/><answer name="a">x</answer>{extend}<p name="p">$a.disabled $b.disabled</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "false false");
        let k = doc.resolve_path("k").unwrap();
        let cell = doc.prop_cells(k, "value").unwrap()[0];
        doc.request(&[Request { cell, value: 1.0 }]);
        assert_eq!(text(&doc, "p"), "false true", "{extend}");
    }
}

#[test]
fn a_weight_written_on_an_extend_is_an_error() {
    let doc = load(r#"<answer name="a">x</answer><answer extend="$a" disabled weight="2"/>"#);
    let doc = doc.unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-e0083"), "{codes:?}");
}
