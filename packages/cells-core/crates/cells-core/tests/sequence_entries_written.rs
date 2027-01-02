//! A value written into a sequence is gone once the sequence's values move,
//! and doesn't come back with them (sequence.written-entry, #5239).

mod common;

use cells_core::testing::test_utils::load_unpruned;

#[test]
fn a_written_value_does_not_come_back() {
    let mut doc = load_unpruned(
        r#"<mathInput name="s" prefill="1"/><p name="p"><repeatForSequence from="$s" length="2" valueName="v" fixed="false"><mathInput name="mi" bindValueTo="$v"/>$v</repeatForSequence></p>
        <p name="q"><sequence name="t" from="$s" length="2" fixed="false"/></p><mathInput name="i" bindValueTo="$t[2]"/>"#,
    )
    .unwrap();
    common::set(&mut doc, "i", "value", 9.0);
    assert_eq!(common::text(&doc, "q"), "1, 9");
    common::type_into(&mut doc, "s", "5");
    assert_eq!(common::text(&doc, "q"), "5, 6");
    common::type_into(&mut doc, "s", "1");
    assert_eq!(common::text(&doc, "q"), "1, 2");
    common::set(&mut doc, "i", "value", 8.0);
    assert_eq!(common::text(&doc, "q"), "1, 8");
}
