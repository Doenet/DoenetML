//! An orbital diagram has no property `value`: a reference to it names
//! nothing, an error at the reference, and so does one to an atom's
//! diagram's; the diagram itself is read, extended and compared as before
//! (orbitalDiagram.no-value, DIAGNOSTICS-2.7, #5588).

use cells_core::testing::test_utils::load;

#[test]
fn a_value_named_is_an_error() {
    let doc = load(
        r#"<orbitalDiagram name="o" labels="1s">(u)</orbitalDiagram><atom name="n" symbol="H"/>
        <p name="p">[<text>$o.value</text>] [<text>$n.orbitalDiagram.value</text>]</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].contains("$o.value"), "{errors:?}");
    assert!(errors[1].contains("$n.orbitalDiagram.value"), "{errors:?}");
}

#[test]
fn the_diagram_is_read_as_before() {
    let doc = load(
        r#"<orbitalDiagram name="o" labels="1s">(u)</orbitalDiagram><orbitalDiagram name="e" extend="$o"/><orbitalDiagram name="c">$o</orbitalDiagram>
        <atom name="n" symbol="H"/><orbitalDiagram name="a" extend="$n.orbitalDiagram"/><boolean name="b">$o = $e</boolean>"#,
    )
    .unwrap();
    let text = |n: &str| doc.text_value(doc.cell(n, "value").unwrap());
    let one = r#"[{"orbitalText":"1s","boxes":["U"]}]"#;
    assert_eq!(text("e"), one);
    assert_eq!(text("c"), one);
    assert_eq!(text("a"), one);
    assert_eq!(doc.value("b", "value"), Some(1.0));
}
