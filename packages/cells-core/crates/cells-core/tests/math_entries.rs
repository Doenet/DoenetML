//! A `<math>` written as a tuple holds its entries (ADR 0064 §1, ADR 0076
//! step 8; `docs/math-entries-plan.md`, step 1): one cell per entry, a
//! number where the entry is numeric and a math cell where it is symbolic.
//! What it holds, how its entries are named and written, and a point read
//! from it are in `src/components/values/math.spec.rs`; here, that such a
//! math is a `<math>`, that the template graph covers each document, and
//! a container copy's math.

mod common;
use cells_core::Document;
use cells_core::components::ComponentType;
use cells_core::session::{Counts, Session};
use cells_core::testing::test_utils::{dast_json, load};
use cells_core::testing::{graph_edges, reference, round_trip, uncovered};
use common::*;

/// `src` loaded, checked against the reference oracle, the template graph
/// and a round trip of every request.
fn loaded(src: &str) -> Document {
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
}

/// A math holding entries is a `<math>`, and the template graph covers
/// every document its spec's cases load.
#[test]
fn a_tuple_is_a_math_and_the_template_graph_covers_its_documents() {
    let doc = loaded(r#"<math name="m">(1,2)</math>"#);
    let m = doc.resolve_path("m").unwrap();
    assert_eq!(doc.component_type(m), ComponentType::Math);
    for src in [
        r#"<math name="m">(1,2)</math><math name="m3">(1+1, 2, 3)</math>
           <math name="sx">(x, 1)</math><math name="sxp">(x+1, 2)</math>
           <number name="n">$m3.numDimensions</number>"#,
        r#"<numberInput name="c" value="5"/>
           <math name="mc">($c, 2)</math><math name="mx">(x+1, $c)</math>"#,
        r#"<numberInput name="c" value="5"/>
           <math name="m">(1,2)</math><mathInput name="mi" bindValueTo="$m"/>
           <math name="mc">($c, 2)</math><mathInput name="mic" bindValueTo="$mc"/>
           <math name="ms">(x, 2)</math><mathInput name="mis" bindValueTo="$ms"/>"#,
        r#"<math name="m">(1,2)</math><math name="m3">(1+1, 2, 3)</math>
           <math name="sx">(x, 1)</math><numberInput name="k" value="2"/>
           <p name="a">$m3[1]</p><p name="b">$sx[1]</p><p name="c">$m[$k]</p>
           <p name="d">$m.y</p><p name="e">$m3.x3</p><number name="n">$m[2] + 1</number>
           <mathInput name="mi" bindValueTo="$m[1]"/>"#,
        r#"<math name="m">(1,2)</math><math name="m3">(1,2,3)</math><math name="mx">x+1</math>
           <graph>
             <point name="P" coords="$m"/><point name="Q">$m</point>
             <point name="E" extend="$m"/><vector name="V" extend="$m"/>
             <polygon name="pg" vertices="$m (3,4) (5,6)"/>
             <point name="R" coords="$m3"/><point name="S" extend="$mx"/>
           </graph>"#,
    ] {
        loaded(src);
    }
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

/// A sum's `isNumber`, a boolean its operator makes, shows as a boolean
/// in text, as in a `<boolean>` (#2987).
#[test]
fn a_derived_boolean_prop_shows_as_a_boolean() {
    let doc = cells_core::testing::test_utils::load(
        r#"<number name="a">2</number><math name="x">x</math><p><sum name="s">$a $a</sum>|<sum name="t">$a $x</sum></p><p name="q">$s.isNumber|$t.isNumber|<boolean>$s.isNumber</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("q").unwrap()),
        "true|false|true"
    );
}
