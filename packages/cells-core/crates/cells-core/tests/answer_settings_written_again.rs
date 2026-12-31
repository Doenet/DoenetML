//! A setting on an `<answer>` that its award, or its choice input, writes
//! again passes down where it isn't written again, so it is read: no
//! error that nothing reads it (answer.compare-settings, #5219).

use cells_core::testing::test_utils::load;

#[test]
fn an_answer_setting_written_again_below_is_no_error() {
    let doc = load(
        r#"<answer name="a1" matchPartial><mathInput name="i1"/><award matchPartial><when>$i1 = (2,3)</when></award></answer>
        <answer name="a2" symbolicEquality><mathInput name="i2"/><award symbolicEquality="false"><when>$i2 = 2x</when></award></answer>
        <answer name="a3" selectMultiple><choiceInput name="c" selectMultiple><choice credit="1">p</choice><choice credit="1">q</choice><choice>r</choice></choiceInput></answer>
        <answer name="a4" allowedErrorInNumbers="0.5"><mathInput name="i4"/><award allowedErrorInNumbers="0.01">10</award></answer>"#,
    )
    .unwrap();
    // The inputs' accessibility infos aside.
    let found: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code != "doenet-a0003")
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}
