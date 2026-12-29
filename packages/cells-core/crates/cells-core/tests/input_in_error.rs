//! An input bound to nothing, or to a component in error, is an input of
//! its own: the error is told once, at its cause (DIAGNOSTICS-2.5), and an
//! entry is kept (#3630).

use cells_core::testing::test_utils::load;

#[test]
fn an_input_bound_to_what_is_in_error_keeps_an_entry() {
    let error = r#"<math name="m">1, 2</math>"#;
    for (input, math) in [
        (r#"<mathInput name="i" bindValueTo="$m"/>"#, true),
        (r#"<mathInput name="i">$m</mathInput>"#, true),
        (r#"<mathInput name="i" list bindValueTo="$m"/>"#, true),
        (r#"<mathInput name="i" bindValueTo="$nope"/>"#, true),
        (r#"<textInput name="i" bindValueTo="$m"/>"#, false),
        (r#"<textInput name="i">$m</textInput>"#, false),
        (r#"<textInput name="i" bindValueTo="$nope"/>"#, false),
        (r#"<codeEditor name="i" bindValueTo="$m"/>"#, false),
        (r#"<codeEditor name="i" bindValueTo="$nope"/>"#, false),
    ] {
        for src in [
            format!("{error}{input}<p>$i.value</p>"),
            format!("{input}{error}<p>$i.value</p>"),
        ] {
            let mut doc = load(&src).unwrap();
            let errors = |code: &str| doc.diagnostics().iter().filter(|d| d.code == code).count();
            assert_eq!(errors("doenet-e0098"), 1, "{src}");
            let i = doc.resolve_path("i").unwrap();
            let typed = if math {
                doc.parse_math("5").unwrap()
            } else {
                doc.typed_text("5")
            };
            doc.act(i, "updateImmediateValue", &[typed]);
            let entered = doc.act(i, "updateValue", &[]);
            assert!(entered.dropped.is_empty(), "{src}");
            if math {
                assert_eq!(doc.value("i", "expr"), Some(typed), "{src}");
            } else {
                let value = doc.value("i", "value").unwrap_or_else(|| panic!("{src}"));
                assert_eq!(doc.text_of(value), Some("5"), "{src}");
            }
        }
    }
}
