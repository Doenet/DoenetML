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

/// An index is still an entry of the value (ADR 0041), read in the
/// handle until step 2 binds it to the entry's cell.
#[test]
fn an_index_reads_an_entry() {
    let doc = loaded(
        r#"<math name="m3">(1+1, 2, 3)</math><math name="sx">(x, 1)</math>
           <p name="a">$m3[1]</p><p name="b">$sx[1]</p>"#,
    );
    assert_eq!(text(&doc, "a"), "2");
    assert_eq!(text(&doc, "b"), "x");
}

/// Outside `math_with_entries` nothing changes: a written pair is still
/// a point.
#[test]
fn without_the_switch_a_pair_is_a_point() {
    let doc = load(r#"<math name="m">(1,2)</math>"#).unwrap();
    let m = doc.resolve_path("m").unwrap();
    assert_eq!(doc.component_type(m), ComponentType::Point);
}
