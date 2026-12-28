//! A list of points shows each by what is written on it, then on the list,
//! then by what gives it, and skips a hidden one, wherever its points come
//! from: written, a repeat, a collect, a sort (LISTS-1.5, #4658).

mod common;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::{text, type_into};

fn shows(before: &str, body: &str, want: &str) {
    let src = format!(r#"{before}<p name="p">{body}</p>"#);
    for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
        assert_eq!(text(&doc, "p"), want, "{src}");
    }
}

const REPEAT: &str = r#"<setup><repeat name="r" for="1.23456 2 3" valueName="v"><point displayDigits="4" hide="$v=2">($v,3.98765)</point></repeat></setup>"#;
const COLLECT: &str = r#"<setup><group name="g"><point hide>(1.23456,2)</point><point displayDigits="4">(2.34567,2)</point></group></setup><collect hide="false" name="c" from="$g" componentType="point"/>"#;

#[test]
fn points_and_vectors_show_by_the_lists_settings() {
    for ty in ["point", "vector"] {
        for (setting, want) in [
            ("", "(1.23, 0.001)"),
            (r#"displayDigits="2""#, "(1.2, 0.001)"),
            (r#"displayDecimals="1""#, "(1.2, 0)"),
            (r#"displayDecimals="3" padZeros"#, "(1.235, 0.001)"),
            (r#"displaySmallAsZero="0.01""#, "(1.23, 0)"),
        ] {
            shows(
                "",
                &format!(r#"<list type="{ty}" {setting}>(1.23456,0.001)</list>"#),
                want,
            );
        }
    }
    shows(
        "",
        r#"<list type="point">(a,2) (,3)</list>"#,
        "(a, 2), (＿, 3)",
    );
}

#[test]
fn points_named_show_by_their_own_settings_and_hide() {
    let r = "(1.235, 3.988), (3, 3.988)";
    shows(REPEAT, r#"<list type="point">$r</list>"#, r);
    shows(
        REPEAT,
        r#"<list type="point" displayDigits="2">$r</list>"#,
        "(1.2, 4), (3, 4)",
    );
    shows(
        REPEAT,
        r#"<list type="point">(1,2) $r</list>"#,
        &format!("(1, 2), {r}"),
    );
    shows(
        REPEAT,
        r#"<list type="point">$r (1,2)</list>"#,
        &format!("{r}, (1, 2)"),
    );
    let c = "(2.346, 2)";
    shows(COLLECT, r#"<list type="point">$c</list>"#, c);
    shows(
        COLLECT,
        r#"<list type="point" displayDigits="2">$c</list>"#,
        "(2.3, 2)",
    );
    // What follows a collect's points keeps its own place.
    shows(
        COLLECT,
        r#"<list type="point">$c <point displayDigits="1">(3.456,1)</point> (4.5678,1)</list>"#,
        "(2.346, 2), (3, 1), (4.57, 1)",
    );
}

#[test]
fn a_sort_of_points_shows_by_its_operands_settings() {
    let points = r#"<setup><point name="P" displayDigits="2">(1.23456,2)</point><point name="Q" displayDigits="4">(0.123456,2)</point></setup>"#;
    shows(points, "<sort>$P $Q</sort>", "(0.1235, 2), (1.2, 2)");
    shows(points, "<shuffle>$P</shuffle>", "(1.2, 2)");
    shows(
        points,
        r#"<sort displayDigits="1">$P $Q</sort>"#,
        "(0.1, 2), (1, 2)",
    );
    shows(
        points,
        r#"<sort><point displayDigits="4">(1.23456,2)</point></sort>"#,
        "(1.235, 2)",
    );
}

/// Both follow what they are given by, a hidden one coming back in place.
#[test]
fn they_follow_a_change() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><mathInput name="d" prefill="2"/>
        <setup><repeatForSequence name="r" from="1" to="3" valueName="v"><point hide="$v=$n">($v/3,1)</point></repeatForSequence></setup>
        <p name="p"><list type="point" displayDigits="$d">$r</list>|<list type="point" displayDigits="$d">$r (5,6)</list></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(0.33, 1), (1, 1)|(0.33, 1), (1, 1), (5, 6)"
    );
    type_into(&mut doc, "n", "1");
    assert_eq!(
        text(&doc, "p"),
        "(0.67, 1), (1, 1)|(0.67, 1), (1, 1), (5, 6)"
    );
    type_into(&mut doc, "d", "3");
    assert_eq!(
        text(&doc, "p"),
        "(0.667, 1), (1, 1)|(0.667, 1), (1, 1), (5, 6)"
    );
}

/// A point written after a shape's vertices shows by its own settings.
#[test]
fn a_point_after_a_shapes_vertices_keeps_its_place() {
    shows(
        r#"<graph><polygon name="pg" vertices="(1,2) (3,4) (5,7)"/></graph>"#,
        r#"<list type="point">$pg.vertices <point displayDigits="4">(1.23456,1)</point> <point hide>(8,8)</point></list>"#,
        "(1, 2), (3, 4), (5, 7), (1.235, 1)",
    );
}
