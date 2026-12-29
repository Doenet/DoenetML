//! One value made from a whole repeat, even of one iteration, is an error
//! at the extend; one made from an iteration is made (REFERENCES-2.2,
//! #5013).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn errors(doc: &cells_core::Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("doenet-e"))
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_math_from_a_repeat_is_an_error_and_one_from_its_iteration_is_made() {
    for of in ["1", "1 2"] {
        let doc = load(&format!(
            r#"<repeat name="r" for="{of}" valueName="v"><math>$v</math></repeat>
            <p name="p"><math extend="$r"/></p><p name="q"><math extend="$r[1]"/></p>"#
        ))
        .unwrap();
        assert_eq!(errors(&doc), ["doenet-e0064"], "for={of}");
        assert_eq!(text(&doc, "q"), "1");
    }
}

#[test]
fn a_math_in_a_repeat_extending_it_is_one_error() {
    let doc = load(
        r#"<p name="p"><repeat name="r" for="1 2"><math extend="$r"/></repeat></p><p name="q">after</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["doenet-e0064"]);
    assert_eq!(text(&doc, "q"), "after");
}
