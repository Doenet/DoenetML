//! A container's display settings are those of what is in it, at every level
//! (INHERITANCE-1.5, #3214): in place of the usual ones only, never of what
//! is written on it or its source, nor of a reference elsewhere.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// The text of `<div name="d">` around `source`, which has no diagnostic.
fn shown(source: &str) -> String {
    let doc = load(&format!(r#"<div name="d">{source}</div>"#)).unwrap();
    let said: Vec<_> = doc.diagnostics().iter().map(|d| &d.message).collect();
    assert!(said.is_empty(), "{source}: {said:?}");
    text(&doc, "d")
}

const N: &str = r#"<number name="n">3.14159265</number>"#;

#[test]
fn what_is_in_a_container_shows_by_its_settings() {
    for (container, end) in [
        ("section", "section"),
        ("div", "div"),
        ("group", "group"),
        ("ol", "ol"),
        (
            r#"conditionalContent condition="true""#,
            "conditionalContent",
        ),
        (r#"repeat for="1" valueName="v""#, "repeat"),
    ] {
        let li = if end == "ol" {
            ["<li>", "</li>"]
        } else {
            [""; 2]
        };
        let source = format!(
            r#"<{container} displayDigits="5">{}<number>3.14159265</number>{}</{end}>"#,
            li[0], li[1]
        );
        assert_eq!(shown(&source), "3.1416", "{container}");
    }
    let nested = format!(r#"<div displayDigits="5"><div displayDecimals="1">{N}</div></div>"#);
    assert_eq!(shown(&nested), "3.1", "digits and decimals are one");
    let padded = r#"<p displayDigits="4" padZeros><number>3</number></p>"#;
    assert_eq!(shown(padded), "3.000");
}

#[test]
fn a_text_of_it_is_as_it_shows() {
    assert_eq!(
        shown(&format!(
            r#"<p displayDigits="5">{N} $n.text <text>$n</text> <text>$n.</text></p>"#
        )),
        "3.1416 3.1416 3.1416 3.1416."
    );
    assert_eq!(
        shown(r#"<p displayDigits="5"><math name="m">3.14159265x</math> $m.text $m.latex</p>"#),
        "3.1416 x 3.1416 x 3.1416 x"
    );
    assert_eq!(
        shown(
            r#"<p displayDigits="5"><list name="l">1.23456789 2</list> <text>$l</text> <text>$l[1]</text></p>"#
        ),
        "1.2346, 2 1.2346, 2 1.2346"
    );
}

/// A text of a repeat's value shows as the value does, by what the repeat or
/// a container around it writes.
#[test]
fn a_text_of_a_repeats_value_is_as_it_shows() {
    let body = "$v <text>$v</text> <text>$v.</text>";
    for repeat in [
        r#"<repeat for="1.23456789" valueName="v""#,
        r#"<repeatForSequence from="1.23456789" length="1" valueName="v""#,
        r#"<repeatForSequence type="math" from="1.23456789" length="1" valueName="v""#,
    ] {
        let end = if repeat.contains("Sequence") {
            "repeatForSequence"
        } else {
            "repeat"
        };
        for source in [
            format!(r#"{repeat} displayDigits="5">{body}</{end}>"#),
            format!(r#"<div displayDigits="5">{repeat}>{body}</{end}></div>"#),
            format!(r#"<div displayDecimals="1">{repeat} displayDigits="5">{body}</{end}></div>"#),
        ] {
            assert_eq!(shown(&source), "1.2346 1.2346 1.2346.", "{source}");
        }
        let usual = format!("{repeat}>{body}</{end}>");
        assert_eq!(shown(&usual), "1.23 1.23 1.23.", "{usual}");
    }
    let named = format!(
        r#"<repeatForSequence length="1" displayDigits="5">{N} $n.text <text>$n</text></repeatForSequence>"#
    );
    assert_eq!(shown(&named), "3.1416 3.1416 3.1416");
}

#[test]
fn what_is_written_on_it_or_its_source_wins() {
    assert_eq!(
        shown(
            r#"<setup><number name="s" displayDigits="2">3.14159265</number></setup><p displayDecimals="5"><number name="o" displayDigits="4">3.14159265</number> $o.text $s</p>"#
        ),
        "3.142 3.142 3.1"
    );
    // A tag's own digits, not the usual ones (INHERITANCE-1.8).
    assert_eq!(
        shown(r#"<p displayDigits="2"><round numDecimals="4">3.14159265</round></p>"#),
        "3.1416"
    );
}

#[test]
fn a_reference_takes_its_own_containers_not_its_sources() {
    assert_eq!(
        shown(&format!(
            r#"<div displayDigits="5">{N}</div> $n <div displayDigits="2">$n</div>"#
        )),
        "3.1416 3.14 3.1"
    );
    // A copy of the container brings what it writes; its own wins.
    assert_eq!(
        shown(&format!(
            r#"<div name="c" displayDigits="5">{N}</div> <div copy="$c"/> <div copy="$c" displayDigits="2"/>"#
        )),
        "3.1416 3.1416 3.1"
    );
}

/// One a value that can change gives is refused in words, never left out in
/// silence.
#[test]
fn one_a_value_gives_is_refused() {
    let doc = load(
        r#"<mathInput name="k" prefill="4"/><p name="p" displayDigits="$k"><number>3.14159</number></p>"#,
    )
    .unwrap();
    let refused = (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported-attribute");
    assert!(refused, "{:?}", doc.diagnostics());
}
