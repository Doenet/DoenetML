//! A lone request inverts by walking straight down its chain; two requests
//! go through the gathering queue. A request sent twice to one cell must
//! resolve exactly as it does alone, for every cell of documents that use
//! every kind of inverse.

use cells_core::CellIdx;
use cells_core::Request;
use cells_core::program::SymRun;
use cells_core::testing::test_utils::load;

const DOCS: &[&str] = &[
    r#"<numberInput name="n" value="1"/><number name="a">$n + 1</number><number name="b">2 * $a</number><number name="c">-$b</number><number name="d">clamp($c, -9, 9)</number><number name="e">round($d)</number><number name="f">$e + $n</number><number name="g">$f / $b</number><number name="h">max($g, $n)</number><number name="i">$h + $a</number><graph><point name="p" x="$i" y="$e"/></graph>"#,
    r#"<numberInput name="n" value="1"/><math name="m">3$n + 2</math><slider name="s" from="-9" to="9" step="0.5" bindValueTo="$m"/><graph><point name="p" x="$s" y="0"/></graph>"#,
    r#"<graph name="g"><point name="a">(1,2)</point><point name="b">(4,7)</point><line name="l" through="$a $b"/><circle name="c" center="$a" through="$b"/><polygon name="pg" vertices="(0,0) (2,0) (1,2)" rigid/></graph>"#,
    r#"<mathInput name="mi" prefill="x+1"/><numberInput name="t" value="2"/><evaluate name="e" function="$mi" input="$t"/><math name="m" simplify>$e x + $mi</math><graph><point name="p" x="$t" y="$e"/></graph>"#,
];

#[test]
fn the_walk_matches_the_queue() {
    let mut checked = 0;
    for src in DOCS {
        let mut doc = load(src).unwrap();
        let essentials = doc.essentials();
        for cell in CellIdx::below(doc.cells.len()) {
            for value in [0.5, -3.0, 7.25] {
                let r = Request { cell, value };
                let alone = cells_core::tick::invert::invert_requests(
                    &doc.built.program,
                    &mut SymRun {
                        state: &mut doc.built.sym,
                        engine: &mut doc.math.engine,
                        texts: None,
                    },
                    &doc.built.cells,
                    essentials.clone(),
                    &[r],
                    &[],
                );
                let twice = cells_core::tick::invert::invert_requests(
                    &doc.built.program,
                    &mut SymRun {
                        state: &mut doc.built.sym,
                        engine: &mut doc.math.engine,
                        texts: None,
                    },
                    &doc.built.cells,
                    essentials.clone(),
                    &[r, r],
                    &[],
                );
                // A write into a math cell is a handle; the engine makes a
                // new one each time, so compare what the handles say.
                let shown = |writes: &[(CellIdx, f64)]| {
                    writes
                        .iter()
                        .map(|&(c, v)| {
                            let engine = &doc.math.engine;
                            if doc.value_types[c.index()] == cells_core::ValueType::Math
                                && v.fract() == 0.0
                                && (0.0..engine.len() as f64).contains(&v)
                            {
                                (c, engine.text(cells_core::sym::Handle::from_value(v)))
                            } else {
                                (c, v.to_string())
                            }
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(
                    shown(&alone.writes),
                    shown(&twice.writes),
                    "cell {cell} <- {value} in {src}"
                );
                assert_eq!(
                    alone.dropped.is_empty(),
                    twice.dropped.is_empty(),
                    "cell {cell} <- {value} in {src}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 100);
}

// A request on a cell the document has not, alone or in a point group, is
// dropped at the entry; the rest resolve as they do without it (ADR 0114).
#[test]
fn a_request_on_no_cell_is_dropped() {
    let mut doc = load(DOCS[2]).unwrap();
    let essentials = doc.essentials();
    let past = CellIdx::new(doc.cells.len() as u32 + 7);
    let point = cells_core::PointRequest {
        cells: [CellIdx::new(0), past],
        values: [1.0, 2.0],
    };
    let mut realized = Vec::new();
    let mut sym = SymRun {
        state: &mut doc.built.sym,
        engine: &mut doc.math.engine,
        texts: None,
    };
    let lone = Request {
        cell: past,
        value: 1.0,
    };
    let inv = cells_core::tick::invert::invert_requests(
        &doc.built.program,
        &mut sym,
        &doc.built.cells,
        essentials.clone(),
        &[lone, lone],
        &[vec![point]],
    );
    assert!(inv.writes.is_empty(), "{:?}", inv.writes);
    assert_eq!(inv.dropped.len(), 3, "{:?}", inv.dropped);
    cells_core::tick::invert::realize(
        &doc.built.program,
        &mut sym,
        &doc.built.cells,
        essentials,
        &[(past, 1.0)],
        &mut realized,
    );
    assert!(realized[0].is_nan());
}

/// A dragged point whose y reads its own x under a constraint that holds
/// each coordinate apart (`(1, $P.x)` with `<constrainToGraph/>`): the x
/// asked wins over the x the y's inverse derives, so it lands at (3, 3),
/// as the current core does, not (5, 5) (#3444).
#[test]
fn a_dragged_coordinate_keeps_its_value_against_one_derived_from_the_other() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<graph><point name="P">(1, $P.x)<constrainToGraph/></point></graph>"#,
    )
    .unwrap();
    let cells = [doc.cell("P", "x").unwrap(), doc.cell("P", "y").unwrap()];
    doc.request_points(&[cells_core::PointRequest {
        cells,
        values: [3.0, 5.0],
    }]);
    assert_eq!(
        (doc.value("P", "x"), doc.value("P", "y")),
        (Some(3.0), Some(3.0))
    );
}
