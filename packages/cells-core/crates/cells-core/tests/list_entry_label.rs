//! An entry of a list of points has no label (LISTS-1.4, #2984): `.label`
//! of one written as coordinates is the empty text, and of one a
//! reference gives, that point's.

use cells_core::testing::test_utils::load;

#[test]
fn an_entry_of_a_list_has_no_label() {
    for (src, shows) in [
        (
            r#"<graph><line name="l" labelIsName through="(0,0) (1,1)"/><point name="P" copy="$l.points[1]"/><list name="ps" extend="$l.points"/></graph><p name="p">[$P.label] [$ps[1].label]</p>"#,
            "[] []",
        ),
        (
            r#"<graph><point name="A" labelIsName>(1,2)</point><list name="ps" type="point">$A (3,4)</list></graph><p name="p">[$ps[1].label] [$ps[2].label] [$ps[2].x]</p>"#,
            "[A] [] [3]",
        ),
    ] {
        let doc = load(src).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{src}");
    }
}
