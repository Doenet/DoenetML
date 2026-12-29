//! A `<function>` through the points a list, a repeat or a collect gives, or
//! whose extrema one does: each point the list has, as many as it has now.

mod common;

use cells_core::testing::{reference, test_utils::load};
use common::{set, text};

const COUNTED: &str =
    r#"to="$n" valueName="v"><point name="P">($v, $v^2)</point></repeatForSequence>"#;

#[test]
fn a_function_goes_through_each_point_a_list_has() {
    let repeat = format!(r#"<repeatForSequence name="r" {COUNTED}"#);
    let sources = [
        repeat.clone(),
        format!(r#"{repeat}<collect name="c" componentType="point" from="$r"/>"#),
        format!(r#"{repeat}<list name="l" type="point">$r</list>"#),
        format!(r#"{repeat}<list name="m" type="point">$r (100,1)</list>"#),
    ];
    for (source, name) in sources.iter().zip(["$r", "$c", "$l", "$m"]) {
        let mut doc = load(&format!(
            r#"<setup>{source}<function name="f" through="(0,5) {name}"/></setup><mathInput name="n" prefill="3"><label>n</label></mathInput>
            <p name="p"><number>$$f(0)</number>|<number>$$f(1)</number>|<number>$$f(3)</number>|<number>$$f(20)</number></p>"#
        ))
        .unwrap();
        // Any info is at a parameter a reader enters (DIAGNOSTICS-2.9).
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code == "cells-parameter-may-empty"),
            "{:?}",
            doc.diagnostics()
        );
        let at = |doc: &cells_core::Document| text(doc, "p");
        assert!(at(&doc).starts_with("5|1|9|"), "{name}: {}", at(&doc));
        // More than the load read, up to what a function can hold.
        for n in [20.0, 47.0] {
            set(&mut doc, "n", "value", n);
            assert_eq!(at(&doc), "5|1|9|400", "{name} {n}");
            assert_eq!(reference::check(&doc), None);
        }
        // No further: the count is refused, not a curve through some.
        common::set_unchecked(&mut doc, "n", "value", 80.0);
        assert_eq!(common::v(&doc, "n", "value"), 47.0, "{name}");
        assert_eq!(at(&doc), "5|1|9|400", "{name}");
        set(&mut doc, "n", "value", 3.0);
        assert!(at(&doc).starts_with("5|1|9|"), "{name}: {}", at(&doc));
        set(&mut doc, "n", "value", 0.0);
        assert!(at(&doc).starts_with("5|"), "{name}: {}", at(&doc));
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn extrema_and_named_lists_of_points_are_given_whole() {
    for (given, shown) in [
        (
            r#"<list name="c" type="point">(1,2) (3,6) (5,1)</list><function name="f" through="$c"/>"#,
            "2|5|6|-14",
        ),
        (
            r#"<list name="c" type="point">(1,2) (3,6) (5,1)</list><function name="f" maxima="$c"/>"#,
            "2|1|6|-8",
        ),
        (
            r#"<polygon name="c" vertices="(1,2) (3,6) (5,1)"/><function name="f" through="$c.vertices"/>"#,
            "2|5|6|-14",
        ),
        (
            r#"<function name="c">x^3-3x</function><function name="f" through="$c.extrema"/>"#,
            "-2|-4|-6|-16",
        ),
        // One of them missing: a blank (VALUES-2.3).
        (
            r#"<mathInput name="i"/><list name="c" type="point">(1,2) ($i,6) (5,1)</list><function name="f" through="$c"/>"#,
            "＿|＿|＿|＿",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup>{given}</setup><p name="p"><number>$$f(1)</number>|<number>$$f(2)</number>|<number>$$f(3)</number>|<number>$$f(8)</number></p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shown, "{given}");
    }
}

/// Which point a slope is of is not known where a list of a live length
/// comes before it: refused, not given to another.
#[test]
fn slopes_after_a_list_of_a_live_length_are_refused() {
    for (through, refused) in [("$r (100,1)", true), ("(0,5) $r", false)] {
        let doc = load(&format!(
            r#"<setup><mathInput name="n" prefill="3"/><repeatForSequence name="r" {COUNTED}<function name="f" through="{through}" throughSlopes="1 2"/></setup><p name="p">$$f(1)</p>"#
        ))
        .unwrap();
        let says = |d: &cells_core::Diagnostic| d.message.contains("throughSlopes");
        assert_eq!(doc.diagnostics().iter().any(says), refused, "{through}");
    }
}

/// More points at the load than a function can hold: an error at it.
#[test]
fn more_points_than_a_function_holds_is_an_error() {
    let doc = load(&format!(
        r#"<setup><mathInput name="n" prefill="80"/><repeatForSequence name="r" {COUNTED}<function name="f" through="$r"/></setup><p name="p">$$f(1)</p>"#
    ))
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).any(|d| d.kind == cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}
