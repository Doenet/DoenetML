//! A diagnostic about one attribute names it (`Diagnostic::attribute`), so a
//! viewer marks the attribute, not the whole tag (DIAGNOSTICS-1.1).

mod common;

use cells_core::testing::test_utils::load;

/// The code and attribute of each of the document's errors and warnings.
fn marked(src: &str) -> Vec<(&'static str, Option<String>)> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code, d.attribute.clone()))
        .collect()
}

fn at(code: &'static str, attr: &str) -> Vec<(&'static str, Option<String>)> {
    vec![(code, Some(attr.to_string()))]
}

/// An attribute that takes a literal, written with a reference.
#[test]
fn a_literal_attribute_written_with_a_reference_marks_it() {
    assert_eq!(
        marked(
            r#"<text name="p">x</text><sort sortByProp="$p"><point>(2,1)</point><point>(1,2)</point></sort>"#
        ),
        at("doenet-e0090", "sortByProp")
    );
    assert_eq!(
        marked(
            r#"<boolean name="b">true</boolean><choiceInput selectMultiple="$b"><choice>a</choice><choice>b</choice></choiceInput>"#
        ),
        at("doenet-e0090", "selectMultiple")
    );
    assert_eq!(
        marked(
            r#"<group name="g"><math>x</math></group><text name="t">math</text><collect componentType="$t" from="$g"/>"#
        ),
        at("cells-bad-collect", "componentType")
    );
}

/// A list's `type`: one that names no list, and one in another letter
/// case.
#[test]
fn a_list_type_marks_the_type() {
    assert_eq!(
        marked(r#"<list type="integer">1 2</list>"#),
        at("doenet-e0099", "type")
    );
    assert_eq!(
        marked(r#"<list type="Text">a b</list>"#),
        at("doenet-w0197", "type")
    );
}

/// A bad attribute value marks its attribute.
#[test]
fn a_bad_value_marks_its_attribute() {
    assert_eq!(
        marked(
            r#"<repeatForSequence from="1" to="2" valueName="v" indexName="v">$v</repeatForSequence>"#
        ),
        at("cells-bad-attribute-value", "indexName")
    );
}

/// A graph's bound or setting read from what a reader enters has an info
/// at the attribute, decided at compile and there for good (DIAGNOSTICS-2.2,
/// #3072, #3949); one read from a value no reader enters has none. While
/// the input isn't a number, the bound is its default, and a zoom still
/// writes the input.
#[test]
fn a_bound_or_setting_from_an_input_has_an_info_and_keeps_its_default() {
    assert_eq!(
        marked(r#"<mathInput name="n" prefill="-3"/><graph xMin="$n"/>"#),
        at("cells-bound-default", "xMin")
    );
    assert_eq!(
        marked(r#"<textInput name="t" prefill="dense"/><graph grid="$t"/>"#),
        at("cells-setting-default", "grid")
    );
    assert_eq!(
        marked(
            r#"<number name="k">1</number><text name="t">dense</text><graph xMax="$k" grid="$t"/>"#
        ),
        []
    );
    let mut doc = load(r#"<mathInput name="n" prefill="-3"/><graph name="g" xMin="$n"/>"#).unwrap();
    assert_eq!(common::v(&doc, "g", "xMin"), -3.0);
    common::type_into(&mut doc, "n", "x");
    assert_eq!(common::v(&doc, "g", "xMin"), -10.0);
    common::type_into(&mut doc, "n", "2");
    assert_eq!(common::v(&doc, "g", "xMin"), 2.0);
    common::set(&mut doc, "g", "xMin", -5.0);
    assert_eq!(common::text(&doc, "n"), "-5");
}
