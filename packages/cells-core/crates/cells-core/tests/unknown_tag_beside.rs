//! An unknown tag in an object is boxed, and the object is what the rest
//! makes it (DIAGNOSTICS-2.5). `<constraints>`, a tag of older DoenetML, is
//! one.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn the_object_is_made_of_the_rest() {
    for (object, shown, want) in [
        (r#"<point name="o">(1.2,2)<foo/></point>"#, "$o", "(1.2, 2)"),
        (
            r#"<point name="o">(1.2,2)<foo>a</foo></point>"#,
            "$o",
            "(1.2, 2)",
        ),
        (
            r#"<point name="o" x="1.2" y="2"><foo/><constrainToGrid/></point>"#,
            "$o",
            "(1, 2)",
        ),
        (
            r#"<point name="o">(1.2,2)<constraints><constrainToGrid/></constraints></point>"#,
            "$o",
            "(1.2, 2)",
        ),
        (
            r#"<vector name="o" head="(1,2)"><foo/></vector>"#,
            "$o.head",
            "(1, 2)",
        ),
        (
            r#"<vector name="o">(1,2)<foo/></vector>"#,
            "$o.head",
            "(1, 2)",
        ),
        (
            r#"<circle name="o" center="(1,2)" radius="3"><foo>x</foo></circle>"#,
            "$o.center",
            "(1, 2)",
        ),
        (r#"<line name="o">y=x+1<foo/></line>"#, "$o.slope", "1"),
        (
            r#"<line name="o" through="(1,2) (3,4)"><foo/></line>"#,
            "$o.slope",
            "1",
        ),
        (r#"<function name="o">x^2<foo/></function>"#, "$$o(3)", "9"),
    ] {
        let doc = load(&format!(
            r#"<graph decorative>{object}</graph><p name="p">{shown}</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), want, "{object}");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-e0002"], "{object}");
    }
}
