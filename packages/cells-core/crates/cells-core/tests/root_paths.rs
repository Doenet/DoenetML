//! A path from the document as `$path` resolves it (`resolve_root_path`),
//! which the core API's `resolvePath` gives a host: a name two components
//! bear is not unique, and what a repeat makes is reached only through an
//! iteration.

use cells_core::RootPath;
use cells_core::testing::test_utils::load;

#[test]
fn a_name_two_components_bear_is_not_unique() {
    let doc = load(
        r#"<p><mathInput name="dup" /></p><p><mathInput name="dup" /></p><math name="m">1</math>"#,
    )
    .unwrap();
    assert_eq!(doc.resolve_root_path("dup"), RootPath::NotUnique);
    assert_eq!(doc.resolve_root_path("nothing"), RootPath::NotFound);
    assert_eq!(
        doc.resolve_root_path("m"),
        RootPath::Resolved(doc.resolve_path("m").unwrap())
    );
}

#[test]
fn what_a_repeat_makes_is_reached_through_its_iteration() {
    let doc = load(
        r#"<repeatForSequence name="r" length="3" valueName="v"><group name="g"><answer name="a"><mathInput name="mi" /><award><when>$mi = $v</when></award></answer></group></repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(doc.resolve_root_path("a"), RootPath::NotUnique);
    let RootPath::Resolved(first) = doc.resolve_root_path("r[1].a") else {
        panic!("r[1].a resolves");
    };
    let RootPath::Resolved(second) = doc.resolve_root_path("r[2].g.a") else {
        panic!("r[2].g.a resolves");
    };
    assert_ne!(first, second);
    assert_eq!(doc.resolve_root_path("r[4].a"), RootPath::NotFound);
}
