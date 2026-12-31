//! A list of points read whole gives every one of its points, however they
//! were given: by a shape's own number, an extend, or a list of them
//! (#4315).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::{DiagnosticKind, Document};

/// The text `body` shows after the shapes and lists it reads.
fn shown(body: &str) -> String {
    let doc = load(&format!(
        r#"<graph decorative><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><polygon name="e" extend="$pg"/>
           <polygon name="own" extend="$pg" vertices="(1,1) (2,2)"/>
           <triangle name="tr"/><triangle name="te" extend="$tr"/><rectangle name="re"/>
           <point name="A">(1,1)</point><point name="B">(5,1)</point>
           <polyline name="pn" vertices="$pl"/><polyline name="pr" vertices="$refs (9,9)"/>
           <polyline name="pp" vertices="$both"/><circle name="c" through="$refs"/></graph>
           <list name="pl" type="point">(1,2) (3,4)</list><list name="refs" type="point">$A $B</list>
           <list name="both" type="point">$pl (5,6) $pg.vertices</list><p name="p">{body}</p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.rendered_text(doc.resolve_path("p").unwrap())
        .replace(' ', "")
}

#[test]
fn a_shapes_vertices_in_a_list_are_all_of_them() {
    for (shape, all) in [
        ("e", "(1,2),(3,4),(5,6)"),
        ("own", "(1,1),(2,2)"),
        ("tr", "(0,1),(1,0),(0,0)"),
        ("te", "(0,1),(1,0),(0,0)"),
        ("re", "(0,0),(1,0),(1,1),(0,1)"),
        ("pn", "(1,2),(3,4)"),
        ("pr", "(1,1),(5,1),(9,9)"),
        ("pp", "(1,2),(3,4),(5,6),(1,2),(3,4),(5,6)"),
    ] {
        for list in ["<list>", r#"<list type="point">"#] {
            let body = format!("{list}${shape}.vertices</list>");
            assert_eq!(shown(&body), all, "{body}");
        }
        let n = all.matches('(').count().to_string();
        assert_eq!(
            shown(&format!("<count>${shape}.vertices</count>")),
            n,
            "{shape}"
        );
        assert_eq!(shown(&format!("${shape}.numVertices")), n, "{shape}");
    }
    assert_eq!(shown("$c.radius"), "2");
}

#[test]
fn a_count_of_a_list_of_points_counts_each() {
    assert_eq!(shown("<count>$pl</count>"), "2");
    assert_eq!(shown("<count>$pl (7,8) $both 3</count>"), "10");
    assert_eq!(shown("<count>$pl[1]</count>,<count>$A</count>"), "1,1");
    let list = r#"<list name="m" type="point">$tr.vertices (7,8)</list>"#;
    assert_eq!(
        shown(&format!("{list},$m[4],$m.numItems")),
        "(0,1),(1,0),(0,0),(7,8),(7,8),4"
    );
}

/// A point's `xs` given to an operator is its coordinates, as many as it
/// has, wherever the point is: an entry of a list, a vertex, a point in an
/// iteration, one whose count a value gives (#2989).
#[test]
fn an_operator_over_a_points_xs_reads_each_coordinate() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="(3,4)"><label>m</label></mathInput><number name="n">2</number>
        <list type="point" name="pl">(1,2) (3,4,5)</list><list type="point" name="live">$mi (1,2)</list>
        <graph decorative><polygon name="g" vertices="(1,2) (4,5) (7,8)"/><line name="l" through="(1,2) (3,4)"/><circle name="c" center="(3,1)"/><point name="Q">$mi</point>
        <repeatForSequence name="r" to="2" valueName="v"><point name="a">($v,8,9)</point></repeatForSequence></graph>
        <p name="p"><count>$pl[1].xs</count>|<count>$pl[2].xs</count>|<sum>$pl[2].xs</sum></p>
        <p name="q"><count>$live[1].xs</count>|<sum>$live[1].xs</sum>|<count>$Q.xs</count>|<max>$Q.xs 1</max></p>
        <p name="s"><sum>$g.vertices[2].xs</sum>|<sum>$g.vertices[$n].xs</sum>|<count>$g.vertices[2].xs</count>|<sum>$l.points[1].xs</sum>|<sum>$c.center.xs</sum>|<sum>$g.vertices[2]</sum></p>
        <p name="t"><sum>$r[2].a.xs</sum>|<product>$r[$n].a.xs</product>|<count>$r[1].a.xs $pl[1].xs</count></p>"#,
    )
    .unwrap();
    let text = |doc: &Document, name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        // A position read from the input is an info at load
        // (DIAGNOSTICS-2.9).
        .filter(|d| d.code.starts_with("cells-") && d.code != "cells-position-from-input")
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(text(&doc, "p"), "2|3|12");
    assert_eq!(text(&doc, "q"), "2|7|2|4");
    assert_eq!(text(&doc, "s"), "9|9|2|3|4|(4, 5)");
    assert_eq!(text(&doc, "t"), "19|144|5");
    common::type_into(&mut doc, "mi", "(3,4,5)");
    assert_eq!(text(&doc, "q"), "3|12|3|5");
}

