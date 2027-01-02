//! `<bezierControls>` reads a `<vector>` or a `<math>` written in it as a
//! control, in the order written beside its text; a `<point>` there is a
//! warning and does nothing; a copy of a member that writes content of its
//! own, of a source with nothing else to inherit, is that content (#4967).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn vectors_and_maths_in_bezier_controls_are_controls() {
    let doc = load(
        r#"<setup><vector name="v">(5,6)</vector></setup>
<graph>
  <curve through="(1,2) (3,4) (5,1)"><bezierControls><controlVectors name="cv">(1,1)</controlVectors></bezierControls></curve>
  <curve name="c" through="(1,2) (3,4) (5,1)"><bezierControls><controlVectors copy="$cv">(2,2)</controlVectors></bezierControls></curve>
  <curve through="(0,0) (2,2)"><bezierControls name="b">(1,1) (1,1)</bezierControls></curve>
  <curve name="e" through="(0,0) (2,2)"><bezierControls copy="$b"><vector>(3,4)</vector> $v</bezierControls></curve>
  <curve name="f" through="(0,0) (2,2)"><bezierControls><vector>(3,4)</vector> $v</bezierControls></curve>
  <curve name="g" through="(0,0) (2,2)"><bezierControls copy="$b"><math>(7,8)</math> <point>(1,2)</point></bezierControls></curve>
</graph>
<p name="pc">$c.controlVectors[1][1]</p>
<p name="r">$e.controlVectors[1][1] $e.controlVectors[2][1]|$f.controlVectors[1][1] $f.controlVectors[2][1]</p>
<p name="s">$g.controlVectors[1][1] $g.controlVectors[1][2]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "pc"), "(2, 2)");
    assert_eq!(text(&doc, "r"), "(3, 4) (5, 6)|(3, 4) (5, 6)");
    assert_eq!(text(&doc, "s"), "(7, 8) (-7, -8)");
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes.iter().filter(|&&c| c == "doenet-w0107").count(),
        1,
        "{codes:?}"
    );
    assert!(!codes.iter().any(|c| c.starts_with("cells-")), "{codes:?}");
}

/// A copy of a member with no content of its own is the member again, in the
/// curve it is in.
#[test]
fn a_copy_of_a_member_with_no_content_gives_its_controls() {
    let doc = load(
        r#"<graph>
  <curve through="(0,0) (2,2)"><bezierControls name="b">(3,1) (1,5)</bezierControls></curve>
  <curve name="c" through="(0,0) (2,2)"><bezierControls copy="$b"/></curve>
</graph><p name="p">$c.controlVectors</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(!codes.iter().any(|c| c.starts_with("cells-")), "{codes:?}");
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(3, 1), (-3, -1), (1, 5), (-1, -5)"
    );
}
