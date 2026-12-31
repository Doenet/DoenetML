//! A copy of what holds a repeat of selects made from another
//! (`<repeat><select copy="$s"/></repeat>`) makes those selects again
//! (#4950): a `copy` draws anew, a `copyWithState` keeps each iteration's
//! picks, and a module attribute it writes that reaches them is a warning.

mod common;

use cells_core::testing::test_utils::load;

const S: &str = r#"<variantControl uniqueVariants="false"/><p name="sp"><select name="s" type="number">0 1 2 3 4 5 6 7 8 9</select></p>"#;

#[test]
fn a_copy_of_a_section_holding_them_is_built() {
    let src = format!(
        r#"{S}<section name="c"><p name="p"><repeatForSequence name="r" length="2"><select name="c" copy="$s"/>;</repeatForSequence></p></section><section name="c1" copy="$c"/>"#
    );
    let doc = load(&src).unwrap();
    assert!(doc.diagnostics().iter().all(|d| d.code != "cells-banned"));
    assert_eq!(common::text(&doc, "c1.p").matches(';').count(), 2);
    assert!(!common::text(&doc, "c1.p").starts_with(';'));
}

#[test]
fn a_copy_with_state_keeps_the_picks_and_warns_of_what_reaches_them() {
    let src = format!(
        r#"{S}<setup><module name="c"><moduleAttributes><integer name="k">1</integer></moduleAttributes><p name="p"><repeatForSequence name="r" length="2"><select name="c" copy="$s" numToSelect="$k"/>;</repeatForSequence></p></module></setup>
        <module name="c1" copy="$c"/><module name="cw" copyWithState="$c1" k="2"/><module name="cc" copy="$cw" k="3"/>
        <p name="t">$cc.r[1].c.numItems $cc.r[2].c.numItems $c1.r[1].c.numItems</p>"#
    );
    let doc = load(&src).unwrap();
    assert_eq!(common::text(&doc, "cw.p"), common::text(&doc, "c1.p"));
    assert_eq!(common::text(&doc, "t"), "3 3 1");
    let codes: Vec<String> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["doenet-w0186"]);
}
