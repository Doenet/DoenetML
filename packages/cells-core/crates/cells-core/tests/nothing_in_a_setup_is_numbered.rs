//! What a `<setup>` holds is numbered apart from what is shown, however deep
//! it is in it, and what is made from it is numbered where it is shown
//! (PROPERTIES-2.4, #5914).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};

const ROW: &str = "<title>D</title><tabular><row><cell>1</cell></row></tabular>";

/// The paragraph `q` of `source`, `TABLE` in it for a table's children, as
/// both loads show it.
fn shown(source: &str) -> String {
    let source = source.replace("TABLE", ROW);
    let full = common::text(&load_unpruned(&source).unwrap(), "q");
    let pruned = common::text(&load(&source).unwrap(), "q");
    assert_eq!(full, pruned, "{source}");
    full
}

#[test]
fn a_reference_to_what_a_setup_holds_is_numbered_where_it_is_shown() {
    assert_eq!(
        shown(
            r#"<setup><table name="t">TABLE</table><men name="e">x</men></setup>
               <table name="a">TABLE</table><table extend="$t" name="b"/><table name="c">TABLE</table>
               <men name="f">y</men><men extend="$e" name="g"/><men name="h">z</men>
               <p name="q">$a.tableEnumeration $b.tableEnumeration $c.tableEnumeration $f.equationTag $g.equationTag $h.equationTag</p>"#
        ),
        "1 2 3 1 2 3"
    );
}

#[test]
fn the_name_drawn_counts_nothing_in_a_setup() {
    let doc = load_unpruned(
        r#"<booleanInput name="b"/><setup><conditionalContent><case condition="$b"><figure name="s"><caption>a</caption></figure></case><else><figure name="u"/></else></conditionalContent><figure name="v"/><footnote>n</footnote></setup>
           <figure name="z"><caption>b</caption></figure><p>a<footnote name="f">b</footnote></p>"#,
    )
    .unwrap();
    let drawn = |name: &str| doc.counter_number(doc.resolve_path(name).unwrap());
    assert_eq!(
        (drawn("z"), drawn("f"), drawn("v")),
        (Some(1), Some(1), Some(2))
    );
    // Nor is it drawn again when a case in the setup switches.
    let reads = doc.counter_reads(doc.resolve_path("z").unwrap());
    assert_eq!(reads.len(), 1);
}

#[test]
fn a_setup_in_a_case_or_a_repeat_counts_nothing() {
    assert_eq!(
        shown(
            r#"<booleanInput name="b" prefill="true"/>
               <conditionalContent><case condition="$b"><setup><men>x</men></setup><men name="e">y</men></case></conditionalContent>
               <repeatForSequence length="2"><setup><men>w</men><footnote>n</footnote></setup><men>v</men></repeatForSequence>
               <men name="z">y</men><p>a<footnote name="f">b</footnote></p>
               <p name="q">$z.equationTag $f.footnoteTag</p>"#
        ),
        "4 1"
    );
}
