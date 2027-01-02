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
