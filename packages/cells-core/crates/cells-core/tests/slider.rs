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

/// What holds several values, by reference, is those values, each followed
/// as it changes.
#[test]
fn a_slider_takes_each_value_a_reference_gives() {
    for held in [
        r#"<group name="g"><number name="n">1</number><number>5</number></group>"#,
        r#"<list name="g">1 5</list>"#,
    ] {
        let source =
            format!(r#"<setup>{held}</setup><slider name="s" initialValue="4">$g</slider>"#);
        let doc = load(&source).unwrap();
        assert_eq!(error_codes(&source), [""; 0], "{held}");
        assert_eq!(value(&doc, "s"), 5.0, "{held}");
    }
    let mut doc = load(
        r#"<numberInput name="i" prefill="5"/><setup><group name="g"><number>1</number><number>$i</number></group></setup><slider name="s" initialValue="4">$g</slider>"#,
    )
    .unwrap();
    common::set(&mut doc, "i", "value", 8.0);
    assert_eq!(value(&doc, "s"), 1.0);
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
    assert_eq!(error_codes(src), ["doenet-i0051", "doenet-i0051"]);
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
    let json = serde_json::to_value(view.tree(&doc)).unwrap();
    let elements = json["elements"].as_object().unwrap();
    let id_of = |name: &str| {
        let c = doc.resolve_path(name).unwrap();
        elements
            .values()
            .find(|e| e["id"] == serde_json::json!(c.index()))
            .map(|e| e["id"].clone())
    };
    let children = |name: &str| {
        let id = id_of(name).unwrap();
        elements.values().find(|e| e["id"] == id).unwrap()["children"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|ch| ch.is_u64())
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(!children("g").contains(&id_of("s").unwrap_or_default()));
    assert!(children("p").contains(&id_of("t").unwrap()));
    assert_eq!(value(&doc, "s"), 4.0);
}

/// An `initialValue` read from elsewhere is where the slider starts: moving
/// the slider writes nothing back, and a later change of what it was read
/// from doesn't move it (COPIES-1.7, #4232).
#[test]
fn an_initial_value_is_read_once_and_never_written_back() {
    for (start, first) in [("$mi", "4"), ("$mi+1", "5"), ("$n", "4")] {
        let mut doc = load(&format!(
            r#"<mathInput name="mi" prefill="4"/><number name="n">$mi</number><slider name="s" initialValue="{start}"/><slider name="t" extend="$s"/><slider name="u" copy="$s"/><p name="p">$mi|$s|$t|$u</p>"#
        ))
        .unwrap();
        let p = |doc: &cells_core::Document| common::text(doc, "p");
        assert_eq!(p(&doc), format!("4|{first}|{first}|{first}"), "{start}");
        common::set(&mut doc, "s", "value", 6.0);
        assert_eq!(p(&doc), format!("4|6|6|{first}"), "{start}");
        common::set(&mut doc, "mi", "value", 2.0);
        assert_eq!(p(&doc), format!("2|6|6|{first}"), "{start}");
    }
    // One of the numbers written in it.
    let mut doc = load(
        r#"<mathInput name="mi" prefill="4"/><slider name="s" initialValue="$mi"><number>1</number><number>4</number><number>9</number></slider><p name="p">$mi|$s</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "4|4");
    common::set(&mut doc, "s", "preliminaryValue", 9.0);
    assert_eq!(common::text(&doc, "p"), "4|9");
    common::set(&mut doc, "mi", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "1|9");
}

/// A reference or a math written in a slider is one of its values, as a
/// `<number>` is, and is never written to; what gives several values at
/// once is refused, not ignored (slider.items, #4271).
#[test]
fn what_is_written_in_a_slider_is_its_values() {
    for (held, first, items) in [
        ("$n", "3", "3"),
        ("$n<number>1</number>", "1", "1, 3"),
        ("<math>5</math><math>2</math>", "2", "2, 5"),
        ("<label>$n</label>", "0", ""),
        // Each that a repeat of a known count gives (PLACEMENT-1.1).
        (
            r#"<repeatForSequence from="2" to="4" valueName="v"><number>$v</number></repeatForSequence>"#,
            "2",
            "2, 3, 4",
        ),
    ] {
        let shown = if items.is_empty() { "" } else { "$s.items" };
        let mut doc = load(&format!(
            r#"<number name="n">3</number><slider name="s">{held}</slider><p name="p">$n|$s|{shown}</p>"#
        ))
        .unwrap();
        assert_eq!(
            common::text(&doc, "p"),
            format!("3|{first}|{items}"),
            "{held}"
        );
        common::set(&mut doc, "s", "preliminaryValue", 0.0);
        assert_eq!(
            common::text(&doc, "p"),
            format!("3|{first}|{items}"),
            "{held}"
        );
    }
    let codes = |held: &str| -> Vec<&'static str> {
        let doc = load(&format!(
            r#"<number name="n">3</number><slider name="s" labelIsName>{held}</slider>"#
        ))
        .unwrap();
        doc.diagnostics().iter().map(|d| d.code).collect()
    };
    for held in [
        r#"<list type="number">3 5</list>"#,
        r#"<repeatForSequence length="$n" valueName="v"><number>$v</number></repeatForSequence>"#,
        "<text>a</text>$n",
    ] {
        assert_eq!(codes(held), ["cells-unsupported"], "{held}");
    }
    // What is an error itself, as `<markers>`, which this core has not, is
    // reported once.
    assert_eq!(codes("<markers><number>1</number></markers>").len(), 1);
    assert_eq!(codes("<markers><number>1</number></markers>$n").len(), 1);
    // Text is no value of one, and a warning.
    assert_eq!(codes("3 5"), ["doenet-w0107"]);
    assert_eq!(codes("<number>3</number> 5"), ["doenet-w0107"]);
}

/// A slider of texts takes a reference to a text as one of its texts, in
/// the order written (#4271).
#[test]
fn a_reference_to_a_text_is_one_of_a_sliders_texts() {
    let doc = load(
        r#"<text name="t">a</text><slider name="s" type="text"><text>b</text>$t<text>c</text></slider><p name="p">$s|$s.items</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "b|b, a, c");
}

/// Bound to a text, a slider is at the number it writes, and a move writes
/// the number as the text (INTERACTION-1.1, #4262); a text that is none
/// leaves it at its start, and stays as it is until a move.
#[test]
fn a_slider_bound_to_a_text_reads_and_writes_its_number() {
    let items = "<number>1</number><number>5</number>";
    for (text, attrs, held, at, to, then) in [
        ("4", "", "", "4|4", 6.0, "6|6"),
        ("1/2", r#"step="0.5""#, "", "1/2|0.5", 1.5, "1.5|1.5"),
        ("dog", r#"from="2""#, "", "dog|2", 6.0, "6|6"),
        ("", r#"from="2""#, "", "|2", 6.0, "6|6"),
        ("4", "", items, "4|5", 1.0, "1|1"),
    ] {
        let mut doc = load(&format!(
            r#"<text name="t">{text}</text><slider name="s" bindValueTo="$t" {attrs}>{held}</slider><p name="p">$t|$s</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), at, "{text}");
        let s = doc.resolve_path("s").unwrap();
        let cell = doc.cell("s", doc.write_prop(s, "value")).unwrap();
        doc.request(&[cells_core::Request { cell, value: to }]);
        assert_eq!(common::text(&doc, "p"), then, "{text}");
    }
}

/// `$s.items` of a slider given `from`, `to` and `step`, or none of them,
/// is the values it steps through, where the range is written as numbers
/// (slider.items); an extend's are its source's.
#[test]
fn a_sliders_items_are_the_values_it_steps_through() {
    for (attrs, read, want) in [
        (
            r#"from="1" to="3" step="1""#,
            "$s.items|$s.items[2]|$s.numItems",
            "1, 2, 3|2|3",
        ),
        ("", "$s.items", "0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10"),
        (r#"from="1" to="2" step="0.4""#, "$s.items", "1, 1.4, 1.8"),
        (
            r#"to="3""#,
            r#"<list extend="$s.items"/>|<sum>$s.items</sum>|<text>$s.items</text>"#,
            "0, 1, 2, 3|6|0, 1, 2, 3",
        ),
        (
            r#"to="2""#,
            r#"<repeat for="$s.items" valueName="v">[$v]</repeat>"#,
            "[0], [1], [2]",
        ),
        (r#"to="2""#, r#"$t.items|$t.items[3]"#, "0, 1, 2|2"),
    ] {
        let doc = load(&format!(
            r#"<slider name="s" {attrs}/><slider name="t" extend="$s"/><p name="p">{read}</p>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .collect();
        assert!(errors.is_empty(), "{attrs}: {read}: {errors:?}");
        assert_eq!(common::text(&doc, "p"), want, "{attrs}: {read}");
    }
}

/// A slider whose range follows a value, a copy, one with no range, and one
/// of more values than are listed have no `items`: an error at the
/// reference, not an empty list.
#[test]
fn a_slider_whose_values_are_not_written_has_no_items() {
    for sliders in [
        r#"<number name="n">3</number><slider name="s" to="$n"/>"#,
        r#"<number name="n">3</number><slider name="u" step="$n"/><slider name="s" extend="$u"/>"#,
        r#"<slider name="u" to="3"/><slider name="s" copy="$u"/>"#,
        r#"<slider name="s" to="5000"/>"#,
    ] {
        for read in ["$s.items", "$s.items[2]", r#"<list extend="$s.items"/>"#] {
            let doc = load(&format!(r#"{sliders}<p name="p">{read}</p>"#)).unwrap();
            let codes: Vec<&str> = (doc.diagnostics().iter())
                .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                .map(|d| d.code)
                .collect();
            assert_eq!(codes, ["doenet-e0106"], "{sliders}: {read}");
        }
    }
}

/// A slider's `initialValue` that reads the slider itself, whole or by its
/// value, is a cycle: an error at the reference, and the slider starts as
/// with none; the rest renders (NAMES-1.7, #5175).
#[test]
fn an_initial_value_that_reads_the_slider_is_an_error() {
    let doc = cells_core::testing::test_utils::load(
        r#"<slider name="i" initialValue="$i.value"/><slider name="k" initialValue="$k+1"/>
           <slider name="t" initialValue="$t"><number>1</number><number>5</number></slider><p name="end">end</p>"#,
    )
    .unwrap();
    let cycles = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0005")
        .count();
    assert_eq!(cycles, 3, "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("end").unwrap()), "end");
}
