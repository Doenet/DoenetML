//! LISTS-2.4 (#5276): a property of a `<module>` holding one component,
//! its attributes and a setup aside, is that component's, as for a group
//! of one; a name the module declares comes first. One holding several
//! names nothing.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, usize) {
    let doc = load(src).unwrap();
    let p = doc.resolve_path("p").unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .count();
    (doc.rendered_text(p), errors)
}

#[test]
fn a_property_of_a_module_of_one_is_its_components() {
    let src = r#"<module name="Q"><setup><math name="z">3</math></setup> <point>(3,4)</point></module>
<module name="D"><moduleAttributes><math name="x">9</math></moduleAttributes><point>(3,4)</point></module>
<module name="E" copy="$D" x="8"/>
<p name="p">$Q.x|$Q.y|$Q.hide|$D.x|$D.y|$E.x|$E.y</p>"#;
    assert_eq!(shown(src), ("3|4|false|9|4|8|4".to_string(), 0));
}

#[test]
fn a_property_of_a_module_of_several_names_nothing() {
    let src =
        r#"<module name="M"><point>(3,4)</point><math>1</math></module><p name="p">[$M.x]</p>"#;
    assert_eq!(shown(src).1, 1);
}
