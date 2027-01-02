//! A number with `renderAsMath` is sent with its LaTeX, beside its text,
//! as the JavaScript core sends it, so it is typeset as a math with the
//! same digits; so is a reference to it (number.render-as-math, #5812).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

fn props_of(src: &str, names: &[&str]) -> Vec<(Option<Value>, Option<Value>)> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    names
        .iter()
        .map(|n| {
            let c = doc.resolve_path(n).unwrap();
            let Element::Component { properties, .. } = &root.elements[&view.id_of(c).unwrap()]
            else {
                panic!("an error box at {n}");
            };
            (
                properties.get("renderAsMath").cloned(),
                properties.get("latex").cloned(),
            )
        })
        .collect()
}

#[test]
fn typeset_with_its_digits() {
    let got = props_of(
        r#"<p><number name="a" renderAsMath>pi</number>|<number name="b">pi</number>|<number name="c" renderAsMath="false">2</number></p>"#,
        &["a", "b", "c"],
    );
    assert_eq!(got[0], (Some(true.into()), Some("3.14".into())));
    assert_eq!(got[1], (None, None));
    assert_eq!(got[2], (None, None));
}

#[test]
fn an_extend_and_a_copy_are_typeset_as_it_is() {
    let got = props_of(
        r#"<p><number name="x" renderAsMath>5</number> <number name="a" extend="$x"/> <number name="b" copy="$x"/></p>"#,
        &["a", "b"],
    );
    for g in got {
        assert_eq!(g, (Some(true.into()), Some("5".into())));
    }
}

/// A number made from a number's value is a new value, with none of the
/// number's attributes but its display settings (PROPERTIES-1.1, #5242):
/// whether or not something reads the property.
#[test]
fn one_made_from_the_value_is_text() {
    let numbers = r#"<number name="n" renderAsMath displayDigits="3">1.23456</number><number name="m" extend="$n.value"/><number name="q" extend="$m"/><number name="z" copy="$n.value"/><number name="k" extend="$n"/><number name="w" extend="$n.value" renderAsMath/>"#;
    let reads = r#"<p name="p">$m.renderAsMath $q.renderAsMath $z.renderAsMath $k.renderAsMath $w.renderAsMath</p>"#;
    for src in [numbers.to_string(), format!("{numbers}{reads}")] {
        let got = props_of(&src, &["m", "q", "z", "k", "w"]);
        let math = || (Some(Value::from(true)), Some(Value::from("1.23")));
        let text = || (None, None);
        assert_eq!(got, [text(), text(), text(), math(), math()], "{src}");
    }
    let doc = load(&format!("{numbers}{reads}")).unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "false false false true true");
}
