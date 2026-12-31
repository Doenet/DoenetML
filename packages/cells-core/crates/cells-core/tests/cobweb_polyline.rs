//! `<cobwebPolyline>`'s placed vertices are saved (`cobwebpolyline.test.ts`,
//! "moved vertices are kept through a reload"): the initial point it holds
//! itself and each vertex as placed.

mod common;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

const SOURCE: &str = r#"<function name="f">x/2</function>
    <graph><cobwebPolyline name="cw" function="$f" numPoints="3"/></graph>"#;

fn vertices(doc: &cells_core::Document) -> Vec<f64> {
    ["x1", "y1", "x2", "y2", "x3", "y3"]
        .iter()
        .map(|p| v(doc, "cw", p))
        .collect()
}

#[test]
fn moved_vertices_are_kept_through_a_reload() {
    let mut doc = load_unpruned(SOURCE).unwrap();
    move_points(
        &mut doc,
        "cw",
        &[("x1", "y1"), ("x2", "y2"), ("x3", "y3")],
        &[(2.0, 0.0), (2.0, 1.0), (1.0, 1.0)],
    );
    assert_eq!(vertices(&doc), [2.0, 0.0, 2.0, 1.0, 1.0, 1.0]);
    let saved = doc.save_state();
    let mut fresh = load_unpruned(SOURCE).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(vertices(&fresh), [2.0, 0.0, 2.0, 1.0, 1.0, 1.0]);
}

/// A cobweb is a polyline (the current core's `CobwebPolyline` extends
/// `Polyline`): its length, the sum over its edges, and its center, the
/// mean of its vertices; and a polyline's drag flags, its vertices as
/// draggable as it is. Values as the current core's.
#[test]
fn a_cobwebs_length_and_center_are_a_polylines() {
    let doc = load(
        r#"<function name="f">x^2/3</function>
           <graph><cobwebPolyline name="c" function="$f" initialPoint="(1,0)" numPoints="5" lockToSolution/>
           <cobwebPolyline name="one" function="$f" initialPoint="(1,0)"/>
           <cobwebPolyline name="d" function="$f" initialPoint="(1,0)" numPoints="3" draggable="false"/></graph>
           <p name="p">$c.length $c.center $c.centerX1</p>
           <p name="single">$one.length $one.center</p>
           <p name="flags">$c.preserveSimilarity $c.allowDilation $c.verticesDraggable $d.verticesDraggable</p>
           <p name="dl">$d.length $d.center</p>"#,
    )
    .unwrap();
    // (1,0) (1,1/3) (1/3,1/3) (1/3,1/27) (1/27,1/27): 1/3 + 2/3 + 8/27 +
    // 8/27 = 43/27, centered at (73/135, 20/135).
    assert_eq!(common::text(&doc, "p"), "1.59 (0.541, 0.148) 0.541");
    assert_eq!(common::text(&doc, "single"), "0 (1, 0)");
    assert_eq!(common::text(&doc, "flags"), "false true true false");
    // Two vertices placed at the graph's center: (1,0) (0,0) (0,0).
    assert_eq!(common::text(&doc, "dl"), "1 (0.333, 0)");
}

/// A `numPoints` only a build knows: the length and center would count
/// the vertices it hides, so they are refused, with a warning.
#[test]
fn a_cobwebs_length_with_numpoints_from_an_input_is_refused() {
    let doc = load(
        r#"<function name="f">x^2/3</function><numberInput name="n" prefill="3"/>
           <graph><cobwebPolyline name="c" function="$f" initialPoint="(1,0)" numPoints="$n"/></graph>
           <p name="p">$c.length</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-limit-reached"),
        "{:?}",
        doc.diagnostics()
    );
}

