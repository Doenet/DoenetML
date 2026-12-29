//! A list of a repeat whose iterations each hold a list (#3853): made by
//! extend or copy, of a count the DoenetML fixes, the list holds their
//! entries (LISTS-2.5), as `$r[1] $r[2]` reads them. Written in the list,
//! the reference is a list of lists, an error at it (LISTS-2.11), also of
//! iterations each holding only a reference to a list, not a count of
//! iterations beside the entries shown.

use cells_core::testing::test_utils::load;
mod common;

const SETUP: &str = r#"<setup><list name="x">1 2 3</list><repeat name="rr" for="1 2" valueName="v">$x</repeat><repeat name="r2" for="1 2" valueName="v"><list>1 2</list></repeat></setup>"#;

fn codes(doc: &cells_core::Document) -> Vec<&'static str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_list_of_iterations_of_a_list_reference_is_refused() {
    let doc = load(&format!(
        r#"{SETUP}<p name="p"><list name="e">$rr</list>|$e.numItems</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "＿|1");
    assert!(
        codes(&doc).contains(&"cells-list-of-lists"),
        "{:?}",
        codes(&doc)
    );
}

#[test]
fn written_in_it_iterations_each_holding_a_written_list_are_refused() {
    let doc = load(&format!(
        r#"{SETUP}<p name="p"><list name="e">$r2</list>|$e.numItems</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "＿|1");
    assert!(
        codes(&doc).contains(&"cells-list-of-lists"),
        "{:?}",
        codes(&doc)
    );
}

#[test]
fn made_by_extend_or_copy_it_is_their_entries() {
    for attr in ["extend", "copy"] {
        let doc = load(&format!(
            r#"{SETUP}<p name="p"><list name="e" {attr}="$rr"/>|$e.numItems|$e[5]</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), "1, 2, 3, 1, 2, 3|6|2", "{attr}");
        assert!(codes(&doc).is_empty(), "{attr}: {:?}", codes(&doc));
    }
}

#[test]
fn of_iterations_a_value_counts_it_stays_an_error() {
    let doc = load(r#"<number name="n">2</number><repeatForSequence name="rd" from="1" to="$n"><list>1 2</list></repeatForSequence><p name="p"><list name="e" extend="$rd"/></p>"#).unwrap();
    assert!(
        codes(&doc).contains(&"cells-list-of-lists"),
        "{:?}",
        codes(&doc)
    );
}

#[test]
fn each_iteration_by_its_index_is_its_entries() {
    let doc = load(&format!(
        r#"{SETUP}<p name="p"><list name="e">$rr[1] $rr[2]</list>|$e.numItems|$e[5]</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "1, 2, 3, 1, 2, 3|6|2");
}
