//! A matching whose every premise is hidden for good is a warning at it, and
//! one whose premises a value a reader can change hides an info at load
//! (matching.diagnostics, DIAGNOSTICS-2.9, #5869).

use cells_core::testing::test_utils::load;

const HIDDEN: &str = "doenet-w0241";
const MAY_HIDE: &str = "cells-matching-premises-may-hide";

/// The diagnostics on hidden premises of a matching of `premises`, after
/// `before`.
fn said(before: &str, premises: &str) -> Vec<&'static str> {
    let doc = load(&format!(
        r#"{before}<matching><label>x</label><shortDescription>s</shortDescription>{premises}<response>1</response></matching>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter_map(|d| [HIDDEN, MAY_HIDE].into_iter().find(|&c| d.code == c))
        .collect()
}

#[test]
fn hidden_for_good_is_a_warning() {
    for (before, premises) in [
        ("", "<premise hide>a</premise>"),
        (
            "",
            r#"<premise hide="true">a</premise><premise hide>b</premise>"#,
        ),
        (
            "",
            "<match><premise hide>a</premise><response>2</response></match>",
        ),
        (
            r#"<boolean name="t">true</boolean>"#,
            r#"<premise hide="$t">a</premise>"#,
        ),
        (
            r#"<setup><premise name="e" hide>a</premise></setup>"#,
            r#"<premise extend="$e"/>"#,
        ),
    ] {
        assert_eq!(said(before, premises), [HIDDEN], "{before}{premises}");
    }
}

#[test]
fn hidden_by_what_can_change_is_an_info() {
    let input = r#"<booleanInput name="b"/>"#;
    let written = r#"<boolean name="b">false</boolean><updateValue target="$b" newValue="true"/>"#;
    let through = r#"<booleanInput name="a"/><boolean name="b">not $a</boolean>"#;
    for before in [input, written, through] {
        for premises in [
            r#"<premise hide="$b">a</premise>"#,
            r#"<premise hide="$b">a</premise><premise hide>b</premise>"#,
            r#"<premise hide="$b">a</premise><premise hide="$b">b</premise>"#,
        ] {
            assert_eq!(said(before, premises), [MAY_HIDE], "{before}{premises}");
        }
    }
}

#[test]
fn nothing_where_one_always_shows() {
    let input = r#"<booleanInput name="b"/>"#;
    for (before, premises) in [
        ("", "<premise>a</premise><premise hide>b</premise>"),
        ("", r#"<premise hide="false">a</premise>"#),
        (
            r#"<boolean name="t">false</boolean>"#,
            r#"<premise hide="$t">a</premise>"#,
        ),
        (
            input,
            r#"<premise hide="$b">a</premise><premise>b</premise>"#,
        ),
        (
            input,
            r#"<premise hide="$b">a</premise><premise hide="not $b">b</premise>"#,
        ),
        (
            input,
            r#"<premise hide="!($b)">a</premise><premise hide="$b">b</premise>"#,
        ),
    ] {
        assert!(said(before, premises).is_empty(), "{before}{premises}");
    }
}