/// A cobweb's vertices read as a list are as many as `numPoints` says, a
/// value; those past it are blank, and where they were when it shows them
/// again.
#[test]
fn vertices_of_a_live_count_are_a_list_of_as_many() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
           <graph name="g" decorative><function name="f">x+1</function><circle name="c" radius="2"/><line name="k">y=0</line>
           <cobwebPolyline name="cw" function="$f" initialPoint="(1,0)" numPoints="$n"/>
           <intersection name="is">$c $k</intersection></graph>
           <p name="bare">$cw.vertices</p>
           <p name="points"><list>$cw.vertices</list></p>
           <p name="after"><list name="l" type="point">(7,8) $cw.vertices</list>, $l.numItems, $l[2], $l[3].x</p>
           <p name="maths"><list type="math">$cw.vertices</list></p>
           <p name="count"><count>$cw.vertices</count>, <count>$l</count></p>
           <p name="past">$cw.vertices[3].x</p>
           <p name="meet"><list>$is</list>, $is[2].x</p>"#,
    )
    .unwrap();
    let text = |doc: &cells_core::Document, p: &str| {
        doc.rendered_text(doc.resolve_path(p).unwrap())
            .replace(' ', "")
    };
    // An index past the points before a list a reader's count decides
    // may name nothing: an info at each (DIAGNOSTICS-2.9); and the count,
    // read from what a reader enters, its own at numPoints.
    let infos: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code, d.message.split('\'').nth(1).unwrap_or("")))
        .collect();
    assert_eq!(
        infos,
        [
            ("cells-setting-default", ""),
            ("doenet-i0054", "$l[2]"),
            ("doenet-i0054", "$l[3].x"),
        ],
        "{:?}",
        doc.diagnostics()
    );
    for p in ["bare", "points", "maths"] {
        assert_eq!(text(&doc, p), "(1,0),(0,0)", "{p}");
    }
    assert_eq!(text(&doc, "after"), "(7,8),(1,0),(0,0),3,(1,0),0");
    assert_eq!(text(&doc, "count"), "2,3");
    assert_eq!(text(&doc, "past"), "＿");
    assert_eq!(text(&doc, "meet"), "(2,0),(-2,0),-2");
    set(&mut doc, "n", "value", 3.0);
    for p in ["bare", "points", "maths"] {
        assert_eq!(text(&doc, p), "(1,0),(0,0),(0,0)", "{p}");
    }
    assert_eq!(text(&doc, "count"), "3,4");
    assert_eq!(text(&doc, "past"), "0");
}

/// A polyline over a list of points has a vertex for each, whether its
/// count is a value's or written (#2989).
#[test]
fn vertices_of_a_live_count_are_a_polylines_vertices() {
    let src = |n: &str| {
        format!(
            r#"<number name="n">2</number><graph decorative><function name="f">x+1</function>
               <cobwebPolyline name="cw" function="$f" initialPoint="(1,0)" numPoints="{n}"/>
               <polyline name="pl" vertices="$cw.vertices"/></graph><p name="p">$pl.numVertices</p>"#
        )
    };
    for n in ["$n", "2"] {
        let doc = load(&src(n)).unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), "2", "{n}");
    }
}

/// `correctVertices` is a flag for each vertex graded, as many as a count
/// a value gives leaves: shown, repeated over, indexed, and the operands
/// of a connective, each past them no operand (LISTS-2.5).
#[test]
fn the_flags_of_a_live_count_are_the_operands_of_a_connective() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="3"/><graph decorative><function name="f">x/2</function>
             <cobwebPolyline name="c" function="$f" initialPoint="(1,0)" numPoints="$n"/></graph>
           <p name="flags">$c.correctVertices|<list>$c.correctVertices</list>|<repeat for="$c.correctVertices" valueName="v">$v</repeat>|$c.correctVertices[2]</p>
           <p name="iterates"><list>$c.iterateValues</list></p>
           <p name="ops"><and>$c.correctVertices</and> <or>$c.correctVertices</or> <xor>$c.correctVertices</xor> <iff>$c.correctVertices</iff> <and>true $c.correctVertices</and> <or>$c.correctVertices true</or></p>
           <sequence name="s" length="$n"/><repeat name="r" for="$s" valueName="v"><boolean>$v &lt; 4</boolean></repeat>
           <p name="rep"><and>$r</and> <or>$r</or> <xor>$r</xor> <iff>$r</iff></p>"#,
    )
    .unwrap();
    let text =
        |doc: &cells_core::Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    let ops = "false true true false false true";
    assert_eq!(
        text(&doc, "flags"),
        "false, true|false, true|false, true|true"
    );
    assert_eq!(text(&doc, "iterates"), "1, 0");
    assert_eq!(text(&doc, "ops"), ops);
    assert_eq!(text(&doc, "rep"), "true true false true");
    common::type_into(&mut doc, "n", "5");
    assert_eq!(
        text(&doc, "flags"),
        "false, true, true, true|false, true, true, true|false, true, true, true|true"
    );
    assert_eq!(text(&doc, "ops"), "false true false false false true");
    assert_eq!(text(&doc, "rep"), "false true false false");
    // None graded: what each gives of no operand.
    common::type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "flags"), "|||\u{ff3f}");
    assert_eq!(text(&doc, "ops"), "true false false true true true");
    assert_eq!(text(&doc, "rep"), "true true true true");
}

