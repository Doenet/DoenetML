//! An item of what a `<collect>` gathers from cases, from the iterations of
//! a repeat or from the options of a select: which one it is only a build
//! knows, and every prop it reads has a cell whichever it is.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shows(src: &str, p: &str) {
    let doc: Document = load(src).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        p,
        "{src}"
    );
}

const SHAPES: &str = r#"<graph>
  <rectangle name="q" width="4" height="2"/><rectangle name="r" width="2" height="1"/>
  <polygon name="s" vertices="(0,0) (1,0) (0,1)"/><polygon name="t" vertices="(0,0) (2,0) (2,2) (0,2)"/>
  <circle name="a" radius="5"/><circle name="b" radius="6"/>
  <regularPolygon name="m" sideLength="3"/><regularPolygon name="n" sideLength="2"/>
  <triangle name="u" vertices="(0,0) (1,0) (0,1)"/><triangle name="v" vertices="(0,0) (2,0) (0,2)"/>
</graph>"#;

/// The second of two shapes, in the case shown: the sizes of each kind.
#[test]
fn a_shape_in_the_case_shown_has_its_sizes() {
    for (tag, [first, second], prop, size) in [
        ("rectangle", ["q", "r"], "width", "2"),
        ("rectangle", ["q", "r"], "height", "1"),
        ("rectangle", ["q", "r"], "area", "2"),
        ("rectangle", ["q", "r"], "perimeter", "6"),
        ("polygon", ["s", "t"], "area", "4"),
        ("polygon", ["s", "t"], "perimeter", "8"),
        ("circle", ["a", "b"], "radius", "6"),
        ("circle", ["a", "b"], "diameter", "12"),
        ("regularPolygon", ["m", "n"], "sideLength", "2"),
        ("regularPolygon", ["m", "n"], "perimeter", "6"),
        ("triangle", ["u", "v"], "area", "2"),
    ] {
        let collect = format!(
            r#"{SHAPES}<graph name="h"><conditionalContent><case condition="false">${first}</case><else>${second}</else></conditionalContent></graph>
            <collect name="d" from="$h" componentType="{tag}"/>"#
        );
        shows(&format!(r#"{collect}<p name="p">$d[1].{prop}</p>"#), size);
        shows(
            &format!(
                r#"{collect}<p name="p"><repeat for="$d" valueName="w">$w.{prop}</repeat></p>"#
            ),
            size,
        );
    }
}

/// So has one a repeat shows by its item.
#[test]
fn a_shape_a_repeat_shows_has_its_sizes() {
    shows(
        &format!(
            r#"{SHAPES}<graph name="h"><repeat for="$s $t" valueName="v">$v</repeat></graph>
            <collect name="d" from="$h" componentType="polygon"/>
            <p name="p"><repeat for="$d" valueName="w">[$w.area]</repeat></p>"#
        ),
        "[0.5], [4]",
    );
}

/// An item past the iterations the graph has one of, and one of a select's
/// two picks with what follows them.
#[test]
fn an_item_after_iterations_or_picks_has_its_props() {
    shows(
        r#"<section name="g"><repeat for="1 2 3" valueName="v"><math>$v x</math></repeat><math>y</math></section>
        <collect name="d" from="$g" componentType="math"/><p name="p">$d[3].latex, $d[4].latex</p>"#,
        "3 x, y",
    );
    shows(
        r#"<section name="g"><select numToSelect="2"><option><math>x</math></option><option><math>x</math></option><option><math>x</math></option></select><math>z</math></section>
        <collect name="d" from="$g" componentType="math"/><p name="p">$d[2].latex, $d[3].latex</p>"#,
        "x, z",
    );
}

/// An item that reads one always before it is in no circle.
#[test]
fn an_item_may_read_one_before_it() {
    shows(
        r#"<graph name="g"><conditionalContent><case condition="false"><point x="7" y="0"/></case></conditionalContent>
        <point x="8" y="1"/><point name="z" x="$d[1].x" y="5"/></graph>
        <collect name="d" from="$g" componentType="point"/><p name="p">$z.x, $d[2].y</p>"#,
        "8, 5",
    );
}

/// Nor is one in a circle that reads the first, after a repeat's or a
/// case's: the first pass has no iteration and no case yet, so there it is
/// the first itself.
#[test]
fn an_item_may_read_the_first_after_iterations_or_cases() {
    for (graph, p) in [
        (
            r#"<repeat for="1 2" valueName="v"><point x="$v" y="0"/></repeat><point name="z" x="$d[1].x" y="5"/>"#,
            "1, 5",
        ),
        (
            r#"<repeat for="1 2" valueName="v"><point x="$v" y="0"/></repeat><point name="z" x="$d[2].x+1" y="5"/>"#,
            "3, 5",
        ),
        (
            r#"<conditionalContent><case condition="true"><point x="7" y="0"/></case><else><point x="6" y="0"/></else></conditionalContent><point name="z" x="$d[1].x" y="5"/>"#,
            "7, 5",
        ),
    ] {
        shows(
            &format!(
                r#"<graph name="g">{graph}</graph><collect name="d" from="$g" componentType="point"/><p name="p">$z.x, $z.y</p>"#
            ),
            p,
        );
    }
}
