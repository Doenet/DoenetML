//! A property of a repeat's item that is a math value, read through a math
//! made of it (LISTS-2.3, REPEATS-2.1, #2987, #2965, #3495).

use cells_core::testing::test_utils::load;

/// What `<div name="d">` of `source` shows.
fn shown(source: &str) -> String {
    let doc = load(source).unwrap();
    doc.rendered_text(doc.resolve_path("d").unwrap())
}

#[test]
fn an_item_of_a_math_list_has_what_a_math_has() {
    let source = r#"<setup><list type="math" name="l">x+1 (3,4)</list></setup>
        <div name="d"><repeat for="$l" valueName="v">$v.text|$v.latex|$v.isNumeric|$v.list|$v.numDimensions|$v.matrix;</repeat></div>"#;
    assert_eq!(
        shown(source),
        r"x + 1|x + 1|false|x + 1|1|[[x + 1]];, (3, 4)|\left( 3, 4 \right)|false|3, 4|2|[[3], [4]];"
    );
}

#[test]
fn its_text_has_the_items_digits() {
    let source = r#"<setup><list type="math" name="l">1.2345 x+1.2345</list></setup>
        <div name="d"><repeat for="$l" valueName="v" displayDigits="2">$v.text $v.latex;</repeat></div>"#;
    assert_eq!(shown(source), "1.2 1.2;, x + 1.2 x + 1.2;");
}

#[test]
fn a_repeat_goes_over_the_maths_one_value_holds() {
    let source = r#"<setup><matrix name="A"><row>9 2</row><row>2 6</row></matrix>
        <eigenDecomposition name="e">$A</eigenDecomposition></setup>
        <div name="d"><repeat for="$A.rows" valueName="w">$w $w.y;</repeat>|<repeat for="$A.columns" valueName="w">$w.x;</repeat>|<sort><repeat for="$e.eigenvectors" valueName="w"><number>$w.x</number></repeat></sort></div>"#;
    assert_eq!(shown(source), "(9, 2) 2;, (2, 6) 6;|9;, 2;|-0.447, 0.894");
}

#[test]
fn an_item_has_no_property_a_math_has_not() {
    let source = r#"<div name="d"><repeat for="x y" valueName="v">$v.foo</repeat></div>"#;
    let doc = load(source).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-e0106"), "{codes:?}");
}

#[test]
fn an_item_of_a_list_has_a_coordinate_where_one_written_may() {
    let of = |list: &str| {
        let source = format!(
            r#"<setup><math name="m">(5,6)</math><list type="math" name="l">{list}</list></setup><div name="d"><repeat for="$l" valueName="v">$v.y</repeat></div>"#
        );
        let doc = load(&source).unwrap();
        let errors = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-e0106");
        (
            doc.rendered_text(doc.resolve_path("d").unwrap()),
            errors.count(),
        )
    };
    assert_eq!(of("(1,2) (3,4)"), ("2, 4".into(), 0));
    assert_eq!(of("$m (3,4)"), ("6, 4".into(), 0));
    assert_eq!(of("x+1 y").1, 1);
}
