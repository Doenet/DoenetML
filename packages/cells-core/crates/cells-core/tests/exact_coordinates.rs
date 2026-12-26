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
