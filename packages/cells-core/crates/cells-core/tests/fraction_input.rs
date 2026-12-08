//! `<fractionInput>`: the inputs it owns (ADR 0045), unnamed and holding
//! state; that it is its answer's input; and what its refusal of a math
//! child says. Typing into its boxes, the fraction they make, and the
//! fraction input bound or as an answer's input are in its spec
//! (`src/components/inputs/fraction_input.spec.rs`).

use cells_core::components::ComponentType;

use cells_core::testing::test_utils::{load, load_error, load_unpruned};
use cells_core::{Child, CompIdx, Document};

/// The fraction input's owned inputs, numerator first.
fn boxes(doc: &Document, name: &str) -> Vec<CompIdx> {
    let fi = doc.resolve_path(name).unwrap();
    doc.children(fi)
        .filter_map(|c| match c {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
        .filter(|&k| doc.component_type(k) == ComponentType::FractionInputPart)
        .collect()
}

#[test]
fn it_owns_a_numerator_and_a_denominator_input() {
    let doc = load_unpruned(r#"<fractionInput name="fi"/>"#).unwrap();
    let bs = boxes(&doc, "fi");
    assert_eq!(bs.len(), 2);
    for &b in &bs {
        assert_eq!(doc.name(b), None, "made for it, unnamed");
        assert!(doc.is_essential(doc.prop_cells(b, "expr").unwrap()[0]));
    }
}

#[test]
fn it_is_its_answers_input() {
    let doc = load(
        r#"<answer name="ans"><fractionInput name="fi"/><award><math>2/3</math></award></answer>"#,
    )
    .unwrap();
    let ans = doc.resolve_path("ans").unwrap();
    assert_eq!(
        doc.answer_inputs(ans),
        vec![doc.resolve_path("fi").unwrap()]
    );
}

/// A `<math>` child is math inside math, refused (COMP-1), the message
/// naming what was written.
#[test]
fn a_math_child_is_refused_naming_it() {
    let (_, m) = load_error(r#"<fractionInput name="fi"><math>a/b</math></fractionInput>"#);
    assert!(m.contains("<fractionInput> whose content"), "{m}");
}
