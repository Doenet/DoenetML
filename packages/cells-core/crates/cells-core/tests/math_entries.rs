//! A `<math>` written as a tuple holds its entries (ADR 0064 §1, ADR 0076
//! step 8; `docs/math-entries-plan.md`, step 1): one cell per entry, a
//! number where the entry is numeric and a math cell where it is symbolic,
//! and its expression the tuple of them, whose inverse writes each entry
//! it changes. Until it is the only way, a document loads so only inside
//! `math_with_entries`.

mod common;
use cells_core::Document;
use cells_core::components::ComponentType;
use cells_core::session::{Counts, Session};
use cells_core::testing::test_utils::{dast_json, load};
use cells_core::testing::{graph_edges, math_with_entries, reference, round_trip, uncovered};
use common::*;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// `src` loaded with maths holding their entries, checked against the
/// reference oracle, the template graph and a round trip of every
/// request.
fn loaded(src: &str) -> Document {
    math_with_entries(|| {
        let doc = load(src).unwrap();
        assert_eq!(reference::check(&doc), None, "{src}");
        let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
        let compiled = cells_core::testing::compile(&dast).unwrap();
        let missing = uncovered(
            &graph_edges(&compiled),
            &compiled,
            &Session::new(0),
            &Counts::default(),
        )
        .unwrap();
        assert!(
            missing.is_empty(),
            "{src}: the template graph misses {}",
            missing[0]
        );
        let _ = round_trip::sweep(&doc);
        doc
    })
}

#[test]
fn a_tuple_is_a_math_holding_its_entries() {
    let doc = loaded(
        r#"<math name="m">(1,2)</math><math name="m3">(1+1, 2, 3)</math>
           <math name="sx">(x, 1)</math><math name="sxp">(x+1, 2)</math>
           <number name="n">$m3.numDimensions</number>"#,
    );
    let m = doc.resolve_path("m").unwrap();
    assert_eq!(doc.component_type(m), ComponentType::Math);
    assert_eq!(text(&doc, "m"), "(1, 2)");
    assert_eq!(text(&doc, "m3"), "(2, 2, 3)");
    assert_eq!(text(&doc, "sx"), "(x, 1)");
    assert_eq!(text(&doc, "sxp"), "(x + 1, 2)");
    assert_eq!(v(&doc, "n", "value"), 3.0);
}

/// An entry that reads a reference follows it.
#[test]
fn an_entry_follows_what_it_reads() {
    let mut doc = loaded(
        r#"<numberInput name="c" value="5"/>
           <math name="mc">($c, 2)</math><math name="mx">(x+1, $c)</math>"#,
    );
    assert_eq!(text(&doc, "mc"), "(5, 2)");
    assert_eq!(text(&doc, "mx"), "(x + 1, 5)");
    set(&mut doc, "c", "value", 9.0);
    assert_eq!(text(&doc, "mc"), "(9, 2)");
    assert_eq!(text(&doc, "mx"), "(x + 1, 9)");
    assert_eq!(reference::check(&doc), None);
}

/// A value asked of the whole math writes each entry it changes: a
/// number to a numeric entry, through to what an entry reads; an
/// expression to a symbolic one, which writes as a `<math>` of it would.
#[test]
fn the_tuple_writes_each_entry_it_changes() {
    let mut doc = loaded(
        r#"<numberInput name="c" value="5"/>
           <math name="m">(1,2)</math><mathInput name="mi" bindValueTo="$m"/>
           <math name="mc">($c, 2)</math><mathInput name="mic" bindValueTo="$mc"/>
           <math name="ms">(x, 2)</math><mathInput name="mis" bindValueTo="$ms"/>"#,
    );
    type_into(&mut doc, "mi", "(7, 8)");
    assert_eq!(text(&doc, "m"), "(7, 8)");
    type_into(&mut doc, "mic", "(6, 2)");
    assert_eq!(v(&doc, "c", "value"), 6.0);
    assert_eq!(text(&doc, "mc"), "(6, 2)");
    // A symbolic entry written as constant text is no state, as a
    // `<math>x</math>` is not: only the numeric entry changes.
    type_into(&mut doc, "mis", "(y, 3)");
    assert_eq!(text(&doc, "ms"), "(x, 3)");
    // A value of another count names no entries to write.
    type_into(&mut doc, "mi", "(1, 2, 3)");
    assert_eq!(text(&doc, "m"), "(7, 8)");
    assert_eq!(reference::check(&doc), None);
}

