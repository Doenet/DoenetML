//! The constants of the golden set and `sir.doenet`: per document, at
//! load, how many constants it has, how many the pool holds, and how many
//! template slots are document or scope constants; and the pool, the folds
//! and drawn curves.

use std::collections::HashSet;

use cells_core::api::Element;
use cells_core::build::SlotClass;
use cells_core::program::SAMPLES;
use cells_core::testing::test_utils::{dast_json, golden_paths, stem};
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, LoadOptions};

/// The points the curve of `name` is drawn through.
fn drawn(doc: &Document, name: &str) -> Vec<[f64; 2]> {
    let mut view = View::new(doc, DisplayFlags::default(), Default::default());
    let root = view.tree(doc);
    let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
    let Element::Component { properties, .. } = &root.elements[&id] else {
        panic!("{name} is not drawn");
    };
    let points = properties["numericalVertices"].as_array().unwrap();
    points
        .iter()
        .map(|p| [0, 1].map(|k| p[k].as_f64().unwrap()))
        .collect()
}

/// Checks that the curve of `name` is drawn through the points of `a`x² at
/// its samples' places.
fn assert_parabola_drawn(doc: &Document, name: &str, a: f64) {
    let points = drawn(doc, name);
    assert_eq!(points.len(), SAMPLES, "{name}");
    for (k, [x, y]) in points.into_iter().enumerate() {
        let at = -1.2 + 2.4 * k as f64 / (SAMPLES - 1) as f64;
        assert!((x - at).abs() < 1e-9, "{name}: point {k} is at {x}");
        assert!((y - a * at * at).abs() < 1e-9, "{name}: point {k} is {y}");
    }
}

/// (name, source) of the golden set and `sir.doenet`.
fn documents() -> Vec<(String, String)> {
    golden_paths()
        .iter()
        .map(|p| (stem(p), std::fs::read_to_string(p).unwrap()))
        .collect()
}

#[test]
fn census() {
    let mut total = [0usize; 4];
    for (name, src) in documents() {
        // Pruned, as a browser loads.
        let (doc, _) = Document::load(dast_json(&src).as_bytes(), LoadOptions::default()).unwrap();
        let (mut document, mut scope) = (0, 0);
        let mut values = HashSet::new();
        for &(_, class) in &doc.structure.slot_classes {
            match class {
                SlotClass::Constant {
                    value,
                    document: true,
                    ..
                } => {
                    document += 1;
                    values.insert(value.to_bits());
                }
                SlotClass::Constant { .. } => scope += 1,
                _ => {}
            }
        }
        // The document constants share the pool's cells, one per distinct
        // value, beside the operators' constants and the missing cell; a
        // scope constant has a cell of its own after the pool (ADR 0028).
        assert!(values.len() <= doc.n_pool, "{name}");
        assert!(scope <= doc.n_const - doc.n_pool, "{name}");
        eprintln!(
            "{name:>10}: constants {:>5}   pooled {:>4}   document slots {document:>5} ({:>4} values)   scope {scope:>4}",
            doc.n_const,
            doc.n_pool,
            values.len(),
        );
        if name != "sir" {
            total[0] += doc.n_const;
            total[1] += document;
            total[2] += doc.n_pool;
            total[3] += scope;
        }
    }
    eprintln!(
        "golden set: constants {}, pooled {}, document slots {}, scope {}",
        total[0], total[2], total[1], total[3]
    );
    assert!(total[1] > 0, "no document constant in the golden set");
}

/// A folded instruction is a constant: after the load, a full recompute
/// changes no cell, and nothing the program runs writes a constant.
#[test]
fn a_full_recompute_changes_no_constant() {
    for (name, src) in documents() {
        let (mut doc, _) =
            Document::load(dast_json(&src).as_bytes(), LoadOptions::default()).unwrap();
        let constants = 0..doc.n_const;
        for ins in &doc.program.instrs {
            assert!(
                !constants.contains(&ins.out.index()),
                "{name}: an instruction writes constant {}",
                ins.out
            );
        }
        let before = doc.cells.clone();
        doc.recompute();
        for (i, (a, b)) in before.iter().zip(&doc.cells).enumerate() {
            assert!(
                a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                "{name}: cell {i} was {a}, {b} after a full recompute"
            );
        }
    }
}

