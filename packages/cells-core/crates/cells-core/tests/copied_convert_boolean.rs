//! A copy of a `<number convertBoolean>` with content of its own counts
//! booleans too (COPIES-1.10, #4543).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_copy_with_content_takes_convert_boolean() {
    let src = r#"<setup><booleanInput name="b" prefill="true"/><number name="k" convertBoolean/></setup><p name="p"><number copy="$k">$b</number>|<number copy="$k">$b+1</number>|<number copy="$k" convertBoolean="false">$b</number></p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "1|2|＿");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), "0|1|＿");
        assert_eq!(reference::check(&doc), None);
    }
}
