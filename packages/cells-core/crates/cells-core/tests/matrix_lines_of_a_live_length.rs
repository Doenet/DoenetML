//! A row or a column of a matrix holds as many entries as a collection in it
//! has as the document runs, the shorter lines filled out (LISTS-2.2, #5988).
use cells_core::testing::test_utils::load;
mod common;
use common::{set, text, type_into};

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

#[test]
fn a_row_read_by_name_has_the_entries_its_matrix_shows() {
    let mut doc = load(
        r#"<mathInput name="n">2</mathInput><matrix name="M"><row name="r"><sequence length="$n"/> 5</row></matrix>
        <p name="p">$r|<list>$r 9</list>|<sum>$r</sum>|$r.numComponents|$r[3]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2, 5|1, 2, 5, 9|8|3|5");
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(text(&doc, "p"), "1, 2, 3, 5|1, 2, 3, 5, 9|11|4|3");
}

#[test]
fn a_copy_follows_the_count_and_keeps_its_own_change() {
    let mut doc = load(
        r#"<mathInput name="n">2</mathInput><matrix name="M"><row><sequence length="$n"/> 5</row><row>7 8</row></matrix>
        <matrix copy="$M" name="K"/><matrix extend="$M" name="E"/>
        <mathInput name="a">$K[1][3]</mathInput><mathInput name="b">$K[2][1]</mathInput><mathInput name="c">$E[1][3]</mathInput>
        <p name="p">$M|$K|$E</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "[[1, 2, 5], [7, 8, 0]]|[[1, 2, 5], [7, 8, 0]]|[[1, 2, 5], [7, 8, 0]]"
    );
    // A change to an entry after the sequence, and to one of the other row.
    type_into(&mut doc, "a", "11");
    type_into(&mut doc, "b", "12");
    type_into(&mut doc, "c", "13");
    assert_eq!(
        text(&doc, "p"),
        "[[1, 2, 13], [7, 8, 0]]|[[1, 2, 11], [12, 8, 0]]|[[1, 2, 13], [7, 8, 0]]"
    );
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(
        text(&doc, "p"),
        "[[1, 2, 3, 13], [7, 8, 0, 0]]|[[1, 2, 3, 11], [12, 8, 0, 0]]|[[1, 2, 3, 13], [7, 8, 0, 0]]"
    );
}

#[test]
fn a_row_in_a_case_has_as_many_entries_as_its_sequence() {
    let mut doc = load(
        r#"<mathInput name="n">2</mathInput><matrix name="M"><conditionalContent><case condition="$n > 1"><row><sequence length="$n"/> 5</row></case><else><row>1</row></else></conditionalContent><row>7 8</row></matrix>
        <matrix copy="$M" name="K"/><p name="p">$M|$K</p>"#,
    )
    .unwrap();
    let both = |one: &str| format!("{one}|{one}");
    assert_eq!(text(&doc, "p"), both("[[1, 2, 5], [7, 8, 0]]"));
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(text(&doc, "p"), both("[[1, 2, 3, 5], [7, 8, 0, 0]]"));
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(text(&doc, "p"), both("[[1, 0], [7, 8]]"));
}

#[test]
fn a_row_named_in_a_case_shows_its_entries() {
    let mut doc = load(
        r#"<mathInput name="n">2</mathInput><conditionalContent name="c"><case condition="$n > 2"><matrix><row name="r">1 5 7</row></matrix></case><else><matrix><row name="r">1 5</row></matrix></else></conditionalContent>
        <conditionalContent name="d" condition="$n > 0"><matrix><row name="r"><sequence length="$n"/> 5</row></matrix></conditionalContent>
        <p name="p">$c.r</p><p name="q">$d.r</p>"#,
    )
    .unwrap();
    assert_eq!((&*text(&doc, "p"), &*text(&doc, "q")), ("1, 5", "1, 2, 5"));
    set(&mut doc, "n", "value", 3.0);
    assert_eq!(
        (&*text(&doc, "p"), &*text(&doc, "q")),
        ("1, 5, 7", "1, 2, 3, 5")
    );
}
