//! A `width` or a `height` given by a number a reader enters follows it, in
//! pixels (ATTRIBUTES-1.2), and a setting of an answer that is read as the
//! document loads, given by one, is an error at it that leaves the answer
//! (DIAGNOSTICS-2.8).

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};
use serde_json::{Value, json};

/// The property `name` of the component of type `ty` in the view.
fn drawn(doc: &Document, ty: &str, name: &str) -> Value {
    fn find(j: &Value, ty: &str) -> Option<Value> {
        match j {
            Value::Array(a) => a.iter().find_map(|x| find(x, ty)),
            Value::Object(o) if j["kind"] == "component" && j["type"] == ty => {
                let _ = o;
                Some(j["properties"].clone())
            }
            Value::Object(o) => o.values().find_map(|x| find(x, ty)),
            _ => None,
        }
    }
    let mut view = cells_core::view::View::new(
        doc,
        cells_core::view::DisplayFlags::default(),
        Default::default(),
    );
    find(&serde_json::to_value(view.tree(doc)).unwrap(), ty).unwrap()[name].clone()
}

#[test]
fn a_size_follows_a_number() {
    for (ty, name) in [("slider", "width"), ("spreadsheet", "width")] {
        let src = format!(r#"<mathInput name="n" prefill="200"/><{ty} name="s" {name}="$n"/>"#);
        for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            let size = |n: f64| json!({ "size": n, "isAbsolute": true });
            assert_eq!(drawn(&doc, ty, name), size(200.0), "{ty}");
            common::type_into(&mut doc, "n", "120");
            assert_eq!(drawn(&doc, ty, name), size(120.0), "{ty}");
        }
    }
}

#[test]
fn a_setting_of_an_answer_that_can_t_follow_leaves_the_answer() {
    for name in [
        "creditByAttempt",
        "numSignErrorsMatched",
        "numPeriodicSetMatchesRequired",
    ] {
        let doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/><answer name="a" {name}="$n"><award><math>x</math></award></answer>"#
        ))
        .unwrap();
        assert!(doc.resolve_path("a").is_some(), "{name}");
        let codes: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code.starts_with("doenet-e") || d.code.starts_with("cells-"))
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, ["doenet-e0090"], "{name}");
    }
}

#[test]
fn a_matrix_whose_size_can_t_follow_is_made_without_it() {
    let doc = load(
        r#"<mathInput name="n" prefill="1"/><p name="p"><matrix numRows="$n"><row>1 2</row><row>3 4</row></matrix></p>"#,
    )
    .unwrap();
    assert!(common::text(&doc, "p").contains('4'));
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0090"));
}
