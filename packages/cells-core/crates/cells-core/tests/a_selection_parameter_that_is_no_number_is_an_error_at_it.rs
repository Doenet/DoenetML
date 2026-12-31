//! A selection's parameter that isn't a number, or isn't math, is an
//! error at the attribute, and the selection is its box alone; one worked
//! out from the others (a `from` a `length` gives) is the error at the
//! one written that isn't a number (DIAGNOSTICS-2.8, CHOICES-2.5, #5401).

use cells_core::testing::test_utils::load;

fn attributes(src: &str) -> Vec<Option<String>> {
    let doc = load(src).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "");
    doc.diagnostics()
        .iter()
        .inspect(|d| assert_eq!(d.kind, cells_core::DiagnosticKind::Error, "{d:?}"))
        .map(|d| d.attribute.clone())
        .collect()
}

#[test]
fn each_is_an_error_at_the_attribute() {
    let setup = r#"<variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="1" to="3"/></setup>"#;
    for (body, attr) in [
        (
            r#"<select numToSelect="$a+"><option>x</option><option>y</option></select>"#,
            "numToSelect",
        ),
        (
            r#"<selectFromSequence from="1" to="4" exclude="$a+"/>"#,
            "exclude",
        ),
        (r#"<selectFromSequence step="x" length="3"/>"#, "step"),
        (r#"<selectFromSequence from="x" length="3"/>"#, "from"),
        (
            r#"<selectRandomNumbers type="uniform" from="x" to="1"/>"#,
            "from",
        ),
        (
            r#"<selectRandomNumbers type="discreteUniform" from="1" to="5" step="x"/>"#,
            "step",
        ),
    ] {
        let src = format!(r#"{setup}<p name="p">{body}</p>"#);
        assert_eq!(attributes(&src), [Some(attr.to_string())], "{body}");
    }
}
