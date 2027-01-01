//! A group of one conditional with no else is no item of a list, a sum or a
//! count while it shows nothing, as the conditional itself is (LISTS-2.4,
//! CHOICES-1.8, #4457). Its hidden value was added to a sum.

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

#[test]
fn it_is_no_item_while_it_shows_nothing() {
    let group = r#"<group name="g"><conditionalContent condition="$b"><math>5</math></conditionalContent></group>"#;
    let written = group.replace(r#" name="g""#, "");
    for (setup, item) in [
        (group.to_string(), "$g"),
        (format!(r#"{group}<group name="h">$g</group>"#), "$h"),
        (String::new(), written.as_str()),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><setup>{setup}</setup>
            <p name="p"><sum>{item} 3</sum>|<list name="l">{item} 3</list>|$l.numItems|<max>{item} 3</max>|<sum>{item}</sum>|<list name="k">{item}</list>|$k.numItems</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3|3|1|3|0||0", "{item}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "8|5, 3|2|5|5|5|1", "{item}");
    }
}

/// Nor is a conditional in a case of another, while either shows nothing, and
/// what a conditional shows is none of a list's items where it has several
/// cases and shows none.
#[test]
fn a_conditional_in_a_case_is_no_item_while_either_shows_nothing() {
    let nested = |name: &str| {
        format!(
            r#"<conditionalContent{name} condition="$d"><conditionalContent condition="$b"><math>5</math></conditionalContent></conditionalContent>"#
        )
    };
    for (setup, item) in [
        (nested(r#" name="c""#), "$c".to_string()),
        (String::new(), nested("")),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><booleanInput name="d"/><setup>{setup}</setup>
            <p name="p"><sum>{item} 3</sum>|<list name="l">{item} 3</list>|$l.numItems|<list name="k">{item}</list>|$k.numItems</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3|3|1||0", "{item}");
        set(&mut doc, "d", "value", 1.0);
        assert_eq!(text(&doc, "p"), "3|3|1||0", "{item}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "8|5, 3|2|5|1", "{item}");
    }
    let doc = load(
        r#"<booleanInput name="d"/><conditionalContent name="c"><case condition="$d"><list>1 2</list></case><case condition="$d"><math>5</math></case></conditionalContent><p name="p"><list name="l">$c 3</list>|$l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|1");
}

/// So where the group holds a reference to the conditional.
#[test]
fn a_group_of_a_reference_to_one() {
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><conditionalContent name="k" condition="$b"><number>5</number></conditionalContent></setup>
        <p name="p"><sum><group>$k</group> 3</sum>|<list><group>$k</group> 3</list>|<sort><group>$k</group> 3</sort>|<max><group>$k</group> 3</max>|<sum><group><group>$k</group></group> 3</sum></p>"#,
    )
    .unwrap();
    for (b, shown) in [
        (0.0, "3|3|3|3|3"),
        (1.0, "8|5, 3|3, 5|5|8"),
        (0.0, "3|3|3|3|3"),
    ] {
        common::set(&mut doc, "b", "value", b);
        assert_eq!(common::text(&doc, "p"), shown, "{b}");
    }
}

/// A group of a reference to a text is that text, whose number a sum reads
/// (LISTS-2.4): it read the text's place among the document's texts.
#[test]
fn a_group_of_a_reference_to_a_text() {
    let mut doc = load(
        r#"<text name="k">5</text><textInput name="i" prefill="7"/>
        <p name="p"><sum><group>$k</group> 3</sum>|<max><group>$i</group> 3</max>|<mean><group>$k</group> 3</mean></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "8|7|4");
    let value = doc.typed_text("9");
    common::set(&mut doc, "i", "value", value);
    assert_eq!(common::text(&doc, "p"), "8|9|4");
}

/// A group of a reference to a boolean is that boolean, which is no number
/// (VALUES-1.4): it counted as 0 or 1, with nothing said.
#[test]
fn a_group_of_a_reference_to_a_boolean() {
    let doc = load(
        r#"<boolean name="k">true</boolean><p name="p"><sum><group>$k</group> 3</sum></p><p name="q"><sum>$k 3</sum></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), common::text(&doc, "q"));
    let mixes = doc.diagnostics();
    assert_eq!(mixes.iter().filter(|d| d.code == "doenet-w0203").count(), 2);
}

/// A point or a vector shown at times is no operand and no item of a list of
/// maths while it isn't (CHOICES-1.8): it was a tuple of blanks.
#[test]
fn a_point_or_a_vector_shown_at_times() {
    for tag in ["point", "vector"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><setup><conditionalContent name="k" condition="$b"><{tag}>(1,2)</{tag}></conditionalContent></setup>
            <p name="p"><sum>$k (1,1)</sum>|<mean><group>$k</group> (1,1)</mean>|<list type="math">$k (3,4)</list>|<count>$k 1</count>|<product>$k 2</product></p>"#,
        ))
        .unwrap();
        for (b, shown) in [
            (0.0, "(1, 1)|(1, 1)/1|(3, 4)|1|2"),
            (
                1.0,
                "(1, 2) + (1, 1)|((1, 2) + (1, 1))/2|(1, 2), (3, 4)|2|(1, 2) * 2",
            ),
            (0.0, "(1, 1)|(1, 1)/1|(3, 4)|1|2"),
        ] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "p"), shown, "{tag} {b}");
        }
    }
}

/// A group of a point shown at times in a list of points likewise: the list
/// showed it always. So did a list of vectors one shown at times, which has no
/// live length: an error.
#[test]
fn a_group_of_a_point_in_a_list_of_points() {
    for group in [
        "<group>$k</group>",
        r#"<group><conditionalContent condition="$b"><point>(1,2)</point></conditionalContent></group>"#,
        "$g",
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><setup><conditionalContent name="k" condition="$b"><point>(1,2)</point></conditionalContent><group name="g">$k</group></setup>
            <p name="p"><list>{group} (3,4)</list></p>"#,
        ))
        .unwrap();
        for (b, shown) in [(0.0, "(3, 4)"), (1.0, "(1, 2), (3, 4)"), (0.0, "(3, 4)")] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "p"), shown, "{group} {b}");
        }
    }
    let doc = load(
        r#"<booleanInput name="b"/><p name="p"><list><conditionalContent condition="$b"><vector>(1,2)</vector></conditionalContent></list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
}

