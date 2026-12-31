//! A `<sequence>` in a list of points is its items, each a point of one
//! coordinate: written there, by reference or in a copy (LISTS-2.8, #5126).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn each_item_of_a_sequence_is_a_point_of_one_coordinate() {
    const SETUP: &str = r#"<setup><sequence name="s" from="4" length="2"/><list name="pl" type="point">(1,2)</list></setup>"#;
    for (list, shown) in [
        (
            r#"<list name="l" type="point">(1,2) <sequence from="4" length="2"/></list> $l.numItems $l[2].numDimensions $l[3].x"#,
            "(1, 2), 4, 5 3 1 5",
        ),
        (
            r#"<list name="l" type="point">$s (1,2)</list> $l.numItems $l[1].x"#,
            "4, 5, (1, 2) 3 4",
        ),
        (
            r#"<list type="point" copy="$pl"><sequence from="3" length="1"/></list>"#,
            "(1, 2), 3",
        ),
        (
            r#"<list type="point" maxNumber="2">(1,2) $s</list>"#,
            "(1, 2), 4",
        ),
    ] {
        let doc = load(&format!(r#"{SETUP}<p name="p">{list}</p>"#)).unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(common::text(&doc, "p"), shown, "{list}");
    }
}

/// One as long as a value makes it is as many points as it has.
#[test]
fn a_sequence_of_a_live_length_is_as_many_points() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="2"/><p name="p"><list name="l" type="point"><sequence from="4" length="$k"/> <point>(1,2)</point> (7,8,9)</list> $l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "4, 5, (1, 2), (7, 8, 9) 4");
    common::type_into(&mut doc, "k", "3");
    assert_eq!(common::text(&doc, "p"), "4, 5, 6, (1, 2), (7, 8, 9) 5");
    common::type_into(&mut doc, "k", "0");
    assert_eq!(common::text(&doc, "p"), "(1, 2), (7, 8, 9) 2");
}
