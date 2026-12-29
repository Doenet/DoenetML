//! A list `referencesAreResponses` names is one response holding it
//! (ANSWERS-1.2, #5323), as one a `<considerAsResponses>` holds is.

mod common;

use cells_core::testing::test_utils::load;

fn submitted(doenet: &str) -> (String, String) {
    let mut doc = load(doenet).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let before = common::text(&doc, "p");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    (before, common::text(&doc, "p"))
}

#[test]
fn a_list_of_points_is_one_response() {
    assert_eq!(
        submitted(
            r#"<list name="pl" type="point">(1,2) (3,4)</list><answer name="a"><award referencesAreResponses="$pl"><when>$pl = (1,2), (3,4)</when></award></answer><p name="p">$a.numResponses|$a.submittedResponses|$a.creditAchieved</p>"#
        ),
        ("1|＿|0".into(), "1|(1, 2), (3, 4)|1".into())
    );
}

#[test]
fn a_list_of_points_and_one_of_vectors_are_two() {
    assert_eq!(
        submitted(
            r#"<list name="pl" type="point">(1,2) (3,4)</list><list name="vl" type="vector">(5,6)</list><answer name="a"><award referencesAreResponses="$pl $vl"><when>$pl = (1,2), (3,4) and $vl = (5,6)</when></award></answer><p name="p">$a.numResponses|$a.submittedResponses|$a.creditAchieved</p>"#
        )
        .1,
        "2|(1, 2), (3, 4), (5, 6)|1"
    );
}

#[test]
fn a_list_of_texts_is_one_response() {
    assert_eq!(
        submitted(
            r#"<list name="tl" type="text">a b</list><answer name="a"><award referencesAreResponses="$tl"><when>$tl = a b</when></award></answer><p name="p">$a.numResponses|$a.submittedResponses</p>"#
        )
        .1,
        "1|a, b"
    );
}
