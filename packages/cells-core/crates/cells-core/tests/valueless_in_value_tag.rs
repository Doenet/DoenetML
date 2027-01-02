//! A `<text>` whose content is one reference to a component with no value
//! (a `<group>`, a repeat, a `<conditionalContent>`, a `<circle>`, a
//! `<collect>`, a `<section>`, a `<graph>`) loaded with a panic in the
//! seal's type check: the text's value aliased what has no value. A group
//! of one, and a conditional whose cases each hold one, stand in as that
//! component (ADR 0076 §5), in a text and bound to a `<textInput>`. A
//! repeat of values in a text is its items (#3847). Any other is a blank in a text, with `doenet-w0203` (REFERENCES-2.2), and an
//! input bound to it is refused, as the same reference in a `<math>`, a
//! `<number>` or a `<boolean>` already was.

use cells_core::testing::test_utils::load;

/// Each source loads, with one of `codes` among its diagnostics.
fn loads_with(sources: &[&str], codes: &[&str]) {
    for src in sources {
        let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let got: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(got.iter().any(|c| codes.contains(c)), "{src}: {got:?}");
    }
}

/// The shapes that panicked and stand in as nothing: a text of one
/// reference to each, and an input bound to one.
#[test]
fn a_text_of_a_valueless_component_loads_with_an_error() {
    loads_with(
        &[
            r#"<circle name="g"/><p><text>$g</text></p>"#,
            r#"<graph name="q"><line through="(0,0) (1,1)"/></graph><collect name="g" from="$q" componentType="line"/><p><text>$g</text></p>"#,
            r#"<section name="g"><text>x</text></section><p><text>$g</text></p>"#,
            r#"<graph name="g"/><p><text>$g</text></p>"#,
        ],
        &["doenet-w0203"],
    );
    loads_with(
        &[
            r#"<group name="g"><text>a</text><text>b</text></group><textInput bindValueTo="$g"/>"#,
            r#"<repeat name="g" for="1 2" valueName="v"><text>$v</text></repeat><textInput bindValueTo="$g"/>"#,
        ],
        &["cells-no-default-prop", "cells-value-does-not-fit"],
    );
}

/// A line in a text is its equation (REFERENCES-2.2, #5187).
#[test]
fn a_text_of_a_line_is_its_equation() {
    let doc =
        load(r#"<line name="g" through="(0,0) (1,1)"/><p name="p"><text>$g</text></p>"#).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "0 = -x + y"
    );
}

/// A group of one stands in as its component in a text beside other text
/// and in a `<boolean>` too (ADR 0076 §5): it reads that component's
/// value, with no error.
#[test]
fn a_group_of_one_in_other_value_tags_is_its_value() {
    for (src, shown) in [
        (
            r#"<group name="g"><text>x</text></group><p name="p"><text>a $g b</text></p>"#,
            "a x b",
        ),
        // So is one of written text (REFERENCES-1.3, #5646).
        (
            r#"<group name="g">x</group><p name="p"><text>$g</text></p>"#,
            "x",
        ),
        // A conditional is what it shows, with no else too (CHOICES-1.8).
        (
            r#"<conditionalContent name="g" condition="true"><text>a</text></conditionalContent><p name="p"><text>$g</text></p>"#,
            "a",
        ),
        (
            r#"<group name="g"><boolean>true</boolean></group><p name="p"><boolean>$g</boolean></p>"#,
            "true",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{src}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shown,
            "{src}"
        );
    }
}

/// In math a group of one stands in as its component, read as its value
/// (REFERENCES-1.3, ADR 0076 §5).
#[test]
fn a_group_of_one_in_math_is_its_value() {
    for src in [
        r#"<group name="g"><number>2</number></group><p name="p"><math>$g + 1</math></p>"#,
        r#"<group name="g"><number>2</number></group><p name="p"><number>$g + 1</number></p>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-no-default-prop"),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}

/// What has a value is shown as before: a selection, a sequence.
#[test]
fn a_text_of_a_valued_component_is_its_text() {
    let doc =
        load(r#"<sequence name="g" from="1" to="2"/><p name="p"><text>$g</text></p>"#).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 2");
    assert!(doc.diagnostics().is_empty());
}

/// A group of one, and a conditional whose cases each hold one, stand in as
/// that component (ADR 0076 §5): a text shows it, and an input bound to it
/// shows and writes it.
#[test]
fn a_group_or_conditional_of_one_stands_in_as_its_component() {
    for (src, shows) in [
        (
            r#"<group name="g"><text>hi</text></group><p name="p"><text>$g</text></p>"#,
            "hi",
        ),
        (
            r#"<group name="g"><number>2</number></group><p name="p"><text>$g</text></p>"#,
            "2",
        ),
        (
            r#"<conditionalContent name="g"><case condition="false"><text>yes</text></case><else><text>no</text></else></conditionalContent><p name="p"><text>$g</text></p>"#,
            "no",
        ),
        (
            r#"<group name="g"><text>hi</text></group><textInput name="ti" bindValueTo="$g"/><p name="p">$ti.value</p>"#,
            "hi",
        ),
    ] {
        let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shows,
            "{src}"
        );
        let codes: Vec<&str> = doc
            .diagnostics()
            .iter()
            .map(|d| d.code)
            .filter(|c| !c.starts_with("doenet-a"))
            .collect();
        assert!(codes.is_empty(), "{src}: {codes:?}");
    }
    // Typed into, the bound input writes the group's text.
    let mut doc = load(
        r#"<group name="g"><text name="t">hi</text></group><textInput name="ti" bindValueTo="$g"/><p name="p">$t</p>"#,
    )
    .unwrap();
    let id = doc.typed_text("bye");
    let cell = doc.cell("ti", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: id }]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "bye");
}

/// A group of several written with text and elements alone is its
/// content in a text (PLACEMENT-1.1, #3015), with no warning.
#[test]
fn a_group_of_several_in_a_text_is_its_content() {
    let doc = load(
        r#"<group name="g"><text>a</text><text>b</text></group><p name="p"><text>$g</text></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "ab");
}

/// A line is its equation where a math reads it, alone or in a list of
/// maths (REFERENCES-2.2, #4166); a number, a point and a vector read no
/// value of it: a blank with a warning at the reference (#3263).
#[test]
fn a_line_is_its_equation_in_a_math_and_a_blank_in_a_number_or_a_point() {
    let doc = load(
        r#"<line name="l" through="(0,0) (1,1)"/><p name="p"><math>$l</math>|<list type="math">$l 2</list>|<number>$l</number>|<point>$l</point>|<vector>$l</vector></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "0 = -x + y|0 = -x + y, 2|＿|＿|＿"
    );
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0203"; 3]);
}
