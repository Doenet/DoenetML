//! One value gives both where a shape is and how big it is. A whole drag asks
//! for the shape elsewhere at the size it has, so what it writes is the
//! value that puts it there. The size read back from the corners dragged to
//! differs by rounding from the one it had; written too, it put the value
//! back, and the drag did nothing (docs: reference/repeat).

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

/// Every vertex of `name` (its center, where it lists none) moved by `by`.
fn drag(doc: &mut Document, name: &str, by: [f64; 2]) {
    let c = doc.resolve_path(name).unwrap();
    let cells = doc
        .prop_cells(c, "vertices")
        .or_else(|| doc.prop_cells(c, "center"))
        .unwrap();
    let all: Vec<PointRequest> = cells
        .chunks(2)
        .map(|p| PointRequest {
            cells: [p[0], p[1]],
            values: [0, 1].map(|k| doc.cells[p[k].index()] + by[k]),
        })
        .collect();
    doc.request_points(&all);
}

/// Each `shape`, in a repeat over a list and by a number, dragged up by
/// several distances `d`: the value `v`, 3, is then `3 + per * d`.
fn follows(shape: &str, per: f64) {
    for d in [0.1, 0.2, 0.3, 0.37, 0.7, 0.731, 1.0, 1.1, 2.3, -0.1, -0.213] {
        let repeat = format!(
            r#"<list type="number" name="n">2 3</list><graph><repeat name="r" for="$n" valueName="v">{shape}</repeat></graph><number name="t">$n[2]</number>"#
        );
        let alone = format!(
            r#"<number name="v">3</number><graph>{shape}</graph><number name="t">$v</number>"#
        );
        for (source, name) in [(repeat, "r[2].s"), (alone, "s")] {
            let mut doc = load(&source).unwrap();
            drag(&mut doc, name, [d, d]);
            let got = doc.value("t", "value").unwrap();
            assert!(
                (got - (3.0 + per * d)).abs() < 1e-9,
                "{shape}, {name} by {d}: {got}"
            );
        }
    }
}

#[test]
fn a_rectangle_by_its_center() {
    follows(
        r#"<rectangle name="s" center="(1,$v/2)" width="4" height="$v" filled/>"#,
        2.0,
    );
    follows(
        r#"<rectangle name="s" center="(1,$v)" width="4" height="$v"/>"#,
        1.0,
    );
}

#[test]
fn a_rectangle_by_a_corner() {
    follows(
        r#"<rectangle name="s" vertices="(1,$v/2)" width="4" height="$v"/>"#,
        2.0,
    );
}

#[test]
fn a_circle() {
    follows(r#"<circle name="s" center="(1,$v/2)" radius="$v"/>"#, 2.0);
}

#[test]
fn a_regular_polygon() {
    for size in ["circumradius", "sideLength", "inradius"] {
        follows(
            &format!(r#"<regularPolygon name="s" numVertices="4" center="(1,$v)" {size}="$v"/>"#),
            1.0,
        );
    }
}

/// Corner `k` of `shape` dragged by (0.1, 0.7), the opposite one asked to
/// stay, leaves the value `v`, 3, at `want`, in a repeat and alone.
fn corner_gives(shape: &str, k: usize, want: f64) {
    let repeat = format!(
        r#"<list type="number" name="n">2 3</list><graph><repeat name="r" for="$n" valueName="v">{shape}</repeat></graph><number name="t">$n[2]</number>"#
    );
    let alone =
        format!(r#"<number name="v">3</number><graph>{shape}</graph><number name="t">$v</number>"#);
    for (source, name) in [(repeat, "r[2].s"), (alone, "s")] {
        let mut doc = load(&source).unwrap();
        let c = doc.resolve_path(name).unwrap();
        let cells = doc.prop_cells(c, "vertices").unwrap();
        let at = |i: usize, by: [f64; 2]| PointRequest {
            cells: [cells[2 * i], cells[2 * i + 1]],
            values: [0, 1].map(|j| doc.cells[cells[2 * i + j].index()] + by[j]),
        };
        let asked = [at(k, [0.1, 0.7]), at((k + 2) % 4, [0.0, 0.0])];
        doc.request_points(&asked);
        let got = doc.value("t", "value").unwrap();
        assert!(
            (got - want).abs() < 1e-9,
            "{shape}, corner {k} of {name}: {got}, not {want}"
        );
    }
}

/// A corner dragged changes the place and the size, which ask for different
/// values of `v`: the place's, the first write, wins, also where the drag
/// leaves the place as it is (INTERACTION-2.4).
#[test]
fn a_corner_dragged_writes_the_place() {
    let corner = r#"<rectangle name="s" vertices="(1,$v/2)" width="4" height="$v"/>"#;
    let center = r#"<rectangle name="s" center="(1,$v)" width="4" height="$v"/>"#;
    corner_gives(corner, 0, 4.4);
    corner_gives(corner, 2, 3.0);
    for k in 0..4 {
        corner_gives(center, k, 3.35);
    }
}

/// Two corners, or a corner and the center, that read one value: what the
/// corner dragged is written from takes the drop, and the opposite corner,
/// which the value moves, doesn't move the drop further.
#[test]
fn a_corner_dragged_writes_its_own_coordinates() {
    let corners = r#"<rectangle name="s" vertices="(1,$v/2) (5,$v)"/>"#;
    for (k, want) in [(0, 4.4), (1, 4.4), (2, 3.7), (3, 3.7)] {
        corner_gives(corners, k, want);
    }
    let center = r#"<rectangle name="s" vertices="(1,$v/2)" center="(3,$v)"/>"#;
    for (k, want) in [(0, 4.4), (1, 4.4), (2, 3.35), (3, 3.35)] {
        corner_gives(center, k, want);
    }
}

/// An end of a vector whose displacement and head are one value: the drag of
/// its tail changes it, though the head is asked to stay (INTERACTION-1.5).
#[test]
fn a_vector_written_from_its_own_displacement() {
    for vector in [
        r#"<vector name="h" head="$(h.displacement)" displacement="(3,4)"/>"#,
        r#"<vector name="h" displacement="$(h.head)" head="(3,4)"/>"#,
    ] {
        let source = format!("<graph>{vector}</graph>");
        let mut doc = load(&source).unwrap();
        let h = doc.resolve_path("h").unwrap();
        let [tail, head] = ["tail", "head"].map(|p| doc.prop_cells(h, p).unwrap());
        let at = |c: &[cells_core::CellIdx], values| PointRequest {
            cells: [c[0], c[1]],
            values,
        };
        doc.request_points(&[at(&tail, [1.0, 1.0]), at(&head, [3.0, 4.0])]);
        let now = [0, 1].map(|k| doc.cells[head[k].index()]);
        assert!(now != [3.0, 4.0], "{vector}: {now:?}");
    }
}
