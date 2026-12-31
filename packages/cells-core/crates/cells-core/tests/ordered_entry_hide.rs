//! An entry of a `<sort>` or a `<shuffle>` of components is the component
//! the run puts there: after an index, its `hide` is that component's own
//! and its `hidden` whether it is hidden, by what is around it or with
//! the list (#2982).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn shown(doenet: &str) -> String {
    let doc = load(doenet).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{doenet}: {:?}",
        doc.diagnostics()
    );
    text(&doc, "p")
}

#[test]
fn a_sorts_entry_has_its_components_hide_and_hidden() {
    assert_eq!(
        shown(
            r#"<p><sort name="m"><number hide>1</number><number>2</number></sort></p><p name="p">$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#
        ),
        "true true false false"
    );
    // A hidden group of one around it hides it; its own hide is false.
    assert_eq!(
        shown(
            r#"<p><sort name="m"><group hide><number>1</number></group><number>2</number></sort></p><p name="p">$m[1].hide $m[1].hidden</p>"#
        ),
        "false true"
    );
    // Hidden with the list.
    assert_eq!(
        shown(
            r#"<p><sort name="m" hide><number>2</number><number>1</number></sort></p><p name="p">$m[1].hide $m[1].hidden</p>"#
        ),
        "false true"
    );
}

#[test]
fn a_shuffles_entry_follows_the_order_it_draws() {
    let doc = load(
        r#"<p><shuffle name="m"><number hide>1</number><number>2</number></shuffle></p><p name="p">$m[1] $m[1].hide $m[1].hidden|$m[2] $m[2].hide $m[2].hidden</p>"#,
    )
    .unwrap();
    let p = text(&doc, "p");
    assert!(
        ["1 true true|2 false false", "2 false false|1 true true"].contains(&p.as_str()),
        "{p}"
    );
}

/// What `$s[k].hide` refuses: a `cells-path-too-deep`, not a false.
fn refused(doenet: &str) {
    let doc = load(doenet).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-path-too-deep"),
        "{doenet}: {:?}",
        doc.diagnostics()
    );
}

