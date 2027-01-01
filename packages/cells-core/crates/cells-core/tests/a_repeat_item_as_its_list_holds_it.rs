//! An item of a repeat over a list of components has the props of the type
//! the list holds its items as (TYPES-2.1, LISTS-2.8, #4719), whatever its
//! own.

mod common;

use cells_core::testing::test_utils::load;

const SHAPES: &str = r#"<graph><rectangle name="a" width="4"/><rectangle name="b"/></graph><setup><sort name="s" sortByProp="width">$a $b</sort></setup>"#;

#[test]
fn a_rectangle_held_as_a_polygon_has_no_width() {
    for (list, reads) in [
        (r#"<list name="l">$a $b</list>"#, Some("4 4, 4 1")),
        (r#"<list name="l" type="polygon">$a $b</list>"#, None),
        (r#"<list name="l">$s</list>"#, Some("4 1, 4 4")),
        (r#"<list name="l" type="polygon">$s</list>"#, None),
    ] {
        let doc = |prop: &str| {
            load(&format!(
                r#"{SHAPES}<setup>{list}</setup><p name="p"><repeat for="$l" valueName="v">{prop}</repeat></p>"#
            ))
            .unwrap()
        };
        assert_eq!(common::text(&doc("$v.numVertices"), "p"), "4, 4", "{list}");
        let wide = doc("<text>$v.numVertices $v.width</text>");
        let errors: Vec<_> = (wide.diagnostics().iter().map(|d| d.code))
            .filter(|c| !c.starts_with("doenet-a"))
            .collect();
        match reads {
            Some(shown) => {
                assert_eq!(common::text(&wide, "p"), shown, "{list}");
                assert!(errors.is_empty(), "{list}: {errors:?}");
            }
            None => assert_eq!(errors, ["doenet-e0106"], "{list}"),
        }
    }
}
