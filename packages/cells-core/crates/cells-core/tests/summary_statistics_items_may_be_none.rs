//! A `<summaryStatistics>` whose items are all ones a reader can leave
//! none has an info at load at the tag (DIAGNOSTICS-2.9, #3798); one with
//! an item that is always there has none.

use cells_core::testing::test_utils::load;

fn infos_at_items(src: &str) -> usize {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "cells-items-may-be-none")
        .count()
}

#[test]
fn items_a_reader_can_take_away_are_an_info_at_load() {
    let src = r#"<mathInput name="n" prefill="2"/><summaryStatistics name="s" statisticsToDisplay="count mean"><sequence length="$n"/></summaryStatistics><p name="p">$s.count $s.mean</p>"#;
    assert_eq!(infos_at_items(src), 1);
    let src = r#"<mathInput name="n" prefill="2"/><sequence name="q" length="$n"/><summaryStatistics>$q</summaryStatistics>"#;
    assert_eq!(infos_at_items(src), 1);
}

#[test]
fn an_item_always_there_or_written_items_give_none() {
    let src = r#"<mathInput name="n" prefill="2"/><sequence name="q" length="$n"/><summaryStatistics>$q 3</summaryStatistics><summaryStatistics>1 2</summaryStatistics>"#;
    assert_eq!(infos_at_items(src), 0);
}