#[test]
fn an_entry_from_a_reference_or_a_typed_list_has_its_sources_hide() {
    // A reference takes its source's own hide (INHERITANCE-2.4).
    assert_eq!(
        shown(
            r#"<math name="a" hide>1</math><math name="b">2</math><p><sort name="s">$a $b</sort></p><p name="p">$s[1].hide $s[1].hidden $s[2].hide $s[2].hidden</p>"#
        ),
        "true true false false"
    );
    // A typed list's entries, by reference or written in the sort.
    assert_eq!(
        shown(
            r#"<setup><mathList name="k"><math hide>1</math><math>2</math></mathList></setup><p><sort name="s">$k</sort></p><p name="p">$s[1].hide $s[1].hidden $s[2].hide $s[2].hidden</p>"#
        ),
        "true true false false"
    );
    let mut doc = load(
        r#"<booleanInput name="h"/><p><sort name="s"><mathList hide="$h">1 3</mathList><mathList><math hide>2</math></mathList><number>7</number></sort></p><p name="p">$s[1].hide $s[1].hidden $s[2].hide $s[2].hidden $s[3].hide $s[3].hidden</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false true true false false");
    // A list's entry made from its text has no hide of its own, and is
    // hidden with its list.
    set(&mut doc, "h", "value", 1.0);
    assert_eq!(text(&doc, "p"), "false true true true false true");
}

#[test]
fn an_entry_whose_hide_the_sort_does_not_read_is_refused() {
    // A group around a repeat (a list of lists), a collection's items, a
    // bare input's value, an indexed reference, and a typed list of
    // elements and text.
    refused(
        r#"<p><sort name="s"><group hide><repeatForSequence length="1"><number>1</number></repeatForSequence></group><number>2</number></sort></p><p name="p">$s[1].hide</p>"#,
    );
    refused(
        r#"<setup><section name="c"><number hide>1</number><number>2</number></section></setup><p><sort name="s"><collect from="$c" componentType="number"/></sort></p><p name="p">$s[1].hide</p>"#,
    );
    refused(
        r#"<mathInput name="mi" hide prefill="2"/><p><sort name="s">$mi 1</sort></p><p name="p">$s[1].hide</p>"#,
    );
    refused(
        r#"<setup><mathList name="k"><math hide>1</math><math>2</math></mathList></setup><p><sort name="s">$k[1] $k[2]</sort></p><p name="p">$s[1].hide</p>"#,
    );
    refused(
        r#"<p><sort name="s"><mathList><math hide>2</math> 3</mathList></sort></p><p name="p">$s[1].hide</p>"#,
    );
}

#[test]
fn an_entrys_hide_and_hidden_in_one_template_are_two_cells() {
    // Plans that differ only in what they read after the entry are not
    // one class.
    assert_eq!(
        shown(
            r#"<booleanInput name="h" prefill="true"/><setup><shuffle name="sh"><mathList hide="$h">1</mathList><number>7</number></shuffle></setup><p name="p"><boolean>$sh[1].hide or $sh[2].hide</boolean> <boolean>$sh[1].hidden or $sh[2].hidden</boolean></p>"#
        ),
        "false true"
    );
}

/// Every element's text the view draws in `<p>`s, hidden ones left out.
fn drawn(doenet: &str) -> String {
    use cells_core::api::{Child, Element, Tree};
    use cells_core::view::{DisplayFlags, View};
    fn show(root: &Tree, id: u32, out: &mut String) {
        let Some(el @ Element::Component { children, .. }) = root.elements.get(&id) else {
            return;
        };
        let el = serde_json::to_value(el).unwrap();
        let value = ["value", "latex", "text"]
            .iter()
            .find_map(|k| el.pointer(&format!("/properties/{k}")))
            .filter(|v| !v.is_null() && el["type"] != "p");
        if let Some(v) = value {
            out.push_str(&v.to_string().replace('"', ""));
            return;
        }
        for c in children {
            match c {
                Child::Element(c) => show(root, *c, out),
                Child::Text(t) => out.push_str(t),
            }
        }
    }
    let doc = load(doenet).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    let root = view.tree(&doc);
    let mut out = String::new();
    for c in &[Child::Element(root.root)] {
        if let Child::Element(c) = c {
            show(&root, *c, &mut out);
        }
    }
    out
}

/// LISTS-1.5: an entry hidden by its own `hide` is drawn nowhere: not in
/// its list, by a reference to the list, by index, nor through an extend
/// of it, unless the extend writes its own `hide` (#4278, #4378).
#[test]
fn a_hidden_entry_is_drawn_by_no_reference() {
    for (doenet, expect) in [
        (
            r#"<setup><math name="h" hide>1</math></setup><p><mathList name="l">$h 2</mathList>|$l|$l[1]|$l[2]</p>"#,
            "2|2||2",
        ),
        (
            r#"<p><sort name="l"><number hide>1</number><number>2</number></sort>|$l|$l[1]|$l[2]</p>"#,
            "2|2||2",
        ),
        (
            r#"<p><numberList name="l"><sort><number hide>1</number><number>2</number></sort></numberList>|$l|$l[1]|$l[2]</p>"#,
            "2|2||2",
        ),
        (
            r#"<p><mathList name="l"><mathList><math hide>1</math></mathList><math>2</math></mathList>|$l|$l[1]|$l[2]</p>"#,
            "2|2||2",
        ),
        (
            r#"<setup><mathList name="k"><math hide>1</math><math>2</math></mathList></setup><p><mathList name="l" extend="$k"/>|$l|$l[1]|$l[2]</p>"#,
            "2|2||2",
        ),
        (
            r#"<p><sort name="l"><math hide>1</math><math>2</math></sort>|<math extend="$l[1]"/>|<math extend="$l[1]" hide="false"/></p>"#,
            "2||1",
        ),
    ] {
        assert_eq!(drawn(doenet), expect, "{doenet}");
    }
}

/// INHERITANCE-2.4: a hidden list or group around the entry hides no
/// reference to it.
#[test]
fn what_is_around_an_entry_hides_no_reference_to_it() {
    for (doenet, expect) in [
        (
            r#"<p><mathList name="l" hide><math>1</math><math hide>2</math></mathList>|$l|$l[1]|$l[2]</p>"#,
            "||1|",
        ),
        (
            r#"<p><mathList name="l"><group hide><math>1</math></group><math>2</math></mathList>|$l|$l[1]</p>"#,
            "2|2|1",
        ),
        (
            r#"<p><mathList name="l"><group><math hide>1</math></group><math>2</math></mathList>|$l|$l[1]</p>"#,
            "2|2|",
        ),
    ] {
        assert_eq!(drawn(doenet), expect, "{doenet}");
    }
}

/// LISTS-2.7: an entry's `hidden` counts what is around its list, and its
/// `hide` and `hidden` are read through a group, a list or a sort written
/// in the list, and through an extend of the list.
#[test]
fn an_entrys_hidden_counts_all_around_it() {
    for (doenet, expect) in [
        (
            r#"<section hide><p><sort name="m"><number hide>2</number><number>1</number></sort></p></section><p name="p">$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#,
            "false true true true",
        ),
        (
            r#"<p><numberList name="m" hide><sort><number hide>2</number><number>1</number></sort></numberList></p><p name="p">$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#,
            "false true true true",
        ),
        (
            r#"<p><mathList name="m"><group hide><math>1</math></group><math>2</math></mathList></p><p name="p">$m[1].hide $m[1].hidden $m[2].hidden</p>"#,
            "false true false",
        ),
        (
            r#"<p><mathList name="m"><mathList><math>1</math><math hide>2</math></mathList><math>3</math></mathList></p><p name="p">$m[2].hide $m[2].hidden $m[3].hide</p>"#,
            "true true false",
        ),
        (
            r#"<p><mathList name="m"><mathList hide>1 2</mathList><math hide>3</math></mathList></p><p name="p">$m[2].hide $m[2].hidden $m[3].hide</p>"#,
            "false true true",
        ),
        (
            r#"<setup><mathList name="k"><math hide>1</math><math>2</math></mathList></setup><p><mathList name="m" extend="$k"/></p><p name="p">$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#,
            "true true false false",
        ),
    ] {
        assert_eq!(shown(doenet), expect, "{doenet}");
    }
}

/// An entry after text or a list whose count isn't read here is refused,
/// not read as another component's.
#[test]
fn an_entry_at_no_known_place_is_refused() {
    for doenet in [
        r#"<p><mathList name="m"><mathList>(1,2) 4</mathList><math hide>3</math></mathList> $m[2].hide</p>"#,
        r#"<setup><mathList name="j"><math hide>1</math></mathList></setup><p><mathList name="m" extend="$j"><math>5</math></mathList> $m[1].hide</p>"#,
    ] {
        let doc = load(doenet).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-path-too-deep"),
            "{doenet}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A point's coordinates are a value, drawn though the point is hidden
/// (#3944); a reference to a hidden label's text is hidden with it, and a
/// label of an empty `<m>` is empty (#4376).
#[test]
fn a_value_is_drawn_though_its_source_is_hidden_but_a_label_is_not() {
    for (doenet, expect) in [
        (
            r#"<graph><point name="P" hide>(1,2)</point></graph><p>[$P.x][$P]</p>"#,
            "[1][]",
        ),
        (
            r#"<textInput name="ti" labelIsName><label name="l" hide>T</label></textInput><p>[$ti.label][$l][$l.value]</p>"#,
            "[][][T]",
        ),
        (
            r#"<graph><point name="P" labelIsName><label><m></m></label></point></graph><p>[$P.label]</p>"#,
            "[]",
        ),
    ] {
        assert!(
            drawn(doenet).ends_with(expect),
            "{doenet}: {}",
            drawn(doenet)
        );
    }
}

/// ATTRIBUTES-1.1: a boolean attribute holding only a space is written
/// empty, read as not written with a warning (#4588); with no value it is
/// true.
#[test]
fn a_boolean_attribute_of_spaces_is_not_written() {
    assert_eq!(
        drawn(r#"<p hide=" ">a</p><p hide>b</p><p hide="">c</p>"#),
        "ac"
    );
    let doc = load(r#"<p hide=" ">a</p>"#).unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0072"));
}

/// A component `<moduleAttributes>` declares with one of `<module>`'s own
/// names keeps its default, with a warning at it (#4226).
#[test]
fn a_modules_own_attribute_name_declares_nothing() {
    for (name, written) in [("disabled", "false"), ("isResponse", "x"), ("asList", "x")] {
        let doc = load(&format!(
            r#"<setup><module name="m"><moduleAttributes><text name="{name}">d</text></moduleAttributes><p>[${name}]</p></module></setup><module name="c" copy="$m" {name}="{written}"/>"#
        ))
        .unwrap();
        let warned: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-w0075")
            .collect();
        assert_eq!(warned.len(), 1, "{name}: {:?}", doc.diagnostics());
    }
    assert_eq!(
        drawn(
            r#"<setup><module name="m"><moduleAttributes><text name="disabled">d</text></moduleAttributes><p>[$disabled]</p></module></setup><module copy="$m" disabled="x"/>"#
        ),
        "[d]"
    );
}

/// An iteration's component among a sort's or a shuffle's operands is
/// hidden where the repeat is, its own `hide` its own; the entry the run
/// puts first is read as such (LISTS-2.4, #4178).
#[test]
fn an_entry_from_a_hidden_repeat_is_hidden_and_has_its_own_hide() {
    let doc = |tag: &str, body: &str| {
        shown(&format!(
            r#"<p><{tag} name="m">{body}</{tag}></p><p name="p">$m[1]|$m[2]|$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#
        ))
    };
    let hidden_repeat = r#"<repeatForSequence length="2" hide valueName="v"><number>$v-5</number></repeatForSequence><number>2</number>"#;
    assert_eq!(doc("sort", hidden_repeat), "-4|-3|false true false true");
    let own = r#"<repeatForSequence length="1"><number hide>1</number></repeatForSequence><number>2</number>"#;
    assert_eq!(doc("sort", own), "1|2|true true false false");
    // A shuffle's entries are its operands in the order drawn: each
    // entry's hides are the operand's it shows.
    let s = doc(
        "shuffle",
        r#"<repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number>"#,
    );
    assert!(
        ["1|2|false true false false", "2|1|false false false true"].contains(&s.as_str()),
        "{s}"
    );
}

/// An entry a collect in a typed list gives, where its source says what
/// it gathers, is that component: shown by a reference, of no hide of its
/// own, and hidden where the collect is (INHERITANCE-2.4, #2982). One
/// whose component writes its own `hide` stays refused.
#[test]
fn an_entry_from_a_collect_in_a_list_is_hidden_where_the_collect_is() {
    let doc = |list: &str| {
        shown(&format!(
            r#"<setup><section name="s"><text>q</text></section></setup><p>{list}</p><p name="p">$m[1]|$m[2]|$m|$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#
        ))
    };
    assert_eq!(
        doc(r#"<textList name="m"><collect hide componentType="text" from="$s"/> r</textList>"#),
        "q|r|r|false true false false"
    );
    assert_eq!(
        doc(r#"<textList name="m"><collect componentType="text" from="$s"/> r</textList>"#),
        "q|r|q, r|false false false false"
    );
    assert_eq!(
        doc(r#"<textList name="m" hide><collect componentType="text" from="$s"/> r</textList>"#),
        "q|r||false true false true"
    );
    refused(
        r#"<setup><section name="s"><text hide>q</text></section></setup><p><textList name="m"><collect componentType="text" from="$s"/> r</textList></p><p name="p">$m[1].hide</p>"#,
    );
}
