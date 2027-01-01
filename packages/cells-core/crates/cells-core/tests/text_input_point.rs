//! A text input whose value is a point shows the point's text, and an
//! entry is read back as a point: a tuple of its dimension writes it,
//! anything else is refused and the point kept (COPIES-1.10, #4979; ADR
//! 0076 §4, amended).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_text_input_bound_to_a_point_shows_and_writes_it() {
    for body in [
        r#"<textInput name="a">$P</textInput>"#,
        r#"<textInput name="a" copy="$ti">$P</textInput>"#,
        r#"<textInput name="a" bindValueTo="$P"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<point name="P">(8,9)</point><textInput name="ti" prefill="hi"/><p name="q">$a.value|$P</p>{body}"#
        ))
        .unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells-")),
            "{body}"
        );
        assert_eq!(text(&doc, "q"), "(8, 9)|(8, 9)", "{body}");
        let a = doc.resolve_path("a").unwrap();
        let enter = |doc: &mut cells_core::Document, typed: &str| {
            let id = doc.typed_text(typed);
            doc.act(a, "updateImmediateValue", &[id]);
            doc.act(a, "updateValue", &[])
        };
        let out = enter(&mut doc, "(3,4)");
        assert!(out.dropped.is_empty(), "{body}");
        assert_eq!(text(&doc, "q"), "(3, 4)|(3, 4)", "{body}");
        for refused in ["(1,2,3)", "x", "hello"] {
            let out = enter(&mut doc, refused);
            assert!(!out.dropped.is_empty(), "{body} {refused}");
            assert_eq!(text(&doc, "q"), "(3, 4)|(3, 4)", "{body} {refused}");
        }
    }
}

/// A text or a list attribute written with no value is an error at it,
/// read as not written (ATTRIBUTES-1.1, #5065).
#[test]
fn a_text_attribute_with_no_value_is_an_error_read_as_not_written() {
    let doc = load(
        r#"<textInput name="ti" prefill/><p name="p">[$ti]</p><matchesPattern name="m" pattern="x" parameters>x</matchesPattern>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "[]");
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.attribute.clone())
        .collect();
    assert_eq!(
        errors,
        [Some("prefill".to_string()), Some("parameters".to_string())]
    );
}

/// So is an attribute a module declares, but a boolean, and an
/// `<indexOf>`'s `target`, which then finds nothing.
#[test]
fn a_modules_attribute_with_no_value_keeps_its_default() {
    let doc = load(
        r#"<module name="m"><moduleAttributes><number name="n">1</number><text name="t">a</text><boolean name="b">false</boolean></moduleAttributes><p name="p">$n $t $b</p></module><module name="c" copy="$m" n t b/><p name="q"><indexOf target>1 2</indexOf></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "c.p"), "1 a true");
    assert_eq!(text(&doc, "q"), "0");
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.attribute.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(errors, ["n", "t", "target"]);
}
