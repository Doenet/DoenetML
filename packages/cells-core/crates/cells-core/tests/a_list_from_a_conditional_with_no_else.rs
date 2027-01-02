//! A list made from a conditional that may show nothing is the list that
//! holds it (REFERENCES-2.2): its items are what is shown, and none while
//! nothing is (VALUES-1.2, CHOICES-1.8, #4457).

mod common;

use cells_core::testing::test_utils::load;

/// What `<p name="p">` shows with `i` typed 1, then 0.
fn shows(holds: &str, list: &str, shown: &str, none: &str) {
    let mut doc = load(&format!(
        r#"<mathInput name="i" prefill="0"/><setup><conditionalContent name="cc">
        <case condition="$i=1">{holds}</case></conditionalContent></setup>
        <p name="p">[{list}] $l.numItems</p>"#,
    ))
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), none, "{list}, at load");
    for (typed, want) in [("1", shown), ("0", none)] {
        common::type_into(&mut doc, "i", typed);
        assert_eq!(doc.rendered_text(p), want, "{list}, {typed} typed");
    }
}

#[test]
fn a_list_of_a_value_shown_at_times() {
    let math = "<math>x</math>";
    shows(math, r#"<list name="l" extend="$cc"/>"#, "[x] 1", "[] 0");
    shows(
        math,
        r#"<list name="l" type="math" extend="$cc"/>"#,
        "[x] 1",
        "[] 0",
    );
    shows(
        math,
        r#"<list name="l" extend="$cc">z</list>"#,
        "[x, z] 2",
        "[z] 1",
    );
}

#[test]
fn a_list_of_a_point_shown_at_times() {
    let point = "<point>(1,2)</point>";
    shows(
        point,
        r#"<list name="l" extend="$cc"/>"#,
        "[(1, 2)] 1",
        "[] 0",
    );
    shows(point, r#"<list name="l">$cc</list>"#, "[(1, 2)] 1", "[] 0");
    shows(
        point,
        r#"<list name="l" type="point">(0,0) $cc (5,6)</list>"#,
        "[(0, 0), (1, 2), (5, 6)] 3",
        "[(0, 0), (5, 6)] 2",
    );
}

/// What is written in the list follows what it is made from (REFERENCES-1.9).
#[test]
fn a_list_of_one_value_and_more() {
    let doc = load(
        r#"<setup><math name="a">x</math><point name="P">(1,2)</point></setup>
        <p name="p"><list extend="$a">z</list> | <list extend="$P">(3,4)</list></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "x, z | (1, 2), (3, 4)");
}

/// An index after an iteration's is the list's that its case shows, whose
/// cases hold lists of points of unlike lengths (LISTS-2.4, #4584).
#[test]
fn an_index_into_the_list_an_iterations_case_shows() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="0"/><setup><repeat name="a" for="1 2" valueName="v"><conditionalContent name="o">
        <case condition="$i=1"><list type="point">(5,6)</list></case><else><list type="point">(1,2) (3,4)</list></else></conditionalContent></repeat></setup>
        <p name="p">$a[1][2].x $a[2][1] $a[1].numItems $a[1].o[2] <math>$a[1].o[1].y</math></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3 (1, 2) 2 (3, 4) 2");
    common::type_into(&mut doc, "i", "1");
    assert_eq!(doc.rendered_text(p), "＿ (5, 6) 1 ＿ 6");
}
