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

/// An `<li>` written directly in a `<list>` is left out, with
/// `doenet-w0212` (D46 part 1, item 4): it belongs in a `<ul>` or `<ol>`.
#[test]
fn an_li_in_a_list_is_left_out() {
    let doc = load(r#"<p name="p"><list name="l">1 <li>x</li> 2</list></p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "1, 2");
    assert_eq!(
        codes(r#"<list name="l">1 <li>x</li> 2</list>"#),
        ["doenet-w0212"]
    );
    assert_eq!(
        text(
            &load(r#"<div name="d"><list><p>a</p><li>x</li></list></div>"#).unwrap(),
            "d"
        ),
        "a"
    );
}

/// A list of components holds items written as references, shown as
/// copies and reached through `$l[k]` to what they name; a list of
/// components in it is flattened into its items (COLL-4); an index only
/// the run decides picks among them as it changes; and `type` may name
/// any object or content tag (D83), its items then of it.
#[test]
fn a_list_of_components_takes_references_nesting_and_a_dynamic_index() {
    let mut doc = load(
        r#"<graph>
             <circle name="c1" center="(0,0)" radius="1"/><circle name="c2" center="(2,0)" radius="3"/>
             <list name="refs">$c1 $c2</list>
             <list name="l"><line through="(0,0) (1,1)"/>
               <list><line through="(0,1) (1,3)"/><line through="(0,1) (1,4)"/></list></list>
             <list name="flat"><line through="(0,0) (1,1)"/><line through="(0,1) (1,3)"/></list>
           </graph>
           <number name="r2">$refs[2].radius</number><number name="nr">$refs.numItems</number>
           <number name="s3">$l[3].slope</number><number name="nl">$l.numItems</number>
           <numberInput name="k" value="2"/><number name="sk">$flat[$k].slope</number>
           <list name="empty" type="line"/><number name="ne">$empty.numItems</number>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "r2", "value"), 3.0);
    assert_eq!(v(&doc, "nr", "value"), 2.0);
    assert_eq!(v(&doc, "s3", "value"), 3.0);
    assert_eq!(v(&doc, "nl", "value"), 3.0);
    assert_eq!(v(&doc, "sk", "value"), 2.0);
    set(&mut doc, "k", "value", 1.0);
    assert_eq!(v(&doc, "sk", "value"), 1.0);
    set(&mut doc, "k", "value", 5.0);
    assert!(v(&doc, "sk", "value").is_nan());
    assert_eq!(v(&doc, "ne", "value"), 0.0);
    // `type` naming no object or content: an error, ignored; items not of
    // the type named: `doenet-e0076`.
    assert!(codes(r#"<list name="l" type="group"/>"#).contains(&"doenet-e0099".to_string()));
    assert!(
        codes(r#"<list name="l" type="line"><p>a</p></list>"#)
            .contains(&"doenet-e0076".to_string())
    );
}

/// A list of its own pieces set as a whole takes any count (D85 item 2);
/// one whose entries come from elsewhere keeps its count, the press
/// warning `doenet-w0223` (item 3); a `<mathInput list>` is a list of
/// maths a `<list>` takes the items of (D81 item 3), and bound to a list
/// writes it as a whole (D85 items 5, 7), or bound to one math sees a
/// list of one (item 9).
#[test]
fn a_list_of_its_own_pieces_takes_any_count_and_a_list_input_writes_whole() {
    let mut doc = load(
        r#"<p name="p"><list name="l" type="number">1 2 3</list></p><number name="n">$l.numItems</number>
           <updateValue name="u" target="$l" newValue="4 5"/>
           <number name="a">1</number><list name="fromA" type="number">$a 2</list>
           <updateValue name="ua" target="$fromA" newValue="7 8 9"/>
           <p name="q"><list name="m">x y</list></p><mathInput name="mi" list bindValueTo="$m"/>
           <mathInput name="src" list prefill="1, x, 3"/><p name="r"><list name="ov">$src</list></p>
           <math name="second">$src[2]</math>
           <updateValue name="uo" target="$ov" newValue="c d"/>
           <math name="one">x</math><mathInput name="mo" list bindValueTo="$one"/>"#,
    )
    .unwrap();
    let press = |doc: &mut cells_core::Document, n: &str| {
        let u = doc.resolve_path(n).unwrap();
        doc.trigger(u)
    };
    assert_eq!(
        (text(&doc, "p"), v(&doc, "n", "value")),
        ("1, 2, 3".into(), 3.0)
    );
    press(&mut doc, "u");
    assert_eq!(
        (text(&doc, "p"), v(&doc, "n", "value")),
        ("4, 5".into(), 2.0)
    );
    let out = press(&mut doc, "ua");
    assert!(
        out.warnings.iter().any(|w| w.code == "doenet-w0223"),
        "{:?}",
        out.warnings
    );
    assert_eq!(v(&doc, "a", "value"), 1.0);
    type_into(&mut doc, "mi", "a, b, c");
    assert_eq!(text(&doc, "q"), "a, b, c");
    assert_eq!(text(&doc, "r"), "1, x, 3");
    assert_eq!(text(&doc, "second"), "x");
    press(&mut doc, "uo");
    assert_eq!(text(&doc, "r"), "c, d");
    type_into(&mut doc, "mo", "y");
    assert_eq!(text(&doc, "one"), "y");
    type_into(&mut doc, "mo", "a, b");
    assert_eq!(text(&doc, "one"), "y");
}

/// A list of its own pieces with `maxNumber`, set as a whole, takes any
/// count up to it, and a value of more snaps back with `doenet-w0223`
/// (D85 item 8); written with more pieces, it shows `maxNumber` of them.
#[test]
fn a_whole_write_past_max_number_snaps_back() {
    let mut doc = load(
        r#"<p name="p"><list name="l" type="number" maxNumber="3">1 2 3 4</list></p>
           <number name="n">$l.numItems</number>
           <updateValue name="two" target="$l" newValue="5 6"/>
           <updateValue name="four" target="$l" newValue="7 8 9 10"/>
           <mathInput name="mi" list bindValueTo="$l"/>"#,
    )
    .unwrap();
    let press = |doc: &mut cells_core::Document, n: &str| {
        let u = doc.resolve_path(n).unwrap();
        doc.trigger(u)
    };
    assert_eq!(
        (text(&doc, "p"), v(&doc, "n", "value")),
        ("1, 2, 3".into(), 3.0)
    );
    press(&mut doc, "two");
    assert_eq!(
        (text(&doc, "p"), v(&doc, "n", "value")),
        ("5, 6".into(), 2.0)
    );
    let out = press(&mut doc, "four");
    assert!(out.warnings.iter().any(|w| w.code == "doenet-w0223"));
    assert_eq!(text(&doc, "p"), "5, 6");
    type_into(&mut doc, "mi", "1, 2, 3");
    assert_eq!(text(&doc, "p"), "1, 2, 3");
    type_into(&mut doc, "mi", "1, 2, 3, 4");
    assert_eq!(text(&doc, "p"), "1, 2, 3");
}

/// A `<sort>` or `<shuffle>` of components (D46 part 2) holds them
/// themselves, in its order (`componentOrder`): a sort by `sortByProp`,
/// which it must name, a shuffle drawn at load; `$s[k]` is the component
/// it shows `k`-th, and `numItems` how many.
#[test]
fn a_sort_or_shuffle_of_components_orders_them() {
    let doc = load(
        r#"<graph><sort name="s" sortByProp="slope">
             <line name="steep" through="(0,0) (1,3)"/><line name="flat" through="(0,0) (1,1)"/>
           </sort></graph>
           <number name="first">$s[1].slope</number><number name="second">$s[2].slope</number>
           <number name="n">$s.numItems</number>
           <shuffle name="sh"><p>a</p><p>b</p><p>c</p></shuffle>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "first", "value"), 1.0);
    assert_eq!(v(&doc, "second", "value"), 3.0);
    assert_eq!(v(&doc, "n", "value"), 2.0);
    // The shuffle shows each paragraph once, in the order it drew.
    let mut shown: Vec<char> = text(&doc, "sh").chars().collect();
    assert_eq!(shown.len(), 3);
    shown.sort();
    assert_eq!(shown, ['a', 'b', 'c']);
    assert!(
        codes(r#"<sort name="s"><p>a</p><p>b</p></sort>"#)
            .contains(&"cells-unsupported".to_string())
    );
}

/// A `<sort>` or `<shuffle>` given components by reference holds copies
/// of them, a list of components given so its items (COLL-4), and orders
/// them as it does components written in it.
#[test]
fn a_sort_or_shuffle_of_components_by_reference() {
    let doc = load(
        r#"<graph><line name="steep" through="(0,0) (1,3)"/><line name="flat" through="(0,0) (1,1)"/>
             <sort name="s" sortByProp="slope">$steep $flat</sort>
             <list name="l"><line through="(0,0) (1,5)"/><line through="(0,0) (1,2)"/></list>
             <sort name="sl" sortByProp="slope">$l</sort></graph>
           <number name="s1">$s[1].slope</number><number name="sl1">$sl[1].slope</number>
           <number name="nl">$sl.numItems</number>
           <list name="ps"><p>a</p><p>b</p><p>c</p></list><shuffle name="sh">$ps</shuffle>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "s1", "value"), 1.0);
    assert_eq!(v(&doc, "sl1", "value"), 2.0);
    assert_eq!(v(&doc, "nl", "value"), 2.0);
    let mut shown: Vec<char> = text(&doc, "sh").chars().collect();
    shown.sort();
    assert_eq!(shown, ['a', 'b', 'c']);
    assert_eq!(reference::check(&doc), None);
}
