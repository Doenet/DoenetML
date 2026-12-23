//! A diagnostic about one attribute names it (`Diagnostic::attribute`), so a
//! viewer marks the attribute, not the whole tag (DIAGNOSTICS-1.1).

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