/// A sort or a shuffle of points has none of one not shown, and its items by
/// an index are points: it had a blank one last.
#[test]
fn a_sort_of_a_point_shown_at_times() {
    for tag in ["sort", "shuffle"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><setup><conditionalContent name="k" condition="$b"><point>(1,2)</point></conditionalContent></setup>
            <graph><{tag} name="s">$k <point>(0,1)</point></{tag}></graph><p name="p">$s</p><p name="n">$s.numItems</p><p name="q"><sort>$k (0,1)</sort></p><p name="x">$s[1].x</p>"#,
        ))
        .unwrap();
        for (b, n, sorted) in [(0.0, "1", "(0, 1)"), (1.0, "2", "(0, 1), (1, 2)")] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "n"), n, "{tag} {b}");
            assert_eq!(text(&doc, "q"), sorted, "{tag} {b}");
            if b == 0.0 {
                assert_eq!(text(&doc, "p"), "(0, 1)", "{tag}");
                assert_eq!(text(&doc, "x"), "0", "{tag}");
            }
        }
    }
}

/// An option of a select that holds only a conditional with no else: how many
/// items it is can't be told when the DoenetML is read, so it is an error; its
/// value was an item always.
#[test]
fn an_option_that_may_show_nothing() {
    let select = |more: &str| {
        format!(
            r#"<booleanInput name="b"/><p name="p"><sum><select><option><conditionalContent><case condition="$b"><number>5</number></case>{more}</conditionalContent></option></select> 3</sum></p>"#
        )
    };
    let doc = load(&select("")).unwrap();
    assert_eq!(text(&doc, "p"), "");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
    let doc = load(&select("<else><number>6</number></else>")).unwrap();
    assert_eq!(text(&doc, "p"), "9");
}
