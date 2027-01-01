//! A matrix's rows may be given by a repeat in a `<conditionalContent>` or
//! a `<select>`, each with the entries written in the repeat.

use cells_core::testing::test_utils::load;

fn shown(inside: &str) -> String {
    let doc = load(&format!(
        r#"<matrix name="A"><row>1 2</row>{inside}</matrix><p name="p">$A</p>"#
    ))
    .unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn has_the_entries_of_the_repeat() {
    let rows = r#"<repeat for="7 8" valueName="v"><row>$v 4 5</row></repeat>"#;
    let plain = shown(rows);
    for held in [
        format!(r#"<conditionalContent condition="true">{rows}</conditionalContent>"#),
        format!(
            r#"<conditionalContent><case condition="true"><group>{rows}</group></case></conditionalContent>"#
        ),
        format!("<select><option>{rows}</option></select>"),
    ] {
        assert_eq!(shown(&held), plain, "{held}");
    }
    assert!(plain.contains("7, 4, 5"), "{plain}");
}
