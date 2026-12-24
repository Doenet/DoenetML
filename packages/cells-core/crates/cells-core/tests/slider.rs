//! `<slider>` in numeric mode: which of its cells are state (ADR 0018), and
//! that a bound slider keeps none of its own. What it holds and where a
//! request lands is its spec, `src/components/inputs/slider.spec.rs`.

mod common;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

#[test]
fn a_sliders_only_state_is_its_stored_value() {
    let doc = load(r#"<slider name="s" from="0" to="10" step="1" initialValue="3"/>"#).unwrap();
    // The stored value: `from`, `to` and `step` are the author's, which no
    // student can change, so they are constants (ADR 0018).
    assert_eq!(doc.n_essential, 1);
    let stored = doc.cell("s", "preliminaryValue").unwrap();
    assert!(doc.is_essential(stored));
    assert!(doc.is_const(doc.cell("s", "step").unwrap()));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_bound_slider_stores_its_value_in_what_it_is_bound_to() {
    let doc = load(r#"<numberInput name="n" value="2"/><slider name="s" from="0" to="20" step="1" bindValueTo="$n"/>"#).unwrap();
    // The bound value is the slider's storage: no essential cell of its own.
    assert_eq!(doc.cell("s", "preliminaryValue"), doc.cell("n", "value"));
}

/// A slider bound to an entry of a list of maths shows that entry, and a
/// drag writes it (INTERACTION-1.1, #4230): it read and wrote the entry's
/// expression handle, and a drag past the table stopped the core.
#[test]
fn a_slider_bound_to_an_entry_of_a_list_of_maths_shows_and_writes_it() {
    let mut doc =
        load(r#"<list name="l">1 2 3</list><slider name="s" bindValueTo="$l[2]"/><p name="p">$s</p><p name="q">$l</p>"#)
            .unwrap();
    let shows =
        |doc: &cells_core::Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows(&doc, "p"), "2");
    common::set(&mut doc, "s", "value", 7.0);
    assert_eq!(shows(&doc, "p"), "7");
    assert_eq!(shows(&doc, "q"), "1, 7, 3");
}

fn error_codes(src: &str) -> Vec<&'static str> {
    let json = cells_core::testing::test_utils::dast_json(src);
    let dast = cells_core::dast::load(json.as_bytes()).unwrap();
    cells_core::diagnose(&dast)
        .into_iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

fn value(doc: &cells_core::Document, s: &str) -> f64 {
    doc.value(s, "value").unwrap()
}

/// A literal step of 0 or less is an error at it, and the slider's step is
/// 1 (#4261, DIAGNOSTICS-2.8).
#[test]
fn a_literal_step_of_zero_or_less_is_an_error_and_the_step_is_one() {
    let src = r#"<slider name="a" step="0"/><slider name="b" step="-1"/>"#;
    assert_eq!(error_codes(src), ["cells-bad-number", "cells-bad-number"]);
    let mut doc = load(src).unwrap();
    for s in ["a", "b"] {
        assert_eq!(value(&doc, s), 0.0);
        common::set(&mut doc, s, "value", 4.2);
        assert_eq!(value(&doc, s), 4.0, "{s}");
    }
}

/// A literal `from` above `to` is an error, the slider boxed (#4261,
/// DIAGNOSTICS-1.2).
#[test]
fn a_literal_from_above_to_is_an_error_boxing_the_slider() {
    let src = r#"<p>a</p><slider name="s" from="10" to="0"/>"#;
    assert_eq!(error_codes(src), ["cells-slider-empty-range"]);
    assert!(error_codes(r#"<slider from="0" to="0"/>"#).is_empty());
}

/// A range or a step a value read from elsewhere makes impossible holds the
/// slider at `from`, and a move then is refused; it returns to its value
/// once possible (#4261).
#[test]
fn an_impossible_range_or_step_holds_the_slider_at_from() {
    let mut doc = load(
        r#"<mathInput name="b" prefill="10"/><mathInput name="st" prefill="1"/>
           <slider name="s" from="3" to="$b" step="$st" initialValue="8"/>"#,
    )
    .unwrap();
    assert_eq!(value(&doc, "s"), 8.0);
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(value(&doc, "s"), 3.0);
    common::set(&mut doc, "s", "value", 2.0);
    assert_eq!(value(&doc, "s"), 3.0);
    common::set(&mut doc, "b", "value", 10.0);
    assert_eq!(value(&doc, "s"), 8.0);
    for st in [0.0, -1.0] {
        common::set(&mut doc, "st", "value", st);
        assert_eq!(value(&doc, "s"), 3.0, "step {st}");
    }
    common::set(&mut doc, "st", "value", 1.0);
    assert_eq!(value(&doc, "s"), 8.0);
}

/// Bound to an expression, it writes back through it; an extend with its
/// own range keeps the shared value (INTERACTION-1.3).
#[test]
fn a_slider_bound_to_an_expression_writes_back_through_it() {
    let mut doc = load(
        r#"<number name="n">3</number><slider name="s" bindValueTo="$n+1"/>
           <slider name="t" initialValue="2"/><slider name="t2" extend="$t" to="5"/>"#,
    )
    .unwrap();
    assert_eq!(value(&doc, "s"), 4.0);
    common::set(&mut doc, "s", "value", 7.0);
    assert_eq!(doc.value("n", "value").unwrap(), 6.0);
    common::set(&mut doc, "t2", "value", 4.0);
    assert_eq!((value(&doc, "t"), value(&doc, "t2")), (4.0, 4.0));
}

/// A slider in a graph is not drawn there, and keeps its value; one in a
/// paragraph is drawn in it. Each is a warning at what holds it
/// (graph.children, DIAGNOSTICS-2.1, #4263).
#[test]
fn a_slider_in_a_graph_or_a_paragraph_is_a_warning_at_it() {
    let doc = load(
        r#"<graph name="g"><slider name="s" initialValue="4"/><point name="P">($s,1)</point></graph><p name="p">a <slider name="t"/> b</p><slider name="u"/>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0107")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(warned.len(), 2, "{warned:?}");
    let mut view = cells_core::view::View::new(
        &doc,
        cells_core::view::DisplayFlags::default(),
        std::collections::HashMap::new(),
    );
    let json = serde_json::to_value(view.flat_dast(&doc)).unwrap();
    let elements = json["elements"].as_object().unwrap();
    let id_of = |name: &str| {
        let c = doc.resolve_path(name).unwrap();
        elements
            .values()
            .find(|e| e["data"]["id"] == serde_json::json!(c.index()))
            .map(|e| e["data"]["id"].clone())
    };
    let children = |name: &str| {
        let id = id_of(name).unwrap();
        elements.values().find(|e| e["data"]["id"] == id).unwrap()["children"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|ch| ch.get("id").cloned())
            .collect::<Vec<_>>()
    };
    assert!(!children("g").contains(&id_of("s").unwrap_or_default()));
    assert!(children("p").contains(&id_of("t").unwrap()));
    assert_eq!(value(&doc, "s"), 4.0);
}
