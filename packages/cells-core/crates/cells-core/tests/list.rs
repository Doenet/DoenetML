//! `<list>`, the one tag for a list of values (D46 part 1, the list plan,
//! step 1): its entry type decided at load from a literal `type`, else
//! from its items, else math; then it is that typed list.

mod common;
use cells_core::components::ComponentType;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::*;

fn text(doc: &cells_core::Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn ty(src: &str) -> ComponentType {
    let doc = load(src).unwrap();
    doc.component_type(doc.resolve_path("l").unwrap())
}

fn codes(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn its_type_is_written_else_its_items_else_math() {
    assert_eq!(
        ty(r#"<list name="l">1, 2, 3</list>"#),
        ComponentType::MathList
    );
    assert_eq!(ty(r#"<list name="l"/>"#), ComponentType::MathList);
    assert_eq!(
        ty(r#"<list name="l" type="number">1 2</list>"#),
        ComponentType::NumberList
    );
    assert_eq!(
        ty(r#"<list name="l" type="boolean">true</list>"#),
        ComponentType::BooleanList
    );
    assert_eq!(
        ty(r#"<list name="l" type="interval">(1,2)</list>"#),
        ComponentType::IntervalList
    );
    assert_eq!(
        ty(r#"<list name="l"><text>a</text><text>b</text></list>"#),
        ComponentType::TextList
    );
    assert_eq!(
        ty(r#"<point name="P">(1,2)</point><list name="l">$P (3,4)</list>"#),
        ComponentType::PointList
    );
    // A number beside a math is a math.
    assert_eq!(
        ty(r#"<list name="l"><number>1</number><math>x</math></list>"#),
        ComponentType::MathList
    );
    // What a reference names decides, also another `<list>` written
    // after it.
    assert_eq!(
        ty(r#"<list name="l">$a z</list><list name="a" type="text">x y</list>"#),
        ComponentType::TextList
    );
}

#[test]
fn it_is_the_typed_list_it_settles_as() {
    let doc = load(
        r#"<p name="p"><list name="l" type="number">1, 2, 3</list></p>
           <number name="s">$l[1] + $l[3]</number><number name="n">$l.numItems</number>
           <p name="q"><list>x + 1, y</list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2, 3");
    assert_eq!(v(&doc, "s", "value"), 4.0);
    assert_eq!(v(&doc, "n", "value"), 3.0);
    // A comma outside brackets separates the entries, and then only it.
    assert_eq!(text(&doc, "q"), "x + 1, y");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_type_is_a_tag_name() {
    // Another letter case is applied, with a warning.
    let src = r#"<list name="l" type="Text">a, b</list>"#;
    assert_eq!(ty(src), ComponentType::TextList);
    assert_eq!(codes(src), ["doenet-w0197"]);
    // A type naming no list is an error, ignored.
    let src = r#"<list name="l" type="foo">1 2</list>"#;
    assert_eq!(ty(src), ComponentType::MathList);
    assert_eq!(codes(src), ["doenet-e0099"]);
}

#[test]
fn items_of_more_than_one_type_are_an_error() {
    let src = r#"<list name="l"><point>(1,2)</point><text>b</text></list>"#;
    assert!(codes(src).iter().any(|c| c == "doenet-e0076"));
}

/// A list of maths written as text alone that reads unlike it looks gets
/// a hint, an info (D46 part 1, item 5).
#[test]
fn words_and_tuples_in_a_graph_get_a_hint() {
    assert_eq!(
        codes(r#"<list name="l">red, green, blue</list>"#),
        ["doenet-i0062"]
    );
    assert!(codes(r#"<list name="l">x, y, z</list>"#).is_empty());
    assert!(codes(r#"<list name="l" type="text">red green</list>"#).is_empty());
    // (A graph with no description has an accessibility note too.)
    assert!(
        codes(r#"<graph><list name="l">(1,2) (3,4)</list></graph>"#)
            .contains(&"doenet-i0063".to_string())
    );
    assert!(codes(r#"<list name="l">(1,2) (3,4)</list>"#).is_empty());
}

/// A list of tuples is a math list (D46 part 1, item 11), what a
/// `<tupleList>` was.
#[test]
fn a_list_of_tuples_is_a_math_list() {
    let doc = load(r#"<p name="p"><list name="l">(1,2) (3,4)</list></p>"#).unwrap();
    assert_eq!(
        ty(r#"<list name="l">(1,2)</list>"#),
        ComponentType::MathList
    );
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4)");
}

/// A `<list>` of objects or content is a list of those components (D46
/// part 2, the list plan, step 4): shown as its items, counted by
/// `numItems`, and `$l[k]` its `k`-th item; a group of several is one
/// item, kept whole; content beside a value is `doenet-e0076`.
#[test]
fn a_list_of_components_holds_them_as_items() {
    let doc = load(
        r#"<graph><list name="l"><line through="(0,0) (1,1)"/><line through="(0,1) (1,3)"/></list></graph>
           <number name="s">$l[2].slope</number><number name="n">$l.numItems</number>
           <div name="d"><list name="c"><group><p>a</p><p>b</p></group><p>c</p></list></div>
           <number name="m">$c.numItems</number>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "s", "value"), 2.0);
    assert_eq!(v(&doc, "n", "value"), 2.0);
    assert_eq!(text(&doc, "d"), "abc");
    assert_eq!(v(&doc, "m", "value"), 2.0);
    // A group kept whole is one item, so there is no third.
    assert!(
        codes(r#"<list name="l"><group><p>a</p><p>b</p></group><p>c</p></list><p>$l[3]</p>"#)
            .contains(&"cells-no-entry".to_string())
    );
    assert!(
        codes(r#"<list name="l"><p>a</p><math>b</math></list>"#)
            .contains(&"doenet-e0076".to_string())
    );
}

/// A list target is set as a whole (D85): `newValue` read as a list, each
/// entry written through its own inverse when the counts agree (to what
/// an entry reads, too), none when they don't; one entry is one target.
#[test]
fn an_update_value_sets_a_list_as_a_whole() {
    let mut doc = load(
        r#"<number name="a">1</number>
           <p name="p"><list name="l" type="number">$a 2 3</list></p>
           <p name="q"><list name="m">x, y</list></p>
           <list name="src">u+1 v</list>
           <updateValue name="u1" target="$l" newValue="4 5 6"/>
           <updateValue name="u2" target="$l" newValue="7 8"/>
           <updateValue name="u3" target="$m" newValue="$src"/>
           <updateValue name="u4" target="$l[2]" newValue="9"/>"#,
    )
    .unwrap();
    let press = |doc: &mut cells_core::Document, n: &str| {
        let u = doc.resolve_path(n).unwrap();
        doc.trigger(u)
    };
    press(&mut doc, "u1");
    assert_eq!(text(&doc, "p"), "4, 5, 6");
    assert_eq!(v(&doc, "a", "value"), 4.0);
    // Another count: the entries come from elsewhere, so nothing changes.
    assert!(!press(&mut doc, "u2").dropped.is_empty());
    assert_eq!(text(&doc, "p"), "4, 5, 6");
    press(&mut doc, "u3");
    assert_eq!(text(&doc, "q"), "u + 1, v");
    press(&mut doc, "u4");
    assert_eq!(text(&doc, "p"), "4, 9, 6");
    assert_eq!(reference::check(&doc), None);
}

/// The typed lists' tags are gone (D46 part 1, item 6): each is
/// `doenet-e0002`, naming the `<list>` to write instead.
#[test]
fn a_typed_lists_tag_names_the_list_to_write() {
    for (tag, written) in [
        ("mathList", "<list>"),
        ("numberList", r#"<list type="number">"#),
        ("pointList", r#"<list type="point">"#),
        ("tupleList", "<list>"),
    ] {
        let doc = load(&format!("<{tag}>1 2</{tag}>")).unwrap();
        let d = doc
            .diagnostics()
            .iter()
            .find(|d| d.code == "doenet-e0002")
            .unwrap_or_else(|| panic!("{tag}: {:?}", doc.diagnostics()));
        assert!(d.message.contains(written), "{tag}: {}", d.message);
    }
}
