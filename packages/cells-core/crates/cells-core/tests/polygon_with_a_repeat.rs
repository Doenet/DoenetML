//! A polygon's or a polyline's vertices holding a repeat whose count
//! follows a value, beside other points (#4852): the shape is over the
//! repeat's points with the others before and after them (ADR 0075,
//! amended). Elsewhere (a curve's `through`) such a repeat beside points
//! is refused, naming why, not read as one point.

use cells_core::testing::test_utils::load;

const REPEAT: &str = r#"<math name="n">2</math><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence>"#;

fn errors(shape: &str) -> Vec<(&'static str, String)> {
    let doc = load(&format!(
        "<graph><shortDescription>g</shortDescription>{REPEAT}{shape}</graph>"
    ))
    .unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| (d.code, d.message.clone()))
        .collect()
}

#[test]
fn a_shape_takes_points_before_and_after_a_repeat_a_value_counts() {
    for shape in [
        r#"<polygon name="pg" vertices="$r (0,6)"/>"#,
        r#"<polyline name="pg" vertices="(2,5) (0,6) $r"/>"#,
        r#"<polygon name="pg" vertices="($n,5) (0,6) $r (1,1)"/>"#,
    ] {
        assert!(errors(shape).is_empty(), "{shape}: {:?}", errors(shape));
    }
}

#[test]
fn rigid_stays_refused_on_a_shape_over_a_repeats_points() {
    let errors = errors(r#"<polygon name="pg" rigid vertices="($n,5) (0,6) $r"/>"#);
    assert!(
        matches!(&errors[..], [("cells-unsupported-attribute", m)] if m.contains("'rigid'")),
        "{errors:?}"
    );
}

#[test]
fn elsewhere_a_repeat_a_value_counts_beside_points_is_refused_naming_why() {
    let errors = errors(r#"<curve name="c" through="(2,5) $r"/>"#);
    assert!(
        matches!(&errors[..], [("cells-unsupported", m)] if m.contains("a repeat whose count a value gives")),
        "{errors:?}"
    );
}

#[test]
fn alone_or_with_a_fixed_count_it_loads() {
    assert!(errors(r#"<polygon name="pg" vertices="$r"/>"#).is_empty());
    let fixed = r#"<repeatForSequence name="f" from="1" to="2" valueName="w"><point>($w,1)</point></repeatForSequence><polygon name="q" vertices="(2,5) (0,6) $f"/>"#;
    assert!(errors(fixed).is_empty());
}
