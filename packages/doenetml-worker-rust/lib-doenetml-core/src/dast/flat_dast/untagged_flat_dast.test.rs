use assert_json_diff::assert_json_eq;

use super::*;
use crate::test_utils::*;

#[test]
fn can_flatten_dast_root() {
    let source = r#"<document>hi<foo my_attr="777 $x.y.z[$a]"/>and$$f(<bar>xxx</bar>)</document>"#;
    let dast_root = dast_root_no_position(source);
    let flat_root = FlatRoot::from_dast(&dast_root);
    // It is easier to compare JSON, so we serialize and deserialize for the comparison.
    assert_json_eq!(
        serde_json::to_value(&flat_root).unwrap(),
        json!(
            {
                "type": "flatRoot",
                "children": [0],
                "sources": [source],
                "nodes": [
                  {
                    "type": "element",
                    "name": "document",
                    "children": ["hi", 1, "and", 4],
                    "attributes": [],
                    "idx": 0
                  },
                  {
                    "type": "element",
                    "name": "foo",
                    "parent": 0,
                    "children": [],
                    "attributes": [
                      { "type": "attribute", "name": "my_attr", "parent": 1, "children": ["777 ", 2] }
                    ],
                    "idx": 1
                  },
                  {
                    "type": "ref",
                    "parent": 1,
                    "path": [
                      { "type": "flatPathPart", "name": "x", "index": [] },
                      { "type": "flatPathPart", "name": "y", "index": [] },
                      { "type": "flatPathPart", "name": "z", "index": [{"value": [3]}] }
                    ],
                    "idx": 2
                  },
                  {
                    "type": "ref",
                    "parent": 2,
                    "path": [
                      { "type": "flatPathPart", "name": "a", "index": [] },
                    ],
                    "idx": 3
                  },
                  {
                    "type": "functionRef",
                    "parent": 0,
                    "path": [{ "type": "flatPathPart", "name": "f", "index": [] }],
                    "input": [[5]],
                    "idx": 4
                  },
                  {
                    "type": "element",
                    "name": "bar",
                    "parent": 4,
                    "children": ["xxx"],
                    "attributes": [],
                    "idx": 5
                  }
                ]
              }
        )
    );
}

