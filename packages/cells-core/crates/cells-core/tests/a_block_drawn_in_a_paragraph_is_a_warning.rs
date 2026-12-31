//! An orbital diagram, its input and a subset input are blocks of their
//! own: in a `<p>` each is drawn with a warning at it, and an atom's
//! diagram a reference puts there has it at the reference
//! (orbitalDiagram.in-paragraph, DIAGNOSTICS-2.1, #5587).

use cells_core::testing::test_utils::load;

fn w0107(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0107")
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn each_is_a_warning() {
    for (src, tag) in [
        (
            r#"<p>a <orbitalDiagram name="o">(u)</orbitalDiagram> b</p>"#,
            "orbitalDiagram",
        ),
        (
            r#"<p>a <orbitalDiagramInput name="o"/> b</p>"#,
            "orbitalDiagramInput",
        ),
        (
            r#"<p>a <subsetOfRealsInput name="S" prefill="(0,1)"/> b</p>"#,
            "subsetOfRealsInput",
        ),
        (
            r#"<atom name="n" symbol="H"/><p>a $n.orbitalDiagram b</p>"#,
            "orbitalDiagram",
        ),
    ] {
        let w = w0107(src);
        assert_eq!(w.len(), 1, "{src}: {w:?}");
        assert!(w[0].contains(&format!("`<{tag}>`")), "{src}: {w:?}");
    }
}

#[test]
fn outside_a_paragraph_none() {
    assert!(w0107(r#"<orbitalDiagram>(u)</orbitalDiagram><atom name="n" symbol="H"/>$n.orbitalDiagram<div>$n.orbitalDiagram</div>"#).is_empty());
}
