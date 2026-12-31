//! A pretzel's hidden statement isn't drawn: its place names no
//! statement, and its text is nowhere in the tree, while its problem's
//! answer and box are (#5044), as a hidden statement in a plain problem
//! isn't drawn.

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn a_hidden_statement_in_a_pretzel_is_not_drawn() {
    let doc = load(
        r#"<pretzel>
  <problem><statement hide><p>P1</p></statement><answer>A1</answer></problem>
  <problem><statement><p>P2</p></statement><answer>A2</answer></problem>
</pretzel>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    let tree = serde_json::to_value(view.tree(&doc)).unwrap();
    let text = tree.to_string();
    assert!(!text.contains("P1"), "{text}");
    assert!(text.contains("P2"), "{text}");
    let places = find(&tree, "places").expect("the pretzel's places");
    let places = places.as_array().unwrap();
    let hidden: Vec<bool> = places.iter().map(|p| p["statement"].is_null()).collect();
    assert_eq!(hidden.iter().filter(|&&h| h).count(), 1, "{places:?}");
    assert!(
        places
            .iter()
            .all(|p| !p["answer"].is_null() && !p["response"].is_null()),
        "{places:?}"
    );
}

fn find<'a>(v: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    match v {
        serde_json::Value::Object(m) => {
            m.get(key).or_else(|| m.values().find_map(|x| find(x, key)))
        }
        serde_json::Value::Array(a) => a.iter().find_map(|x| find(x, key)),
        _ => None,
    }
}
