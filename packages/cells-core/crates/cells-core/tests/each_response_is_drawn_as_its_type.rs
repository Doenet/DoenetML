//! An answer's whole record of several responses, shown by a reference, is
//! drawn a response at a time, each as what it is: a math typeset, a text, a
//! boolean (TYPES-2.2). What it shows as text is the same.

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

mod common;
use common::{text, type_into};

/// What the paragraph that says `marker` first holds: each element's type
/// and value, and the text between.
fn drawn(root: &Value, marker: &str) -> Vec<String> {
    let elements = root["elements"].as_object().unwrap();
    let p = (elements.values())
        .find(|e| e["children"][0].as_str() == Some(marker))
        .unwrap();
    (p["children"].as_array().unwrap().iter())
        .skip(1)
        .map(|child| match child.as_str() {
            Some(text) => text.to_string(),
            None => {
                let e = &elements[&child.to_string()];
                let shown = match &e["properties"]["latex"] {
                    Value::Null => &e["properties"]["value"],
                    latex => latex,
                };
                format!("{} {shown}", e["type"].as_str().unwrap())
            }
        })
        .collect()
}

#[test]
fn each_is_drawn_as_its_type_as_it_changes() {
    let answer = r#"<answer name="a" displayDigitsForResponses="3"><mathInput name="mi"/><textInput name="ti"/><booleanInput name="bi"/></answer>"#;
    let shows = |a: &str| {
        format!(
            r#"<p name="now">now ${a}.currentResponses</p><p name="sent">sent ${a}.submittedResponses</p>"#
        )
    };
    for (scope, doenetml) in [
        ("", format!("{answer}{}", shows("a"))),
        // Of a copied answer.
        (
            "t.",
            format!(
                r#"<section name="s">{answer}</section><section name="t" copy="$s"/>{}"#,
                shows("t.a")
            ),
        ),
    ] {
        let mut doc = load(&doenetml).unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let tree = serde_json::to_value(view.tree(&doc)).unwrap();
        let now = drawn(&tree, "now ");
        assert_eq!(now[0], "math \"\u{ff3f}\"", "{now:?}");
        assert_eq!(now.last().unwrap(), "boolean false", "{now:?}");
        assert_eq!(now.len(), 5, "{now:?}");

        let tick = type_into(&mut doc, &format!("{scope}mi"), "x/1.23456");
        view.after_tick(&doc, &tick);
        let ti = doc.resolve_path(&format!("{scope}ti")).unwrap();
        let id = doc.typed_text("a b");
        let tick = doc.act(ti, "updateImmediateValue", &[id]);
        view.after_tick(&doc, &tick);
        let tick = doc.act(ti, "updateValue", &[]);
        view.after_tick(&doc, &tick);
        let a = doc.resolve_path(&format!("{scope}a")).unwrap();
        let tick = doc.act(a, "submitAnswer", &[]);
        view.after_tick(&doc, &tick);
        let tree = serde_json::to_value(view.tree(&doc)).unwrap();
        let each = [
            r#"math "\\frac{x}{1.23}""#,
            ", ",
            r#"text "a b""#,
            ", ",
            "boolean false",
        ];
        assert_eq!(drawn(&tree, "now "), each);
        assert_eq!(drawn(&tree, "sent "), each);
        assert_eq!(text(&doc, "now"), "now x/1.23, a b, false");
        assert_eq!(text(&doc, "sent"), "sent x/1.23, a b, false");
    }
}

#[test]
fn a_change_alone_is_sent() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><mathInput name="mj"/></answer><p>now $a.currentResponses</p>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    view.tree(&doc);
    let tick = type_into(&mut doc, "mj", "x/2");
    // The response alone is sent again, not the paragraph it is in.
    let sent = serde_json::to_string(&view.after_tick(&doc, &tick)).unwrap();
    assert!(sent.contains(r#"\\frac{x}{2}"#), "{sent}");
    assert!(!sent.contains("now "), "{sent}");
}

#[test]
fn one_response_is_drawn_as_the_value_it_is_of() {
    for (read, as_drawn) in [("$P.y", "math \"-5\""), ("$n", "number null")] {
        let mut doc = load(&format!(
            r#"<graph><point name="P">(3,-5)</point></graph><number name="n">-5</number>
            <answer name="a"><award><when>{read} &lt; 0</when></award></answer>
            <p>sent $a.submittedResponses</p>"#
        ))
        .unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        view.tree(&doc);
        let a = doc.resolve_path("a").unwrap();
        let tick = doc.act(a, "submitAnswer", &[]);
        view.after_tick(&doc, &tick);
        let tree = serde_json::to_value(view.tree(&doc)).unwrap();
        assert_eq!(drawn(&tree, "sent "), [as_drawn], "{read}");
    }
}
