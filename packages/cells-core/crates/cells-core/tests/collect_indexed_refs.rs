//! A collect gathers an indexed reference (`$l[$i]`) as it does a bare one,
//! while what the index names exists: a list's entry, a value in an
//! iteration, a coordinate, a collect's item (#5039; VALUES cases, tags
//! collect.md).

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn errors(doc: &Document) -> usize {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .count()
}

/// What a collect of `ty` from `$p`, which holds `refs` after `setup`,
/// shows, with how many it gathers.
fn gathered(setup: &str, refs: &str, ty: &str) -> String {
    let doc = load(&format!(
        r#"<setup>{setup}</setup><p name="p">{refs}</p>
           <p name="c"><collect name="k" from="$p" componentType="{ty}"/>|$k.numItems</p>"#
    ))
    .unwrap();
    text(&doc, "c")
}

const LIST: &str = r#"<list name="l" type="number">7 8</list>"#;

#[test]
fn an_entry_that_exists_is_gathered_and_one_past_the_end_is_not() {
    assert_eq!(gathered(LIST, "$l[2] $l[3] $l[1]", "number"), "8, 7|2");
    let values = format!(r#"{LIST}<number name="i">2</number><number name="j">3</number>"#);
    assert_eq!(
        gathered(&values, "$l[$i] $l[$j] $l[$i-1]", "number"),
        "8, 7|2"
    );
    let points = r#"<list name="l" type="point">(1,2) (3,4)</list>"#;
    assert_eq!(gathered(points, "$l[2] $l[3]", "point"), "(3, 4)|1");
    let polygon = r#"<polygon name="t" vertices="(0,0) (1,0) (0,1)"/>"#;
    assert_eq!(
        gathered(polygon, "$t.vertices[2] $t.vertices[7]", "point"),
        "(1, 0)|1"
    );
}

#[test]
fn what_an_iteration_a_pick_and_a_collect_hold_is_gathered() {
    let repeat = r#"<repeatForSequence name="r" to="2" valueName="v"><number name="k">$v</number></repeatForSequence>"#;
    assert_eq!(
        gathered(repeat, "$r[1].k $r[5].k $r[2]", "number"),
        "1, 2|2"
    );
    let select = r#"<select name="s" type="number" numToSelect="2" withReplacement>4</select>"#;
    assert_eq!(gathered(select, "$s[1] $s[3]", "number"), "4|1");
    let collect = r#"<group name="g"><number>1</number><number>2</number></group><collect name="k0" componentType="number" from="$g"/>"#;
    assert_eq!(gathered(collect, "$k0[2] $k0[9]", "number"), "2|1");
    // An iteration that holds an indexed reference of its own.
    let nested = format!(
        r#"<repeatForSequence name="r" to="2" valueName="v"><p>$l[$v]</p></repeatForSequence>{LIST}"#
    );
    assert_eq!(gathered(&nested, "$r[2]", "number"), "8|1");
}

#[test]
fn a_coordinate_and_an_entry_of_a_math_are_maths() {
    let setup = r#"<point name="P">(1,2)</point><point name="Q">(a,b)</point><math name="m">(3,4)</math><circle name="C" center="(6,7)"/>"#;
    let refs = "$P.x $Q.x $P[2] $m[2] $C.center.x";
    assert_eq!(gathered(setup, refs, "math"), "1, a, 2, 4, 6|5");
    // Each that is a number is one too (VALUES-1.8).
    assert_eq!(gathered(setup, refs, "number"), "1, 2, 4, 6|4");
}

#[test]
fn it_follows_the_index_and_what_it_indexes() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="3"/><mathInput name="n" prefill="2"/><mathInput name="m" prefill="3"/>
           <setup><list name="l"><math>1</math><math>2</math></list>
           <repeatForSequence name="r" to="$n" valueName="v"><math name="k">10$v</math></repeatForSequence>
           <list name="q" type="math" maxNumber="$m">4 5 6</list></setup>
           <p name="s">$l[$i]</p><p name="t">$r[3].k</p><p name="u">$q[3] $q[$i]</p>
           <p name="a"><collect name="c" from="$s" componentType="math"/>|$c.numItems</p>
           <p name="b"><collect name="d" from="$t" componentType="math"/>|$d.numItems</p>
           <p name="e"><collect name="f" from="$u" componentType="math"/>|$f.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), 0, "{:?}", doc.diagnostics());
    let all = |doc: &Document| ["a", "b", "e"].map(|n| text(doc, n));
    assert_eq!(all(&doc), ["|0", "|0", "6, 6|2"]);
    common::type_into(&mut doc, "i", "2");
    assert_eq!(all(&doc), ["2|1", "|0", "6, 5|2"]);
    common::type_into(&mut doc, "i", "3");
    assert_eq!(all(&doc), ["|0", "|0", "6, 6|2"]);
    common::type_into(&mut doc, "n", "4");
    assert_eq!(all(&doc), ["|0", "10 * 3|1", "6, 6|2"]);
    common::type_into(&mut doc, "n", "2");
    common::type_into(&mut doc, "m", "2");
    assert_eq!(all(&doc), ["|0", "|0", "|0"]);
}

#[test]
fn a_collect_that_would_gather_itself_is_a_loop() {
    for source in [
        r#"<p name="p">$c[1] <number>3</number></p><collect name="c" from="$p" componentType="number"/>"#,
        r#"<setup><list name="l" type="number">7 8</list><number name="i">$c.numItems</number></setup>
           <p name="p">$l[$i]</p><collect name="c" from="$p" componentType="number"/>"#,
    ] {
        let doc = load(source).unwrap();
        assert!(errors(&doc) > 0, "{source}");
    }
}

#[test]
fn one_past_the_end_at_the_load_is_gathered_once_the_index_reaches_it() {
    let mut doc = load(
        r#"<setup><list name="l"><math>1</math><math>2</math></list></setup><mathInput name="i" prefill="3"/>
        <section name="s">$l[$i]</section>
        <p name="p"><collect name="c" from="$s" componentType="math"/></p><p name="q">$c.numItems</p>"#,
    )
    .unwrap();
    let all = |doc: &Document| ["p", "q"].map(|n| text(doc, n));
    assert_eq!(all(&doc), ["", "0"]);
    common::type_into(&mut doc, "i", "2");
    assert_eq!(all(&doc), ["2", "1"]);
    common::type_into(&mut doc, "i", "3");
    assert_eq!(all(&doc), ["", "0"]);
}

#[test]
fn a_list_as_long_as_a_value_says_is_gathered_as_long_as_it_is() {
    let mut doc = load(
        r#"<mathInput name="m" prefill="1"/><setup><list name="q" type="number" maxNumber="$m">4 5 6</list></setup>
        <p name="s">$q</p><p name="t">$q[2]</p>
        <p name="p"><collect from="$s" componentType="number"/></p><p name="u"><collect from="$t" componentType="number"/></p>"#,
    )
    .unwrap();
    let all = |doc: &Document| ["p", "u"].map(|n| text(doc, n));
    assert_eq!(all(&doc), ["4", ""]);
    common::type_into(&mut doc, "m", "2");
    assert_eq!(all(&doc), ["4, 5", "5"]);
    common::type_into(&mut doc, "m", "1");
    assert_eq!(all(&doc), ["4", ""]);
}
