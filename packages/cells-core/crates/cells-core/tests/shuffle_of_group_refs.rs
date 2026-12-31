//! A shuffle of references to groups moves the groups whole and draws
//! what they hold (LISTS-2.5, #3163).

use cells_core::testing::test_utils::load;

#[test]
fn a_shuffle_of_references_to_groups_draws_them() {
    let doc = load(
        r#"<setup><group name="g1"><text>a</text> <text>b</text></group><group name="g2"><text>c</text> <text>d</text></group></setup><p name="p"><shuffle name="sh2">$g1 $g2</shuffle></p><p name="q">$sh2.numItems</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
    assert!(shown == "a b, c d" || shown == "c d, a b", "{shown:?}");
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "2");
}

fn shown(doc: &str, name: &str) -> String {
    let doc = load(doc).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn groups_written_beside_the_shuffle_and_a_written_group() {
    let s = shown(
        r#"<group name="g1"><text>a</text> <text>b</text></group><p name="p"><shuffle>$g1 <group><text>c</text> <text>d</text></group></shuffle></p>"#,
        "p",
    );
    assert!(s == "a b, c d" || s == "c d, a b", "{s:?}");
}

#[test]
fn a_shuffle_draws_both_orders_over_variants() {
    let doc = r#"<setup><group name="g1"><text>a</text> <text>b</text></group><group name="g2"><text>c</text> <text>d</text></group><group name="g3"><text>e</text> <text>f</text></group></setup><p name="p"><shuffle>$g1 $g2 $g3</shuffle></p>"#;
    let s = shown(doc, "p");
    let mut parts: Vec<_> = s.split(", ").collect();
    parts.sort();
    assert_eq!(parts, ["a b", "c d", "e f"], "{s:?}");
}

#[test]
fn a_sort_of_references_to_groups_stays_an_error() {
    let doc = load(
        r#"<setup><group name="g"><math>3</math><math>4</math></group><group name="h"><math>1</math><math>2</math></group></setup><p name="p"><sort name="t">$g $h</sort></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error && d.message.contains("<group>")),
        "{:?}",
        doc.diagnostics()
    );
}

/// `$sh[1]` is the group its order puts first, whole, and a place past the
/// last item is an error with a blank.
#[test]
fn an_index_names_the_group_shown_there() {
    let sh = r#"<p name="p"><shuffle name="sh"><group><math>1</math> <math>2</math></group><group><math>3</math> <math>4</math></group><group><math>5</math> <math>6</math></group></shuffle></p>"#;
    let doc = format!(r#"{sh}<p name="q">$sh[1], $sh[2], $sh[3]</p>"#);
    let order = shown(&doc, "p");
    assert_eq!(shown(&doc, "q"), order);

    let doc = load(&format!(r#"{sh}<p name="q">[$sh[4]]</p>"#)).unwrap();
    let codes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["cells-no-entry"]);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("q").unwrap()),
        "[\u{ff3f}]"
    );
}
