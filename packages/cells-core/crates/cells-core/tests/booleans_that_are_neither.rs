//! Text that is neither true nor false in a boolean setting is an error at
//! it, read as not written (ATTRIBUTES-1.2, DIAGNOSTICS-2.8, #5536).

use cells_core::testing::test_utils::load;

#[test]
fn a_setting_no_planner_checks_is_an_error() {
    for (attr, source) in [
        ("createButton", r#"<ref @ to="https://doenet.org">x</ref>"#),
        ("boxAll", "<cascade @><section/></cascade>"),
        ("revealAll", "<cascade @/>"),
        ("includeAutoName", "<section @/>"),
        ("includeAutoNumber", "<section @/>"),
        ("noAutoTitle", "<aside @/>"),
        ("nearestPointAsCurve", "<function @>x</function>"),
    ] {
        let told = |value: &str| {
            let doc = load(&source.replace('@', &format!("{attr}{value}"))).unwrap();
            (doc.diagnostics().iter())
                .filter(|d| d.attribute.as_deref() == Some(attr))
                .count()
        };
        assert_eq!(told(r#"="maybe""#), 1, "{attr}");
        for fine in ["", r#"="true""#, r#"="False""#, r#"="1 > 2""#] {
            assert_eq!(told(fine), 0, "{attr}{fine}");
        }
    }
}

/// Read as not written: the section keeps its default title, as one
/// without the attribute has.
#[test]
fn it_is_read_as_not_written() {
    let doc = load(
        r#"<section name="a" includeAutoName="maybe"/><section name="b"/><p name="p">$a.title, $b.title, $a.includeAutoName</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "Section 1, Section 2, false");
}
