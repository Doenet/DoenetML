//! A boolean read as a point, a vector or one of their coordinates is a
//! type mix: the blank, with a warning (VALUES-1.4, #4541).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_boolean_is_no_point_nor_coordinate() {
    for (content, shows, warnings) in [
        ("<point>$b</point>", "＿", 1),
        ("<vector>$b</vector>", "＿", 1),
        (
            r#"<list type="point">(1,2) ($b, 1) $b</list>"#,
            "(1, 2), (＿, 1), ＿",
            2,
        ),
        (
            r#"<list type="vector">(1,2) ($b, 1) $b</list>"#,
            "(1, 2), (＿, 1), ＿",
            2,
        ),
        (r#"<list type="point">($n, 1)</list>"#, "(1, 1)", 0),
    ] {
        let src = format!(
            r#"<setup><boolean name="b">true</boolean><number name="n" convertBoolean>$b</number></setup><p name="p">{content}</p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), shows, "{content}");
            let said = doc.diagnostics();
            let mixes = said.iter().filter(|d| d.code == "doenet-w0203").count();
            assert_eq!(mixes, warnings, "{content}: {said:?}");
        }
    }
}
