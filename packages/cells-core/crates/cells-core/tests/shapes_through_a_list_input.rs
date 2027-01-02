//! A list input, or a list holding one, as the points of a line, a segment,
//! a triangle, a circle and a curve: a point for each entry, following what
//! is typed (LISTS-2.2, #5779). A list of one gave the default shape.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

fn doc(shape: &str, shown: &str) -> Document {
    load(&format!(
        r#"<mathInput name="i" list prefill="(1,2),(3,4)"/><setup><list name="k" type="math">$i</list></setup>
        <graph>{shape}</graph><p name="p">{shown}</p>"#
    ))
    .unwrap()
}

fn infos(doc: &Document) -> Vec<&str> {
    (doc.diagnostics().iter().map(|d| d.code))
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_line_and_a_segment_go_through_the_entries() {
    for of in ["$k", "$i"] {
        for (shape, points) in [("line", "through"), ("lineSegment", "endpoints")] {
            let mut doc = doc(
                &format!(r#"<{shape} name="l" {points}="{of}"/>"#),
                "$l.endpoints[1] $l.endpoints[2]",
            );
            assert_eq!(infos(&doc), ["cells-position-from-input"]);
            assert_eq!(text(&doc, "p"), "(1, 2) (3, 4)");
            type_into(&mut doc, "i", "(0,1),(2,5)");
            assert_eq!(text(&doc, "p"), "(0, 1) (2, 5)");
        }
    }
}

/// A circle goes through as many as there are, up to three.
#[test]
fn a_circle_goes_through_as_many_as_are_typed() {
    for of in ["$k", "$i"] {
        let mut doc = doc(
            &format!(r#"<circle name="c" through="{of}"/>"#),
            "$c.center $c.numThroughPoints",
        );
        assert_eq!(text(&doc, "p"), "(2, 3) 2");
        type_into(&mut doc, "i", "(0,1),(0,7)");
        assert_eq!(text(&doc, "p"), "(0, 4) 2");
        type_into(&mut doc, "i", "(1,0),(0,1),(-1,0)");
        assert_eq!(text(&doc, "p"), "(0, 0) 3");
    }
}

#[test]
fn a_curve_goes_through_the_entries() {
    for of in ["$k", "(0,0) $i"] {
        let doc = doc(&format!(r#"<curve name="c" through="{of}"/>"#), "");
        assert_eq!(infos(&doc), ["cells-position-from-input"], "{of}");
    }
}

/// An entry has an info where it is named, of how many are typed, and the
/// shape's attribute its own, of what is typed there.
#[test]
fn an_entry_named_has_both_infos() {
    for of in ["$k[2]", "$i[2]"] {
        for shape in ["ray", "line"] {
            let doc = doc(&format!(r#"<{shape} through="{of}"/>"#), "");
            assert_eq!(
                infos(&doc),
                ["doenet-i0054", "cells-position-from-input"],
                "{shape} {of}"
            );
        }
    }
    // Of a list of points, only the index is typed.
    let doc = load(
        r#"<mathInput name="n" prefill="1"/><setup><list name="l" type="point">(1,2) (3,4)</list></setup>
        <graph><ray through="$l[$n]"/></graph>"#,
    )
    .unwrap();
    assert_eq!(infos(&doc), ["doenet-i0054"]);
}

/// Beside other points, and where a list of points holds them, each entry
/// is a point all the same, in the order written (LISTS-2.1, #5262).
#[test]
fn points_beside_them_are_in_order() {
    for (shape, name, points) in [
        ("curve", "through", "throughPoints"),
        ("polygon", "vertices", "vertices"),
        ("polyline", "vertices", "vertices"),
    ] {
        for of in ["$i, (5,5)", "$k (5,5)", "$l"] {
            let mut doc = load(&format!(
                r#"<mathInput name="i" list prefill="(1,2),(3,4)"/>
                <setup><list name="k" type="math">$i</list><list name="l" type="point">$i (5,5)</list></setup>
                <graph><{shape} name="s" {name}="{of}"/></graph><p name="p">$s.{points}</p>"#
            ))
            .unwrap();
            if of != "$l" {
                assert_eq!(infos(&doc), ["cells-position-from-input"], "{shape} {of}");
            }
            assert_eq!(text(&doc, "p"), "(1, 2), (3, 4), (5, 5)", "{shape} {of}");
            type_into(&mut doc, "i", "(0,1)");
            assert_eq!(text(&doc, "p"), "(0, 1), (5, 5)", "{shape} {of}");
        }
    }
}

/// So are a function's extrema, a repeat's points and a collect's.
#[test]
fn points_a_value_counts_beside_others() {
    let src = |of: &str| {
        format!(
            r#"<number name="n">2</number><function name="f">x^3-3x</function>
            <repeatForSequence name="r" length="$n" valueName="v"><point>($v,2)</point></repeatForSequence>
            <graph name="g"><point name="A">(1,1)</point><point>(2,3)</point></graph><collect name="c" componentType="point" from="$g"/>
            <graph><curve name="s" through="{of}"/><polygon name="t" vertices="{of}"/></graph>
            <p name="p">$s.throughPoints</p><p name="q">$t.vertices</p>"#
        )
    };
    for (of, points) in [
        ("$f.extrema (0,3)", "(-1, 2), (1, -2), (0, 3)"),
        ("$f.maxima $f.minima", "(-1, 2), (1, -2)"),
        ("$r (7,7) $r", "(1, 2), (2, 2), (7, 7), (1, 2), (2, 2)"),
        ("$c", "(1, 1), (2, 3)"),
    ] {
        let doc = load(&src(of)).unwrap();
        assert_eq!(text(&doc, "p"), points, "curve {of}");
        assert_eq!(text(&doc, "q"), points, "polygon {of}");
    }
}

/// Where a shape reads a fixed number of points, they are refused, not left
/// out.
#[test]
fn they_are_never_left_out_silently() {
    for shape in [
        r#"<line through="$k (5,5)"/>"#,
        r#"<rectangle vertices="$k"/>"#,
        r#"<angle through="$k"/>"#,
    ] {
        assert_eq!(infos(&doc(shape, "")), ["cells-unsupported"], "{shape}");
    }
}
