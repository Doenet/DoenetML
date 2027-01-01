//! References in what owns them, and entries a tag generates: a matrix's
//! rows by reference (matrix.entries, #5861), a choice named among a
//! choice input's choices (choiceInput.choice-reference, #5866), and the
//! entries of a sequence `fixed="false"` lets change (sequence.written-entry,
//! INHERITANCE-2.3, #5863).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text, type_into};

#[test]
fn a_matrix_has_the_rows_it_names() {
    for (doenet, want, warned) in [
        (
            r#"<p name="p"><matrix><setup><row name="s">1 2</row></setup>$s</matrix></p>"#,
            "[[1, 2]]",
            false,
        ),
        (
            r#"<p name="p"><matrix><setup><column name="q">1 2</column></setup>$q<column>3 4</column></matrix></p>"#,
            "[[1, 3], [2, 4]]",
            false,
        ),
        (
            r#"<matrix><row name="r">1 2</row><row>3 4</row></matrix><p name="p"><matrix>$r<row>5 6</row></matrix><matrix>$r</matrix></p>"#,
            "[[1, 2], [5, 6]][[1, 2]]",
            false,
        ),
        (
            r#"<setup><row name="r"><cell>1</cell></row></setup><p name="p"><matrix>$r<row>3 4</row></matrix></p>"#,
            "[[3, 4]]",
            true,
        ),
        (
            r#"<tabular><row name="r"><cell>1</cell></row></tabular><p name="p"><matrix>$r<row>3 4</row></matrix></p>"#,
            "[[3, 4]]",
            true,
        ),
    ] {
        let doc = load(doenet).unwrap();
        assert_eq!(text(&doc, "p"), want, "{doenet}");
        let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        let expected: &[&str] = if warned { &["doenet-w0107"] } else { &[] };
        assert_eq!(codes, expected, "{doenet}");
    }
}

#[test]
fn a_choice_named_among_choices_leaves_the_values_maths() {
    let doc = load(
        r#"<setup><choice name="c">dog</choice></setup><choiceInput name="a" preselectChoice="1"><choice><math>(1,2)</math></choice>$c</choiceInput><p name="p"><point extend="$a"/> <point extend="$a.selectedValue"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2) (1, 2)");
}

#[test]
fn an_entry_takes_a_change_where_fixed_false_is_written() {
    let src = r#"<p name="p"><sequence name="l" type="letters" length="3" fixed="false"/>|<sequence name="m" type="math" from="x" length="2" fixed="false"/></p>
        <group fixed="false"><p name="q"><sequence name="g" length="2"/>|<sequence name="h" type="letters" length="2"/>|<sequence name="k" length="2" fixed/></p></group>
        <textInput name="i1" bindValueTo="$l[1]"/><mathInput name="i2" bindValueTo="$l[2].math"/><mathInput name="i3" bindValueTo="$l[3].number"/><mathInput name="i4" bindValueTo="$m[2]"/><mathInput name="i5" bindValueTo="$g[1]"/><textInput name="i6" bindValueTo="$h[2]"/><mathInput name="i7" bindValueTo="$k[1]"/>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "a, b, c|x, x + 1");
    assert_eq!(text(&doc, "q"), "1, 2|a, b|1, 2");
    for (input, typed) in [("i1", "q"), ("i6", "r")] {
        let id = doc.typed_text(typed);
        set(&mut doc, input, "value", id);
    }
    type_into(&mut doc, "i2", "z");
    set(&mut doc, "i3", "value", 7.0);
    type_into(&mut doc, "i4", "t^3");
    set(&mut doc, "i5", "value", 9.0);
    set(&mut doc, "i7", "value", 9.0);
    let mut again = load(src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    for doc in [&doc, &again] {
        assert_eq!(text(doc, "p"), "q, z, 7|x, t³");
        assert_eq!(text(doc, "q"), "9, 2|a, r|1, 2");
    }
}
