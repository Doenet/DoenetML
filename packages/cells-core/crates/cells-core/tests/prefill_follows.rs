//! A math input's prefill is followed until a value is written to it (ADR
//! 0012, amended; #2996, #3602): a prefill naming a value, computed or
//! not, and a literal prefill a document reads and writes
//! (`$mi.prefill`). The reader's entry takes over, and a save keeps
//! which it is: followed, or the entry.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::text;

/// The reader types `latex` into input `name` and enters it.
fn enter(doc: &mut Document, name: &str, latex: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_latex_for(c, latex).unwrap();
    let id = doc.typed_text(latex);
    doc.act(c, "updateImmediateValue", &[h, id]);
    doc.act(c, "updateValue", &[]);
}

/// `doc` saved and loaded again from `src`.
fn reloaded(doc: &Document, src: &str) -> Document {
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    fresh
}

const COMPUTED: &str = r#"<mathInput name="n" prefill="2"/><math name="h" simplify>$n + 1</math>
    <mathInput name="mi" prefill="$h"/><p name="p">$mi</p>"#;

#[test]
fn a_prefill_naming_a_computed_value_is_followed_until_an_entry() {
    let mut doc = load(COMPUTED).unwrap();
    assert_eq!(text(&doc, "p"), "3");
    enter(&mut doc, "n", "5");
    assert_eq!(text(&doc, "p"), "6", "followed");
    enter(&mut doc, "mi", "x");
    assert_eq!(text(&doc, "p"), "x", "the entry takes over");
    enter(&mut doc, "n", "7");
    assert_eq!(text(&doc, "p"), "x", "and is kept");
    assert_eq!(text(&doc, "h"), "8", "the source was never written");
}

#[test]
fn a_save_keeps_a_followed_prefill_followed_and_an_entry_entered() {
    let mut doc = load(COMPUTED).unwrap();
    enter(&mut doc, "n", "5");
    let mut followed = reloaded(&doc, COMPUTED);
    assert_eq!(text(&followed, "p"), "6");
    enter(&mut followed, "n", "1");
    assert_eq!(text(&followed, "p"), "2", "still followed after a reload");
    enter(&mut followed, "mi", "y");
    let mut entered = reloaded(&followed, COMPUTED);
    assert_eq!(text(&entered, "p"), "y");
    enter(&mut entered, "n", "9");
    assert_eq!(text(&entered, "p"), "y", "an entry survives a reload");
}

#[test]
fn a_literal_prefill_written_through_its_prop_moves_the_value_until_an_entry() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="(1,2)"/><mathInput name="mipf" bindValueTo="$mi.prefill"/><p name="p">$mi|$mipf</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2)|(1, 2)");
    enter(&mut doc, "mipf", "(1,5)");
    assert_eq!(text(&doc, "p"), "(1, 5)|(1, 5)");
    enter(&mut doc, "mi", "(1,9)");
    assert_eq!(text(&doc, "p"), "(1, 9)|(1, 5)");
    enter(&mut doc, "mipf", "(1,7)");
    assert_eq!(text(&doc, "p"), "(1, 9)|(1, 7)");
}

/// An entry equal to the value it follows is an entry all the same: the
/// input follows no more, though nothing changed and `valueChanged` stays
/// false (INTERACTION-1.8).
#[test]
fn an_equal_entry_ends_the_following() {
    let mut doc = load(
        r#"<mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/><p name="p">$b $b.valueChanged</p>"#,
    )
    .unwrap();
    enter(&mut doc, "b", "1");
    assert_eq!(text(&doc, "p"), "1 false");
    enter(&mut doc, "a", "5");
    assert_eq!(text(&doc, "p"), "1 false", "followed no more");
}

/// A text input's `prefill`, written as text, is a value an `updateValue`
/// may change, and a reload keeps the change (#3611).
#[test]
fn a_text_inputs_prefill_written_through_survives_a_reload() {
    let src = r#"<textInput name="ti" prefill="abc"/><updateValue name="u" target="$ti.prefill" newValue="zz"/><p name="p">$ti.prefill</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "abc");
    let u = doc.resolve_path("u").unwrap();
    let _ = doc.trigger(u);
    assert_eq!(text(&doc, "p"), "zz");
    let fresh = reloaded(&doc, src);
    assert_eq!(text(&fresh, "p"), "zz");
}
