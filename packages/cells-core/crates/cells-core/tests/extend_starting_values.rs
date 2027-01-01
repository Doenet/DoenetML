//! A starting value written on an extend of an input is ignored, the two
//! staying one input, with a warning at the attribute (DIAGNOSTICS-2.8,
//! #4827).

use cells_core::testing::test_utils::load;

#[test]
fn a_starting_value_on_an_extend_of_an_input_warns() {
    let doc = load(
        r#"<slider name="s" from="1" to="5" initialValue="3"/><slider name="t" extend="$s" initialValue="4"/><mathInput name="o" prefill="3"/><mathInput name="e" extend="$o" prefill="4"/><math name="m">9</math><mathInput name="f" extend="$o" bindValueTo="$m"/><p name="p">$s $t|$o $e $f</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "3 3|3 3 3"
    );
    let ignored: Vec<(String, Option<String>)> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0168")
        .map(|d| (d.code.to_string(), d.attribute.clone()))
        .collect();
    let attrs: Vec<Option<&str>> = ignored.iter().map(|(_, a)| a.as_deref()).collect();
    assert_eq!(
        attrs,
        [Some("initialValue"), Some("prefill"), Some("bindValueTo")]
    );
}

/// So are an orbital diagram's and a subset of the reals', whose inputs
/// hold no value of a plain type.
#[test]
fn so_does_one_on_an_extend_of_a_diagram_or_a_subset_input() {
    let doc = load(
        r#"<subsetOfRealsInput name="s" prefill="(0,1)"/><subsetOfRealsInput name="e" extend="$s" prefill="(2,3)"/><subsetOfRealsInput name="c" copy="$s" prefill="(4,5)"/><orbitalDiagramInput name="o" prefill="(ud)" prefillLabel="1s"/><orbitalDiagramInput name="f" extend="$o" prefillLabel="a"/><p name="p">$s $e $c <boolean>$f = $o</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(0, 1) (0, 1) (4, 5) true"
    );
    let attrs: Vec<Option<&str>> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0168")
        .map(|d| d.attribute.as_deref())
        .collect();
    assert_eq!(attrs, [Some("prefill"), Some("prefillLabel")]);
}
