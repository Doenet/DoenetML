//! A tag in a point that is none of its coordinates or constraints does
//! nothing: a warning at it, or an error at an input, and the point is made
//! of the rest (DIAGNOSTICS-2.1, REFERENCES-1.11, #5351, #5093).

mod common;
use cells_core::testing::test_utils::load;
use common::text;

fn codes(doc: &cells_core::Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn the_point_is_made_of_the_rest() {
    for (inside, shows, said) in [
        ("<graph/>", "(0, 0)", "doenet-w0107"),
        ("(1,2)<p>hi</p>", "(1, 2)", "doenet-w0107"),
        ("(1,2)<line/>", "(1, 2)", "doenet-w0107"),
        ("(1,2)<mathInput/>", "(1, 2)", "doenet-e0100"),
        ("<mathInput/>", "(0, 0)", "doenet-e0100"),
    ] {
        let src = format!(r#"<point name="P">{inside}</point><p name="p">$P</p>"#);
        let doc = load(&src).unwrap();
        assert_eq!(text(&doc, "p"), shows, "{inside}");
        assert_eq!(codes(&doc), [said], "{inside}");
    }
}

#[test]
fn a_constraint_and_a_value_are_read_as_before() {
    for (inside, shows) in [
        ("(1.2,2.3)<constrainToGrid/>", "(1, 2)"),
        ("<math>(1,2)</math>", "(1, 2)"),
        ("<point>(1,2)</point>", "(1, 2)"),
        ("(1,2)<label>A</label>", "(1, 2)"),
    ] {
        let src = format!(r#"<point name="P">{inside}</point><p name="p">$P</p>"#);
        let doc = load(&src).unwrap();
        assert_eq!(text(&doc, "p"), shows, "{inside}");
        assert!(codes(&doc).is_empty(), "{inside}: {:?}", codes(&doc));
    }
}
