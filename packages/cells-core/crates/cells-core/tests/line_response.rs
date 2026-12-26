//! A line as an answer's response (TYPES-2.1, TYPES-2.2, #4481): the
//! response is a line, so a line can be made from it and a text can't,
//! and its record is the line's equation.

mod common;
use cells_core::testing::test_utils::load;

const LINES: &str = r#"<graph><shortDescription>g</shortDescription><line name="l" through="(1,2) (3,4)"/><line name="m" through="(0,0) (1,1)"/></graph>"#;

fn codes(doc: &cells_core::Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_line_can_be_made_from_a_line_response_and_a_text_cannot() {
    for (answer, response) in [
        (
            r#"<answer name="a"><award><when>$l = $m</when></award></answer>"#,
            "$a.currentResponses.l",
        ),
        (
            r#"<answer name="a"><considerAsResponses>$l</considerAsResponses><award><when>true</when></award></answer>"#,
            "$a.currentResponse",
        ),
        (
            r#"<answer name="a"><considerAsResponses><line/></considerAsResponses><award><when>true</when></award></answer>"#,
            "$a.currentResponse",
        ),
    ] {
        let doc = load(&format!(
            r#"{LINES}{answer}<p><text extend="{response}"/></p><graph><shortDescription>h</shortDescription><line name="r" extend="{response}"/></graph>"#
        ))
        .unwrap();
        assert_eq!(
            codes(&doc),
            ["doenet-e0065"],
            "{answer} {:?}",
            doc.diagnostics()
        );
    }
}

#[test]
fn a_line_response_is_recorded_as_its_equation_at_a_submission() {
    let mut doc = load(&format!(
        r#"{LINES}<answer name="a"><award><when>$l = $m</when></award></answer><p name="p">$a.submittedResponses.l</p><p name="q"><math>$a.submittedResponses.l</math>|<math>$a.currentResponses.l</math></p>"#
    ))
    .unwrap();
    assert!(codes(&doc).is_empty(), "{:?}", doc.diagnostics());
    let equation = "0 = -2 x + 2 y - 2";
    assert_eq!(common::text(&doc, "p"), "＿");
    assert_eq!(common::text(&doc, "q"), format!("＿|{equation}"));
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(common::text(&doc, "p"), equation);
    assert_eq!(common::text(&doc, "q"), format!("{equation}|{equation}"));
    assert_eq!(doc.value("a", "creditAchieved"), Some(0.0));
}
