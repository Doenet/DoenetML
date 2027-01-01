//! No tag of one value is made from an answer's response that is a list
//! (REFERENCES-2.2, ANSWERS-1.2, #5847): an error at the tag.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_math_made_from_it_is_an_error() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi" list prefill="1,2"/><award><when>$mi = <list>1 2</list></when></award></answer>
        <mathInput name="mj" list prefill="3,4"/><answer name="b"><considerAsResponses>$mj</considerAsResponses><award><when>$mj = <list>1 2</list></when></award></answer>
        <answer name="c"><considerAsResponses><list name="k">5 6</list><math name="m">z</math></considerAsResponses><award><when>true</when></award></answer><answer name="d" copy="$c"/>
        <p><math extend="$a.currentResponses.mi"/><text extend="$a.currentResponse"/><math extend="$b.currentResponse"/><math extend="$c.currentResponses.k"/><math extend="$d.currentResponses.k"/></p>
        <p name="p"><list extend="$a.currentResponse"/> | <list extend="$b.currentResponse"/> | <math extend="$d.currentResponses.m"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2 | 3, 4 | z");
    let codes: Vec<&str> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.contains("-a"))
        .collect();
    assert_eq!(codes, ["doenet-e0064"; 5]);
}
