//! The host's `initializeCounters` (`LoadOptions::initialize_counters`,
//! #3996): the document's divisions are numbered from it, as in the
//! current core, in the viewer's load as in the whole one.

use cells_core::testing::test_utils::dast_json;
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, LoadOptions};

/// What a reference shows of each division, in the document's order, with
/// the counters starting at `start`: "Section 2.1".
fn labels(source: &str, start: &[(&str, f64)]) -> Vec<String> {
    let [pruned, whole] = [true, false].map(|prune| {
        let (doc, _) = Document::load(
            dast_json(source).as_bytes(),
            LoadOptions {
                prune,
                initialize_counters: start.iter().map(|&(t, n)| (t.to_string(), n)).collect(),
                ..Default::default()
            },
        )
        .unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let flat = serde_json::to_value(view.tree(&doc)).unwrap();
        let mut divisions: Vec<_> = flat["elements"]
            .as_object()
            .unwrap()
            .values()
            .filter(|e| e["type"] == "division")
            .collect();
        divisions.sort_by_key(|e| e["id"].as_u64());
        let label = |e: &serde_json::Value| {
            let of = &e["properties"]["xrefLabel"];
            let part = |key: &str| of[key].as_str().unwrap().to_string();
            format!("{} {}", part("label"), part("global_ident"))
        };
        divisions.into_iter().map(label).collect::<Vec<_>>()
    });
    assert_eq!(pruned, whole, "{source}");
    pruned
}

const MIXED: &str = "<section/><problem/><section><section/></section><example/>";

#[test]
fn a_counter_starts_at_the_number_of_a_division_it_counts() {
    assert_eq!(
        labels(MIXED, &[]),
        [
            "Section 1",
            "Problem 1",
            "Section 2",
            "Section 2.1",
            "Example 2"
        ]
    );
    assert_eq!(
        labels(MIXED, &[("problem", 5.0)]),
        [
            "Section 1",
            "Problem 5",
            "Section 2",
            "Section 2.1",
            "Example 6"
        ]
    );
    // The first entry for a counter is the one taken; a tag that is no
    // division, and a number that is none, count for nothing.
    assert_eq!(
        labels(
            MIXED,
            &[
                ("p", 9.0),
                ("subsection", f64::NAN),
                ("section", 4.0),
                ("paragraphs", 8.0),
                ("aside", 3.0),
            ]
        ),
        [
            "Section 4",
            "Problem 3",
            "Section 5",
            "Section 5.1",
            "Example 4"
        ]
    );
}

#[test]
fn the_count_goes_on_through_a_container_and_a_repeat() {
    let source = r#"<div><section/></div>
<repeatForSequence length="2"><section/></repeatForSequence>
<section/>"#;
    assert_eq!(
        labels(source, &[("section", 7.0)]),
        ["Section 7", "Section 8", "Section 9", "Section 10"]
    );
}

#[test]
fn a_document_element_starts_there_too() {
    let source = "<document><section/></document>";
    assert_eq!(labels(source, &[("section", 3.0)]), ["Section 3"]);
}
