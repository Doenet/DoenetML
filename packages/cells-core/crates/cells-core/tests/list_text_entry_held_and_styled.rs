//! An entry of a list of points or vectors written as text has the
//! list's fixed, fixLocation and styleNumber, beside an entry written as
//! an element too, and an extend of it has them (LISTS-2.2,
//! INHERITANCE-1.1, #5308).

use cells_core::testing::test_utils::load;

fn shows(src: &str, names: &[(&str, &str)]) -> Vec<Option<f64>> {
    let doc = load(src).unwrap();
    names.iter().map(|(n, p)| doc.value(n, p)).collect()
}

#[test]
fn a_text_entry_is_held_as_the_list_is() {
    let src = r#"<list name="fl" type="point" fixed><point draggable="false">(1,2)</point> (3,4)</list>
    <list name="al" type="point" fixed>(1,2) (3,4)</list>
    <list name="ll" type="point" fixLocation>(1,2)</list>
    <list name="gl" type="point"><point fixed>(1,2)</point> (3,4)</list>
    <list name="fv" type="vector" fixed>(1,2)</list>
    <graph><point name="F2" extend="$fl[2]"/><point name="G2" extend="$gl[2]"/></graph>
    <boolean name="a">$fl[2].fixed</boolean><boolean name="b">$F2.fixed</boolean>
    <boolean name="c">$al[1].fixed</boolean><boolean name="d">$ll[1].fixLocation</boolean>
    <boolean name="e">$G2.fixed</boolean><boolean name="f">$fv[1].fixed</boolean>"#;
    let got = shows(
        src,
        &[
            ("a", "value"),
            ("b", "value"),
            ("c", "value"),
            ("d", "value"),
            ("e", "value"),
            ("f", "value"),
        ],
    );
    let want = [1.0, 1.0, 1.0, 1.0, 0.0, 1.0].map(Some);
    assert_eq!(got, want);
}

#[test]
fn a_text_entry_has_the_lists_style() {
    let src = r#"<graph><list name="sl" type="vector" styleNumber="2">(1,2) <vector styleNumber="3" head="(3,4)"/></list>
    <list name="pl" type="point" styleNumber="4"><point>(1,2)</point> (3,4)</list></graph>
    <number name="a">$sl[1].styleNumber</number><number name="b">$sl[2].styleNumber</number>
    <number name="c">$pl[2].styleNumber</number>"#;
    let got = shows(src, &[("a", "value"), ("b", "value"), ("c", "value")]);
    assert_eq!(got, [2.0, 3.0, 4.0].map(Some));
}
