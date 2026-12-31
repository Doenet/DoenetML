//! A point made from a conditional none of whose cases may be a tuple is
//! missing, with an info at the point, said at load: whichever case is
//! shown, it is no tuple (REFERENCES-1.1, #4957).

use cells_core::testing::test_utils::load;

fn infos(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0053")
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn cases_of_maths_that_are_no_tuples() {
    let src = r#"<mathInput name="mi" prefill="x"/><conditionalContent name="cc"><case condition="true"><math>$mi</math></case><else><math>5</math></else></conditionalContent>
    <p name="p"><point extend="$cc"/></p>"#;
    assert_eq!(
        infos(src),
        [
            "A `<point>` can't be made from `$cc` while its value, x or 5, isn't a tuple of coordinates, so it is missing until it is."
        ]
    );
    let doc = load(src).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "＿");
}

#[test]
fn cases_of_references_to_maths() {
    let src = r#"<mathInput name="mi" prefill="x"/><setup><math name="m">$mi</math><math name="m2">y</math><conditionalContent name="cc"><case condition="true">$m</case><else>$m2</else></conditionalContent></setup>
    <p name="p">[<point extend="$cc"/>]</p>"#;
    assert_eq!(
        infos(src),
        [
            "A `<point>` can't be made from `$cc` while its value, x or y, isn't a tuple of coordinates, so it is missing until it is."
        ]
    );
}

#[test]
fn a_case_that_may_be_a_tuple_or_no_else_says_nothing() {
    for src in [
        r#"<conditionalContent name="cc"><case condition="true"><math>(1,2)</math></case><else><math>5</math></else></conditionalContent><p><point extend="$cc"/></p>"#,
        r#"<conditionalContent name="cc"><case condition="true"><math>5</math></case></conditionalContent><p><point extend="$cc"/></p>"#,
    ] {
        assert!(infos(src).is_empty(), "{src}");
    }
}
