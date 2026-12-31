//! A group extending an iteration by an index a reader enters
//! (`extend="$r[$k]"`), its value and index read from inside a case: the
//! index is read where the group is, not where the case is (the nightly
//! fuzz crash of 12-29).

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

#[test]
fn the_iteration_s_value_and_index_follow_what_is_entered() {
    let doc = r#"<mathInput name="k" prefill="2"/><repeatForSequence from="5" indexName="i" name="r" to="7" valueName="v"><number>$v+$i</number></repeatForSequence><setup><group extend="$r[$k]" name="h"/></setup><p name="p">$h.v <conditionalContent condition="true">$h.i</conditionalContent></p>"#;
    let mut d = load(doc).unwrap();
    assert_eq!(text(&d, "p"), "6 2");
    type_into(&mut d, "k", "3");
    assert_eq!(text(&d, "p"), "7 3");
}
