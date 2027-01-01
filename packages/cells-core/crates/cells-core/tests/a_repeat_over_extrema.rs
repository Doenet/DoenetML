//! A repeat over a function's extrema, their locations or their values has
//! an iteration for each there is now (REPEATS-2.1), as the current core's.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn each_extremum_is_an_item() {
    let mut doc = load(
        r#"<mathInput name="a" prefill="3"/><function name="f">x^3-$a x</function>
        <p name="p"><repeat for="$f.extrema" valueName="v" indexName="i">$i:$v $v.y;</repeat>/<repeat for="$f.maximumLocations" valueName="v">$v;</repeat>/<repeat for="$f.extremumValues" valueName="v"><number>$v+1</number>;</repeat></p>"#,
    )
    .unwrap();
    let three = "1:(-1, 2) 2;, 2:(1, -2) -2;/-1;/3;, -1;";
    assert_eq!(shown(&doc), three);
    common::type_into(&mut doc, "a", "-1");
    assert_eq!(shown(&doc), "//");
    common::type_into(&mut doc, "a", "12");
    assert_eq!(shown(&doc), "1:(-2, 16) 16;, 2:(2, -16) -16;/-2;/17;, -15;");
}

/// A point made from each, named through the repeat.
#[test]
fn a_point_is_made_from_each() {
    let doc = load(
        r#"<function name="f">x^3-3x</function><graph><repeat for="$f.extrema" valueName="v" name="r"><point name="P">$v</point></repeat></graph><p name="p">$r[1].P|$r[2].P.x</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "(-1, 2)|1");
}
