//! A value made from a sort or a shuffle written with one component is
//! made from that one; from one of several it is an error, as from a list
//! (#5011).

use cells_core::testing::test_utils::load;

#[test]
fn a_math_from_a_sort_or_a_shuffle_of_one_is_that_one() {
    let doc = load(
        r#"<setup><sort name="s"><math>3</math></sort><shuffle name="t"><math>4</math></shuffle><shuffle name="u"><text>hi</text></shuffle></setup><p name="p"><math extend="$s"/>|<math copy="$t"/>|<text extend="$u"/>|<number extend="$s"/></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "3|4|hi|3"
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn a_math_from_a_sort_of_several_is_an_error() {
    let doc = load(
        r#"<setup><sort name="s"><math>3</math><math>1</math></sort></setup><p name="p"><math extend="$s"/></p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0064"]);
}