/// The coordinates of a vertex a value may give three are refused as a
/// list, not read as one point.
#[test]
fn the_xs_of_a_vertex_of_a_live_count_are_refused() {
    let doc = load(
        r#"<mathInput name="mi" prefill="(3,4,5)"/><graph><polygon name="g" vertices="$mi (1,2) (0,0)"/></graph><p name="p"><sum>$g.vertices[1].xs</sum></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
}

/// A point's `xs` among the entries of a list or a matrix's row, or what a
/// repeat goes over, is each of its coordinates (#2989).
#[test]
fn a_points_xs_are_the_entries_of_what_reads_them() {
    let doc = load(
        r#"<graph decorative><point name="P">(5,2,9)</point><vector name="V" head="(4,6)" tail="(1,2)"/>
        <polygon name="g" vertices="(1,2) (4,5) (7,8)"/></graph>
        <p name="p"><matrix><row>$P.xs</row></matrix>|<matrix><row>$P.x $P.y</row><row>$V.head.xs</row></matrix>|<matrix><column>$P.xs</column></matrix></p>
        <p name="q"><list name="L">$P.xs</list>|<count>$L</count>|$L[2]</p>
        <p name="r"><repeat for="$P.xs" valueName="v">$v;</repeat>|<repeat for="$g.vertices[2].xs $V.head.xs 7" valueName="v" indexName="i">$i=$v;</repeat></p>"#,
    )
    .unwrap();
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("p"), "[[5, 2, 9]]|[[5, 2], [4, 6]]|[[5], [2], [9]]");
    assert_eq!(text("q"), "5, 2, 9|3|2");
    assert_eq!(text("r"), "5;, 2;, 9;|1=4;, 2=5;, 3=4;, 4=6;, 5=7;");
}

/// A list of a point's `xs` holds as many entries as the point has
/// coordinates, where a value, an iteration or a vertex gives them.
#[test]
fn a_list_of_live_xs_counts_and_indexes_its_coordinates() {
    let doc = load(
        r#"<setup><mathInput name="mi" prefill="(3,4)"/><point name="Q" coords="$mi"/><repeatForSequence name="r" to="2" valueName="v"><point name="a">($v,8,9)</point></repeatForSequence><polygon name="g" vertices="(1,2) (4,5) (6,7)"/></setup>
           <list name="M">$Q.xs 7</list><list name="A">$r[2].a.xs</list><list name="G">$g.vertices[2].xs</list>
           <p name="p">$M;<count>$M</count>;$M[3]|$A;<count>$A</count>;$A[2];<sum>$A</sum>|$G;<count>$G</count>;$G[2]</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "3, 4, 7;3;7|2, 8, 9;3;8;19|4, 5;2;5"
    );
}

/// Several lists of live lengths in one are the entries of each in turn,
/// whatever their type, as their lengths change (ADR 0129, amended).
#[test]
fn several_live_lists_in_one_are_the_entries_of_each() {
    let mut doc = load(
        r#"<setup><mathInput name="n" prefill="2"/><textInput name="t" prefill="a b"/>
           <list name="L" maxNumber="$n">3 4 5</list><list name="B" type="boolean" maxNumber="$n">true false true</list>
           <list name="M">$L 9 $L</list><list name="N" type="text">$t.words $t.words</list><list name="O" type="boolean">$B $B</list>
           <mathInput name="mi" prefill="(3,4)"/><point name="Q" coords="$mi"/><list name="X">$Q.xs $Q.xs</list></setup>
           <p name="p">$M;<count>$M</count>;$M[4];<sum>$M</sum>|$N;<count>$N</count>;$N[3]|$O;<count>$O</count>|$X;<count>$X</count>;$X[3]</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p),
        "3, 4, 9, 3, 4;5;3;23|a, b, a, b;4;a|true, false, true, false;4|3, 4, 3, 4;4;3"
    );
    common::type_into(&mut doc, "n", "3");
    assert_eq!(
        doc.rendered_text(p),
        "3, 4, 5, 9, 3, 4, 5;7;9;33|a, b, a, b;4;a|true, false, true, true, false, true;6|3, 4, 3, 4;4;3"
    );
}
