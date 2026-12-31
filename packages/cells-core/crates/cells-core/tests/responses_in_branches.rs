//! A response of an answer in a conditional's cases or a select's options,
//! read by a reference (ANSWERS-1.2, CHOICES-1.5).

mod common;
use cells_core::testing::test_utils::load;

const BOX: &str = r#"<booleanInput name="b" prefill="true"/>"#;

#[test]
fn an_answers_response_is_read_through_a_case() {
    let mut doc = load(&format!(
        r#"{BOX}<conditionalContent name="cc"><case condition="$b"><answer name="a"><mathInput prefill="5"/><award>5</award></answer></case><else><answer name="a"><mathInput prefill="7"/><award>6</award></answer></else></conditionalContent><p name="p">$cc.a.submittedResponse|$cc.a.currentResponse|<math extend="$cc.a.submittedResponse"/>|<math>$cc.a.currentResponse+1</math>|$a.submittedResponse</p>"#
    ))
    .unwrap();
    let shows = |doc: &cells_core::Document, text: &str| {
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), text);
    };
    shows(&doc, "＿|5|＿|5 + 1|＿");
    let a = doc.resolve_path("cc.a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    shows(&doc, "5|5|5|5 + 1|5");
    common::set_unchecked(&mut doc, "b", "value", 0.0);
    shows(&doc, "＿|7|＿|7 + 1|＿");
    let a = doc.resolve_path("cc.a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    shows(&doc, "7|7|7|7 + 1|7");
}

/// Of the type its input gives, and by its input's name where it has several.
#[test]
fn a_response_read_through_a_choice_has_its_inputs_type() {
    for (answer, read, text) in [
        (
            r#"<textInput prefill="hi"/><award>x</award>"#,
            "$cc.a.currentResponse",
            "hi",
        ),
        (
            r#"<booleanInput name="i" prefill="true"/><award><when>$i</when></award>"#,
            "$cc.a.currentResponse",
            "true",
        ),
        (
            r#"<textInput name="i" prefill="hi"/><mathInput name="j" prefill="4"/><award><when>$i=hi</when></award>"#,
            "$cc.a.currentResponses.i|$cc.a.currentResponses.j",
            "hi|4",
        ),
    ] {
        for (open, close) in [
            (
                r#"<conditionalContent name="cc" condition="$b">"#,
                "</conditionalContent>",
            ),
            (r#"<select name="cc"><option>"#, "</option></select>"),
        ] {
            let doc = load(&format!(
                r#"{BOX}{open}<answer name="a">{answer}</answer>{close}<p name="p">{read}</p>"#
            ))
            .unwrap();
            assert_eq!(
                doc.rendered_text(doc.resolve_path("p").unwrap()),
                text,
                "{open}{answer}"
            );
        }
    }
}

/// Several responses as one is the error it is of the answer itself.
#[test]
fn one_response_of_several_through_a_case_is_an_error() {
    let doc = load(&format!(
        r#"{BOX}<conditionalContent name="cc" condition="$b"><answer name="a"><mathInput name="i"/><mathInput name="j"/><award><when>$i=$j</when></award></answer></conditionalContent><p>$cc.a.currentResponse</p>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0102"),
        "{:?}",
        doc.diagnostics()
    );
}
