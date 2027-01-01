//! What a case or a group writes beside text of a `<math>` is math text read
//! where it stands (conditionalContent.in-math, LISTS-2.4): the digits `4`
//! and `2` are 42. Where nothing else was in the math they were a product,
//! 8, though `4` and `2` before `+1` were 42.

use cells_core::testing::test_utils::load;

fn shown(body: &str) -> String {
    let source = format!(r#"<boolean name="b" hide>true</boolean><p name="p">{body}</p>"#);
    let doc = load(&source).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{body}"
    );
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn digits_beside_digits_are_one_number() {
    let case = |s: &str| format!(r#"<conditionalContent condition="$b">{s}</conditionalContent>"#);
    for (math, shows) in [
        (format!("4{}", case("2")), "42"),
        (format!("4{}0", case("2")), "420"),
        (format!("-4{}", case("2")), "-42"),
        (format!("1.{}", case("5")), "1.5"),
        ("4<group>2</group>".into(), "42"),
        ("4<!-- two -->2".into(), "42"),
        // A space, or a component, between is a product.
        (format!("4 {}", case("2")), "4 * 2"),
        ("4<number>2</number>".into(), "4 * 2"),
    ] {
        assert_eq!(shown(&format!("<math>{math}</math>")), shows, "{math}");
    }
    assert_eq!(
        shown(&format!("<math simplify>4{}</math>", case("2"))),
        "42"
    );
}
