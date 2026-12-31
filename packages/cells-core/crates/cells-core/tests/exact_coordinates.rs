//! A coordinate written as an exact number, `1/2`, is shown as it, and so
//! is what arithmetic makes of it (#2987, ADR 0141).

use cells_core::testing::{request_prop, test_utils::load};

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("t").unwrap())
}

#[test]
fn a_written_fraction_is_kept() {
    assert_eq!(
        shows(
            r#"<graph><point name="P">(1/2,2)</point><point name="Q" x="2/4" y="1/3"/><point name="R" xs="1/2 3/4"/></graph>
            <p name="t">$P|$P.x|$P.coords|$Q|$R|<math>$P.x+1</math></p>"#
        ),
        "(1/2, 2)|1/2|(1/2, 2)|(1/2, 1/3)|(1/2, 3/4)|1/2 + 1"
    );
}

#[test]
fn a_decimal_is_a_decimal() {
    assert_eq!(
        shows(r#"<graph><point name="P">(0.5,1.5/2)</point></graph><p name="t">$P</p>"#),
        "(0.5, 0.75)"
    );
}

#[test]
fn a_number_of_one_is_a_decimal_and_so_is_its_math() {
    assert_eq!(
        shows(
            r#"<graph><point name="P">(1/2,2)</point></graph><number name="n">$P.x</number>
            <p name="t">$n|<math>$n</math>|<number>$P.x</number></p>"#
        ),
        "0.5|0.5|0.5"
    );
}

#[test]
fn arithmetic_on_one_is_exact_and_a_center_is_not() {
    assert_eq!(
        shows(
            r#"<graph><vector name="v" tail="(1/2,1)" head="(2,1/3)"/><circle name="c" center="(1/2,1)" radius="1/3"/></graph>
            <p name="t">$v.displacement|$c.center</p>"#
        ),
        "(3/2, -2/3)|(0.5, 1)"
    );
}

#[test]
fn a_constant_point_keeps_its_math() {
    assert_eq!(
        shows(r#"<setup><point name="P">(1/2,a+a)</point></setup><p name="t">$P|$P.x</p>"#),
        "(1/2, 2 a)|1/2"
    );
}

#[test]
fn a_write_of_a_decimal_drops_it_and_a_reload_keeps_both() {
    let src = r#"<graph><point name="P">(1/2,1/3)</point></graph><p name="t">$P</p>"#;
    let mut doc = load(src).unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("t").unwrap());
    request_prop(&mut doc, "P.x", 0.25);
    assert_eq!(shown(&doc), "(0.25, 1/3)");
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(shown(&again), "(0.25, 1/3)");
    request_prop(&mut again, "P.y", 1.0 / 3.0 + 1.0);
    assert_eq!(shown(&again), "(0.25, 1.33)");
}

/// A coordinate that is an expression with a value is shown as it,
/// simplified, and is at its value, written or read from a math.
#[test]
fn a_coordinate_with_a_value_is_shown_as_its_math() {
    for (m, shown, number) in [
        ("e", "e", "2.72"),
        ("2e", "2 e", "5.44"),
        ("1.5e", "1.5 e", "4.08"),
        ("sqrt(2)", "sqrt(2)", "1.41"),
        ("sqrt(4)", "2", "2"),
        ("1/3", "1/3", "0.333"),
        ("6/4", "3/2", "1.5"),
        ("1.5/2", "0.75", "0.75"),
        ("pi/2", "\u{3c0}/2", "1.57"),
        ("sin(1)", "sin(1)", "0.841"),
        ("e^2", "e\u{b2}", "7.39"),
        ("0.5", "0.5", "0.5"),
        ("$k+1", "e + 1", "3.72"),
        ("$k/3", "e/3", "0.906"),
    ] {
        for point in ["$m".to_string(), format!("({m},2)")] {
            let src = format!(
                r#"<math name="k">e</math><math name="m">({m},2)</math><graph><point name="P">{point}</point></graph>
                <p name="t">$P|$P.x|<math>$P</math>|<math>$P.x+1</math>|<number>$P.x</number>|<point>$P</point></p>"#
            );
            assert_eq!(
                shows(&src),
                format!("({shown}, 2)|{shown}|({shown}, 2)|{shown} + 1|{number}|({shown}, 2)"),
                "{m} in {point}"
            );
            let doc = load(&src).unwrap();
            let x = doc.value("P", "x").unwrap();
            assert!(
                (x - number.parse::<f64>().unwrap()).abs() < 0.01,
                "{m}: {x}"
            );
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
}

/// A drag writes decimals through to the math, and the point shows them.
#[test]
fn a_drag_of_a_point_of_a_math_shows_the_decimal() {
    let src = r#"<math name="m">(2e,2)</math><graph><point name="P">$m</point></graph><p name="t">$P|$m</p>"#;
    let mut doc = load(src).unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("t").unwrap());
    assert_eq!(shown(&doc), "(2 e, 2)|(2 e, 2)");
    request_prop(&mut doc, "P.x", 0.25);
    assert_eq!(shown(&doc), "(0.25, 2)|(0.25, 2)");
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(shown(&again), "(0.25, 2)|(0.25, 2)");
}

/// A coordinate written with a named constant takes a drag, as any number
/// given does.
#[test]
fn a_coordinate_written_with_e_takes_a_drag() {
    let src = r#"<graph><point name="P">(2e,2)</point></graph><p name="t">$P</p>"#;
    let mut doc = load(src).unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("t").unwrap());
    assert_eq!(shown(&doc), "(2 e, 2)");
    request_prop(&mut doc, "P.x", 0.5);
    assert_eq!(shown(&doc), "(0.5, 2)");
}

/// A circle's center is numbers, written or read from a math.
#[test]
fn a_center_read_from_a_math_is_a_decimal() {
    assert_eq!(
        shows(
            r#"<math name="m">(2e,1/2)</math><graph><circle name="c" center="$m"/><circle name="d" center="(2e,1/2)"/></graph>
            <p name="t">$c.center|$d.center</p>"#
        ),
        "(5.44, 0.5)|(5.44, 0.5)"
    );
}
