//! A component marked `isResponse` in an award is a field of the answer's
//! responses by its own name, whatever it is made from (ANSWERS-1.2,
//! answer.designated-responses, #3683).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_component_marked_as_a_response_is_a_field_by_its_name() {
    let mut doc = load(
        r#"<mathInput name="mi1"/><mathInput name="mi2"/><math name="m">x+1</math>
        <answer name="a"><award><when><math name="r1" extend="$mi1" isResponse/>+<math name="r2" isResponse>$mi2</math> = 2x</when></award></answer>
        <answer name="b"><award><when><math name="r3" extend="$m" isResponse/> = x+1</when></award></answer>
        <answer name="c"><award><when><math name="r4" extend="$mi1" isResponse/> = x</when></award></answer>
        <p name="p">$a.submittedResponses.r1|$a.submittedResponses.r2|$b.submittedResponses.r3|$c.submittedResponses.r4|$c.currentResponses.r4</p>
        <p name="q">$a.submittedResponses.r3</p>"#,
    )
    .unwrap();
    // One answer's is no field of another.
    let errors = |doc: &cells_core::Document| {
        (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0101")
            .count()
    };
    assert_eq!(errors(&doc), 1);
    common::type_into(&mut doc, "mi1", "x");
    common::type_into(&mut doc, "mi2", "y");
    assert_eq!(
        common::text(&doc, "p"),
        "\u{ff3f}|\u{ff3f}|\u{ff3f}|\u{ff3f}|x"
    );
    for name in ["a", "b", "c"] {
        let answer = doc.resolve_path(name).unwrap();
        assert_eq!(doc.act(answer, "submitAnswer", &[]).dropped, []);
    }
    assert_eq!(common::text(&doc, "p"), "x|y|x + 1|x|x");
}
