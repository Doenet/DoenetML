//! Each attribute that decides what an extend's source holds, and content
//! written in the extend, is an error of its own, the extend boxed once
//! (DIAGNOSTICS-2.3, #4987); a reference in that content to the name a
//! written valueName would give names nothing (DIAGNOSTICS-2.7).

use cells_core::dast::{NodeId, NodeKind};
use cells_core::testing::test_utils::{dast_json, load};

/// Each error's code and what it marks: a tag, or a reference.
fn errors(src: &str) -> Vec<(&'static str, String)> {
    let doc = load(src).unwrap();
    let d = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    let at = |n: NodeId| match d.kind(n) {
        NodeKind::Element => d.str(n).to_string(),
        k => format!("{k:?}"),
    };
    (doc.diagnostics().iter())
        .filter(|x| x.kind == cells_core::DiagnosticKind::Error)
        .map(|x| (x.code, x.node.map(at).unwrap_or_default()))
        .collect()
}

fn e(code: &'static str, at: &str) -> (&'static str, String) {
    (code, at.to_string())
}

const R: &str = r#"<repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat>"#;

#[test]
fn each_problem_of_an_extend_of_a_repeat_is_an_error() {
    let repeat = |content: &str| {
        errors(&format!(
            r#"<p>{R}|<repeat extend="$r" for="3" valueName="w">{content}</repeat></p>"#
        ))
    };
    assert_eq!(
        repeat("<text>b</text>"),
        [
            e("doenet-e0056", "repeat"),
            e("doenet-e0056", "repeat"),
            e("doenet-e0057", "repeat")
        ]
    );
    assert_eq!(
        repeat("<text>$w</text>"),
        [
            e("doenet-e0104", "Macro"),
            e("doenet-e0056", "repeat"),
            e("doenet-e0056", "repeat"),
            e("doenet-e0057", "repeat")
        ]
    );
}

#[test]
fn each_deciding_attribute_of_an_extend_of_a_select_is_an_error() {
    assert_eq!(
        errors(
            r#"<booleanInput name="b"/><mathInput name="n" prefill="2"/><p><select name="s"><option><text>a</text></option></select>|<select extend="$s" withReplacement="$b" numToSelect="$n"/></p>"#
        ),
        [e("doenet-e0056", "select"), e("doenet-e0056", "select")]
    );
}

#[test]
fn each_deciding_attribute_of_an_extend_of_a_sampler_is_an_error() {
    assert_eq!(
        errors(
            r#"<setup><sampleRandomNumbers name="s" type="gaussian" numSamples="2" mean="0"/></setup><p><sampleRandomNumbers extend="$s" numSamples="3" mean="5"/></p>"#
        ),
        [
            e("doenet-e0056", "sampleRandomNumbers"),
            e("doenet-e0056", "sampleRandomNumbers")
        ]
    );
}
