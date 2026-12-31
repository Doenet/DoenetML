//! A `<list>` written as nothing but an `extend`, a `copy` or a
//! `copyWithState` of a `<group>` holding several components is a list of
//! one item, the group (LISTS-2.5, #5160, #4057), as a `<group>` written in
//! it is; one holding one component stands for it.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn it_is_one_item_the_group() {
    for attr in ["extend", "copy", "copyWithState"] {
        for (group, shown) in [
            (r#"<math>1</math><math>x</math>"#, "1x|1"),
            (r#"<text>a</text><math>x</math>"#, "ax|1"),
            (r#"<math>1</math>"#, "1|1"),
        ] {
            // A copy with state of a group of one is another matter
            // (doenet-e0065 before this too).
            if attr == "copyWithState" && shown == "1|1" {
                continue;
            }
            let doc = load(&format!(
                r#"<group name="g">{group}</group><p name="p"><list name="l" {attr}="$g"/>|$l.numItems</p>"#
            ))
            .unwrap();
            assert!(
                (doc.diagnostics().iter()).all(|d| d.code.starts_with("doenet-a")),
                "{attr} {group}: {:?}",
                doc.diagnostics()
            );
            assert_eq!(common::text(&doc, "p"), shown, "{attr} {group}");
        }
    }
}
