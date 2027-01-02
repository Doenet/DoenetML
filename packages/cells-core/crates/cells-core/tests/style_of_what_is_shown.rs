//! The style of what shows something else: a reference, an extend, an entry
//! of a list and what a collect gathers take what their source writes, then
//! what the list or the collect does, then that of where they sit
//! (INHERITANCE-1.5, 1.7, 2.4, LISTS-1.5).

use cells_core::testing::test_utils::{load, load_unpruned};

/// The style of each of `names` is the one beside it: drawn whether or not
/// anything reads it, as told, in a pruned load as in a whole one.
fn styles(source: &str, names: &[(&str, f64)]) {
    let told: String = names
        .iter()
        .enumerate()
        .map(|(i, (n, _))| format!("<number name=\"told{i}\">${n}.styleNumber</number>"))
        .collect();
    let read = format!("{source}{told}");
    for (doc, shown) in [
        (load(source).unwrap(), false),
        (load(&read).unwrap(), true),
        (load_unpruned(&read).unwrap(), true),
    ] {
        for (i, &(name, style)) in names.iter().enumerate() {
            if let Some(c) = doc.resolve_path(name) {
                assert_eq!(doc.style_number(c).0, style, "{name} drawn, {source}");
            }
            if shown {
                let told = doc.value(&format!("told{i}"), "value").unwrap();
                assert_eq!(told, style, "{name} told, {source}");
            }
        }
    }
}

#[test]
fn a_zero_around_a_graphical_object_stops_there() {
    styles(
        r#"<div styleNumber="2"><p><group styleNumber="0"><point name="P"/> <text name="t">a</text></group></p>
<graph styleNumber="0"><point name="Q"/></graph><p styleNumber="0"><point name="R"/></p><p><group><point name="S"/></group></p></div>"#,
        &[("P", 1.0), ("t", 0.0), ("Q", 1.0), ("R", 1.0), ("S", 2.0)],
    );
}

#[test]
fn an_extend_takes_what_its_source_writes_wherever_that_is() {
    styles(
        r#"<p name="r"><em styleNumber="4"><text name="n">1</text></em></p><p name="e" extend="$r" styleNumber="5"/>"#,
        &[("e.n", 4.0)],
    );
    styles(
        r#"<number name="sn">4</number><repeatForSequence name="r" length="2" valueName="v"><p><number name="m" styleNumber="$sn">1</number></p></repeatForSequence>
<p styleNumber="3"><number name="x" extend="$r[1].m"/></p>"#,
        &[("x", 4.0)],
    );
    // One in a copied module, whose style names what was copied with it.
    styles(
        r#"<module name="b"><moduleAttributes><number name="color">2</number></moduleAttributes><p><text name="c" styleNumber="$color">hi</text></p></module>
<module name="m" copy="$b" color="4"/><p><text name="x" extend="$m.c"/></p>"#,
        &[("x", 4.0)],
    );
}

#[test]
fn an_extend_of_an_entry_takes_what_the_entry_or_its_list_writes() {
    styles(
        r#"<graph styleNumber="5"><point name="Q" styleNumber="4">(1,3)</point>
<list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point>$Q</list>
<list name="k" type="point" styleNumber="7"><point>(3,4)</point></list></graph>
<graph><point name="A" extend="$l[1]"/><point name="B" extend="$l[2]"/><point name="C" extend="$l[3]"/><point name="D" extend="$k[1]"/></graph>
<graph styleNumber="6"><point name="E" extend="$l[2]"/></graph>"#,
        &[("A", 3.0), ("B", 1.0), ("C", 4.0), ("D", 7.0), ("E", 6.0)],
    );
}

#[test]
fn a_collect_styles_what_writes_no_style_and_is_in_no_styled_list() {
    styles(
        r#"<setup><point name="A" styleNumber="3">(1,2)</point><point name="B">(1,2)</point></setup>
<graph name="g" styleNumber="4">$A $B <point extend="$A"/><point>(3,4)</point><group styleNumber="6"><point>(1,1)</point></group>
<list type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><list type="point" styleNumber="7"><point>(3,4)</point></list></graph>
<setup><collect name="c" from="$g" componentType="point" styleNumber="2"/></setup>"#,
        &[
            ("c[1]", 3.0),
            ("c[2]", 2.0),
            ("c[3]", 3.0),
            ("c[4]", 2.0),
            ("c[5]", 2.0),
            ("c[6]", 3.0),
            ("c[7]", 2.0),
            ("c[8]", 7.0),
        ],
    );
}

#[test]
fn a_row_for_a_reference_takes_the_style_of_its_list() {
    styles(
        r#"<setup><point name="B">(1,2)</point></setup>
<graph styleNumber="6"><list name="l" type="point" styleNumber="7">$B (3,4)</list></graph>"#,
        &[("l[1]", 7.0), ("l[2]", 7.0)],
    );
}
