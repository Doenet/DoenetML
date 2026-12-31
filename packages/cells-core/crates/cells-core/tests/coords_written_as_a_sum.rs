//! Coordinates written as arithmetic on tuples are read as the tuple
//! they come to (REFERENCES-2.2, #5745): a `<coords>` of `(1,2)+(3,4)` is
//! the point (4, 6) in a circle's center, a segment's or a polygon's
//! points and a vector's displacement, where it was a blank, and a drag of
//! one of them writes the tuple.

use cells_core::Document;
use cells_core::testing::request_prop as request;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

const SRC: &str = r#"<setup><coords name="c">(1,2)+(3,4)</coords></setup>
<graph><point name="P">$c</point><circle name="o" center="$c"/><lineSegment name="s" endpoints="$c (0,0)"/><polygon name="g" vertices="$c (0,0) (1,1)"/><vector name="v">$c</vector></graph>
<p name="p">$P|$o.center|$s.endpoints|$g.vertices|$v.displacement|$P.x</p>"#;

#[test]
fn a_sum_of_tuples_is_the_tuple() {
    let doc = load(SRC).unwrap();
    assert_eq!(
        shown(&doc, "p"),
        "(4, 6)|(4, 6)|(4, 6), (0, 0)|(4, 6), (0, 0), (1, 1)|(4, 6)|4"
    );
}

#[test]
fn a_drag_of_what_reads_it_changes_the_tuple() {
    let mut doc = load(SRC).unwrap();
    request(&mut doc, "P.x", 5.0);
    assert_eq!(
        shown(&doc, "p"),
        "(5, 6)|(5, 6)|(5, 6), (0, 0)|(5, 6), (0, 0), (1, 1)|(5, 6)|5"
    );
    request(&mut doc, "o.centerX", 2.0);
    assert_eq!(
        shown(&doc, "p"),
        "(2, 6)|(2, 6)|(2, 6), (0, 0)|(2, 6), (0, 0), (1, 1)|(2, 6)|2"
    );
}
