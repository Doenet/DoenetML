//! A coordinate's name after a repeat's value made of a math, `$P.x` of
//! `(1,2)`, reads that entry, as `$P[1]` does and as it does of a `<math>`
//! (LISTS-1.3, ADR 0041). Its `for` writes each item, so the item's type
//! is settled when the reference is read.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, Vec<&'static str>) {
    let doc = load(src).unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

#[test]
fn a_coordinate_name_after_a_repeat_value_reads_its_entry() {
    for (body, want) in [
        (r#"for="(1,2) (3,4)" valueName="P">$P.x "#, "1, 3"),
        (r#"for="(1,2) (3,4)" valueName="P">$P.y "#, "2, 4"),
        (r#"for="(1,2) (3,4)" valueName="P">$P.x2 "#, "2, 4"),
        (r#"for="(1,2,5) (3,4,6)" valueName="P">$P.z "#, "5, 6"),
        (
            r#"for="(1,2) (3,4)" valueName="P" type="vector">$P.x "#,
            "1, 3",
        ),
    ] {
        let src = format!(r#"<p name="p"><repeat {body}</repeat></p>"#);
        assert_eq!(shown(&src), (want.to_string(), Vec::new()), "{src}");
    }
}

/// One with no such entry in any item names nothing: a scalar has no
/// coordinates, and `.z` of pairs is past the last (LISTS-1.3).
#[test]
fn a_coordinate_name_no_item_written_has_is_an_error() {
    for body in [
        r#"for="1 2" valueName="v">$v.x "#,
        r#"for="x+1 y" valueName="v">$v.x "#,
        r#"for="(1,2) (3,4)" valueName="v">$v.z "#,
    ] {
        let src = format!(r#"<p name="p"><repeat {body}</repeat></p>"#);
        assert_eq!(shown(&src).1, ["doenet-e0106"], "{src}");
    }
}

/// Over a collect of points inside a list of maths, the item is the point,
/// whose `x` the name reads.
#[test]
fn a_coordinate_name_after_a_point_collected_reads_its_x() {
    let src = r#"<graph name="gr"><point x="2" y="5"/><point x="3" y="6"/></graph>
<setup><collect name="col" componentType="point" from="$gr"/></setup>
<p name="p"><list type="math"><repeat for="$col" valueName="c">$c.x</repeat></list></p>"#;
    assert_eq!(shown(src), ("2, 3".to_string(), Vec::new()));
}
