//! An `<updateValue>` of a setting of words (`$m.simplify`) whose newValue is
//! written as none of them can never act: an error at load (ACTIONS-1.3).

use cells_core::testing::test_utils::load;
mod common;

fn clicked(new_value: &str, prop: &str) -> (String, Vec<String>) {
    let mut doc = load(&format!(
        r#"<math name="x">a+a</math><updateValue name="u" target="$x.{prop}" newValue="{new_value}" type="text"/><p name="p">$x.{prop}</p>"#
    ))
    .unwrap();
    if let Some(u) = doc.resolve_path("u") {
        doc.act(u, "updateValue", &[]);
    }
    let errors = doc.diagnostics().iter().map(|d| d.message.clone());
    (
        common::text(&doc, "p"),
        errors.filter(|m| m.contains("can never act")).collect(),
    )
}

#[test]
fn a_word_that_is_none_of_a_settings_is_an_error_and_changes_nothing() {
    for (word, prop, was) in [
        ("7", "simplify", "none"),
        ("nonsense", "renderMode", "inline"),
    ] {
        let (shows, errors) = clicked(word, prop);
        assert_eq!(shows, was);
        assert_eq!(errors.len(), 1, "{word} {prop}: {errors:?}");
    }
}

#[test]
fn a_word_of_the_setting_sets_it() {
    for (word, prop) in [
        ("full", "simplify"),
        ("numbersPreserveOrder", "simplify"),
        ("display", "renderMode"),
    ] {
        assert_eq!(clicked(word, prop), (word.to_string(), vec![]));
    }
}
