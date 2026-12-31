//! The input an `<answer>` makes for itself is disabled where one written in
//! it is: with the answer, by a container of it, and once no attempts are
//! left (INHERITANCE-1.4, INHERITANCE-1.10).

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::set;
use serde_json::Value;

/// The `disabled` each input but a `<booleanInput name="b">` is drawn with.
fn drawn(doc: &Document) -> Vec<bool> {
    fn find(j: &Value, out: &mut Vec<bool>) {
        match j {
            Value::Array(a) => a.iter().for_each(|x| find(x, out)),
            Value::Object(o) => {
                if j["kind"] == "component"
                    && j["type"].as_str().is_some_and(|n| n.ends_with("Input"))
                {
                    out.push(j["properties"]["disabled"] == true);
                }
                o.values().for_each(|x| find(x, out));
            }
            _ => {}
        }
    }
    let mut view = cells_core::view::View::new(
        doc,
        cells_core::view::DisplayFlags::default(),
        Default::default(),
    );
    let mut out = Vec::new();
    find(&serde_json::to_value(view.tree(doc)).unwrap(), &mut out);
    out
}

const ANSWERS: [&str; 5] = [
    "<answer name=\"a\">2</answer>",
    "<answer name=\"a\"><award><math>2</math></award></answer>",
    "<answer name=\"a\" type=\"text\">cat</answer>",
    "<answer name=\"a\" type=\"boolean\">true</answer>",
    "<answer name=\"a\"><choice credit=\"1\">x</choice><choice>y</choice></answer>",
];

#[test]
fn it_is_disabled_with_what_holds_its_answer() {
    for answer in ANSWERS {
        for src in [
            answer.replace("name=\"a\"", "name=\"a\" disabled"),
            format!("<section disabled>{answer}</section>"),
            format!("<section disabled><p>{answer}</p></section>"),
        ] {
            for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
                assert_eq!(drawn(&doc), [true], "{src}");
            }
        }
        assert_eq!(drawn(&load(answer).unwrap()), [false], "{answer}");
    }
}

#[test]
fn it_follows_a_reference() {
    for answer in ANSWERS {
        let src = format!("<section disabled=\"$b\">{answer}</section><booleanInput name=\"b\"/>");
        let mut doc = load(&src).unwrap();
        assert_eq!(drawn(&doc), [false, false], "{src}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(drawn(&doc), [true, false], "{src}");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(drawn(&doc), [false, false], "{src}");
    }
}

#[test]
fn it_is_disabled_once_no_attempts_are_left() {
    for answer in ANSWERS {
        let src = answer.replace("name=\"a\"", "name=\"a\" maxNumAttempts=\"1\"");
        let mut doc = load(&src).unwrap();
        assert_eq!(drawn(&doc), [false], "{src}");
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(drawn(&doc), [true], "{src}");
    }
}
