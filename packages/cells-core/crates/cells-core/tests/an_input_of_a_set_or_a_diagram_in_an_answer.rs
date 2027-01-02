//! An input whose value is a set or a diagram, written in an answer, is its
//! response as any input is (ANSWERS-1.2), compared in a `<when>`; and a
//! `<parsons>` a `<considerAsResponses>` names is one, recording the order
//! of its blocks as one written in the answer does.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{CompIdx, Document};
use common::text;

const SHOWN: &str = r#"<p name="p">$a.creditAchieved $a.numResponses $a.submittedResponses</p>"#;

fn submitted(answer: &str) -> Document {
    let mut doc = load(&format!("{answer}{SHOWN}")).unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    doc
}

fn adds_an_input(doc: &Document) -> bool {
    (0..doc.n_components() as u32)
        .map(CompIdx::new)
        .any(|c| doc.component_type(c).tag() == "mathInput")
}

#[test]
fn a_subset_input_in_an_answer_is_its_response() {
    for (entered, credit) in [("(-2,2)", "1"), ("(-2,3)", "0")] {
        let doc = submitted(&format!(
            r#"<answer name="a"><subsetOfRealsInput name="s" prefill="{entered}"/><award><when>$s = <subsetOfReals>(-2,2)</subsetOfReals></when></award></answer>"#
        ));
        let shown = entered.replace(',', ", ");
        assert_eq!(text(&doc, "p"), format!("{credit} 1 {shown}"));
        assert!(!adds_an_input(&doc));
    }
}

#[test]
fn an_orbital_input_in_an_answer_is_its_response() {
    let doc = submitted(
        r#"<answer name="a"><orbitalDiagramInput name="o" prefill="(u)"/><award><when>$o = <orbitalDiagram>(u)</orbitalDiagram></when></award></answer>"#,
    );
    assert_eq!(text(&doc, "p"), r#"1 1 [{"orbitalText":"","boxes":["U"]}]"#);
    assert!(!adds_an_input(&doc));
}

// Content with no `<when>` isn't compared with the set: an error, never a
// second input beside it.
#[test]
fn content_beside_a_subset_input_is_refused() {
    for content in ["(-2,2)", "<award><math>(-2,2)</math></award>"] {
        let doc = submitted(&format!(
            r#"<answer name="a"><subsetOfRealsInput name="s" prefill="(-2,2)"/>{content}</answer>"#
        ));
        assert!(
            (doc.diagnostics().iter()).any(|d| format!("{:?}", d.kind) == "Error"),
            "{content}"
        );
        assert!(!adds_an_input(&doc), "{content}");
    }
}

#[test]
fn a_parsons_considered_a_response_records_its_order() {
    let problem = r#"<parsons name="s"><label>l</label><block>a</block><block>b</block></parsons>"#;
    for answer in [
        format!(
            r#"{problem}<answer name="a"><considerAsResponses>$s</considerAsResponses><award><when>$s.correct</when></award></answer>"#
        ),
        format!(r#"<answer name="a">{problem}<award><when>$s.correct</when></award></answer>"#),
    ] {
        let mut doc = submitted(&answer);
        assert_eq!(text(&doc, "p"), "0 1 ＿", "{answer}");
        let s = doc.resolve_path("s").unwrap();
        let a = doc.resolve_path("a").unwrap();
        for (order, shown) in [([2.0, 1.0], "0 1 2, 1"), ([1.0, 2.0], "1 1 1, 2")] {
            doc.act(s, "updateArrangement", &[order[0], order[1], 0.0, 0.0]);
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(text(&doc, "p"), shown, "{answer}");
        }
    }
}
