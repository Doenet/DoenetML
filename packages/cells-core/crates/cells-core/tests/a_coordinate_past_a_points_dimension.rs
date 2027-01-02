//! A coordinate a point can't have, by its name as by its index, is an
//! error at the reference and a blank (DIAGNOSTICS-2.7, #2674).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// The references the errors of `source` name, in order, each error the one
/// for a place past the end.
fn errors(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let mut out: Vec<String> = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| {
            assert_eq!(d.code, "cells-no-entry", "{}", d.message);
            let named = d.message.split('\'').nth(1).unwrap_or("");
            named.to_string()
        })
        .collect();
    out.sort();
    out
}

#[test]
fn of_a_point_written_in_the_plane() {
    assert_eq!(
        errors(r#"<point name="P">(1,2)</point><p>$P.y $P.z $P.x3 $P.xs[3]</p>"#),
        ["$P.x3", "$P.xs[3]", "$P.z"]
    );
    // Through an extend, and beside a reference to a number.
    assert_eq!(
        errors(
            r#"<number name="a">1</number><point name="P">($a,2)</point><point name="Q" extend="$P"/><p>$P.z $Q.y $Q.z</p>"#
        ),
        ["$P.z", "$Q.z"]
    );
    // One of a line's points.
    assert_eq!(
        errors(r#"<line name="l" through="(1,2) (3,4)"/><p>$l.points[1].y $l.points[1].z</p>"#),
        ["$l.points[1].z"]
    );
}

/// Its old name's warning gives way to the error.
#[test]
fn an_old_name_is_one_error() {
    let doc = load(r#"<point name="P">(1,2)</point><p>$P.x3</p>"#).unwrap();
    let codes: Vec<_> = (doc.diagnostics().iter()).map(|d| d.code).collect();
    assert_eq!(codes, ["cells-no-entry"]);
}

#[test]
fn of_an_iterations_point() {
    let doc = |point: &str, read: &str| {
        format!(
            r#"<repeatForSequence name="r" length="3" indexName="i"><point name="P">{point}</point></repeatForSequence><p>$r[2].P.{read}</p><p><repeat for="$r" valueName="ev">$ev.{read}</repeat></p>"#
        )
    };
    assert_eq!(errors(&doc("($i)", "y")), ["$ev.y", "$r[2].P.y"]);
    assert_eq!(errors(&doc("($i, 2)", "z")), ["$ev.z", "$r[2].P.z"]);
    assert!(errors(&doc("($i, 2)", "y")).is_empty());
    assert!(errors(&doc("($i, 2, 3)", "z")).is_empty());
}

/// None where a value decides how many there are, or a third is written.
#[test]
fn none_where_it_may_have_one() {
    for source in [
        r#"<mathInput name="mi" prefill="(1,2)"/><point name="P" coords="$mi"/><p>$P.z</p>"#,
        r#"<point name="P" z="5"/><p>$P.z</p>"#,
        r#"<point name="P">(1,2)</point><point name="Q" extend="$P" z="3"/><p>$Q.z</p>"#,
    ] {
        assert!(errors(source).is_empty(), "{source}");
    }
}

/// By the names a math has for its entries, as by an index into it; and in a
/// sort of numbers, whichever is first.
#[test]
fn of_a_maths_parts() {
    let math = r#"<math name="w">(3,4)</math><math name="u" format="latex">\begin{bmatrix}1&2\\3&4\end{bmatrix}</math><math name="n">5</math>"#;
    assert_eq!(
        errors(&format!(
            "{math}<p>$w.list[2] $w.list[3] $u.matrix[2][2] $u.matrix[3] $u.matrix[1][3] $n.list[1]</p>"
        )),
        ["$u.matrix[1][3]", "$u.matrix[3]", "$w.list[3]"]
    );
    // A tuple's matrix is one column.
    assert_eq!(
        errors(
            r#"<math name="w">(3,4)</math><math name="t">((1,2),(3,4))</math><p>$w.matrix[2][1] $w.rows[1][1] $w.matrix[3][1] $w.matrix[1][2] $t.matrix[1][1][2]</p>"#
        ),
        ["$w.matrix[1][2]", "$w.matrix[3]"]
    );
    assert_eq!(
        errors(r#"<sort name="i">3 1</sort><p>$i[1] $i[1][1]</p>"#),
        ["$i[1][1]"]
    );
}

/// A response or a vertex past the end of a list is an error too, though it
/// is recorded as missing.
#[test]
fn of_a_list_read_as_a_response() {
    for (list, read) in [
        (r#"type="text">a"#, "<award><when>$l[3] = c</when></award>"),
        (
            r#"type="text">a"#,
            "<award><when>true</when></award><considerAsResponses>$l[3]</considerAsResponses>",
        ),
        (
            r#"type="point">(1,2)"#,
            r#"<award><when>true</when></award><considerAsResponses><polygon vertices="(0,0) $l[3] (1,1)"/></considerAsResponses>"#,
        ),
    ] {
        let doc = format!(r#"<list name="l" {list}</list><answer>{read}</answer>"#);
        assert_eq!(errors(&doc), ["$l[3]"], "{doc}");
    }
}

/// Of a point written as a component in a list of points.
#[test]
fn of_a_point_in_a_list() {
    let of = |refs: &str| {
        errors(&format!(
            r#"<mathInput name="m"/><point name="A">(1,2)</point><list type="point" name="pl"><point>(1,2)</point><point>(3,4,5)</point><point>$m</point><point>(1,2)</point></list><p>{refs}</p>"#
        ))
    };
    assert_eq!(
        of("$pl[1].y $pl[1].z $pl[2].z $pl[3].z $pl[4].z"),
        ["$pl[1].z", "$pl[4].z"]
    );
    // Beside references to points and tuples, which are entries too.
    assert_eq!(
        errors(
            r#"<point name="A">(1,2)</point><list type="point" name="l">$A (3,4) <point>(5,6,7)</point></list><p>$l[1].z $l[2].z $l[3].z</p>"#
        ),
        ["$l[1].z", "$l[2].z"]
    );
}

/// A tally of what is always empty finds no category; one of what a button
/// fills may (#3075).
#[test]
fn of_a_category_of_an_empty_tally() {
    let list = r#"<list name="l"/><tally name="t">$l</tally><p>$t.categories[1]</p>"#;
    assert_eq!(errors(list), ["$t.categories[1]"]);
    let filled = format!(r#"{list}<updateValue target="$l" newValue="3"/>"#);
    assert!(errors(&filled).is_empty());
    assert!(
        errors(r#"<list name="l"/><tally name="t">$l 3</tally><p>$t.categories[1]</p>"#).is_empty()
    );
}
