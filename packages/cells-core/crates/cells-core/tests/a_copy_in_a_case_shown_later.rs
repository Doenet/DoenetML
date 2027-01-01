//! A copy of a value, written in a case, holds the value its source has
//! when the case is first shown, and keeps it (COPIES-1.1, COPIES-1.5,
//! #4554).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_value_copied_in_a_case_is_the_one_when_it_is_shown() {
    let mut doc = load(
        r#"<mathInput name="b" prefill="0"/><mathInput name="m" prefill="1"/><p name="p"><conditionalContent
        condition="$b=1"><math copy="$m.value"/> <number copy="$m.value"/> <text copy="$m.text"/></conditionalContent></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    for (input, typed, want) in [
        ("m", "7", ""),
        ("b", "1", "7 7 7"),
        ("m", "8", "7 7 7"),
        ("b", "0", ""),
        ("b", "1", "7 7 7"),
    ] {
        common::type_into(&mut doc, input, typed);
        assert_eq!(doc.rendered_text(p).trim(), want, "{input} typed {typed}");
    }
}
