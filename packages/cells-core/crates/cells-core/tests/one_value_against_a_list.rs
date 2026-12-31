//! One value compared with, or ordered against, a list (LISTS-1.7,
//! #3311): said at load, at the list, by what the list holds as written.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// The (kind, code) of each diagnostic of `src` about a list compared
/// with one value.
fn said(src: &str) -> Vec<(DiagnosticKind, &'static str)> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-list-"))
        .map(|d| (d.kind, d.code))
        .collect()
}

fn in_boolean(condition: &str) -> String {
    format!(
        r#"<mathInput name="i"/><mathInput name="n" prefill="2"/><setup><sequence name="three" length="3"/><list name="one">4</list></setup><p name="p"><boolean>{condition}</boolean></p>"#
    )
}

const NEVER: (DiagnosticKind, &str) = (DiagnosticKind::Error, "cells-list-never-equal");

#[test]
fn a_list_of_several_or_none_is_an_error_and_of_one_works() {
    for condition in [
        "$i = $three",
        "<list>5 6</list> = $i",
        "$i != <list>5 6</list>",
        "$i = <list/>",
        "$i = 3 or $i = <list>7 8</list>",
        "$i < <list>5 6</list>",
        "$i <= <list/>",
        // A count that can change, never one.
        r#"$i = <list>1 2 <sequence length="$n"/></list>"#,
    ] {
        assert_eq!(said(&in_boolean(condition)), [NEVER], "{condition}");
    }
    for condition in [
        "$i = $one",
        "$i = <list>4</list>",
        "$i < <list>4</list>",
        "$i elementof $three",
    ] {
        assert!(said(&in_boolean(condition)).is_empty(), "{condition}");
    }
}

#[test]
fn a_count_that_can_change_and_may_be_one_is_an_info() {
    assert_eq!(
        said(&in_boolean(r#"$i = <list><sequence length="$n"/></list>"#)),
        [(DiagnosticKind::Info, "cells-list-may-be-one")]
    );
    // A math input beside a number is no list.
    assert!(said(&in_boolean("$i = 1")).is_empty());
}

/// A reference in a list written in the condition is one item, unless
/// it names a list.
#[test]
fn a_reference_in_a_written_list_is_one_item() {
    assert!(said(&in_boolean("$i = <list>$n</list>")).is_empty());
    assert_eq!(said(&in_boolean("$i = <list>$n $n</list>")), [NEVER]);
    assert_eq!(said(&in_boolean("$i = <list>$one 5</list>")), [NEVER]);
}

/// What isn't surely one value is not this rule's: a list input, a text.
#[test]
fn a_list_input_or_a_text_beside_a_list_is_no_mismatch() {
    assert!(
        said(r#"<mathInput name="i" list/><p><boolean>$i = <list>1 2</list></boolean></p>"#)
            .is_empty()
    );
    assert!(
        said(r#"<textInput name="t"/><p><boolean>$t = <list type="text">a b</list></boolean></p>"#)
            .is_empty()
    );
}

/// The error suggests `<mathInput list>` where the one value is a plain
/// math input, and its box follows the `<boolean>`.
#[test]
fn beside_a_plain_math_input_it_suggests_a_list_input() {
    let doc = load(&in_boolean("$i = <list>5 6</list>")).unwrap();
    let d = (doc.diagnostics().iter())
        .find(|d| d.code == "cells-list-never-equal")
        .unwrap();
    assert!(d.message.contains("<mathInput list>"), "{}", d.message);
    let boxes = doc.error_boxes();
    assert_eq!(boxes.len(), 1);
    assert_eq!(
        doc.component_type(boxes[0].at),
        cells_core::components::ComponentType::Boolean
    );
}

/// With `matchPartial` what is said follows from the credit the award can
/// earn: a warning, an info where another award or a part joined by `or`
/// can give it all, nothing under `not` or with `!=`.
#[test]
fn with_match_partial_it_follows_from_the_credit() {
    use DiagnosticKind::{Info, Warning};
    let answer = |awards: &str| format!(r#"<mathInput name="i"/><answer>{awards}</answer>"#);
    let first = "<award><when matchPartial>$i = <list>1 2</list></when></award>";
    for (awards, kind) in [
        (first.to_string(), Some(Warning)),
        (
            format!("{first}<award><when>$i = 7</when></award>"),
            Some(Info),
        ),
        (
            format!(r#"{first}<award credit="0.5"><when>$i = 7</when></award>"#),
            Some(Warning),
        ),
        (
            "<award><when matchPartial>$i = <list>1 2</list> or $i = 7</when></award>".to_string(),
            Some(Info),
        ),
        (
            "<award><when matchPartial>$i = <list>1 2</list> and $i = 1</when></award>".to_string(),
            Some(Warning),
        ),
        (
            "<award><when matchPartial>not ($i = <list>1 2</list>)</when></award>".to_string(),
            None,
        ),
        (
            "<award><when matchPartial>$i != <list>1 2</list></when></award>".to_string(),
            None,
        ),
    ] {
        let expected: Vec<_> = (kind.iter())
            .map(|&kind| (kind, "cells-list-part-of-the-credit"))
            .collect();
        assert_eq!(said(&answer(&awards)), expected, "{awards}");
    }
}

/// A sequence whose length a reader enters may hold one value.
#[test]
fn a_sequence_of_a_length_a_reader_enters_is_an_info() {
    let src = r#"<mathInput name="i"/><mathInput name="n" prefill="2"/><setup><sequence name="s" length="$n"/></setup><p><boolean>$i = $s</boolean></p>"#;
    assert_eq!(said(src), [(DiagnosticKind::Info, "cells-list-may-be-one")]);
}
