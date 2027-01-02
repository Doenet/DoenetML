//! A literal index into a math written as one number: an info where
//! something can give the math that entry, and an error where the DoenetML
//! proves nothing does (DIAGNOSTICS-2.2, DIAGNOSTICS-2.7, #5341).

mod common;

use cells_core::testing::test_utils::load;

/// The codes of the diagnostics about entries that `$a[2]`, read by a
/// paragraph beside `rest`, reports.
fn codes(rest: &str) -> Vec<&'static str> {
    let doc = load(&format!(
        r#"<setup><math name="a">5</math></setup>{rest}<p name="p">$a[2]</p>"#
    ))
    .unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| ["doenet-i0054", "cells-no-entry"].contains(c))
        .collect()
}

#[test]
fn an_info_where_something_writes_the_math() {
    for rest in [
        r#"<mathInput bindValueTo="$a"/>"#,
        r#"<updateValue target="$a" newValue="(1,2)"/>"#,
        r#"<graph><point>($a, 1)</point></graph>"#,
        r#"<setup><math name="m">$a+1</math></setup><mathInput bindValueTo="$m"/>"#,
        r#"<point name="P">($a, 1)</point><callAction target="$P" actionName="movePoint"/>"#,
        // Typed in a spreadsheet's cell.
        r#"<spreadsheet><cell>$a</cell></spreadsheet>"#,
        r#"<spreadsheet><row fixed><cell fixed="false">$a</cell></row></spreadsheet>"#,
        // In a case not shown yet.
        r#"<booleanInput name="b"/><conditionalContent condition="$b"><mathInput bindValueTo="$a"/></conditionalContent>"#,
    ] {
        assert_eq!(codes(rest), ["doenet-i0054"], "{rest}");
    }
}

#[test]
fn an_error_where_nothing_does() {
    for rest in [
        "",
        // Drawn nowhere, so not dragged.
        r#"<setup><point>($a, 1)</point></setup>"#,
        // Outside a graph, so not dragged.
        r#"<point>($a, 1)</point>"#,
        r#"<graph><point fixed>($a, 1)</point></graph>"#,
        r#"<spreadsheet><cell fixed>$a</cell></spreadsheet>"#,
        r#"<spreadsheet fixed><cell fixed="false">$a</cell></spreadsheet>"#,
        r#"<spreadsheet disabled><cell>$a</cell></spreadsheet>"#,
        r#"<setup><spreadsheet><cell>$a</cell></spreadsheet></setup>"#,
        r#"<setup><point name="Q">($a, 1)</point></setup><graph><point copy="$Q" fixed/></graph>"#,
    ] {
        assert_eq!(codes(rest), ["cells-no-entry"], "{rest}");
    }
}

/// An error is one at the reference, wherever it is written: the rest of
/// the document loads.
#[test]
fn an_error_leaves_the_rest_of_the_document() {
    for inside in [
        r#"<math>$a[2]+1</math>"#,
        r#"<point x="$a[2]" y="1"/>"#,
        r#"<mathInput bindValueTo="$a[2]"/>"#,
        r#"<math extend="$a[2]"/>"#,
        r#"<math copy="$a[2]"/>"#,
    ] {
        let doc = load(&format!(
            r#"<math name="a">5</math>{inside}<p name="p">hi</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "hi", "{inside}");
        let errors = (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-no-entry")
            .count();
        assert_eq!(errors, 1, "{inside}");
    }
}

/// The entry shows once the math has it.
#[test]
fn the_entry_shows_once_typed() {
    let mut doc = load(
        r#"<math name="a">x</math><mathInput name="i" bindValueTo="$a"/><p name="p">$a[2]</p>"#,
    )
    .unwrap();
    let i = doc.resolve_path("i").unwrap();
    let h = doc.parse_math("(1,2)").unwrap();
    doc.act(i, "updateImmediateValue", &[h]);
    doc.act(i, "updateValue", &[]);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2");
}

/// A math of one reference has the entries of what that is written with: a
/// text's as math, a number's and a coordinate's none (#5378).
#[test]
fn a_math_made_from_what_is_written() {
    for (rest, code) in [
        (
            r#"<text name="u">5</text><math name="c">$u</math>"#,
            Some("cells-no-entry"),
        ),
        (
            r#"<text name="u">(1,2)</text><math name="c">$u</math>"#,
            None,
        ),
        (
            r#"<number name="u">5</number><math name="c">$u</math>"#,
            Some("cells-no-entry"),
        ),
        (
            r#"<math name="u">5</math><math name="c">$u</math>"#,
            Some("cells-no-entry"),
        ),
        (
            r#"<point name="u">(5,1)</point><math name="c">$u.x</math>"#,
            Some("cells-no-entry"),
        ),
        (
            r#"<graph><point name="u">(5,1)</point></graph><math name="c">$u.x</math>"#,
            Some("doenet-i0054"),
        ),
        (
            r#"<text name="u">5</text><textInput><text>$u</text></textInput><math name="c">$u</math>"#,
            Some("doenet-i0054"),
        ),
        (
            r#"<math name="u">5</math><mathInput bindValueTo="$u"/><math name="c">$u</math>"#,
            Some("doenet-i0054"),
        ),
    ] {
        let doc = load(&format!(r#"{rest}<p name="p">$c[2]</p>"#)).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter().map(|d| d.code))
            .filter(|c| ["doenet-i0054", "cells-no-entry"].contains(c))
            .collect();
        assert_eq!(found, Vec::from_iter(code), "{rest}");
    }
}

/// A math computed from single values has no entries, as one written as a
/// number has none (#5378).
#[test]
fn of_an_expression_of_single_values() {
    let made = r#"<math name="b">2</math><number name="c">3</number>"#;
    let of = |rest: &str, math: &str| {
        let doc = load(&format!(
            r#"{made}{rest}<math name="m">{math}</math><p>$m[2]</p>"#
        ))
        .unwrap();
        (doc.diagnostics().iter())
            .map(|d| d.code)
            .filter(|c| ["doenet-i0054", "cells-no-entry"].contains(c))
            .collect::<Vec<_>>()
    };
    for math in ["$b+1", "2$b", "$b^$c+$c$b"] {
        assert_eq!(of("", math), ["cells-no-entry"], "{math}");
        let input = r#"<mathInput bindValueTo="$b"/>"#;
        assert_eq!(of(input, math), ["doenet-i0054"], "{math}");
    }
    assert_eq!(of(r#"<mathInput name="i"/>"#, "$i+1"), ["doenet-i0054"]);
    // An operation has none whatever it is of.
    let pair = r#"<math name="t">(1,2)</math>"#;
    for math in ["$t+(1,1)", "2$t", "$t/2", "$t $t", "sin($b)"] {
        assert_eq!(of(pair, math), ["cells-no-entry"], "{math}");
    }
    // One that may have entries says nothing.
    for math in ["$t^T", "$t'", "+$t"] {
        assert!(of(pair, math).is_empty(), "{math}");
    }
}

/// An operation simplified may come to a tuple, where it is or in what is
/// made from it.
#[test]
fn of_an_operation_simplified() {
    let doc = load(
        r#"<math name="t">(1,2)</math><math name="m">2$t</math><math name="a" simplify>2$t</math><math name="b" extend="$m" simplify/><math name="c" simplify>$m</math><p name="p">$a[2] $b[2] $c[2]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().all(|d| d.code != "cells-no-entry"));
    assert_eq!(common::text(&doc, "p"), "4 4 4");
}
