//! A curve's `flipFunction` may be a reference, followed as the document
//! runs (ATTRIBUTES-1.2, #3010): the curve, and a point constrained to it,
//! are what the same curve with the value written has.

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

/// What is drawn of curve `c`, and where point `P` is.
fn drawn(doc: &Document) -> Vec<f64> {
    let cells = |name: &str, prop: &str| -> Vec<f64> {
        let c = doc.resolve_path(name).unwrap();
        let of = doc.prop_cells(c, prop).unwrap();
        of.iter().map(|&cell| doc.cells[cell.index()]).collect()
    };
    let flipped = cells("c", "flipFunction") == [1.0];
    let mut out = cells("c", "flipFunction");
    for prop in ["xmin", "xmax", "parMin", "parMax", "parametric"] {
        out.extend(cells("c", prop));
    }
    let samples = |prop: &str| {
        let c = doc.resolve_path("c").unwrap();
        let first = doc.prop_cells(c, prop).unwrap()[0].index();
        doc.cells[first..first + 20].to_vec()
    };
    out.extend(samples("samples"));
    // Only a flipped one's are drawn.
    if flipped {
        out.extend(samples("samplesX"));
    }
    out.extend(cells("P", "x"));
    out.extend(cells("P", "y"));
    out
}

#[test]
fn a_curve_flipped_by_a_value_is_the_one_written_so() {
    for (range, function) in [
        ("", "<function>x^2-1</function>"),
        ("", r#"<function domain="(0,2]">x^2-1</function>"#),
        (r#"parMin="-1""#, r#"<function variable="u">u^3</function>"#),
        ("", r#"<function through="(0,0) (1,2) (3,1)"/>"#),
    ] {
        for constrain in ["", " relativeToGraphScales"] {
            let of = |flip: &str| {
                format!(
                    r#"<booleanInput name="b"/><boolean name="yes">true</boolean><number name="n">3</number>
                       <graph xMin="-4" xMax="5" yMin="-2" yMax="3">
                         <curve name="c" flipFunction="{flip}" {range}>{function}</curve>
                         <point name="P" x="1.5" y="0.5"><constrainTo{constrain}>$c</constrainTo></point>
                       </graph>"#
                )
            };
            let mut live = load(&of("$b")).unwrap();
            let written = |flip: &str| drawn(&load(&of(flip)).unwrap());
            let same = |a: Vec<f64>, b: Vec<f64>| {
                assert_eq!(a.len(), b.len());
                let near = |(x, y): (&f64, &f64)| x == y || (x.is_nan() && y.is_nan());
                assert!(
                    a.iter().zip(&b).all(near),
                    "{range} {function}\n{a:?}\n{b:?}"
                );
            };
            let input = live.resolve_path("b").unwrap();
            let cell = live.prop_cells(input, "value").unwrap()[0];
            same(drawn(&live), written("false"));
            live.request(&[Request { cell, value: 1.0 }]);
            same(drawn(&live), written("true"));
            live.request(&[Request { cell, value: 0.0 }]);
            same(drawn(&live), written("false"));
            // One that nothing changes.
            same(written("$yes"), written("true"));
        }
    }
}
