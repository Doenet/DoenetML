//! A `<setup>` written inside a value or graphical component is made and
//! can be referenced, and adds nothing to that component: its value,
//! content or diagnostics (PLACEMENT-1.4, #3278).

#[path = "common/mod.rs"]
mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_setup_inside_a_component_adds_nothing_to_it() {
    for (src, shows) in [
        (
            r#"<text name="t">ab<setup><number name="m">5</number></setup></text><p name="q">$t $m</p>"#,
            "ab 5",
        ),
        (
            r#"<text name="t">ab<setup><text name="u">cd</text></setup></text><p name="q">$t $u</p>"#,
            "ab cd",
        ),
        (
            r#"<math name="t">x<setup><number name="k">5</number></setup></math><p name="q">$t $k</p>"#,
            "x 5",
        ),
        (
            r#"<number name="t">3<setup><number name="k">5</number></setup></number><p name="q">$t $k</p>"#,
            "3 5",
        ),
        (
            r#"<boolean name="t">true<setup><number name="k">5</number></setup></boolean><p name="q">$t $k</p>"#,
            "true 5",
        ),
        (
            r#"<graph decorative><point name="t">(1,2)<setup><math name="k">1</math></setup></point></graph><p name="q">$t $k</p>"#,
            "(1, 2) 1",
        ),
        (
            r#"<graph decorative><point name="t"><setup><math name="k">1</math></setup></point></graph><p name="q">$t $k</p>"#,
            "(0, 0) 1",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(common::text(&doc, "q"), shows, "{src}");
        assert!(
            doc.diagnostics().is_empty(),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}
