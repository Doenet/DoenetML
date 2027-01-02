//! A row or a column of a matrix holds as many entries as a collection in it
//! has as the document runs, the shorter lines filled out (LISTS-2.2, #5988).
use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

#[test]
fn a_row_has_as_many_entries_as_its_sequence() {
    let mut doc = load(
        r#"<mathInput name="n">2</mathInput><matrix name="M"><row name="r"><sequence length="$n"/> 5</row><row>7 8</row></matrix>
        <matrix name="N" numColumns="4">$r</matrix><matrix name="C"><column><sequence length="$n"/></column><column>x</column></matrix>
        <matrix name="R"><repeat for="1 2"><row><sequence length="$n"/></row></repeat></matrix>
        <p name="p">$M|$N|$C|$R</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "[[1, 2, 5], [7, 8, 0]]|[[1, 2, 5, 0]]|[[1, x], [2, 0]]|[[1, 2], [1, 2]]"
    );
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(
        text(&doc, "p"),
        "[[1, 5], [7, 8]]|[[1, 5, 0, 0]]|[[1, x]]|[[1], [1]]"
    );
}