#[test]
fn can_iterate_parents() {
    let dast_root = dast_root_no_position(r#"<document><a><b></b><x><c/></x></a></document>"#);
    let flat_root = FlatRoot::from_dast(&dast_root);
    let parent_names = FlatRootOrFragment::Root(&flat_root)
        // Iterate from the `c` node
        .parent_iter(4)
        .map(|e| e.name.clone())
        .collect::<Vec<_>>();
    assert_eq!(vec!["x", "a", "document"], parent_names);
}

#[test]
fn can_iterate_parents_of_an_element_written_inside_an_index() {
    // What is written between a reference's index brackets is parented to the
    // reference, not to an element. The reference is not an ancestor element, so the
    // iterator steps over it and reports where the reference itself sits — which is
    // what lets a name written in an index resolve from the surrounding document.
    let dast_root =
        dast_root_no_position(r#"<document><a><x>$m[<c name="n"/>]</x></a></document>"#);
    let flat_root = FlatRoot::from_dast(&dast_root);

    let c_idx = flat_root
        .nodes
        .iter()
        .find_map(|node| match node {
            FlatNode::Element(element) if element.name == "c" => Some(element.idx),
            _ => None,
        })
        .expect("the element written in the index should be a node of its own");

    // Its parent is the `$m` reference rather than an element.
    assert!(matches!(
        flat_root.nodes[flat_root.nodes[c_idx].parent().unwrap()],
        FlatNode::Ref(_)
    ));

    let parent_names = FlatRootOrFragment::Root(&flat_root)
        .parent_iter(c_idx)
        .map(|e| e.name.clone())
        .collect::<Vec<_>>();
    assert_eq!(vec!["x", "a", "document"], parent_names);
}

#[test]
fn can_iterate_parents_of_an_element_written_as_a_function_reference_argument() {
    // The same shape one layer over: a function reference's arguments are parented
    // to the function reference. This one is not new — `$$f(<math>3</math>)` has
    // parsed into an element argument for as long as `gobbleFunctionArguments` has
    // existed — so before the iterator learned to step over a non-element parent,
    // building the resolver for it panicked.
    let dast_root =
        dast_root_no_position(r#"<document><a><x>$$f(<c name="n"/>)</x></a></document>"#);
    let flat_root = FlatRoot::from_dast(&dast_root);

    let c_idx = flat_root
        .nodes
        .iter()
        .find_map(|node| match node {
            FlatNode::Element(element) if element.name == "c" => Some(element.idx),
            _ => None,
        })
        .expect("the element written as an argument should be a node of its own");

    assert!(matches!(
        flat_root.nodes[flat_root.nodes[c_idx].parent().unwrap()],
        FlatNode::FunctionRef(_)
    ));

    let parent_names = FlatRootOrFragment::Root(&flat_root)
        .parent_iter(c_idx)
        .map(|e| e.name.clone())
        .collect::<Vec<_>>();
    assert_eq!(vec!["x", "a", "document"], parent_names);
}

#[test]
fn can_print_to_xml() {
    let dast_root = dast_root_no_position(r#"<document><a><b></b><x><c/></x></a></document>"#);
    let flat_root = FlatRoot::from_dast(&dast_root);
    assert_eq!(
        "<document><a><b /><x><c /></x></a></document>",
        flat_root.to_xml()
    );

    let dast_root = dast_root_no_position(
        r#"<document><a foo="bar" baz="zip"><b /><x><c/></x></a></document>"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    assert_eq!(
        r#"<document><a baz="zip" foo="bar"><b /><x><c /></x></a></document>"#,
        flat_root.to_xml()
    );

    let dast_root = dast_root_no_position(r#"<x>"#);
    let flat_root = FlatRoot::from_dast(&dast_root);
    assert_eq!(
        r#"<document><x><_error message="Invalid DoenetML: The tag `<x>` has no closing tag. Expected a self-closing tag or a `</x>` tag."/></x></document>"#,
        flat_root.to_xml()
    );
}

#[test]
fn calculate_children_position() {
    let source = r#"<document>hi <text>bye</text></document>"#;
    let dast_root = dast_root(source);
    let flat_root = FlatRoot::from_dast(&dast_root);
    // It is easier to compare JSON, so we serialize and deserialize for the comparison.

    assert_json_eq!(
        serde_json::to_value(&flat_root).unwrap(),
        json!(
            {
                "type": "flatRoot",
                "children": [0],
                "sources": [source],
                "nodes": [
                  {
                    "type": "element",
                    "name": "document",
                    "children": ["hi ", 1],
                    "attributes": [],
                    "idx": 0,
                    "position": {
                      "start": {"line": 1, "column": 1, "offset": 0},
                      "end": {"line": 1, "column": 41, "offset": 40}
                    },
                    "childrenPosition": {
                      "start": {"line": 1, "column": 11, "offset": 10},
                      "end": {"line": 1, "column": 30, "offset": 29}
                    }
                  },
                  {
                    "type": "element",
                    "name": "text",
                    "parent": 0,
                    "children": ["bye"],
                    "attributes": [],
                    "idx": 1,
                    "position": {
                      "start": {"line": 1, "column": 14, "offset": 13},
                      "end": {"line": 1, "column": 30, "offset": 29}
                    },
                    "childrenPosition": {
                      "start": {"line": 1, "column": 20, "offset": 19},
                      "end": {"line": 1, "column": 23, "offset": 22}
                    }
                  },
                ]
              }
        )
    );
}

/// The wire format for a coded parser diagnostic, end to end: `@doenet/parser`
/// writes `code`/`args` on the DAST error node, that JSON is deserialized into
/// a `DastError` here, and flattening has to hand both to the `FlatError` the
/// worker reads on the far side (#1549). The core never looks at either — this
/// is the test that says so, because a field nothing reads is exactly the kind
/// that gets dropped by a refactor and missed.
#[test]
fn flattening_carries_a_parser_diagnostic_code() {
    // An unclosed `<p>`, which the parser reports as `doenet-e0008` with the
    // tag and the tag name filling the message in.
    let dast_root = dast_root_no_position("<p>hello");
    let flat_root = FlatRoot::from_dast(&dast_root);

    let error = flat_root
        .nodes
        .iter()
        .find_map(|node| match node {
            FlatNode::Error(error) => Some(error),
            _ => None,
        })
        .expect("an unclosed tag should have flattened to an error node");

    assert_eq!(error.code.as_deref(), Some("doenet-e0008"));
    assert_eq!(
        error
            .args
            .as_ref()
            .and_then(|args| args.get("tagName"))
            .and_then(|value| value.as_str()),
        Some("p")
    );
    // The English the parser wrote rides along unchanged, so anything without
    // the message catalogs still has something to show.
    assert!(error.message.starts_with("Invalid DoenetML: The tag `<p>`"));
}

/// The attribute names of the first element in `source`, in the order the
/// flattener produced them.
///
/// Deliberately does not go through `FlatRoot::to_xml`, which sorts attributes
/// before printing "to ensure stable printing" -- that sort is what kept the
/// nondeterminism these tests are about invisible to the suite.
fn flattened_attribute_names(source: &str) -> Vec<String> {
    let flat_root = FlatRoot::from_dast(&dast_root(source));
    flat_root
        .nodes
        .iter()
        .find_map(|node| match node {
            FlatNode::Element(element) if !element.attributes.is_empty() => Some(
                element
                    .attributes
                    .iter()
                    .map(|attribute| attribute.name.clone())
                    .collect(),
            ),
            _ => None,
        })
        .expect("no element with attributes was flattened")
}

#[test]
fn flattens_attributes_in_source_order() {
    // Written out of alphabetical order on purpose: sorting by name would pass
    // an `x, y, name` document while still moving the indices if #122 ever
    // replaces the map with a `Vec`.
    assert_eq!(
        flattened_attribute_names(r#"<point y="1" x="0" name="P" />"#),
        vec!["y", "x", "name"]
    );
}

#[test]
fn flattens_attributes_in_the_same_order_every_time() {
    // `DastElement::attributes` is a `HashMap`, and std gives every new map a
    // different iteration order, even within one process -- so repeating the
    // build is what catches the defect. A single build proves nothing: before
    // the fix, ten builds of this document gave five different orders, and
    // saved reader state keyed on the resulting indices could restore a
    // dragged point with its coordinates swapped (Doenet/DoenetML#1944).
    let source = r#"<point x="0" y="1" name="P" />"#;
    let first = flattened_attribute_names(source);

    for _ in 0..20 {
        assert_eq!(flattened_attribute_names(source), first);
    }
}
