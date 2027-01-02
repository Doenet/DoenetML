//! A number or a math holding an `<intComma>` is the number it groups, in a
//! document that reads no other component's math (intComma.value, #4652).

use cells_core::testing::test_utils::load;

#[test]
fn a_value_holding_an_int_comma_is_its_number() {
    for (held, shows) in [
        ("<number><intComma>12345</intComma></number>", "12345"),
        ("<number><intComma>12345</intComma> + 1</number>", "12346"),
        ("<math><intComma>12345</intComma></math>", "12345"),
    ] {
        let doc = load(&format!(r#"<p name="p">{held}</p>"#)).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{held}");
    }
}
