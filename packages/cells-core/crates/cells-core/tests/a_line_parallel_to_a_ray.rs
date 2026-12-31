//! A line `parallelTo` or `perpendicularTo` a `<ray>` takes the ray's
//! direction, as it takes a line's, a segment's and a vector's, with no
//! diagnostic, and a drag of its second point turns the ray (#5794).

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

const SRC: &str = r#"<graph>
  <ray name="r" endpoint="(0,0)" through="(1,2)"/>
  <ray name="r2" endpoint="(1,1)" direction="(1,-3)"/>
  <line name="a" through="(1,2)" parallelTo="$r"/>
  <line name="b" through="(1,2)" perpendicularTo="$r"/>
  <line name="c" through="(1,2)" parallelTo="$r2"/>
</graph>
<p name="p">$a.slope $b.slope $c.slope</p>
<p name="q">$a.points[1] $r.through</p>"#;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn its_slope_is_the_rays_with_no_diagnostic() {
    let doc = load(SRC).unwrap();
    let codes: Vec<&str> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert!(codes.is_empty(), "{codes:?}");
    assert_eq!(shown(&doc, "p"), "2 -0.5 -3");
}

#[test]
fn it_follows_the_ray_and_a_drag_of_its_second_point_turns_it() {
    let mut doc = load(SRC).unwrap();
    let drag = |doc: &mut Document, name: &str, x: &str, y: &str, to: [f64; 2]| {
        let c = doc.resolve_path(name).unwrap();
        let cells = [
            doc.prop_cells(c, x).unwrap()[0],
            doc.prop_cells(c, y).unwrap()[0],
        ];
        doc.request_points(&[PointRequest { cells, values: to }]);
    };
    drag(&mut doc, "r", "throughX", "throughY", [1.0, -1.0]);
    assert_eq!(shown(&doc, "p"), "-1 1 -3");
    // Its first point moves alone; its second turns the ray
    // (INTERACTION-1.2), as the spec's line.md case drags it.
    drag(&mut doc, "a", "x1", "y1", [3.0, 3.0]);
    assert_eq!(shown(&doc, "p"), "-1 1 -3");
    assert_eq!(shown(&doc, "q"), "(3, 3) (1, -1)");
    drag(&mut doc, "a", "x2", "y2", [4.0, 5.0]);
    assert_eq!(shown(&doc, "p"), "2 -0.5 -3");
    // A ray given by a direction turns too.
    drag(&mut doc, "c", "x2", "y2", [2.0, 3.0]);
    assert_eq!(shown(&doc, "p"), "2 -0.5 1");
}