/// `<implies>` of lists of a live length reads the operands there are: of
/// one, its negation; of more than two, false.
#[test]
fn an_implies_reads_a_live_list_as_its_items() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="3"/><setup><sequence name="s" length="$n"/>
             <repeat name="r" for="$s" valueName="v"><boolean>$v &lt; 2</boolean></repeat></setup>
           <p name="p"><implies>$r</implies> <implies>true $r</implies> <implies>$r true</implies> <implies>$r $r</implies></p>"#,
    )
    .unwrap();
    for (n, shows) in [
        ("3", "false false false false"),
        ("2", "false false false false"),
        ("1", "false true true true"),
        ("0", "true false false true"),
    ] {
        common::type_into(&mut doc, "n", n);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shows,
            "of {n}"
        );
    }
}

/// `verticesDraggable` is a cobweb's own flag, `draggable` by default, as
/// the current core's: false refuses a vertex's drag, the cobweb still
/// reading as draggable, and an input may turn it off.
#[test]
fn vertices_draggable_stops_a_vertexs_drag() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><function name="f">x^2/3</function>
           <graph><cobwebPolyline name="no" function="$f" initialPoint="(1,0)" numPoints="3" verticesDraggable="false"/>
           <cobwebPolyline name="yes" function="$f" initialPoint="(1,0)" numPoints="3" draggable="false" verticesDraggable/>
           <cobwebPolyline name="live" function="$f" initialPoint="(1,0)" numPoints="3" verticesDraggable="$b"/></graph>
           <p name="p">$no.draggable $no.verticesDraggable $yes.draggable $yes.verticesDraggable $live.verticesDraggable</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "true false false true true");
    let refused = |doc: &cells_core::Document, name: &str| {
        doc.is_drag_refused(doc.resolve_path(name).unwrap(), "vertices", true, true)
    };
    assert!(refused(&doc, "no"));
    assert!(!refused(&doc, "live"));
    let b = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request {
        cell: b,
        value: 0.0,
    }]);
    assert!(refused(&doc, "live"));
}

/// `fixLocation` holds where the vertices are, not how many there are or
/// how near one is attracted (INHERITANCE-1.2, #5562).
#[test]
fn a_fixed_location_leaves_the_count_and_the_threshold_to_change() {
    let mut doc = load(
        r#"<setup><function name="f">x/2</function></setup><mathInput name="n" prefill="2"/>
        <graph><cobwebPolyline name="b" function="$f" fixLocation numPoints="$n" attractThreshold="0.5" initialPoint="(1,0)"/></graph>
        <mathInput name="j" bindValueTo="$b.numPoints"/><mathInput name="k" bindValueTo="$b.attractThreshold"/><p name="p">$b.numPoints $b.attractThreshold $n</p>"#,
    )
    .unwrap();
    assert!(set(&mut doc, "j", "value", 3.0).dropped.is_empty());
    assert!(set(&mut doc, "k", "value", 1.0).dropped.is_empty());
    assert_eq!(text(&doc, "p"), "3 1 3");
    assert!(!set(&mut doc, "b", "x1", 2.0).dropped.is_empty());
    assert_eq!(v(&doc, "b", "x1"), 1.0);
}

/// A vertex computed from a blank is a blank, locked or placed (VALUES-2.3),
/// and one left at a `defaultPoint` that is no number is that point, shown
/// again by a live count too (#5535).
#[test]
fn a_blank_and_a_symbol_are_kept() {
    let mut doc = load(
        r#"<setup><function name="f">x/2</function></setup><mathInput name="x0"/><mathInput name="n" prefill="2"/>
        <graph>
          <cobwebPolyline name="a" function="$f" initialPoint="$x0" numPoints="3" lockToSolution/>
          <cobwebPolyline name="b" function="$f" defaultPoint="(a,b)" numPoints="2"/>
          <cobwebPolyline name="c" function="$f" defaultPoint="(a,b)" numPoints="$n"/>
        </graph>
        <p name="p">$a.vertices[2].x, $a.vertices[2].y, $a.vertices[3].x</p>
        <p name="q">$b.vertices $b.vertices[2].x $b.correctVertices</p>
        <p name="r">$c.vertices</p>"#,
    )
    .unwrap();
    let text =
        |doc: &cells_core::Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(text(&doc, "p"), "＿, ＿, ＿");
    assert_eq!(text(&doc, "q"), "(0, 0), (a, b) a false");
    assert_eq!(text(&doc, "r"), "(0, 0), (a, b)");
    for (n, shown) in [(1.0, "(0, 0)"), (3.0, "(0, 0), (a, b), (a, b)")] {
        assert!(set(&mut doc, "n", "value", n).dropped.is_empty());
        assert_eq!(text(&doc, "r"), shown);
    }
}

