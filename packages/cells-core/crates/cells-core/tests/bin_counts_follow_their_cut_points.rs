//! `<binCounts>` has one count for each bin its cut points make: as many as a
//! value gives (#5705), and none while they are out of order (#5180).

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

#[test]
fn as_many_bins_as_a_value_gives() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="3"/><setup><sequence name="e" from="0" to="$n"/></setup>
        <p name="p"><binCounts name="b" bins="$e">0.5 1.5 2.5 3.5 4.5 5</binCounts>|$b.numItems|<sum>$b</sum>|<binCounts bins="-1 $e" closed="right">0 3 3</binCounts></p>"#,
    )
    .unwrap();
    for (n, shown) in [
        (3.0, "1, 1, 1|3|3|1, 0, 0, 2"),
        // The last bin holds its upper cut point.
        (5.0, "1, 1, 1, 1, 2|5|6|1, 0, 0, 2, 0, 0"),
        (0.0, "|0|0|1"),
        (1.0, "1|1|1|1, 0"),
    ] {
        set(&mut doc, "n", "value", n);
        assert_eq!(text(&doc, "p"), shown, "{n}");
    }
}

#[test]
fn no_bins_while_a_reader_has_them_out_of_order() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><p name="p"><binCounts name="b" bins="0 $n 4">1 3</binCounts>|$b.numItems|<list name="l">$b</list>|$l.numItems</p>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.attribute.as_deref() == Some("bins")));
    assert_eq!(text(&doc, "p"), "1, 1|2|1, 1|2");
    set(&mut doc, "n", "value", 5.0);
    assert_eq!(text(&doc, "p"), "|0||0");
    set(&mut doc, "n", "value", 0.5);
    assert_eq!(text(&doc, "p"), "0, 2|2|0, 2|2");
}
