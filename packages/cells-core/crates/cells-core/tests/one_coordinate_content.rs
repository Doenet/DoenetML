//! A point or a vector whose content is one reference to a point of one
//! coordinate, or to a `<math>` of one number, beside a `z` of its own:
//! that coordinate from the content, the one between its own, at 0, and a
//! drag writes the content only the coordinate it gives (#2989).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};
use common::*;

fn drag(doc: &mut Document, name: &str, [x, y]: [&str; 2], to: [f64; 2]) {
    let cells = [cells(doc, name, x)[0], cells(doc, name, y)[0]];
    let outcome = doc.request_points(&[PointRequest { cells, values: to }]);
    assert!(outcome.dropped.is_empty(), "{name}: {:?}", outcome.dropped);
}

#[test]
fn a_point_with_a_z_keeps_the_one_coordinate_its_content_gives() {
    let mut doc = load(
        r#"<p name="s"><math name="Qm">3</math> $Q $Q.numDimensions</p>
        <graph>
          <point name="Q">(3)</point>
          <point name="A" z="7">$Q</point>
          <point name="B" z="7">$Qm</point>
          <point name="C" z="7">(3)</point>
        </graph>
        <p name="p">$A $B $C</p>"#,
    )
    .unwrap();
    let told: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect();
    assert!(told.is_empty(), "{told:?}");
    assert_eq!(text(&doc, "p"), "(3, 0, 7) (3, 0, 7) (3, 0, 7)");
    drag(&mut doc, "A", ["x", "y"], [-1.0, -2.0]);
    assert_eq!(text(&doc, "s"), "3 -1 1");
    assert_eq!(text(&doc, "p"), "(-1, -2, 7) (3, 0, 7) (3, 0, 7)");
    drag(&mut doc, "B", ["x", "y"], [-1.0, -2.0]);
    assert_eq!(text(&doc, "s"), "-1 -1 1");
    assert_eq!(text(&doc, "p"), "(-1, -2, 7) (-1, -2, 7) (3, 0, 7)");
    // The content moved moves the one coordinate it gives.
    drag(&mut doc, "Q", ["x", "x"], [4.0, 4.0]);
    assert_eq!(text(&doc, "p"), "(4, -2, 7) (-1, -2, 7) (3, 0, 7)");
}

#[test]
fn a_vector_with_a_z_keeps_the_one_coordinate_its_content_gives() {
    let mut doc = load(
        r#"<p name="p"><point name="Q1" xs="1"/> <math name="m1">1</math></p>
        <graph>
          <vector name="v" z="7">$Q1</vector>
          <vector name="w" z="7">$m1</vector>
        </graph>
        <p name="pv">$v $w</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "pv"), "(1, 0, 7) (1, 0, 7)");
    drag(&mut doc, "v", ["headX", "headY"], [4.0, 6.0]);
    assert_eq!(text(&doc, "pv"), "(4, 6, 7) (1, 0, 7)");
    assert_eq!(text(&doc, "Q1"), "4");
    drag(&mut doc, "w", ["headX", "headY"], [4.0, 6.0]);
    assert_eq!(text(&doc, "pv"), "(4, 6, 7) (4, 6, 7)");
    assert_eq!(text(&doc, "m1"), "4");
}

/// Content of one `<math>` that `x` overrides wholly isn't used: an info,
/// not a warning, as the math is a value, which decides its size
/// (VALUES-2.6).
#[test]
fn content_of_one_math_overridden_is_an_info() {
    for tag in ["point", "vector"] {
        let doc = load(&format!(
            r#"<math name="m">5</math><graph><{tag} name="P" x="3">$m</{tag}></graph><p name="p">$P</p>"#
        ))
        .unwrap();
        let told: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .map(|d| (format!("{:?}", d.kind), d.code))
            .collect();
        assert_eq!(told, [("Info".to_string(), "doenet-w0202")], "{tag}");
        assert_eq!(text(&doc, "p"), "3", "{tag}");
    }
}

/// A math or a number written as a tag, or referred to, in a list of
/// points or vectors is an entry of one coordinate (LISTS-1.2, #4971).
#[test]
fn a_value_in_a_list_of_points_is_an_entry_of_one_coordinate() {
    let pre = r#"<setup><math name="rMath">3</math><number name="rNumber">4</number></setup>"#;
    for (body, want) in [
        (
            r#"<list type="point">(1,2) <math>3</math> <number>4</number> <integer>5</integer></list>"#,
            "(1, 2), 3, 4, 5",
        ),
        (
            r#"<list type="point">(1,2) $rMath $rNumber</list>"#,
            "(1, 2), 3, 4",
        ),
        (
            r#"<list type="vector">(1,2) <math>3</math> $rNumber</list>"#,
            "(1, 2), 3, 4",
        ),
    ] {
        let doc = load(&format!(r#"{pre}<p name="p">{body}</p>"#)).unwrap();
        let told: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .map(|d| d.code)
            .collect();
        assert!(told.is_empty(), "{body}: {told:?}");
        assert_eq!(text(&doc, "p"), want, "{body}");
    }
}

/// A list of points written whole beside one value, of one coordinate,
/// is its entries and that value; a text, an angle, a group of one math
/// and an input read as the one coordinate they give, and a boolean is a
/// blank with a warning (LISTS-1.2, LISTS-2.4, #4971).
#[test]
fn a_list_of_points_beside_one_value_is_its_entries_and_that_value() {
    let setup = r#"<setup><list name="l" type="point">(1,2) (5,6)</list><text name="rText">6</text><textInput name="ti" fixed prefill="12"/><point name="P">(1,2,3)</point></setup>"#;
    for (piece, shows, codes) in [
        ("<math>3</math>", "(1, 2), (5, 6), 3", &[][..]),
        ("<text>6</text>", "(1, 2), (5, 6), 6", &[]),
        ("<angle>7</angle>", "(1, 2), (5, 6), 7", &[]),
        ("<group><math>10</math></group>", "(1, 2), (5, 6), 10", &[]),
        ("$rText", "(1, 2), (5, 6), 6", &[]),
        ("$ti", "(1, 2), (5, 6), 12", &[]),
        ("$P", "(1, 2), (5, 6), (1, 2, 3)", &[]),
        (
            "<boolean>true</boolean>",
            "(1, 2), (5, 6), ＿",
            &["doenet-w0203"],
        ),
    ] {
        let doc = load(&format!(
            r#"{setup}<p name="w"><list type="point">$l {piece}</list></p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "w"), shows, "{piece}");
        let said: Vec<_> = (doc.diagnostics().iter())
            .map(|d| d.code)
            .filter(|c| !c.starts_with("doenet-a"))
            .collect();
        assert_eq!(said, codes, "{piece}");
    }
}
