//! Repeats, lists, selects and samplers: what sweep 7's triage of the
//! parity tests fixed, by what a component shows (ADR 0108).

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

/// The text `name` shows.
fn text(doc: &Document, name: &str) -> String {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no component {name}"));
    doc.rendered_text(c).trim().to_string()
}

/// Write `value` to `name`'s `prop`.
fn set(doc: &mut Document, name: &str, prop: &str, value: f64) {
    let c = doc.resolve_path(name).expect("a component");
    let cell = doc.prop_cells(c, prop).expect("a prop")[0];
    doc.request(&[Request { cell, value }]);
}

#[test]
fn a_collect_hides_a_hidden_originals_copy_unless_its_hide_says_not() {
    let doc = load(
        r#"<p name="p1"><text hide>secret</text><text>public</text></p>
           <p name="p2">Hidden: <collect componentType="text" from="$p1"/></p>
           <p name="p3">Shown: <collect componentType="text" from="$p1" hide="false"/></p>
           <p name="p4">None: <collect componentType="text" from="$p1" hide/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p2"), "Hidden: public");
    assert_eq!(text(&doc, "p3"), "Shown: secret, public");
    assert_eq!(text(&doc, "p4"), "None:");
}

#[test]
fn a_collects_hide_follows_a_reference() {
    let mut doc = load(
        r#"<p name="p1"><text>a</text><text>b</text></p>
           <booleanInput name="h"><label>h</label></booleanInput>
           <p name="p2">c: <collect componentType="text" from="$p1" hide="$h"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p2"), "c: a, b");
    set(&mut doc, "h", "value", 1.0);
    assert_eq!(text(&doc, "p2"), "c:");
}

#[test]
fn a_collect_gathers_at_most_its_max_number() {
    let doc = load(
        r#"<group name="g"><number>1</number><number>2</number><number>3</number></group>
           <p name="p1"><collect name="c" componentType="number" from="$g" maxNumber="2"/></p>
           <p name="p2"><collect name="c2" componentType="number" from="$g"/></p>
           <p name="p3">[$c.numItems] [$c2.numItems]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "1, 2");
    assert_eq!(text(&doc, "p2"), "1, 2, 3");
    // Its `maxNumber` is an attribute, not a property (LISTS-2.3).
    assert_eq!(text(&doc, "p3"), "[2] [3]");
}

#[test]
fn a_count_of_a_repeat_or_a_collect_counts_its_items() {
    let mut doc = load(
        r#"<numberInput name="n" value="3"/>
           <repeatForSequence from="1" to="$n" indexName="i" name="Ps">
             <setup><number name="m">$i</number></setup>
             <point name="P">($m,0)</point>
           </repeatForSequence>
           <group name="g"><number>1</number><number>2</number></group>
           <collect name="c" componentType="number" from="$g"/>
           <p name="p"><count name="k">$Ps</count> <count>$Ps 7 $c</count></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 6");
    set(&mut doc, "n", "value", 5.0);
    assert_eq!(text(&doc, "p"), "5 8");
}

#[test]
fn index_operators_compare_texts_as_text_and_booleans_false_first() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput>
           <p name="p1"><argMax type="text">pear apple fig</argMax></p>
           <p name="p2"><searchSorted type="text" target="b">2 10</searchSorted></p>
           <p name="p3"><indexOf type="boolean" target="$b">false true false</indexOf></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "1");
    assert_eq!(text(&doc, "p2"), "0");
    assert_eq!(text(&doc, "p3"), "1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p3"), "2");
}

/// A count of nothing is 0, written or an empty list (LISTS-2.11,
/// count.items); a count of an empty list and a value counts the value.
#[test]
fn a_count_of_nothing_is_0() {
    for (src, shows) in [
        (
            r#"<list name="e" type="number"/><p name="c"><count>$e</count></p>"#,
            "0",
        ),
        (r#"<p name="c"><count></count></p>"#, "0"),
        (
            r#"<list name="e" type="number"/><p name="c"><count>$e 3</count></p>"#,
            "1",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(text(&doc, "c"), shows, "{src}");
    }
}
