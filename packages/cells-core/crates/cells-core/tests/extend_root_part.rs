//! A reference inside an extended section to a part of the section by its
//! name sees what the extend gives it: a replaced title, through extends
//! of the extend (REFERENCES-1.8, #3163).

use cells_core::testing::test_utils::load;

#[test]
fn a_reference_to_the_root_s_title_sees_the_extend_s() {
    let doc = load(
        r#"<section name="s"><title>Old</title><p name="p">This section: $s.title</p></section><section name="t" extend="$s"><title>New</title></section><section name="u" extend="$t"><title>Third</title></section><section name="v" extend="$t"/>"#,
    )
    .unwrap();
    let shows = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows("s.p"), "This section: Old");
    assert_eq!(shows("t.p"), "This section: New");
    assert_eq!(shows("u.p"), "This section: Third");
    assert_eq!(shows("v.p"), "This section: New");
}
