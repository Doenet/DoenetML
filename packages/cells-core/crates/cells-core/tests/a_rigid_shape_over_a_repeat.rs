//! A `rigid` or similar `<polygon>` or `<polyline>` over the points of a
//! repeat a value counts (#4852): a drag moves it as it moves the same shape
//! of points written out.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{CellIdx, Child, CompIdx, Document, PointRequest};

/// The repeat, of two points an iteration, both where a reader may move
/// them, and the same points written out.
const REPEAT: &str = r#"<repeatForSequence name="r" from="1" to="$n"><point>(3,4)</point><point>(5,1)</point></repeatForSequence>"#;
const WRITTEN: &str = "(3,4) (5,1)";

/// A document of `shape`, over the repeat or over its points written out.
fn doc(shape: &str, over: &str) -> Document {
    let doc = load(&format!(
        r#"<math name="n">1</math><graph><shortDescription>g</shortDescription>{REPEAT}{}</graph><updateValue name="two" target="$n" newValue="2"/>"#,
        shape.replace("$r", over)
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// The cells of each vertex of `s`: its list's, or its iterations' points'.
fn vertex_cells(doc: &Document, name: &str) -> Vec<[CellIdx; 2]> {
    fn points(doc: &Document, c: CompIdx, out: &mut Vec<[CellIdx; 2]>) {
        for k in doc.children(c) {
            let Child::Component(k) = k else { continue };
            if doc.component_type(k).tag() == "point" {
                let at = |p: &str| doc.prop_cells(k, p).unwrap()[0];
                out.push([at("x"), at("y")]);
            } else {
                points(doc, k, out);
            }
        }
    }
    let s = doc.resolve_path(name).unwrap();
    let mut out = Vec::new();
    points(doc, s, &mut out);
    if out.is_empty() {
        let cells = doc.prop_cells(s, "vertices").unwrap();
        out = cells.chunks(2).map(|p| [p[0], p[1]]).collect();
    }
    out
}

/// Where the vertices of `s` are, rounded.
fn vertices(doc: &Document) -> Vec<[f64; 2]> {
    at(doc, "s")
}

/// Where the vertices of `name` are, rounded.
fn at(doc: &Document, name: &str) -> Vec<[f64; 2]> {
    let at = |c: cells_core::CellIdx| (doc.cells[c.index()] * 1e6).round() / 1e6 + 0.0;
    vertex_cells(doc, name)
        .into_iter()
        .map(|[x, y]| [at(x), at(y)])
        .collect()
}

/// Drag vertices of `s`, each to a place.
fn drag(doc: &mut Document, to: &[(usize, [f64; 2])]) {
    drag_of(doc, "s", to);
}

/// Drag vertices of `name`, each to a place.
fn drag_of(doc: &mut Document, name: &str, to: &[(usize, [f64; 2])]) {
    let cells = vertex_cells(doc, name);
    let points: Vec<PointRequest> = (to.iter())
        .map(|&(k, values)| PointRequest {
            cells: cells[k],
            values,
        })
        .collect();
    doc.request_points(&points);
}

const SHAPES: [&str; 9] = [
    r#"<polygon name="s" rigid vertices="(0,0) (2,0) $r"/>"#,
    r#"<polyline name="s" rigid vertices="(0,0) $r (2,0)"/>"#,
    r#"<polygon name="s" preserveSimilarity vertices="$r (0,0) (2,0)"/>"#,
    r#"<polygon name="s" preserveSimilarity allowRotation="false" vertices="(0,0) (2,0) $r"/>"#,
    r#"<polygon name="s" preserveSimilarity allowDilation="false" vertices="(0,0) (2,0) $r"/>"#,
    r#"<polygon name="s" rigid allowTranslation="false" vertices="(0,0) (2,0) $r"/>"#,
    r#"<polygon name="s" rigid rotateAround="vertex" rotationVertex="3" vertices="(0,0) (2,0) $r"/>"#,
    r#"<polygon name="s" rigid rotateAround="point" rotationCenter="(1,-1)" vertices="(0,0) (2,0) $r"/>"#,
    r#"<polygon name="s" preserveSimilarity minShrink="0.5" allowRotation="false" vertices="(0,0) (2,0) $r"/>"#,
];

#[test]
fn a_drag_moves_it_as_the_same_points_written_out() {
    for shape in SHAPES {
        let whole: Vec<(usize, [f64; 2])> = vertices(&doc(shape, WRITTEN))
            .into_iter()
            .enumerate()
            .map(|(k, [x, y])| (k, [x + 1.0, y - 2.0]))
            .collect();
        for to in [
            &whole[..],
            &[(3, [1.0, 7.0])],
            &[(0, [-1.0, 2.0])],
            &[(1, [2.5, 0.6])],
        ] {
            let (mut over, mut written) = (doc(shape, "$r"), doc(shape, WRITTEN));
            let before = vertices(&over);
            assert_eq!(before, vertices(&written), "{shape}");
            for d in [&mut over, &mut written] {
                drag(d, to);
            }
            assert_eq!(vertices(&over), vertices(&written), "{shape} to {to:?}");
            // Again, from where it is now.
            for d in [&mut over, &mut written] {
                drag(d, &[(2, [4.0, 4.0])]);
            }
            assert_eq!(
                vertices(&over),
                vertices(&written),
                "{shape} to {to:?}, again"
            );
            assert_ne!(vertices(&over), before, "{shape} to {to:?}");
        }
    }
}

/// Its iterations' points move with it, and a changed count rebuilds it
/// where it is, as rigid as it was.
#[test]
fn it_follows_the_count_from_where_it_was_dragged() {
    let mut d = doc(SHAPES[0], "$r");
    let whole: Vec<_> = (vertices(&d).into_iter().enumerate())
        .map(|(k, [x, y])| (k, [x + 1.0, y + 1.0]))
        .collect();
    drag(&mut d, &whole);
    let button = d.resolve_path("two").unwrap();
    d.act(button, "updateValue", &[]);
    let now = [
        [1.0, 1.0],
        [3.0, 1.0],
        [4.0, 5.0],
        [6.0, 2.0],
        [3.0, 4.0],
        [5.0, 1.0],
    ];
    assert_eq!(vertices(&d), now);
    drag(&mut d, &[(5, [6.0, 1.5])]);
    let turned = vertices(&d);
    assert_ne!(turned, now);
    let side = |v: &[[f64; 2]], a: usize, b: usize| {
        cells_core::fmath::hypot(v[a][0] - v[b][0], v[a][1] - v[b][1])
    };
    for k in 1..6 {
        assert!(
            (side(&turned, 0, k) - side(&now, 0, k)).abs() < 1e-5,
            "{turned:?}"
        );
    }
}

/// One of its vertices reads how many it has: moving it would change the
/// count, so it stays, with nothing said.
#[test]
fn one_whose_vertex_reads_the_count_stays_put() {
    let mut d = load(
        r#"<math name="n">2</math><graph><shortDescription>g</shortDescription><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence><polygon name="s" rigid vertices="($n,5) (0,6) $r"/></graph>"#,
    )
    .unwrap();
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let before = [[2.0, 5.0], [0.0, 6.0], [1.0, 0.0], [2.0, 0.0]];
    assert_eq!(vertices(&d), before);
    let whole: Vec<_> = (before.into_iter().enumerate())
        .map(|(k, [x, y])| (k, [x + 1.0, y]))
        .collect();
    drag(&mut d, &whole);
    drag(&mut d, &[(1, [1.0, 7.0])]);
    assert_eq!(vertices(&d), before);
}

/// A copy of the graph holds one of its own, as rigid.
#[test]
fn a_copied_graph_holds_one_of_its_own() {
    let source = format!(
        r#"<math name="n">1</math><graph name="g"><shortDescription>g</shortDescription>{REPEAT}{}</graph><graph name="h" copy="$g"/>"#,
        SHAPES[0]
    );
    let mut d = load(&source).unwrap();
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let mut alone = doc(SHAPES[0], WRITTEN);
    let was = at(&d, "g.s");
    drag_of(&mut d, "h.s", &[(3, [1.0, 7.0])]);
    drag(&mut alone, &[(3, [1.0, 7.0])]);
    assert_eq!(at(&d, "h.s"), vertices(&alone));
    assert_eq!(at(&d, "g.s"), was);
}

/// More vertices than one instruction takes: an error, and the rest of the
/// document works.
#[test]
fn one_of_too_many_vertices_is_an_error() {
    let d = load(
        r#"<math name="n">200</math><graph><shortDescription>g</shortDescription><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence><polygon name="s" rigid vertices="$r"/></graph><p name="p">$n</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (d.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(
        matches!(&errors[..], [e] if e.message.contains("126 vertices")),
        "{errors:?}"
    );
    assert_eq!(common::text(&d, "p"), "200");
}

/// Not rigid, such a vertex moves and changes the count, before the
/// repeat's points or after them, and no request on it is refused.
#[test]
fn a_vertex_that_reads_the_count_moves_and_changes_it() {
    for (list, at, now) in [
        (
            "($n,5) (0,6) $r",
            0,
            [[3.0, 4.0], [0.0, 6.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0]],
        ),
        (
            "$r ($n,5) (0,6)",
            2,
            [[1.0, 0.0], [2.0, 0.0], [3.0, 0.0], [3.0, 4.0], [0.0, 6.0]],
        ),
    ] {
        let mut d = load(&format!(
            r#"<math name="n">2</math><graph><shortDescription>g</shortDescription><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence><polygon name="s" vertices="{list}"/></graph>"#
        ))
        .unwrap();
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        drag(&mut d, &[(at, [3.0, 4.0])]);
        assert_eq!(vertices(&d), now, "{list}");
    }
}

/// How it may move is read of it as of the same points written out.
#[test]
fn its_settings_are_read() {
    for set in [
        "",
        "rigid",
        "preserveSimilarity",
        "rigid allowDilation",
        r#"allowRotation="false" allowDilation="false""#,
    ] {
        let read = |over: &str| {
            let d = load(&format!(
                r#"<math name="n">1</math><graph><shortDescription>g</shortDescription>{REPEAT}<polygon name="s" {set} vertices="{over}"/></graph><p name="p">$s.rigid $s.preserveSimilarity $s.allowDilation $s.allowRotation $s.allowTranslation</p>"#
            ))
            .unwrap();
            // `allowDilation` beside `rigid` is ignored, a warning at it
            // (polygon.rigid, #5843).
            let said: Vec<_> = (d.diagnostics().iter())
                .map(|d| (d.code, d.attribute.as_deref()))
                .collect();
            let want: &[_] = match set {
                "rigid allowDilation" => &[("cells-attribute-ignored", Some("allowDilation"))],
                _ => &[],
            };
            assert_eq!(said, want, "{set}");
            common::text(&d, "p")
        };
        assert_eq!(read("$r"), read(WRITTEN), "{set}");
    }
}

/// A drag of a shape that extends one over a repeat's points passes back to
/// it, rigid or not.
#[test]
fn a_drag_through_an_extend_reaches_the_points() {
    for (rigid, now) in [
        ("", [[0.0, 0.0], [2.0, 0.0], [3.0, 4.0], [1.0, 7.0]]),
        (
            "rigid",
            [
                [4.54075, -0.659932],
                [3.845848, 1.215464],
                [-0.252396, 0.76336],
                [1.865798, 3.681108],
            ],
        ),
    ] {
        let source = format!(
            r#"<math name="n">1</math><graph><shortDescription>g</shortDescription>{REPEAT}<polygon name="s" {rigid} vertices="(0,0) (2,0) $r"/><polygon name="q" extend="$s"/></graph>"#
        );
        let mut d = load(&source).unwrap();
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        drag_of(&mut d, "q", &[(3, [1.0, 7.0])]);
        assert_eq!(at(&d, "q"), now, "{rigid}");
        assert_eq!(at(&d, "s"), now, "{rigid}");
    }
}

/// A whole drag that would change how many points it has, through a vertex
/// that reads the count, moves nothing (INTERACTION-1.4); one that leaves
/// the count moves it by what its points can (their `y`).
#[test]
fn a_whole_drag_that_would_change_the_count_is_refused() {
    let to = [[3.0, 6.0], [1.0, 7.0], [2.0, 1.0], [3.0, 1.0]];
    let to: Vec<(usize, [f64; 2])> = to.into_iter().enumerate().collect();
    for (first, now) in [
        ("$n", [[2.0, 5.0], [0.0, 6.0], [1.0, 0.0], [2.0, 0.0]]),
        ("2", [[2.0, 6.0], [0.0, 7.0], [1.0, 1.0], [2.0, 1.0]]),
    ] {
        let mut d = load(&format!(
            r#"<math name="n">2</math><graph><shortDescription>g</shortDescription><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence><polygon name="s" rigid vertices="({first},5) (0,6) $r"/></graph>"#
        ))
        .unwrap();
        drag(&mut d, &to);
        assert_eq!(vertices(&d), now, "{first}");
    }
}
