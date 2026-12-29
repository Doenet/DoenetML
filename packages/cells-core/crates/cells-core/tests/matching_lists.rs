//! A card sort's and a matching's list properties hold one entry per item
//! where a reference reads them, and a card sort's `submittedResponses`
//! none before the first submission (#4908).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_card_sorts_lists_hold_one_entry_per_card() {
    let src = r#"<cardSort name="c" shuffleOrder="false"><label>Sort</label>
  <pile><card>a1</card><card>a2</card></pile>
  <card>c</card>
</cardSort>
<p name="p">$c.premiseOrder|$c.currentResponses|$c.submittedResponses|<count>$c.currentResponses</count></p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "1, 2, 3|0, 0, 0||3");
    let c = doc.resolve_path("c").unwrap();
    doc.submit(c);
    assert_eq!(text(&doc, "p"), "1, 2, 3|0, 0, 0|0, 0, 0|3");
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    assert_eq!(text(&reloaded, "p"), "1, 2, 3|0, 0, 0|0, 0, 0|3");
}

#[test]
fn a_matchings_premise_order_holds_one_entry_per_premise() {
    let src = r#"<matching name="m" shuffleOrder="false"><label>Match</label>
  <match><premise>a</premise><response>1</response></match>
  <match><premise>b</premise><response>2</response></match>
  <response>3</response>
</matching>
<p name="p">$m.premiseOrder|$m.responseOrder</p>"#;
    let doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "1, 2|1, 2, 3");
}
