//! A number copied while its source is a blank stays a blank (COPIES-1.5,
//! VALUES-2.3, #4477).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_number_copied_from_a_blank_is_a_blank() {
    let src = r#"<setup><mathInput name="mi"/><number name="j">$mi</number><list name="a" type="number">$mi 2</list></setup><p name="p"><number copy="$j.value"/>|<number copy="$a[1]"/>|<number copy="$a[2]"/>|<math copy="$j.value"/>|<number copy="$j"/></p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "＿|＿|2|＿|＿");
        common::type_into(&mut doc, "mi", "7");
        assert_eq!(text(&doc, "p"), "＿|＿|2|＿|7");
        assert_eq!(reference::check(&doc), None);
        let saved = doc.save_state();
        doc = load(src).unwrap();
        doc.restore_state(&saved).unwrap();
        assert_eq!(text(&doc, "p"), "＿|＿|2|＿|7");
    }
}
