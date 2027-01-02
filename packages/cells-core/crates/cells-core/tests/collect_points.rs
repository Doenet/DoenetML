//! A collect of points read as points (LISTS-1.2, LISTS-2.2, #3847,
//! CORE-REQUESTS row 206): each point it gathers, whatever decides how
//! many.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{set, type_into};

fn clean(src: &str) -> Document {
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        // The info at a parameter a reader enters (DIAGNOSTICS-2.9).
        .filter(|d| !d.code.starts_with("doenet-a") && d.code != "cells-parameter-may-empty")
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    doc
}

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

const POINTS: &str = r#"<graph name="g" decorative><point name="A">(1,2)</point><group><point>(3,4)</point></group><point>(5,0)</point></graph><collect name="c" from="$g" componentType="point"/>"#;

#[test]
fn a_polygons_vertices_are_the_points_a_collect_gathers() {
    let mut doc = clean(&format!(
        r#"{POINTS}<graph decorative><polygon name="p" vertices="$c"/></graph><p name="q">$p.numVertices $p.vertices[2] $p.vertices[3]</p>"#
    ));
    assert_eq!(shown(&doc), "3 (3, 4) (5, 0)");
    set(&mut doc, "A", "x", 7.0);
    assert_eq!(doc.value("p", "x1"), Some(7.0));
}

#[test]
fn the_points_go_among_others_and_a_maximum_cuts_them() {
    let doc = clean(&format!(
        r#"{POINTS}<collect name="two" from="$g" componentType="point" maxNumber="2"/><graph decorative><polyline name="p" vertices="(0,0) $two (9,9)"/></graph><p name="q">$p.numVertices $p.vertices[3] $p.vertices[4]</p>"#
    ));
    assert_eq!(shown(&doc), "4 (3, 4) (9, 9)");
}

#[test]
fn a_reference_shown_in_the_source_is_gathered_as_a_point() {
    let doc = clean(
        r#"<graph decorative><point name="A">(1,2)</point></graph><graph name="g" decorative><point>(3,4)</point>$A</graph><collect name="c" from="$g" componentType="point"/><graph decorative><polyline name="p" vertices="$c"/></graph><p name="q">$p.numVertices $p.vertices[2]</p>"#,
    );
    assert_eq!(shown(&doc), "2 (1, 2)");
}

#[test]
fn a_list_of_points_reads_a_collect_as_its_entries() {
    let doc = clean(&format!(
        r#"{POINTS}<p name="q"><list type="point" name="l">$c</list> $l[2]</p>"#
    ));
    assert_eq!(shown(&doc), "(1, 2), (3, 4), (5, 0) (3, 4)");
}

#[test]
fn a_fit_reads_the_points_a_collect_gathers() {
    let doc = clean(
        r#"<graph name="g" decorative><point>(1,2)</point><point>(3,6)</point><bestFitLine name="b" data="$c"/></graph><collect name="c" componentType="point" from="$g"/><p name="q">$b.slope</p>"#,
    );
    assert_eq!(shown(&doc), "2");
}

/// Points a repeat makes, as many as an input says.
const COUNTED: &str = r#"<mathInput name="n" prefill="3"/><graph name="g" decorative><repeatForSequence from="1" to="$n" valueName="v"><point>($v, 2$v)</point></repeatForSequence>SHAPE</graph><collect name="c" from="$g" componentType="point"/>"#;

#[test]
fn a_shape_follows_a_collect_whose_count_changes() {
    for tag in ["polygon", "polyline"] {
        let mut doc = clean(&format!(
            r#"{}<p name="q">$p.numVertices|<count>$c</count></p>"#,
            COUNTED.replace("SHAPE", &format!(r#"<{tag} name="p" vertices="$c"/>"#))
        ));
        // Its vertices, in the graph the collect gathers from, are not
        // gathered.
        assert_eq!(shown(&doc), "3|3");
        for (n, text) in [("4", "4|4"), ("0", "0|0"), ("2", "2|2")] {
            type_into(&mut doc, "n", n);
            assert_eq!(shown(&doc), text);
        }
    }
}

#[test]
fn a_fit_follows_a_collect_whose_count_changes() {
    let mut doc = load(&format!(
        r#"{}<p name="q">$b.slope</p>"#,
        COUNTED.replace("SHAPE", r#"<bestFitLine name="b" data="$c"/>"#)
    ))
    .unwrap();
    // What is typed can leave it no points: an info at `data`
    // (bestFitLine.no-data, DIAGNOSTICS-2.9).
    let codes: Vec<_> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    let infos = ["cells-parameter-may-empty", "cells-items-may-be-none"];
    assert_eq!(codes, infos, "{:?}", doc.diagnostics());
    assert_eq!(shown(&doc), "2");
    type_into(&mut doc, "n", "0");
    assert_eq!(shown(&doc), "\u{ff3f}");
    // Past what one instruction reads, and past what one list does.
    for n in ["33", "130", "300"] {
        type_into(&mut doc, "n", n);
        assert_eq!(shown(&doc), "2", "{n} points");
    }
}

#[test]
fn a_fit_reads_other_points_beside_a_collect_whose_count_changes() {
    let mut doc = clean(&format!(
        r#"{}<p name="q">$b.slope</p>"#,
        COUNTED.replace("SHAPE", r#"<bestFitLine name="b" data="(0,1) $c (4,1)"/>"#)
    ));
    type_into(&mut doc, "n", "0");
    assert_eq!(shown(&doc), "0");
    // (0,1), (1,2), (2,4), (3,6), (4,1).
    type_into(&mut doc, "n", "3");
    assert_eq!(shown(&doc), "0.4");
}

#[test]
fn a_changing_count_among_other_points_is_refused() {
    let doc = load(&format!(
        r#"{}<p name="q">a</p>"#,
        COUNTED.replace("SHAPE", r#"<polygon name="p" vertices="(0,0) $c"/>"#)
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" && d.message.contains("collect read as points")),
        "{:?}",
        doc.diagnostics()
    );
}