/// A vertex left at a `defaultPoint` that is no number is placed by a drag,
/// under a live count or a lock turned off too, where a point at a symbol
/// stays (INTERACTION-1.4, #5535).
#[test]
fn a_drag_places_a_vertex_left_at_a_symbol() {
    let mut doc = load(
        r#"<setup><function name="f">x/2</function></setup><mathInput name="n" prefill="2"/><booleanInput name="L"/>
        <graph>
          <cobwebPolyline name="b" function="$f" initialPoint="(4,0)" defaultPoint="(a,b)" numPoints="2"/>
          <cobwebPolyline name="c" function="$f" initialPoint="(4,0)" defaultPoint="(a,1)" numPoints="$n"/>
          <cobwebPolyline name="d" function="$f" initialPoint="(4,0)" defaultPoint="(a,b)" numPoints="$n" lockToSolution="$L"/>
          <point name="P">(a,b)</point>
        </graph>
        <p name="p">$b.vertices $c.vertices $d.vertices $P</p>"#,
    )
    .unwrap();
    for (name, x, y) in [
        ("b", "x2", "y2"),
        ("c", "x2", "y2"),
        ("d", "x2", "y2"),
        ("P", "x", "y"),
    ] {
        let cells = [x, y].map(|c| doc.cell(name, c).unwrap());
        let out = doc.request_points(&[cells_core::PointRequest {
            cells,
            values: [4.0, 2.1],
        }]);
        assert_eq!(out.dropped.is_empty(), name != "P", "{name}");
    }
    assert_eq!(
        text(&doc, "p"),
        "(4, 0), (4, 2) (4, 0), (4, 2) (4, 0), (4, 2) (a, b)"
    );
}

/// Its `<label>` is drawn, with the math in it, on an extend and a copy too
/// (INHERITANCE-1.9, #5535): the rows of its vertices stood in its place.
#[test]
fn its_label_is_sent() {
    let src = r#"<setup><function name="f">x^2</function></setup><mathInput name="n" prefill="2"/>
        <graph><cobwebPolyline name="a" function="$f" numPoints="$n"><label>w <m>$n</m></label></cobwebPolyline></graph>
        <graph><cobwebPolyline name="b" extend="$a"/><cobwebPolyline name="c" copy="$a"/></graph>
        <p name="p">$a.vertices | $a.vertices[2]</p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        let mut view = cells_core::view::View::new(&doc, Default::default(), Default::default());
        let sent = serde_json::to_value(view.tree(&doc)).unwrap();
        let labels: Vec<_> = (sent["elements"].as_object().unwrap().values())
            .filter_map(|e| e["properties"].get("labelForGraph"))
            .collect();
        assert_eq!(labels, [r"w \(2\)"; 3]);
        // The label is no vertex.
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "(0, 0), (0, 0) | (0, 0)");
    }
}

/// A `numPoints` a value gives is rounded, and one vertex while it is below
/// 0 or no number, as with none written (`cobwebPolyline.vertices`, #5534,
/// #5589); one a reference fixes below 0 is a warning at it.
#[test]
fn a_numpoints_a_value_gives_is_held_to_a_count() {
    let mut doc = load_unpruned(
        r#"<function name="f">x/2</function><number name="k">-2</number>
           <mathInput name="n" prefill="2.6"/>
           <graph><cobwebPolyline name="c" function="$f" numPoints="$n" initialPoint="(4,0)"/>
           <cobwebPolyline name="d" function="$f" numPoints="$k"/></graph>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "c", "numPoints"), 3.0);
    assert_eq!(v(&doc, "d", "numPoints"), 1.0);
    for (typed, count) in [("-1", 1.0), ("0", 0.0), ("x", 1.0), ("", 1.0), ("2.4", 2.0)] {
        type_into(&mut doc, "n", typed);
        assert_eq!(v(&doc, "c", "numPoints"), count, "{typed:?}");
    }
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-bad-attribute-value"
                && d.attribute.as_deref() == Some("numPoints")),
        "{:?}",
        doc.diagnostics()
    );
}
