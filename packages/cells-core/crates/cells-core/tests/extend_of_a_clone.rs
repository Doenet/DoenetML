//! An extend with children of its own, written in an extend of a group,
//! of an element the group's extend clones (`<p extend="$a">B</p>` in
//! `<group extend="$h1">`, #4897): it holds the clone's children, then its
//! own, and follows what the clone follows. So does a copyWithState with
//! a child of its own in a case or an iteration of a copied div, of a
//! paragraph of the div (#5033).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

#[test]
fn an_extend_of_a_clone_with_a_child_of_its_own_follows_the_source() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="x"/><group name="h1"><p name="a">A<math name="m">$mi</math></p></group><group name="h2" extend="$h1"><p name="b" extend="$a">B<math name="m2">$b.m+1</math></p></group><p name="o">$h2.b|$h2.b.m2</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), [""; 0]);
    assert_eq!(text(&doc, "o"), "AxBx + 1|x + 1");
    type_into(&mut doc, "mi", "y");
    assert_eq!(text(&doc, "o"), "AyBy + 1|y + 1");
}

#[test]
fn a_graph_extending_a_cloned_graph_holds_both_and_reads_its_own() {
    let doc = load(
        r#"<group name="h1"><graph name="g"><point name="P">(1,2)</point></graph><graph name="g3" extend="$g"><circle name="d" radius="1"/></graph></group><group name="h2" extend="$h1"><graph name="g4" extend="$g3"><lineSegment name="s" endpoints="$g4.d.center $g.P"/></graph></group><p name="o">$h2.g4.s.endpoints|$h2.g4.P|$h2.g3.d.center</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), [""; 0]);
    assert_eq!(text(&doc, "o"), "(0, 0), (1, 2)|(1, 2)|(0, 0)");
}

/// A copyWithState of a div holds what the div does, case and iteration
/// included, and keeps its random picks.
#[test]
fn a_copy_with_state_with_a_child_in_a_case_or_an_iteration_of_a_copied_div() {
    for inner in [
        r#"<conditionalContent name="c"><case condition="true"><p copyWithState="$a">;<selectFromSequence to="1000" numToSelect="2"/></p></case></conditionalContent>"#,
        r#"<repeat name="r" for="1 2"><p name="g" copyWithState="$a">;<selectFromSequence to="1000" numToSelect="2"/></p></repeat>"#,
    ] {
        let src = format!(
            r#"<div name="s"><p name="a"><selectFromSequence to="1000" numToSelect="2"/></p>{inner}</div><div name="s2" copyWithState="$s"/>"#
        );
        let doc = load(&src).unwrap();
        assert_eq!(errors(&doc), [""; 0], "{src}");
        assert!(text(&doc, "s").contains(';'), "{src}");
        assert_eq!(text(&doc, "s2"), text(&doc, "s"), "{src}");
    }
}
