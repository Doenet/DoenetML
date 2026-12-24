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
    // A repeat's items, a collection's, a bare input's value, an indexed
    // reference, and a typed list of elements and text.
    refused(
        r#"<p><sort name="s"><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></sort></p><p name="p">$s[1].hide</p>"#,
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
