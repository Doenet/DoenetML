//! Tags written in a list whose `maxNumber` follows a value: a reader is
//! sent as many as it says, and the others once it grows (ATTRIBUTES-1.2,
//! #5412).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// Which of the three texts a reader is sent.
fn sent(doc: &Document) -> [bool; 3] {
    let tree = format!(
        "{:?}",
        View::new(doc, DisplayFlags::default(), HashMap::new()).tree(doc)
    );
    ["FIRST", "SECOND", "THIRD"].map(|t| tree.contains(t))
}

#[test]
fn as_many_as_the_number_read() {
    let mut doc = load(
        r#"<number name="n">2</number><mathInput name="i" bindValueTo="$n"/><p><list maxNumber="$n"><text>FIRST</text><text>SECOND</text><text>THIRD</text></list></p>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    view.tree(&doc);
    assert_eq!(sent(&doc), [true, true, false]);
    let n = doc.resolve_path("n").unwrap();
    let cell = doc.prop_cells(n, "value").unwrap()[0];
    let ticked = doc.request(&[cells_core::Request { cell, value: 3.0 }]);
    assert!(format!("{:?}", view.after_tick(&doc, &ticked)).contains("THIRD"));
    assert_eq!(sent(&doc), [true, true, true]);
    request_prop(&mut doc, "n.value", 1.0);
    assert_eq!(sent(&doc), [true, false, false]);
}

/// A list among a sort's operands is no item of its own: the sort's last
/// item is sent though the empty list makes its tags more than its items.
#[test]
fn an_empty_list_among_the_items_hides_none() {
    let doc = load(
        r#"<list name="ec" type="content"/><div><sort sortByProp="text"><p>FIRST</p><p>SECOND</p>$ec<p>THIRD</p></sort></div>"#,
    )
    .unwrap();
    assert_eq!(sent(&doc), [true; 3]);
}