/// An index, or an entry's name (`x`, `y`, `z`, `x2`, as the current core
/// names a math's entries), is that entry's cell (step 2), which a
/// request writes. A literal past them is an error (D75).
#[test]
fn an_index_or_a_name_is_an_entrys_cell() {
    let mut doc = loaded(
        r#"<math name="m">(1,2)</math><math name="m3">(1+1, 2, 3)</math>
           <math name="sx">(x, 1)</math><numberInput name="k" value="2"/>
           <p name="a">$m3[1]</p><p name="b">$sx[1]</p><p name="c">$m[$k]</p>
           <p name="d">$m.y</p><p name="e">$m3.x3</p><number name="n">$m[2] + 1</number>
           <mathInput name="mi" bindValueTo="$m[1]"/>"#,
    );
    assert_eq!(text(&doc, "a"), "2");
    assert_eq!(text(&doc, "b"), "x");
    assert_eq!(text(&doc, "c"), "2");
    assert_eq!(text(&doc, "d"), "2");
    assert_eq!(text(&doc, "e"), "3");
    assert_eq!(v(&doc, "n", "value"), 3.0);
    set(&mut doc, "mi", "value", 7.0);
    assert_eq!(text(&doc, "m"), "(7, 2)");
    set(&mut doc, "k", "value", 1.0);
    assert_eq!(text(&doc, "c"), "7");
    assert_eq!(reference::check(&doc), None);
    let never = math_with_entries(|| load(r#"<math name="m">(1,2)</math><p>$m[3]</p>"#).unwrap());
    assert!(
        never
            .diagnostics()
            .iter()
            .any(|d| d.code == "cells-no-entry")
    );
}

/// A point's coordinates from a math holding two entries are those
/// entries, and a drag of the point writes them (REF-5's math to point).
/// A math holding another count gives no coordinates, with
/// `doenet-i0053`; three read as an iterate's are its three.
#[test]
fn a_points_coordinates_from_a_math_are_its_entries() {
    let mut doc = loaded(
        r#"<math name="m">(1,2)</math><math name="m3">(1,2,3)</math><math name="mx">x+1</math>
           <graph>
             <point name="P" coords="$m"/><point name="Q">$m</point>
             <point name="E" extend="$m"/><vector name="V" extend="$m"/>
             <polygon name="pg" vertices="$m (3,4) (5,6)"/>
             <point name="R" coords="$m3"/><point name="S" extend="$mx"/>
           </graph>"#,
    );
    let at = |doc: &Document, n: &str| (v(doc, n, "x"), v(doc, n, "y"));
    for n in ["P", "Q", "E", "V"] {
        assert_eq!(at(&doc, n), (1.0, 2.0), "{n}");
    }
    assert_eq!((v(&doc, "pg", "x1"), v(&doc, "pg", "y1")), (1.0, 2.0));
    for n in ["R", "S"] {
        let (x, y) = at(&doc, n);
        assert!(x.is_nan() && y.is_nan(), "{n}");
    }
    let infos = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0053")
        .count();
    assert_eq!(infos, 2);
    move_point(&mut doc, "P", 5.0, 6.0);
    assert_eq!(text(&doc, "m"), "(5, 6)");
    for n in ["Q", "E", "V"] {
        assert_eq!(at(&doc, n), (5.0, 6.0), "{n}");
    }
    assert_eq!(reference::check(&doc), None);
}

/// A container copy's math holds its original's entries, whichever is
/// written first.
#[test]
fn a_clone_holds_its_originals_entries() {
    let g = r#"<graph name="g"><math name="m">(3, 4)</math><point name="A" x="$g2.m.x" y="1"/></graph>"#;
    let g2 = r#"<graph name="g2" extend="$g"/>"#;
    let reads = r#"<number name="n">$g2.A.x</number><number name="y">$g2.m.y</number>"#;
    for src in [format!("{g}{g2}{reads}"), format!("{reads}{g2}{g}")] {
        let doc = loaded(&src);
        assert_eq!(v(&doc, "A", "x"), 3.0, "{src}");
        assert_eq!(v(&doc, "n", "value"), 3.0, "{src}");
        assert_eq!(v(&doc, "y", "value"), 4.0, "{src}");
    }
}

/// Outside `math_with_entries` nothing changes: a written pair is still
/// a point.
#[test]
fn without_the_switch_a_pair_is_a_point() {
    let doc = load(r#"<math name="m">(1,2)</math>"#).unwrap();
    let m = doc.resolve_path("m").unwrap();
    assert_eq!(doc.component_type(m), ComponentType::Point);
}
