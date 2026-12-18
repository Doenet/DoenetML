//! Every element's key is its own, even where two types share a tag: a
//! `<list>` holding a `<group>` is planned as a group's item list, whose
//! tag is `group` too. The unnamed elements under one anchor are counted
//! by the tag their key spells. Before, both were `group#1`, and a debug
//! build panicked ("two elements share a key").

use cells_core::testing::test_utils::load;

#[test]
fn a_list_holding_groups_loads() {
    for src in [
        r#"<list><group><math>1</math><math>x</math></group><group><math>1</math><math>x</math></group></list>"#,
        r#"<list name="l">1 2</list><list><group>$l</group> 3</list><p>c</p>"#,
        r#"<list><group>a, b, c</group> d</list>"#,
    ] {
        load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    }
}
