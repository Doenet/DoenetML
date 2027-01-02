//! A circle whose two points start farther apart than twice its radius, one
//! given by a reference (circle.degenerate, #5379): a warning where nothing
//! can bring them nearer, an info where a reader can drag it there.

use cells_core::testing::test_utils::load;

/// The kinds of `doenet-w0031` a circle through (0,0) and `point` loads with,
/// beside `rest`.
fn kinds(rest: &str, point: &str) -> Vec<String> {
    let doc = load(&format!(
        r#"{rest}<graph fixed><circle radius="1" through="(0,0) {point}"/></graph>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0031")
        .map(|d| {
            assert_eq!(d.attribute.as_deref(), Some("through"));
            format!("{:?}", d.kind)
        })
        .collect()
}

#[test]
fn one_nothing_moves_is_a_warning() {
    for (rest, point) in [
        (r#"<setup><math name="q">(5,0)</math></setup>"#, "$q"),
        (
            r#"<setup><math name="q">(5,0)</math></setup><p>$q</p>"#,
            "$q",
        ),
        (r#"<setup><point name="q">(5,0)</point></setup>"#, "$q"),
        // An extend of what is fixed is fixed.
        (
            r#"<setup><point name="q" fixed>(5,0)</point></setup><graph><point extend="$q"/></graph>"#,
            "$q",
        ),
        // A copy's place is its own.
        (
            r#"<setup><point name="q">(5,0)</point></setup><graph><point copy="$q"/></graph>"#,
            "$q",
        ),
        (
            r#"<graph fixed><math name="q" anchor="(5,0)">x</math></graph>"#,
            "$q.anchor",
        ),
    ] {
        assert_eq!(kinds(rest, point), ["Warning"], "{rest}");
    }
}

#[test]
fn one_a_reader_drags_is_an_info() {
    for (rest, point) in [
        (r#"<graph><point name="q">(5,0)</point></graph>"#, "$q"),
        (
            r#"<setup><point name="q">(5,0)</point></setup><graph><point extend="$q"/></graph>"#,
            "$q",
        ),
        (
            r#"<graph><math name="q" anchor="(5,0)">x</math></graph>"#,
            "$q.anchor",
        ),
    ] {
        assert_eq!(kinds(rest, point), ["Info"], "{rest}");
    }
}

#[test]
fn nothing_is_said_where_something_else_may_write_it_or_they_are_near() {
    for (rest, point) in [
        (
            r#"<setup><math name="q">(5,0)</math></setup><mathInput bindValueTo="$q"/>"#,
            "$q",
        ),
        (
            r#"<setup><math name="q">(5,0)</math></setup><updateValue target="$q" newValue="(1,0)"/>"#,
            "$q",
        ),
        (
            r#"<setup><math name="q">(5,0)</math></setup><graph><point>$q</point></graph>"#,
            "$q",
        ),
        (
            r#"<mathInput name="n" prefill="5"/><setup><math name="q">($n,0)</math></setup>"#,
            "$q",
        ),
        (r#"<setup><math name="q">(1,0)</math></setup>"#, "$q"),
    ] {
        assert!(kinds(rest, point).is_empty(), "{rest}");
    }
}
