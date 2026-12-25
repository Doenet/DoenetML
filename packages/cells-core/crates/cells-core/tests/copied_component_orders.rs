//! A linked copy of a `<shuffle>` or `<sort>` of components (LISTS-2.5):
//! the same components in the same order, never the positions that are its
//! entries (REFERENCES-1.3, REFERENCES-1.9).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// `<section name="p">` of `body`, with what its diagnostics say.
fn of(body: &str) -> (Document, Vec<String>) {
    let doc = load(&format!(r#"<section name="p">{body}</section>"#))
        .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    let said = doc
        .diagnostics()
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                cells_core::DiagnosticKind::Error | cells_core::DiagnosticKind::Warning
            )
        })
        .map(|d| d.message.clone())
        .collect();
    (doc, said)
}

/// The text of `body`, split at `|`.
fn parts(body: &str) -> Vec<String> {
    let (doc, said) = of(body);
    assert!(said.is_empty(), "{body}: {said:?}");
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    text.split('|').map(str::to_string).collect()
}

const FOUR: &str = r#"<shuffle name="s"><p>V</p><p>C</p><p>D</p><p>E</p></shuffle>"#;

#[test]
fn a_copied_container_holds_the_order_it_copies() {
    for (container, copy) in [
        ("group", r#"$g"#),
        ("group", r#"<group extend="$g"/>"#),
        ("section", r#"<section extend="$g"/>"#),
        ("problem", r#"<problem extend="$g"/>"#),
    ] {
        let body = format!(r#"<{container} name="g">{FOUR}</{container}>|{copy}"#);
        let shown = parts(&body);
        assert_eq!(shown[0].len(), 4, "{body}: {shown:?}");
        assert_eq!(shown[0], shown[1], "{body}");
    }
    let shown = parts(
        r#"<group name="g"><tabular><shuffle><row><cell>a</cell></row><row><cell>b</cell></row></shuffle></tabular></group>|<group extend="$g"/>"#,
    );
    assert_eq!(shown[0], shown[1]);
    assert!(shown[0].contains('a') && shown[0].contains('b'));
}

#[test]
fn an_order_is_copied_itself() {
    let shown = parts(&format!(
        r#"{FOUR}|$s|<shuffle name="t" extend="$s"/>|<shuffle extend="$t"/>|$t|<conditionalContent condition="true">$s</conditionalContent>"#
    ));
    assert!(shown.iter().all(|x| *x == shown[0]), "{shown:?}");
    // A copy draws for itself, the same components (COPIES-1.1).
    let shown = parts(&format!(r#"{FOUR}|<shuffle copy="$s"/>"#));
    let mut letters: Vec<char> = shown[1].chars().collect();
    letters.sort_unstable();
    assert_eq!(letters, ['C', 'D', 'E', 'V']);
    // Groups of several, each kept whole; one through a copied section.
    let shown = parts(
        r#"<shuffle name="s"><group><p>V</p><p>C</p></group><group><p>D</p><p>E</p></group></shuffle>|$s"#,
    );
    assert_eq!(shown[0], shown[1]);
    let shown = parts(&format!(
        r#"<section name="g">{FOUR}</section>|<section name="h" extend="$g"/>|$h.s"#
    ));
    assert_eq!([&shown[1], &shown[2]], [&shown[0], &shown[0]]);
}

#[test]
fn an_order_of_components_has_no_value() {
    let (doc, said) = of(&format!(r#"{FOUR}|<text>$s</text>|<text>a $s b</text>"#));
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    assert!(text.ends_with("|\u{ff3f}|a \u{ff3f} b"), "{text}");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].contains("has no value a <text> can show"),
        "{said:?}"
    );
    // A list of one holds what it shows, in its order.
    let shown = parts(&format!(
        r#"{FOUR}|<list>$s</list>|<list extend="$s"/>|<list name="l">$s<p>F</p></list>|$l[5]"#
    ));
    assert_eq!([&shown[1], &shown[2]], [&shown[0], &shown[0]]);
    assert_eq!(shown[3], format!("{}F", shown[0]));
    assert_eq!(shown[4], "F");
}

/// A copy's inputs are its original's: typing in one shows in the other.
#[test]
fn a_copys_inputs_are_its_originals() {
    let (mut doc, _) = of(
        r#"<section name="g"><shuffle><p>V <mathInput name="mi"/></p><p>C</p></shuffle></section><section name="h" extend="$g"/>"#,
    );
    common::type_into(&mut doc, "h.mi", "7");
    for name in ["g", "h"] {
        let text = doc.rendered_text(doc.resolve_path(name).unwrap());
        assert!(text.contains("V 7"), "{name}: {text}");
    }
}
