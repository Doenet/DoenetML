//! An anchor the DoenetML shows is no point of the plane is an error at it,
//! and the component is drawn at the default one (math.anchor, #3488).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_written_anchor_that_is_no_point_is_an_error_and_the_default_is_used() {
    let src = r#"<graph><text name="t" anchor="x">a</text><math name="m" anchor="(1,2,3)">b</math><number name="n" anchor="(1,2)">3</number><number name="u" extend="$n" anchor="y"/></graph><p name="z">$t.anchor|$m.anchor|$n.anchor|$u.anchor</p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "z"), "(0, 0)|(0, 0)|(1, 2)|(1, 2)");
        let messages: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code != "doenet-a0001")
            .map(|d| (d.code, d.message.as_str()))
            .collect();
        let at = |v: &str| format!("Invalid value `{v}` for attribute `anchor`, ignoring it");
        assert_eq!(
            messages,
            [
                ("doenet-i0051", at("x").as_str()),
                ("doenet-i0051", at("(1,2,3)").as_str()),
                ("doenet-i0051", at("y").as_str()),
            ]
        );
    }
}
