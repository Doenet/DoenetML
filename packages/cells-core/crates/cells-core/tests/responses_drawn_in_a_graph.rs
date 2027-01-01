//! An answer's responses read whole in a graph are drawn there, where they
//! are points, vectors or lists of them (ANSWERS-1.2, #5323): they were
//! maths, which a graph doesn't draw.

use cells_core::testing::test_utils::load;
use cells_core::view::View;

/// The renderers of what the last graph of `source` holds.
fn drawn(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let tree = View::new(&doc, Default::default(), Default::default()).tree(&doc);
    let tree = serde_json::to_value(tree).unwrap();
    let elements = tree["elements"].as_object().unwrap();
    let graphs = elements.iter().filter(|(_, e)| e["type"] == "graph");
    let last = graphs.max_by_key(|(k, _)| k.parse::<usize>().unwrap());
    (last.unwrap().1["children"].as_array().unwrap().iter())
        .filter(|c| !c.is_string())
        .map(|c| elements[&c.to_string()]["type"].as_str().unwrap().into())
        .collect()
}

#[test]
fn points_and_vectors_are_drawn() {
    let setup = r#"<graph><point name="P">(1,2)</point><point name="Q">(3,4)</point><list name="pl" type="point">(1,2) (3,4)</list><list name="vl" type="vector">(5,6)</list><line name="l" through="(1,2) (3,4)"/></graph><mathInput name="mi"/>"#;
    for (named, when, read, shown) in [
        (
            "$P $Q",
            "$P = $Q",
            "currentResponses",
            &["point", "point"][..],
        ),
        ("$P", "$P = (1,2)", "currentResponse", &["point"]),
        ("$P", "$P = (1,2)", "currentResponses", &["point"]),
        (
            "$pl $vl",
            "$pl = (1,2), (3,4) and $vl = (5,6)",
            "currentResponses",
            &["point", "point", "vector"],
        ),
        // An input the award only reads is no response.
        ("$P", "$P = $mi", "currentResponses", &["point"]),
        // Of an answer with another response they are as they were.
        ("$P $mi", "$P = $mi", "currentResponses", &["math", "math"]),
    ] {
        let source = format!(
            r#"{setup}<answer name="a"><award referencesAreResponses="{named}"><when>{when}</when></award></answer><graph>$a.{read}</graph>"#
        );
        assert_eq!(drawn(&source), shown, "{named} {when} {read}");
    }
}
