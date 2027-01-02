//! What is made of a math by its settings: a write to its `expand` or its
//! `simplify` changes what it shows (#4554), and a point made from one of
//! `createVectors` has its coordinates (#3444).

use cells_core::testing::test_utils::load;

#[test]
fn a_write_to_expand_or_simplify_changes_the_math_and_what_extends_it() {
    let mut doc = load(
        r#"<setup><math name="m" simplify="full" expand="false">(x+1)^2+x</math><math name="k" extend="$m"/></setup>
        <updateValue name="u1" target="$m.expand" newValue="true" type="boolean"/>
        <updateValue name="u2" target="$m.expand" newValue="false" type="boolean"/>
        <updateValue name="u3" target="$m.simplify" newValue="none" type="text"/>
        <p name="p">$m|$k|$m.simplify|$m.expand</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "x + (x + 1)²|x + (x + 1)²|full|false");
    for (button, shown) in [
        ("u1", "x² + 3 x + 1|x² + 3 x + 1|full|true"),
        ("u2", "x + (x + 1)²|x + (x + 1)²|full|false"),
        ("u3", "(x + 1)² + x|(x + 1)² + x|none|false"),
    ] {
        let at = doc.resolve_path(button).unwrap();
        doc.trigger(at);
        assert_eq!(doc.rendered_text(p), shown, "{button}");
    }
}

#[test]
fn a_point_made_from_a_math_of_vectors_has_its_coordinates() {
    let doc = load(
        r#"<setup><math name="k" createVectors>(1,2)</math></setup>
        <p name="p"><point extend="$k"/>|<vector extend="$k"/>|<coords extend="$k"/></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(1, 2)|(1, 2)|(1, 2)");
    assert!(doc.diagnostics().iter().all(|d| d.code != "doenet-i0053"));
}
