//! `removeStrings` applies to a prefill an input follows: while followed it
//! is read as an entry is, its box showing it as written
//! (mathInput.remove-strings, #3602).

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// Text typed and entered in the math input `name`.
fn enter(doc: &mut Document, name: &str, latex: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_latex_for(c, latex).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn shows(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_followed_prefill_is_read_as_an_entry_until_one_is_made() {
    let mut doc = load(
        r#"<mathInput name="pf">$100</mathInput><mathInput name="mi" removeStrings="$" prefill="$pf"/>
<p name="p">$mi|$mi.rawRendererValue</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), r"100|\$ 100");
    enter(&mut doc, "pf", r"\$250");
    assert_eq!(shows(&doc), r"250|\$ 250");
    // The value it holds, entered: its own from then on.
    enter(&mut doc, "mi", r"\$250");
    enter(&mut doc, "pf", r"\$400");
    assert!(shows(&doc).starts_with("250|"), "{}", shows(&doc));
}

#[test]
fn a_prefill_with_no_removed_string_keeps_its_math() {
    let doc = load(
        r#"<math name="h" functionSymbols="h">h(x)</math><mathInput name="mi" removeStrings="$" prefill="$h"/>
<number name="n">5</number><mathInput name="mn" removeStrings="$ %" prefill="$n"/>
<mathInput name="me" removeStrings="$" prefill="$nothing"/>
<p name="p">$mi|$mn</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "h(x)|5");
}

/// Text and references mixed, and a literal prefill the document reads,
/// which it follows too: `$mi.prefill` is what was written.
#[test]
fn a_mixed_and_a_literal_prefill_are_read_so_too() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="5"/><mathInput name="mi" removeStrings="%" prefill="$n%"/>
<mathInput name="mj" removeStrings="$" functionSymbols="q" prefill="$10"/>
<p name="p">$mi|$mj|$mj.prefill</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "5|10|$ 10");
    enter(&mut doc, "n", "7");
    assert_eq!(shows(&doc), "7|10|$ 10");
}
