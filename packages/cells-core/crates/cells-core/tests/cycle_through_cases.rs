//! A math extending a conditional whose case names a second conditional,
//! whose case names the math, is a cycle: an error at each reference on
//! it and at the extend, decided from the source whichever case shows
//! (DIAGNOSTICS-2.5, #5013).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::{Child, Element};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// How many error boxes the view draws in each paragraph, in order.
fn boxes_by_paragraph(doc: &Document) -> Vec<usize> {
    let tree = View::new(doc, DisplayFlags::default(), HashMap::new()).tree(doc);
    fn count(tree: &cells_core::api::Tree, c: &Child) -> usize {
        match c {
            Child::Element(e) => match &tree.elements[e] {
                Element::Component { children, .. } => {
                    children.iter().map(|c| count(tree, c)).sum()
                }
                Element::Error { .. } => 1,
            },
            _ => 0,
        }
    }
    let Element::Component { children, .. } = &tree.elements[&tree.root] else {
        panic!("a document");
    };
    (children.iter())
        .filter(|c| {
            matches!(c, Child::Element(e) if matches!(&tree.elements[e],
                Element::Component { component_type, .. } if component_type == "p"))
        })
        .map(|c| count(&tree, c))
        .collect()
}

#[test]
fn a_cycle_through_two_conditionals_is_an_error_at_each_reference() {
    let doc = load(
        r#"<booleanInput name="b"/><p name="x"><conditionalContent name="X"><case condition="$b">$c</case><else><text>t</text></else></conditionalContent></p><p name="y"><conditionalContent name="Y"><case condition="$b">$X</case><else><math>2</math></else></conditionalContent></p><p name="p">[<math name="c" extend="$Y"/>]</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(
        errors.iter().all(|(code, _)| *code == "doenet-e0005"),
        "{errors:?}"
    );
    assert!(errors.iter().any(|(_, m)| m.contains("`$c`")), "{errors:?}");
    assert!(errors.iter().any(|(_, m)| m.contains("`$X`")), "{errors:?}");
    // A box at each reference, at its case not shown, and at the math.
    assert_eq!(boxes_by_paragraph(&doc), [1, 1, 1]);
}

/// A third conditional whose case names the second shows no box of the
/// cycle at its case not shown: the box is where `$c` is written.
#[test]
fn a_copy_of_a_conditional_on_the_cycle_shows_no_box_of_it() {
    let doc = load(
        r#"<booleanInput name="b"/><p name="w"><conditionalContent name="W"><case condition="$b">$X</case><else><math>3</math></else></conditionalContent></p><p name="x"><conditionalContent name="X"><case condition="$b">$c</case><else><text>t</text></else></conditionalContent></p><p name="y"><conditionalContent name="Y"><case condition="$b">$X</case><else><math>2</math></else></conditionalContent></p><p name="p">[<math name="c" extend="$Y"/>]</p>"#,
    )
    .unwrap();
    assert_eq!(boxes_by_paragraph(&doc), [0, 1, 1, 1]);
}

/// Without the loop, the extend's error is the type it can't be made as.
#[test]
fn without_the_loop_the_extend_is_its_own_error() {
    let doc = load(
        r#"<booleanInput name="b"/><p name="x"><conditionalContent name="X"><case condition="$b"><math>1</math></case><else><text>t</text></else></conditionalContent></p><p name="y"><conditionalContent name="Y"><case condition="$b">$X</case><else><math>2</math></else></conditionalContent></p><p name="p">[<math name="c" extend="$Y"/>]</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["doenet-e0065"]);
}
