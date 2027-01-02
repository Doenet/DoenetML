//! A container's display settings are those of what is in it, at every level
//! (INHERITANCE-1.5, #3214): in place of the usual ones only, never of what
//! is written on it or its source, nor of a reference elsewhere.

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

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

/// What is in a container follows a setting a value gives it, where it is
/// read and in a text; a copy of the container too.
#[test]
fn what_a_value_gives_is_followed() {
    for body in [
        r#"<number>1.23456789</number>"#,
        r#"<math>1.23456789</math>"#,
        r#"<setup><number name="a">1.23456789</number></setup>$a"#,
        r#"<number name="a">1.23456789</number><setup><text name="t">$a</text></setup>"#,
        r#"<text><number>1.23456789</number></text>"#,
        r#"<setup><math name="a">1.23456789</math></setup><text>$a</text>"#,
        r#"<setup><number name="a">1.23456789</number></setup>$a.text"#,
        r#"<setup><math name="a">1.23456789</math></setup>$a.latex"#,
        r#"<list>1.23456789</list>"#,
        r#"<text><list>1.23456789</list></text>"#,
        r#"<repeat for="1.23456789" valueName="v">$v</repeat>"#,
        r#"<repeat for="1.23456789" valueName="v"><text>$v</text></repeat>"#,
        r#"<sum>1 0.23456789</sum>"#,
    ] {
        for container in ["div", "span", "group"] {
            let source = format!(
                r#"<mathInput name="k" prefill="5"/><{container} name="c" displayDigits="$k">{body}</{container}><{container} name="d" copy="$c"/>"#
            );
            let mut doc = load(&source).unwrap();
            let refused: Vec<_> = (doc.diagnostics().iter())
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .map(|d| &d.message)
                .collect();
            assert!(refused.is_empty(), "{source}: {refused:?}");
            for (typed, shown) in [("5", "1.2346"), ("2", "1.2"), ("", "1.23"), ("3", "1.23")] {
                type_into(&mut doc, "k", typed);
                for name in ["c", "d"] {
                    assert_eq!(text(&doc, name), shown, "{source} {name} {typed}");
                }
            }
        }
    }
}

/// While a container's own is no value it is as if not written: what is
/// around it says.
#[test]
fn a_blank_one_leaves_it_to_the_container_around_it() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="2"/><div displayDigits="5"><div name="d" displayDigits="$k"><number name="n">1.23456789</number> <text>$n</text></div></div>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "d"), "1.2 1.2");
    type_into(&mut doc, "k", "");
    assert_eq!(text(&doc, "d"), "1.2346 1.2346");
}

/// Each other setting, and one that is true or false.
#[test]
fn each_setting_may_be_given() {
    for (setting, v, other, a, b) in [
        (r#"displayDecimals="$k""#, "1", "3", "1.2 0", "1.235 0"),
        (
            r#"displaySmallAsZero="$k""#,
            "2",
            "0",
            "0 0",
            "1.23 1 * 10^(-20)",
        ),
        (
            r#"displayDigits="3" padZeros="$k=1""#,
            "1",
            "2",
            "1.23 0.00",
            "1.23 0",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="k" prefill="{v}"/><div name="d" {setting}><number>1.23456789</number> <number>0.00000000000000000001</number></div>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "d"), a, "{setting}");
        type_into(&mut doc, "k", other);
        assert_eq!(text(&doc, "d"), b, "{setting}");
    }
}

/// The echo that holds it is no property: the current core has none.
#[test]
fn it_is_read_by_no_reference() {
    let doc = load(r#"<math name="k">4</math><div name="d" displayDigits="$k">a</div><p name="p">$d.displayDigits</p>"#).unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0106"));
}

/// A graph's too, whose own echo of them a reference reads.
#[test]
fn a_graphs_are_those_of_what_is_in_it() {
    for (body, name) in [
        (r#"<point name="P">(1.23456789,2)</point>"#, "P"),
        (r#"<text name="P"><number>1.23456789</number></text>"#, "P"),
        (
            r#"<point name="P">(1.23456789,2)<label name="L">$P</label></point>"#,
            "L",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="k" prefill="5"/><graph displayDigits="$k">{body}</graph>"#
        ))
        .unwrap();
        for (typed, shown) in [("5", "1.2346"), ("2", "1.2"), ("", "1.23")] {
            type_into(&mut doc, "k", typed);
            let got = text(&doc, name);
            let got = got.trim_start_matches('(').split(',').next().unwrap();
            assert_eq!(got.trim_end_matches(')'), shown, "{body} {typed}");
        }
    }
}
