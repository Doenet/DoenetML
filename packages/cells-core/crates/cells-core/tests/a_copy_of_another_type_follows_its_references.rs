//! What a copy's content references stays live in it (COPIES-1.6), whatever
//! the tag of the copy (COPIES-2.2): one of another type than its source
//! kept the first value (#4957).

use cells_core::testing::test_utils::load;
mod common;
use common::{move_point, text, type_into};

fn follows(source: &str, copy: &str, typed: &str, before: &str, after: &str) {
    let mut doc = load(&format!(
        r#"<mathInput name="mi" prefill="1"/><setup>{source}</setup><p name="p">{copy}</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), before, "{source} {copy}");
    type_into(&mut doc, "mi", typed);
    assert_eq!(text(&doc, "p"), after, "{source} {copy}");
}

#[test]
fn one_follows_what_its_source_references() {
    let n = r#"<number name="s">$mi+1</number>"#;
    follows(n, r#"<math copy="$s"/>"#, "5", "2", "6");
    follows(n, r#"<integer copy="$s"/>"#, "5", "2", "6");
    let m = r#"<math name="s">($mi,2)</math>"#;
    for tag in ["point", "vector"] {
        follows(
            m,
            &format!(r#"<{tag} copy="$s"/>"#),
            "5",
            "(1, 2)",
            "(5, 2)",
        );
    }
    for source in [
        r#"<point name="s">($mi,2)</point>"#,
        r#"<point name="s" x="$mi" y="2"/>"#,
    ] {
        for tag in ["math", "vector"] {
            follows(
                source,
                &format!(r#"<{tag} copy="$s"/>"#),
                "5",
                "(1, 2)",
                "(5, 2)",
            );
        }
    }
    let v = r#"<vector name="s">($mi,2)</vector>"#;
    follows(v, r#"<point copy="$s"/>"#, "5", "(1, 2)", "(5, 2)");
}

#[test]
fn one_of_a_whole_tuple_follows_it() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="(1,2)"/><math name="m">$mi</math><p name="p"><point copy="$m"/> <vector copy="$m"/></p>"#,
    )
    .unwrap();
    for (typed, want) in [("(5,6)", "(5, 6) (5, 6)"), ("(7,8)", "(7, 8) (7, 8)")] {
        type_into(&mut doc, "mi", typed);
        assert_eq!(text(&doc, "p"), want);
    }
}

#[test]
fn a_coordinate_with_no_reference_is_the_copys_own() {
    let mut doc = load(
        r#"<number name="a">1</number><vector name="v">($a,2)</vector><graph><point name="P" copy="$v"/></graph><p name="p">$a $v.y $P</p>"#,
    )
    .unwrap();
    move_point(&mut doc, "P", 3.0, 4.0);
    assert_eq!(text(&doc, "p"), "3 2 (3, 4)");
}

#[test]
fn one_of_literal_content_or_with_state_keeps_its_value() {
    let keeps = |source: &str, copy: &str| follows(source, copy, "5", "2", "2");
    keeps(
        r#"<number name="s">$mi+1</number>"#,
        r#"<math copyWithState="$s"/>"#,
    );
    keeps(
        r#"<number name="s">$mi+1</number>"#,
        r#"<math copy="$s.value"/>"#,
    );
}
