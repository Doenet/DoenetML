//! A list of a repeat whose iterations each hold only a reference to a list
//! would make a list of lists: an error at the reference, as for one whose
//! iterations hold a written list (LISTS-2.11), not a count of iterations
//! beside the entries shown (#3853).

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
fn as_one_of_written_lists_is() {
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
fn each_iteration_by_its_index_is_its_entries() {
    let doc = load(&format!(
        r#"{SETUP}<p name="p"><list name="e">$rr[1] $rr[2]</list>|$e.numItems|$e[5]</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "1, 2, 3, 1, 2, 3|6|2");
}