/// A curve over constants alone (`fixAxes`) is drawn as any other: its whole
/// run of samples is output. The samples don't fold, for what computes them
/// gives the view more points where the curve bends (`view::refine`).
#[test]
fn a_curve_over_constants_is_still_drawn() {
    for src in [
        r#"<graph xMin="-1" xMax="1"><function name="f">x^2</function></graph>"#,
        r#"<graph xMin="-1" xMax="1" fixAxes><function name="f">x^2</function></graph>"#,
    ] {
        let (doc, _) = Document::load(dast_json(src).as_bytes(), LoadOptions::default()).unwrap();
        assert_eq!(doc.value("f", "curve"), Some(1.0), "{src}");
        let samples = doc.cell("f", "samples").unwrap();
        assert!(!doc.is_essential(samples), "{src}");
        let outputs = doc.output_cells();
        for k in 0..SAMPLES {
            let cell = samples.offset(k);
            assert!(
                outputs.binary_search(&cell).is_ok(),
                "{src}: samples[{k}] is not an output"
            );
            assert!(!doc.is_const(cell), "{src}: samples[{k}] is folded");
            // Past each side of the graph by a tenth of its width
            // (CORE-REQUESTS row 29).
            let x = -1.2 + 2.4 * k as f64 / (SAMPLES - 1) as f64;
            let y = doc.cells[cell.index()];
            assert!(
                (y - x * x).abs() < 1e-9,
                "{src}: samples[{k}] is {y}, not {}",
                x * x
            );
        }
        assert_parabola_drawn(&doc, "f", 1.0);
    }
    // A function of several variables has no curve: one absent constant.
    let src = r#"<graph fixAxes><function name="g" variables="x y">x+y</function></graph>"#;
    let (doc, _) = Document::load(dast_json(src).as_bytes(), LoadOptions::default()).unwrap();
    assert_eq!(doc.value("g", "curve"), Some(0.0));
    assert!(doc.is_const(doc.cell("g", "samples").unwrap()));
}

/// The constant pool: a document constant is one cell per distinct value,
/// shared by every iteration, at the front of the cells, and keeps that
/// cell through every rebuild.
#[test]
fn a_document_constant_keeps_its_cell_across_rebuilds() {
    let src = r#"<numberInput name="n" value="3"/>
<graph><repeatForSequence name="r" length="$n"><point name="q" x="2" y="7" fixed/></repeatForSequence></graph>"#;
    let (mut doc, _) = Document::load(dast_json(src).as_bytes(), LoadOptions::default()).unwrap();
    let x = |doc: &Document, k: usize| {
        let q = doc.resolve_path(&format!("r[{k}].q")).unwrap();
        doc.prop_cells(q, "x").unwrap()[0]
    };
    // Every iteration's `x` is one pooled cell.
    let cell = x(&doc, 1);
    assert!(cell.index() < doc.n_pool, "x is not pooled");
    assert_eq!(doc.cells[cell.index()], 2.0);
    for k in 2..=3 {
        assert_eq!(x(&doc, k), cell, "iteration {k} has its own cell");
    }
    let pool: Vec<u64> = doc.cells[..doc.n_pool]
        .iter()
        .map(|v| v.to_bits())
        .collect();
    for count in [5.0, 0.0, 2.0] {
        let n = doc.cell("n", "value").unwrap();
        let tick = doc.request(&[cells_core::Request {
            cell: n,
            value: count,
        }]);
        assert!(tick.rebuilt, "count {count}");
        assert!(doc.n_pool >= pool.len(), "the pool shrank");
        let now: Vec<u64> = doc.cells[..pool.len()]
            .iter()
            .map(|v| v.to_bits())
            .collect();
        assert_eq!(now, pool, "a pooled cell moved at count {count}");
        if count > 0.0 {
            assert_eq!(x(&doc, 1), cell, "x moved at count {count}");
        }
    }
}

/// A curve shared with another is still drawn: two functions with the same
/// expression over the same cells share their samples, and both
/// functions' samples are outputs.
#[test]
fn a_shared_curve_over_constants_is_still_drawn() {
    let src = r#"<number name="a">2</number>
<graph xMin="-1" xMax="1" fixAxes>
  <function name="f">$a x^2</function>
  <function name="g" styleNumber="2">$a x^2</function>
</graph>"#;
    let (doc, _) = Document::load(dast_json(src).as_bytes(), LoadOptions::default()).unwrap();
    let (f, g) = (
        doc.cell("f", "samples").unwrap(),
        doc.cell("g", "samples").unwrap(),
    );
    assert_eq!(f, g, "the two functions share their samples");
    assert_eq!(doc.value("g", "curve"), Some(1.0));
    let outputs = doc.output_cells();
    for k in 0..SAMPLES {
        let cell = g.offset(k);
        assert!(
            outputs.binary_search(&cell).is_ok(),
            "samples[{k}] is not an output"
        );
        assert!(!doc.is_const(cell), "samples[{k}] is folded");
        let x = -1.2 + 2.4 * k as f64 / (SAMPLES - 1) as f64;
        let y = doc.cells[cell.index()];
        assert!((y - 2.0 * x * x).abs() < 1e-9, "samples[{k}] is {y}");
    }
    assert_parabola_drawn(&doc, "f", 2.0);
    assert_parabola_drawn(&doc, "g", 2.0);
}
