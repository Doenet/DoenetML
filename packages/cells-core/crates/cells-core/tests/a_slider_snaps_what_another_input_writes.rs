//! What an input writes to a value a slider with a step is bound to is
//! snapped to the value the slider shows (INTERACTION-2.3, #3220); what is
//! typed in the input a slider is bound to stays as typed (slider.bound).
mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

/// Enter `value` in input `name`, as its renderer does.
fn enter(doc: &mut Document, name: &str, value: f64) {
    let input = doc.resolve_path(name).unwrap();
    let cell = doc.cell(name, "value").unwrap();
    doc.request_from(input, &[Request { cell, value }]);
}

#[test]
fn what_another_input_writes_is_snapped() {
    for (slider, typed, n) in [
        (r#"<slider name="s" bindValueTo="$n"/>"#, 3.7, 4.0),
        (r#"<slider name="s" bindValueTo="$n"/>"#, 30.0, 10.0),
        (
            r#"<slider name="s" bindValueTo="$n" step="0.5"/>"#,
            3.7,
            3.5,
        ),
        (
            r#"<slider name="s" bindValueTo="$n"><number>1</number><number>5</number></slider>"#,
            3.7,
            5.0,
        ),
    ] {
        let mut doc = load(&format!(
            r#"<number name="n">2</number>{slider}<mathInput name="mi">$n</mathInput>"#
        ))
        .unwrap();
        assert_eq!(doc.value("n", "value"), Some(2.0), "{slider}");
        enter(&mut doc, "mi", typed);
        assert_eq!(doc.value("n", "value"), Some(n), "{slider}");
    }
}

/// Where the value is a count, what is made has the snapped one.
#[test]
fn a_count_is_the_snapped_value() {
    let mut doc = load(
        r#"<number name="n">2</number><slider name="s" bindValueTo="$n"/><mathInput name="mi">$n</mathInput><p name="p"><repeatForSequence length="$n" valueName="v">$v</repeatForSequence></p>"#,
    )
    .unwrap();
    enter(&mut doc, "mi", 3.7);
    assert_eq!(common::text(&doc, "p"), "1, 2, 3, 4");
}

/// The slider's own input keeps what is typed in it, and one that writes
/// something else changes nothing of it.
#[test]
fn what_is_typed_in_its_own_input_stays() {
    let mut doc = load(
        r#"<number name="n">3.4</number><slider name="s" bindValueTo="$n"/><mathInput name="mi" prefill="1"/><slider name="t" bindValueTo="$mi"/><number name="m">1</number><mathInput name="other">$m</mathInput>"#,
    )
    .unwrap();
    enter(&mut doc, "mi", 4.7);
    assert_eq!(doc.value("mi", "value"), Some(4.7));
    assert_eq!(doc.value("t", "value"), Some(5.0));
    enter(&mut doc, "other", 2.5);
    assert_eq!(doc.value("m", "value"), Some(2.5));
    assert_eq!(doc.value("n", "value"), Some(3.4));
}

/// What is typed is entered by the input's own action, as the page does; an
/// action that sets the value sets it as written.
#[test]
fn what_is_typed_and_entered_is_snapped() {
    let mut doc = load(
        r#"<number name="n">2</number><slider name="s" bindValueTo="$n"/><mathInput name="mi">$n</mathInput><updateValue name="u" target="$n" newValue="6.4"/>"#,
    )
    .unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let typed = doc.parse_math_for(mi, "3.7").unwrap();
    doc.act(mi, "updateImmediateValue", &[typed]);
    assert_eq!(doc.value("n", "value"), Some(2.0));
    doc.act(mi, "updateValue", &[]);
    assert_eq!(doc.value("n", "value"), Some(4.0));
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(doc.value("n", "value"), Some(6.4));
}
