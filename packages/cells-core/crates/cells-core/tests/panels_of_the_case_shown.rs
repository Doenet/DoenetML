//! A side-by-side has a panel for each thing it shows: what a case not
//! shown holds is none (sideBySide.panels, PLACEMENT-1.1, #5554).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The widths each side-by-side is drawn with, in document order.
fn drawn(root: &serde_json::Value) -> Vec<usize> {
    let mut found: Vec<(u64, usize)> = (root["elements"].as_object().unwrap().iter())
        .filter_map(|(id, e)| {
            let widths = e["properties"]["widths"].as_array()?;
            Some((id.parse().unwrap(), widths.len()))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, n)| n).collect()
}

#[test]
fn a_case_not_shown_is_no_panel_as_it_changes() {
    let mut doc = load(
        r#"<booleanInput name="b"/>
        <sideBySide><p>a</p><conditionalContent condition="$b"><p>b</p></conditionalContent><p>c</p></sideBySide>
        <sideBySide name="u"><p>d</p><conditionalContent><case condition="$b"><p>e</p></case><else><p>f</p></else></conditionalContent></sideBySide>
        <sideBySide><p>g</p><feedback condition="false"><p>h</p><p>i</p></feedback></sideBySide>
        <p name="p">$u.widths</p>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    let root = serde_json::to_value(view.tree(&doc)).unwrap();
    assert_eq!(drawn(&root), [2, 2, 2]);
    assert_eq!(common::text(&doc, "p"), "50, 50");
    let cell = doc.cell("b", "value").unwrap();
    let tick = doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    // The check alone sends the row its new widths.
    let sent = serde_json::to_string(&view.after_tick(&doc, &tick)).unwrap();
    assert!(sent.contains("33.33"), "{sent}");
    let root = serde_json::to_value(view.tree(&doc)).unwrap();
    assert_eq!(drawn(&root), [3, 2, 2]);
    assert_eq!(common::text(&doc, "p"), "50, 50");
}

/// Its `widths`, `vAligns` and `margins` read back follow how many there
/// are: cases of different sizes, one shown at times, and a repeat whose
/// count a reader enters, past as many as the load read (#5554, #5540).
#[test]
fn the_layout_read_back_follows_how_many_there_are() {
    let mut doc = load(
        r#"<booleanInput name="b"/><mathInput name="n" prefill="2"/>
        <sideBySide name="s" widths="20% 30% 40%" vAligns="top bottom middle"><p>a</p><conditionalContent><case condition="$b"><p>b</p><p>c</p></case><else><p>d</p></else></conditionalContent></sideBySide>
        <sideBySide name="t"><group><conditionalContent condition="$b"><p>b</p></conditionalContent></group><p>c</p></sideBySide>
        <sideBySide name="u"><repeatForSequence length="$n"><p>r</p></repeatForSequence><p>z</p></sideBySide>
        <p name="ps">$s.widths | $s.vAligns | $s.margins | <sum>$s.widths</sum> | <count>$s.widths</count></p>
        <p name="pt">$t.widths</p><p name="pu">$u.widths</p>"#,
    )
    .unwrap();
    let held = |doc: &cells_core::Document| ["ps", "pt", "pu"].map(|p| common::text(doc, p));
    assert_eq!(
        held(&doc),
        [
            "20, 30 | top, bottom | 12.5, 12.5 | 50 | 2",
            "100",
            "33.33, 33.33, 33.33"
        ]
    );
    common::set(&mut doc, "b", "value", 1.0);
    common::set(&mut doc, "n", "value", 19.0);
    assert_eq!(
        held(&doc),
        [
            "20, 30, 40 | top, bottom, middle | 1.67, 1.67 | 90 | 3".to_string(),
            "50, 50".to_string(),
            ["5"; 20].join(", ")
        ]
    );
    common::set(&mut doc, "n", "value", 0.0);
    assert_eq!(common::text(&doc, "pu"), "100");
}
