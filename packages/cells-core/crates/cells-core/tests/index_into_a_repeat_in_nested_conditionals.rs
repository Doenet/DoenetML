//! An index into, and the count of, a repeat named in a conditional in a
//! conditional read the repeat the shown cases hold, `$cc.r` and `$r`
//! alike (CHOICES-1.5, #5142).

use cells_core::testing::test_utils::load;

#[test]
fn an_index_and_num_items_after_a_repeat_in_a_conditional_in_a_conditional() {
    let doc = load(
        r#"<conditionalContent name="cc"><case condition="true"><conditionalContent><case condition="true"><repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></case></conditionalContent></case></conditionalContent>
<p name="a">$cc.r[2].P</p><p name="b">$cc.r.numItems</p><p name="c">$r[2].P</p><p name="d">$r[1]</p>"#,
    )
    .unwrap();
    let shows = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shows("a"), "(2, 1)");
    assert_eq!(shows("b"), "2");
    assert_eq!(shows("c"), "(2, 1)");
    assert_eq!(shows("d"), "(1, 1)");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// Beside a case holding the repeat itself, an index past what every case
/// makes is the error at the reference.
#[test]
fn beside_a_case_holding_the_repeat_itself() {
    let doc = load(
        r#"<booleanInput name="t" prefill="true"><label>t</label></booleanInput>
<conditionalContent name="cc"><case condition="$t"><conditionalContent><case condition="true"><repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></case></conditionalContent></case><else><repeat name="r" for="5 6 7" valueName="v"><point name="P">($v,2)</point></repeat></else></conditionalContent>
<p name="a">$r[2].P</p><p name="b">$r.numItems</p><p name="c">$r[4]</p>"#,
    )
    .unwrap();
    let shows = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shows("a"), "(2, 1)");
    assert_eq!(shows("b"), "2");
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["cells-no-entry"], "{:?}", doc.diagnostics());
}
