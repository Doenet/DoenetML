//! An attribute that holds a value of another type than it takes is read as
//! not written, with an error at the reference (VALUES-1.4,
//! DIAGNOSTICS-2.8, #3311), and a condition that holds one is false.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};

const GIVEN: &str = r#"<setup><number name="n">2</number><text name="t">true</text><boolean name="b">true</boolean><circle name="c"/><list name="l" type="math">1 2</list></setup>"#;
const MIX: &str = "doenet-w0203";

/// The text of a paragraph holding `body` in a pruned load and in a whole
/// one, and the codes of the document's errors.
fn shows(body: &str, text: &str, errors: &[&str]) {
    let source = format!("{GIVEN}<p name=\"p\">{body}</p>");
    for doc in [load(&source).unwrap(), load_unpruned(&source).unwrap()] {
        assert_eq!(common::text(&doc, "p"), text, "{body}");
        let mut found: Vec<&str> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        found.sort_unstable();
        assert_eq!(found, errors, "{body}");
    }
}

#[test]
fn an_attribute_that_holds_a_type_mix_is_as_not_written() {
    for (body, text) in [
        (r#"[<text hide="$n">a</text>]"#, "[a]"),
        (r#"[<text hide="$t">a</text>]"#, "[a]"),
        (r#"[<text hide="not $n">a</text>]"#, "[a]"),
        (r#"[<text hide="$b = 1">a</text>]"#, "[a]"),
        (r#"[<text hide="$c">a</text>]"#, "[a]"),
        (r#"<point coords="$l"/>"#, "(0, 0)"),
        (r#"<point x="$b" y="3"/>"#, "(0, 3)"),
    ] {
        shows(body, text, &[MIX]);
    }
}

#[test]
fn a_condition_that_holds_a_type_mix_shows_no_case() {
    for condition in ["not ($b = 1)", "$n", "$c", "not $c"] {
        let body = format!(
            r#"<conditionalContent><case condition="{condition}">A</case><else>B</else></conditionalContent>"#
        );
        shows(&body, "B", &[MIX]);
    }
}

#[test]
fn what_else_is_wrong_in_the_attribute_is_still_told() {
    let body = r#"<text hide="$n or $nada">a</text>"#;
    shows(body, "a", &["doenet-e0104", MIX]);
}
