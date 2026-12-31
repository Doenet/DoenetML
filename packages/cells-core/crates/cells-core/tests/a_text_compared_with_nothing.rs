//! A text compared with a reference that names nothing, or an ambiguous
//! one: never equal, the error at the reference, and the answer it is in
//! can still be submitted (DIAGNOSTICS-2.7).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn an_award_that_compares_a_text_with_nothing_is_not_met_and_its_answer_submits() {
    for (written, code) in [("$nope.hex1", "doenet-e0104"), ("$dup", "doenet-e0105")] {
        let mut doc = load(&format!(
            r#"<setup><group name="g"><text name="dup">u</text></group><group name="h"><text name="dup">u</text></group></setup><mathInput name="hex"/><answer name="a"><award><when><text>$hex</text>={written}</when></award></answer><p name="p">$a.creditAchieved $a.numSubmissions</p>"#
        ))
        .unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .map(|d| d.code)
            .filter(|c| c.starts_with("doenet-e") || c.starts_with("cells-"))
            .collect();
        assert_eq!(codes, [code], "{written}");
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), "0 1", "{written}");
    }
}

#[test]
fn a_text_compared_with_nothing_is_never_equal_and_always_unequal() {
    let doc = load(
        r#"<setup><text name="t">abc</text><text name="e"></text></setup><p name="p"><boolean>$t=$nope</boolean> <boolean>$t!=$nope</boolean> <boolean>$nope=$t</boolean> <boolean>$e=$nope</boolean> <boolean>$t elementof $nope</boolean> <boolean>$t=a$nope</boolean> <boolean>not ($t=$nope)</boolean> <boolean>$t=$nope or $t=abc</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "false true false false false false true true"
    );
}
