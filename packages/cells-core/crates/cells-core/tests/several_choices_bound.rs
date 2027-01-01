//! Choice inputs with `selectMultiple` bound to each other hold the same
//! choices (choiceInput.bind, #5965).

mod common;
use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn what_is_chosen_or_unchosen_in_one_is_in_the_others() {
    let choices = "<choice>red</choice><choice>blue</choice>";
    for shuffled in ["", "shuffleOrder"] {
        let mut doc = load(&format!(
            r#"<choiceInput name="c" selectMultiple {shuffled}>{choices}</choiceInput>
            <choiceInput name="d" selectMultiple bindValueTo="$c">{choices}</choiceInput>
            <choiceInput name="e" selectMultiple bindValueTo="$c.selectedValues">{choices}</choiceInput>
            <p name="p">$c.numValues|$d.selectedIndices|$e.selectedIndices</p>"#
        ))
        .unwrap();
        let codes: Vec<&str> = (doc.diagnostics().iter()).map(|d| d.code).collect();
        assert!(codes.iter().all(|c| *c == "doenet-a0003"), "{codes:?}");
        assert_eq!(text(&doc, "p"), "0||");
        for (at, chosen, shows) in [
            ("c", &[1.0, 2.0][..], "2|1, 2|1, 2"),
            ("d", &[2.0], "1|2|2"),
            ("d", &[], "0||"),
            ("e", &[1.0], "1|1|1"),
            ("e", &[], "0||"),
            ("d", &[1.0], "1|1|1"),
            ("c", &[], "0||"),
            ("e", &[1.0, 2.0], "2|1, 2|1, 2"),
            ("e", &[2.0], "1|2|2"),
        ] {
            let id = doc.resolve_path(at).unwrap();
            doc.act(id, "updateSelectedIndices", chosen);
            assert_eq!(text(&doc, "p"), shows, "{at} {chosen:?} {shuffled}");
        }
    }
}
