//! What a selection reads from elsewhere: its excludes and its
//! combinations, from lists, texts and numbers (#3892).

/// A combination or an exclude read from a list's entries or a text is
/// the numbers it holds (#3892): `($ec)` and `$ec` of `<list>1 2</list>`
/// leave `2, 1` alone, and `exclude="$ec"` of `<list>1 3</list>` leaves 2.
#[test]
fn combinations_and_excludes_read_from_a_list_are_its_numbers() {
    for seed in 0..8 {
        let doc = cells_core::testing::test_utils::load_with_seed(
            r#"<list name="ec">1 2</list><list name="ex">1 3</list><text name="t1">1</text>
               <p name="a"><selectFromSequence from="1" to="2" numToSelect="2" excludeCombinations="($ec)"/></p>
               <p name="b"><selectFromSequence from="1" to="2" numToSelect="2" excludeCombinations="$ec"/></p>
               <p name="c"><selectFromSequence from="1" to="2" numToSelect="2" excludeCombinations="($t1 2)"/></p>
               <p name="d"><selectFromSequence from="1" to="3" exclude="$ex"/></p>"#,
            seed,
        )
        .unwrap();
        let shows = |name| doc.rendered_text(doc.resolve_path(name).unwrap());
        assert_eq!(shows("a"), "2, 1", "seed {seed}");
        assert_eq!(shows("b"), "2, 1", "seed {seed}");
        assert_eq!(shows("c"), "2, 1", "seed {seed}");
        assert_eq!(shows("d"), "2", "seed {seed}");
    }
}
