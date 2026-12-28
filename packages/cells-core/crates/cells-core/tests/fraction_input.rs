//! `<fractionInput>`: the inputs it owns (ADR 0045), unnamed and holding
//! state; that it is its answer's input; and what its refusal of a math
//! child says. Typing into its boxes, the fraction they make, and the
//! fraction input bound or as an answer's input are in its spec
//! (`src/components/inputs/fraction_input.spec.rs`).

use cells_core::components::ComponentType;

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{Child, CompIdx, Document};

/// The fraction input's owned inputs, numerator first.
fn boxes(doc: &Document, name: &str) -> Vec<CompIdx> {
    let fi = doc.resolve_path(name).unwrap();
    doc.children(fi)
        .filter_map(|c| match c {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
        .filter(|&k| doc.component_type(k) == ComponentType::FractionInputPart)
        .collect()
}

#[test]
fn it_owns_a_numerator_and_a_denominator_input() {
    let doc = load_unpruned(r#"<fractionInput name="fi"/>"#).unwrap();
    let bs = boxes(&doc, "fi");
    assert_eq!(bs.len(), 2);
    for &b in &bs {
        assert_eq!(doc.name(b), None, "made for it, unnamed");
        assert!(doc.is_essential(doc.prop_cells(b, "expr").unwrap()[0]));
    }
}

#[test]
fn it_is_its_answers_input() {
    let doc = load(
        r#"<answer name="ans"><fractionInput name="fi"/><award><math>2/3</math></award></answer>"#,
    )
    .unwrap();
    let ans = doc.resolve_path("ans").unwrap();
    assert_eq!(
        doc.answer_inputs(ans),
        vec![doc.resolve_path("fi").unwrap()]
    );
}

/// A fraction input's and a matrix input's `unionFromU` is how a box of
/// them reads a `U` standing apart in what is typed, as a math input's is:
/// a union where it is written, a variable where it isn't.
#[test]
fn a_box_reads_its_inputs_union_from_u() {
    let mut doc = load(
        r#"<fractionInput name="u" unionFromU><label>u</label></fractionInput>
           <fractionInput name="v"><label>v</label></fractionInput>
           <matrixInput name="m" unionFromU numRows="1" numColumns="1"><label>m</label></matrixInput>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    // The first box: a part the core makes (`_…`), past the label.
    fn first_box(doc: &cells_core::Document, at: cells_core::CompIdx) -> cells_core::CompIdx {
        let mut c = at;
        while let Some(k) = doc.children(c).find_map(|k| match k {
            cells_core::Child::Component(k) if doc.component_type(k).tag().starts_with('_') => {
                Some(k)
            }
            _ => None,
        }) {
            c = k;
        }
        assert_ne!(c, at);
        c
    }
    let mut read = |name: &str| {
        let at = doc.resolve_path(name).unwrap();
        let b = first_box(&doc, at);
        let h = doc.parse_math_latex_for(b, "A U B").unwrap();
        doc.handle_text_latex(h).0
    };
    let (u, v, m) = (read("u"), read("v"), read("m"));
    assert!(u.contains('∪'), "{u}");
    assert!(!v.contains('∪'), "{v}");
    assert!(m.contains('∪'), "{m}");
}

/// A fraction input's `prefillNumerator` and `prefillDenominator` are its
/// boxes' prefills as written, and stay so once a value is entered (the
/// current core's).
#[test]
fn its_prefills_are_props() {
    let mut doc = load(
        r#"<fractionInput name="fi" prefillNumerator="x+1" prefillDenominator="2"><label>f</label></fractionInput>
           <p name="p">$fi.prefillNumerator; $fi.prefillDenominator; $fi.value</p>
           <p name="q">$fi.text|$fi.immediateValue</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(text(&doc), "x + 1; 2; (x + 1)/2");
    let num = boxes(&doc, "fi")[0];
    let h = doc.parse_math_latex_for(num, "y").unwrap();
    let cell = doc.prop_cells(num, "expr").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value: h }]);
    assert_eq!(text(&doc), "x + 1; 2; y/2");
    let q = doc.resolve_path("q").unwrap();
    assert_eq!(doc.rendered_text(q), "y/2|y/2");
}

/// A fraction input's and a matrix input's `splitSymbols` is how its
/// prefills and its boxes read math, as a math input's is: `false` keeps
/// `xy` one symbol.
#[test]
fn its_reading_attributes_reach_its_prefills_and_boxes() {
    let mut doc = load(
        r#"<fractionInput name="f" splitSymbols="false" prefillNumerator="xy" prefillDenominator="2"><label>f</label></fractionInput>
           <fractionInput name="g" prefillNumerator="xy" prefillDenominator="2"><label>g</label></fractionInput>
           <matrixInput name="m" splitSymbols="false" numRows="1" numColumns="1"><label>m</label></matrixInput>
           <p name="p">$f.value | $g.value</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "xy/2 | x y/2");
    // What is typed into a box, read with its input's attributes.
    let num = boxes(&doc, "f")[0];
    let h = doc.parse_math_latex_for(num, "uv").unwrap();
    assert_eq!(doc.handle_text_latex(h).0, "uv");
    let num = boxes(&doc, "g")[0];
    let h = doc.parse_math_latex_for(num, "uv").unwrap();
    assert_eq!(doc.handle_text_latex(h).0, "u v");
    let m = doc.resolve_path("m").unwrap();
    let mut cell = m;
    while let Some(k) = doc.children(cell).find_map(|k| match k {
        Child::Component(k) if doc.component_type(k).tag().starts_with('_') => Some(k),
        _ => None,
    }) {
        cell = k;
    }
    let h = doc.parse_math_latex_for(cell, "uv").unwrap();
    assert_eq!(doc.handle_text_latex(h).0, "uv");
    // LaTeX with them is refused, not read without them.
    let doc = load(
        r#"<matrixInput splitSymbols="false" format="latex" prefill="\begin{matrix}ab\end{matrix}"><label>m</label></matrixInput>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "cells-bad-math"),
        "{:?}",
        doc.diagnostics()
    );
}

/// A reading setting written with a reference is an error at it, and the
/// element is made without it (TYPES-2.5, DIAGNOSTICS-2.8): a math input
/// reads `A U B` as written, and a math reads its content; a reference in
/// another attribute read as written still boxes its element.
#[test]
fn a_reading_setting_written_with_a_reference_is_an_error_at_it() {
    let mut doc = load(
        r#"<boolean name="t">true</boolean><mathInput name="mi" unionFromU="$t"/>
           <math name="m" splitSymbols="$t">xy</math><p name="p">$mi|$m</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, ["doenet-e0090", "doenet-e0090"]);
    for name in ["mi", "m"] {
        let c = doc.resolve_path(name).unwrap();
        assert_ne!(doc.component_type(c), ComponentType::Error, "{name}");
    }
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_latex_for(mi, "A U B").unwrap();
    assert_eq!(doc.handle_text_latex(h).0, "A U B");
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "＿|x y");
    // A text input's prefill may name a value, which it follows until
    // the reader enters one (#3649).
    let follows =
        load(r#"<textInput name="a" prefill="hi"/><textInput name="b" prefill="$a"/>"#).unwrap();
    let b = follows.resolve_path("b").unwrap();
    assert_eq!(follows.component_type(b), ComponentType::TextInput);
    assert_eq!(follows.rendered_text(b), "hi");
}

/// The renderer is sent where its label sits, the start unless the author
/// says the end (#2996).
#[test]
fn its_label_sits_where_the_author_says() {
    for (attrs, want) in [
        ("", "start"),
        (r#" labelPosition="end""#, "end"),
        (r#" labelPosition="END""#, "end"),
        (r#" labelPosition="above""#, "start"),
    ] {
        let doc = load(&format!(
            "<fractionInput{attrs}><label>L</label></fractionInput>"
        ))
        .unwrap();
        let mut view = cells_core::view::View::new(
            &doc,
            cells_core::view::DisplayFlags::default(),
            Default::default(),
        );
        let json = serde_json::to_value(view.flat_dast(&doc)).unwrap();
        let sent = json["elements"]
            .as_object()
            .unwrap()
            .values()
            .find(|e| e["name"] == "fractionInput")
            .map(|e| e["data"]["props"]["labelPosition"].clone());
        assert_eq!(sent.unwrap(), want, "{attrs}");
    }
}
