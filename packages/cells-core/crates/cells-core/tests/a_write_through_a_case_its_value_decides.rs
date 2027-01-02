//! What a case shows takes what is written, also where the value written is
//! in the case's own condition: the condition says which case is shown, and
//! is no second way to the value (INTERACTION-2.2). An input bound to it
//! changed nothing, with a warning.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn it_goes_to_the_value() {
    for (source, bound, shown) in [
        (
            r#"<repeat name="a" for="1 2 3" valueName="v"><conditionalContent><case condition="$v>1"><list>$v 7</list></case></conditionalContent></repeat>"#,
            "$a[2][$k]",
            "9, 7, 3, 7",
        ),
        (
            r#"<math name="v">2</math><conditionalContent name="a"><case condition="$v>1"><math>$v</math></case></conditionalContent>"#,
            "$a",
            "9",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="k" prefill="1"><label>k</label></mathInput>{source}<mathInput name="i" bindValueTo="{bound}"><label>i</label></mathInput><p name="p">$a</p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| !d.code.contains("twice")),
            "{bound}"
        );
        // A number's input asks for its value, a math's for its expression.
        match bound {
            "$a" => common::set(&mut doc, "i", "value", 9.0),
            _ => common::type_into(&mut doc, "i", "9"),
        };
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shown, "{bound}");
    }
}
