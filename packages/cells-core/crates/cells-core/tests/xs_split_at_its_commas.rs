//! A point's `xs` with a comma outside brackets is split at its commas,
//! and then not at its spaces (LISTS-1.6, #5771): `xs="$a+$b, $b"` is two
//! coordinates, where it was refused.

use cells_core::Document;
use cells_core::testing::request_prop as request;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn errors(doc: &Document) -> Vec<String> {
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect()
}

#[test]
fn commas_split_and_spaces_then_join() {
    let doc = load(
        r#"<setup><number name="n1">3</number><number name="n2">4</number><math name="m1">x</math></setup>
<p name="q"><point xs="$n1+$n2, $n2 $m1"/></p>
<p name="r"><point xs="1, 2"/> <point xs="1 ,2,  3"/> <point xs="(1+2), 5"/></p>
<p name="p"><point xs="$n1-$n2 $n1$m1"/>|<point xs="$n1 -$n2"/></p>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    assert_eq!(shown(&doc, "q"), "(7, 4 x)");
    assert_eq!(shown(&doc, "r"), "(1, 2) (1, 2, 3) (3, 5)");
    // Without a comma, spaces split as before.
    assert_eq!(shown(&doc, "p"), "(-1, 3 x)|(3, -4)");
}

#[test]
fn coordinates_split_at_commas_take_a_drag() {
    let mut doc = load(r#"<graph><point name="P" xs="1, 2"/></graph><p name="p">$P</p>"#).unwrap();
    request(&mut doc, "P.x", 5.0);
    assert_eq!(shown(&doc, "p"), "(5, 2)");
}

#[test]
fn an_empty_entry_is_refused() {
    let doc = load(r#"<p><point xs="1,,2"/></p>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-bad-attribute-value"),
        "{:?}",
        errors(&doc)
    );
}
