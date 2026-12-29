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
        at("doenet-w0189", "indexName")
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
        // and an info at the graph: the bounds may cross (graph.crossed-bounds).
        vec![
            ("cells-graph-bounds-may-cross", None),
            ("cells-setting-default", Some("xMin".to_string())),
        ]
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

/// An attribute a segment's other attributes leave unused is a warning at
/// it, with the current core's code and the attribute as a list, which a
/// translation joins and counts (DIAGNOSTICS-2.8, CORE-REQUESTS row 153).
#[test]
fn an_unused_placing_attribute_is_a_coded_warning_at_it() {
    let doc = load(r#"<graph><lineSegment endpoints="(1,2) (4,5)" slope="1"/></graph>"#).unwrap();
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-i0001")
        .expect("a doenet-i0001");
    assert_eq!(d.kind, cells_core::DiagnosticKind::Warning);
    assert_eq!(d.attribute.as_deref(), Some("slope"));
    assert_eq!(
        d.args.get("attributes"),
        Some(&cells_core::DiagnosticArg::List(vec!["slope".to_string()]))
    );
    assert_eq!(
        d.message,
        "slope is ignored when two endpoints are specified"
    );
}

/// A number setting written as text that is no number is an error at it,
/// and the tag is made as if it were not written (DIAGNOSTICS-2.8, #3163).
#[test]
fn a_number_setting_that_is_no_number_is_an_error_at_it() {
    assert_eq!(
        marked(r#"<number displayDigits="bad">1.23456</number>"#),
        at("doenet-i0051", "displayDigits")
    );
    assert_eq!(
        marked(r#"<number displayDigits="2+1">1.23456</number>"#),
        []
    );
}

/// A selection's parameter the load can't analyse is `doenet-e0074` at
/// the attribute, quoting the part it can't analyse (CHOICES-2.6, #3163).
#[test]
fn a_parameter_the_load_cannot_analyse_is_an_error_at_it() {
    let src = r#"<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a^2+5"/>"#;
    assert_eq!(marked(src), at("doenet-e0074", "to"));
    let doc = load(src).unwrap();
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-e0074")
        .unwrap();
    assert_eq!(
        d.args.get("part").map(ToString::to_string).as_deref(),
        Some("$a^2")
    );
}

/// A repeat whose `valueName` and `indexName` are one name is an error at
/// `indexName`, and is made as if it were not written: its iterations
/// read the value (REPEATS-1.1, DIAGNOSTICS-2.8, #3163).
#[test]
fn an_index_name_that_is_the_value_name_is_an_error_at_it() {
    let src = r#"<repeatForSequence from="1" to="2" valueName="v" indexName="v"><number name="k">10$v</number></repeatForSequence>"#;
    assert_eq!(marked(src), at("doenet-w0189", "indexName"));
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("are both `v`"));
}

/// A collect's `componentType` naming a tag in another case is applied,
/// with `doenet-w0197` at the attribute, for one release (NAMES-1.1, #3163).
#[test]
fn a_component_type_in_another_case_is_applied_with_a_warning() {
    let src = r#"<group name="g"><point>(1,2)</point><text>a</text></group><p><collect name="c" componentType="Point" from="$g"/></p>"#;
    assert_eq!(marked(src), at("doenet-w0197", "componentType"));
    let doc = load(src).unwrap();
    assert!(
        common::text(&doc, "c").contains("(1, 2)"),
        "{}",
        common::text(&doc, "c")
    );
}

/// A list's `type` naming a content tag names no type of list: an error at
/// `type` (LISTS-2.8, #3163); an object tag is one.
#[test]
fn a_content_tag_is_no_type_of_list() {
    assert_eq!(
        marked(r#"<list type="p"><p>a</p></list>"#),
        at("doenet-e0099", "type")
    );
    assert_eq!(
        marked(r#"<graph><list type="point"><point/></list></graph>"#),
        []
    );
}

/// A list's `type` on its extend would change how the same entries are
/// read: `doenet-e0056` at the attribute, even naming the source's type
/// (LISTS-2.8, #3075); more entries as content are taken.
#[test]
fn a_type_on_a_lists_extend_is_an_error_at_it() {
    let ml = r#"<list name="ml" type="math"><math>1</math></list>"#;
    assert_eq!(
        marked(&format!(
            r#"{ml}<list name="e" extend="$ml" type="math">3</list>"#
        )),
        at("doenet-e0056", "type")
    );
    assert_eq!(
        marked(&format!(r#"{ml}<list name="e" extend="$ml" type="math"/>"#)),
        at("doenet-e0056", "type")
    );
    assert!(marked(&format!(r#"{ml}<list name="e" extend="$ml">3</list>"#)).is_empty());
}
