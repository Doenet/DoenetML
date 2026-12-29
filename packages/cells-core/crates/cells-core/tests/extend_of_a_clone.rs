//! An extend with children of its own, written in an extend of a group,
//! of an element the group's extend clones (`<p extend="$a">B</p>` in
//! `<group extend="$h1">`, #4897): it holds the clone's children, then its
//! own, and follows what the clone follows.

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
