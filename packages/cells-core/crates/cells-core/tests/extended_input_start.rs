//! An extend of an input is the same input (REFERENCES-1.9): a value to
//! start from, written on the extend, does not give it a value of its own.

mod common;

use cells_core::testing::test_utils::load;
use common::{req, text};

#[test]
fn an_extend_of_a_math_input_shares_its_value_whatever_it_starts_from() {
    for attrs in [
        r#"prefill="4""#,
        r#"prefill="$k""#,
        r#"prefill="4" disabled"#,
        r#"prefillLatex="4""#,
        r#"bindValueTo="$k""#,
    ] {
        let mut doc = load(&format!(
            r#"<math name="k">k</math><mathInput name="o" prefill="3"/><mathInput name="e" extend="$o" {attrs}/><p name="p">$o|$e</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3|3", "{attrs}");
        let input = doc.resolve_path("o").unwrap();
        let h = doc.parse_math_latex_for(input, "x").unwrap();
        let to_source = req(&doc, "o", "expr", h);
        doc.request(&[to_source]);
        assert_eq!(text(&doc, "p"), "x|x", "{attrs}");
    }
}

#[test]
fn an_extend_of_another_input_shares_its_value() {
    for (input, start) in [
        (r#"<textInput name="o" prefill="a"/>"#, r#"prefill="b""#),
        (r#"<booleanInput name="o"/>"#, "prefill"),
        (
            r#"<slider name="o" from="0" to="9" initialValue="3"/>"#,
            r#"initialValue="4""#,
        ),
        (
            r#"<choiceInput name="o" preselectChoice="1"><choice>a</choice><choice>b</choice></choiceInput>"#,
            r#"preselectChoice="2""#,
        ),
    ] {
        let tag = input[1..].split(' ').next().unwrap();
        let doc = load(&format!(
            r#"{input}<{tag} name="e" extend="$o" {start}/><p name="o1">$o</p><p name="e1">$e</p>"#
        ))
        .unwrap();
        assert_ne!(text(&doc, "o1"), "", "{tag}");
        assert_eq!(text(&doc, "o1"), text(&doc, "e1"), "{tag}");
    }
}

/// A copy is an input of its own, which starts where it says.
#[test]
fn a_copy_starts_from_its_own_prefill() {
    let doc = load(
        r#"<mathInput name="o" prefill="3"/><mathInput name="e" copy="$o" prefill="4"/><p name="p">$o|$e</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|4");
}
