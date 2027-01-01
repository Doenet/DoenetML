//! A choice made with extend is an error at it (ANSWERS-2.2), even where
//! the choice input holding it is an error of its own, a copyWithState of
//! a shuffled input adding options (DIAGNOSTICS-2.3, #4943).

use cells_core::dast::{NodeId, NodeKind};
use cells_core::testing::test_utils::{dast_json, load};

/// Each error's code and the tag it marks.
fn errors(src: &str) -> Vec<(&'static str, String)> {
    let doc = load(src).unwrap();
    let d = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    let tag = |n: NodeId| match d.kind(n) {
        NodeKind::Element => d.str(n).to_string(),
        k => format!("{k:?}"),
    };
    let mut list: Vec<_> = (doc.diagnostics().iter())
        .filter(|x| x.kind == cells_core::DiagnosticKind::Error)
        .map(|x| (x.code, x.node.map(tag).unwrap_or_default()))
        .collect();
    list.sort();
    list
}

const X: &str = r#"<choiceInput name="x" shuffleOrder><choice name="c">a</choice><choice>b</choice></choiceInput>"#;

#[test]
fn a_choice_extend_in_a_copy_with_state_adding_options_is_an_error_too() {
    assert_eq!(
        errors(&format!(
            r#"{X}<choiceInput copyWithState="$x"><label>P</label><choice extend="$c"/></choiceInput>"#
        )),
        [
            ("doenet-e0069", "choiceInput".to_string()),
            ("doenet-e0078", "choice".to_string())
        ]
    );
}

#[test]
fn a_choice_copy_there_is_no_error_of_its_own() {
    assert_eq!(
        errors(&format!(
            r#"{X}<choiceInput copyWithState="$x"><label>P</label><choice copy="$c"/></choiceInput>"#
        )),
        [("doenet-e0069", "choiceInput".to_string())]
    );
}

/// The input's box shows its own error, and the choice's has a box after
/// it: two errors are two boxes (DIAGNOSTICS-1.2, #3075).
#[test]
fn a_box_each_where_the_input_is_refused() {
    let boxes = |s: String| load(&s).unwrap().error_boxes().len();
    assert_eq!(
        boxes(format!(
            r#"{X}<choiceInput><label>P</label><choice extend="$c"/></choiceInput>"#
        )),
        1
    );
    assert_eq!(
        boxes(format!(
            r#"{X}<choiceInput copyWithState="$x"><label>P</label><choice extend="$c"/></choiceInput>"#
        )),
        1
    );
}
