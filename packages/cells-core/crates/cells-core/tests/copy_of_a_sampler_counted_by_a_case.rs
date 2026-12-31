//! A copy of a sampler whose count a conditional gives, which writes no
//! count of its own, follows its referent's count: a copyWithState keeps
//! its draws, a copy draws as many again (#3011). The count read through
//! the case is no literal its record can hold.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

const CASES: &str = r#"<conditionalContent name="cc"><case condition="true"><number name="k">2</number></case></conditionalContent>
    <group name="g"><conditionalContent name="dd"><case condition="true"><number name="k">3</number></case></conditionalContent></group>"#;

#[test]
fn a_copy_with_state_of_a_sampler_counted_by_a_case_keeps_its_draws() {
    let doc = load(&format!(
        r#"<p name="a"><sampleRandomNumbers name="s" numSamples="$cc.k"/></p><p name="aw"><sampleRandomNumbers copyWithState="$s"/></p>
        <p name="b"><sampleRandomNumbers name="t" numSamples="$g.dd.k"/></p><p name="bw"><sampleRandomNumbers copyWithState="$t"/></p>
        {CASES}<p name="n">$s.numItems $t.numItems</p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "n"), "2 3");
    assert_eq!(text(&doc, "a"), text(&doc, "aw"));
    assert_eq!(text(&doc, "b"), text(&doc, "bw"));
}

#[test]
fn a_copy_of_a_sampler_counted_by_a_case_draws_as_many() {
    let doc = load(&format!(
        r#"<p name="a"><sampleRandomNumbers name="s" numSamples="$cc.k"/></p><sampleRandomNumbers name="c" copy="$s"/>
        {CASES}<p name="n">$c.numItems</p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "n"), "2");
}
