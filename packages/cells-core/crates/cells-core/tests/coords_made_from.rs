//! A `<coords>` made from a point, a vector or a math that is a tuple holds
//! its coordinates; from a math written as no tuple it is missing, with an
//! info; and a number is not made from coords (REFERENCES-2.2, #5010).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
}

#[test]
fn coords_from_a_point_a_vector_or_a_tuple() {
    let (text, codes) = shows(
        r#"<setup><math name="m">(5,6)</math><math name="m3">(1,2,3)</math><vector name="v">(1,2)</vector><point name="P">(3,4)</point></setup><p name="p"><coords extend="$v"/>|<coords extend="$P"/>|<coords extend="$m"/>|<coords extend="$m3"/>|<coords copy="$m"/></p>"#,
    );
    assert_eq!(text, "(1, 2)|(3, 4)|(5, 6)|(1, 2, 3)|(5, 6)");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn coords_from_a_math_that_is_no_tuple_is_missing() {
    let (text, codes) = shows(
        r#"<setup><math name="m">x+1</math></setup><p name="p"><coords extend="$m"/>|<coords copy="$m"/></p>"#,
    );
    assert_eq!(text, "\u{ff3f}|\u{ff3f}");
    assert_eq!(codes, ["doenet-i0053", "doenet-i0053"]);
}

#[test]
fn a_number_from_coords_is_an_error() {
    let (_, codes) = shows(
        r#"<setup><coords name="c">(3,4)</coords></setup><p name="p"><number extend="$c"/></p>"#,
    );
    assert_eq!(codes, ["doenet-e0065"]);
}
