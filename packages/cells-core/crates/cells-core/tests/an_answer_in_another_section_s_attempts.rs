//! An extend of an answer in a section with another `maxNumAttempts`
//! stops at that one, the two sharing one count (INHERITANCE-1.5, #3221).

mod common;

use cells_core::testing::test_utils::load;
use common::type_into;

const SHOWN: &str = r#"<p name="p">$a.numAttemptsLeft $e.numAttemptsLeft $a.numSubmissions|$a.disabled $e.disabled</p>"#;

fn submits(source: &str, steps: &[(&str, &str)]) {
    let mut doc = load(&format!("{source}{SHOWN}")).unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code.contains("-a0")),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    for (name, shown) in steps {
        if !name.is_empty() {
            let c = doc.resolve_path(name).unwrap();
            doc.act(c, "submitAnswer", &[]);
        }
        assert_eq!(doc.rendered_text(p), *shown, "after `{name}`");
    }
}

#[test]
fn it_goes_on_after_its_source_stops() {
    submits(
        r#"<section maxNumAttempts="1"><answer name="a">x</answer></section><section maxNumAttempts="3"><answer name="e" extend="$a"/></section>"#,
        &[
            ("", "1 3 0|false false"),
            ("a", "0 2 1|true false"),
            ("a", "0 2 1|true false"),
            ("e", "0 1 2|true false"),
            ("e", "0 0 3|true true"),
            ("e", "0 0 3|true true"),
        ],
    );
}

#[test]
fn it_stops_before_its_source() {
    submits(
        r#"<section maxNumAttempts="3"><answer name="a">x</answer></section><section maxNumAttempts="1"><answer name="e" extend="$a"/></section>"#,
        &[
            ("", "3 1 0|false false"),
            ("a", "2 0 1|false true"),
            ("a", "1 0 2|false true"),
            ("e", "1 0 2|false true"),
        ],
    );
}

#[test]
fn one_outside_any_section_has_no_limit() {
    submits(
        r#"<section maxNumAttempts="1"><answer name="a">x</answer></section><answer name="e" extend="$a"/>"#,
        &[("a", "0 ∞ 1|true false"), ("e", "0 ∞ 2|true false")],
    );
}

/// A copy is an answer of its own, with a count of its own.
#[test]
fn a_copy_counts_its_own() {
    submits(
        r#"<section maxNumAttempts="1"><answer name="a">x</answer></section><section maxNumAttempts="3"><answer name="e" copy="$a"/></section>"#,
        &[("a", "0 3 1|true false"), ("e", "0 2 1|true false")],
    );
}

/// Its input takes what a reader enters while its source's no longer does.
#[test]
fn its_input_is_open_while_it_is() {
    let mut doc = load(
        r#"<section maxNumAttempts="1"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></section><section maxNumAttempts="2"><answer name="e" extend="$a"/></section><p name="p">$mi.disabled $e.mi.disabled $mi $e.creditAchieved</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    let [a, e] = ["a", "e"].map(|n| doc.resolve_path(n).unwrap());
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(doc.rendered_text(p), "true false ＿ 0");
    type_into(&mut doc, "e.mi", "x");
    doc.act(e, "submitAnswer", &[]);
    assert_eq!(doc.rendered_text(p), "true true x 1");
}

/// `disableAfterCorrect` is the section's each stands in, too: one in a
/// section with it takes no submission after a correct one.
#[test]
fn each_stops_when_correct_as_its_own_section_says() {
    const A: &str =
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>"#;
    const E: &str = r#"<answer name="e" extend="$a"/>"#;
    for (source, wrong, right, stops) in [
        (
            format!("{A}<section disableAfterCorrect>{E}</section>"),
            "∞ ∞ 1|false false",
            "∞ ∞ 2|false true",
            "e",
        ),
        (
            format!("<section disableAfterCorrect>{A}</section>{E}"),
            "∞ ∞ 1|false false",
            "∞ ∞ 2|true false",
            "a",
        ),
    ] {
        let mut doc = load(&format!("{source}{SHOWN}")).unwrap();
        let p = doc.resolve_path("p").unwrap();
        for (typed, shown) in [("y", wrong), ("x", right)] {
            type_into(&mut doc, "mi", typed);
            let c = doc.resolve_path(stops).unwrap();
            doc.act(c, "submitAnswer", &[]);
            assert_eq!(doc.rendered_text(p), shown, "{source}");
        }
        let c = doc.resolve_path(stops).unwrap();
        doc.act(c, "submitAnswer", &[]);
        assert_eq!(doc.rendered_text(p), right, "{source}");
        assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
    }
}
