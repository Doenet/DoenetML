//! A bare reference to an `<hr>`, a `<br>` or a character makes another
//! (REFERENCES-1.2, #5759).

use cells_core::testing::test_utils::load;

#[test]
fn a_reference_to_a_rule_a_break_or_a_character_makes_another() {
    let src = r#"<hr name="h"/><p name="p1">x<br name="b"/>y</p>$h<p name="p2">z$b<mdash name="m"/>$m</p>"#;
    let doc = load(src).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(doc.rendered_text(doc.resolve_path("p2").unwrap()), "z ——");
}
