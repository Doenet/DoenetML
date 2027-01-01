//! A card sort none of whose piles has two cards shown is a warning at it,
//! and an info where a reader can hide cards so (cardSort.diagnostics,
//! DIAGNOSTICS-2.9, #5856).

use cells_core::DiagnosticKind::{self, Info, Warning};
use cells_core::testing::test_utils::load;

fn said(cards: &str) -> Vec<DiagnosticKind> {
    let doc = load(&format!(
        r#"<booleanInput name="h"/><booleanInput name="g"/><cardSort><label>a</label>{cards}</cardSort>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0244")
        .map(|d| d.kind)
        .collect()
}

#[test]
fn only_cards_shown_make_a_pile_of_two() {
    for (cards, kinds) in [
        ("<pile><card>p</card></pile><card>r</card>", vec![Warning]),
        (
            "<pile><card>p</card><card hide>q</card></pile><card>r</card>",
            vec![Warning],
        ),
        (
            "<pile><card hide>p</card><card hide>q</card></pile>",
            vec![Warning],
        ),
        (
            r#"<pile><card>p</card><card hide="$h">q</card></pile>"#,
            vec![Info],
        ),
        (
            r#"<pile><card>p</card><card hide="$h">q</card></pile><pile><card hide="$g">r</card><card>s</card></pile>"#,
            vec![Info],
        ),
        // A pile of two always shows.
        ("<pile><card>p</card><card>q</card></pile>", vec![]),
        (
            "<pile><card>p</card><card>q</card><card hide>r</card></pile>",
            vec![],
        ),
        (
            r#"<pile><card hide="$h">p</card><card>q</card><card>r</card></pile>"#,
            vec![],
        ),
        (
            r#"<pile><card>p</card><card hide="$h">q</card></pile><pile><card>r</card><card>s</card></pile>"#,
            vec![],
        ),
        (
            r#"<pile><card>p</card><card hide="$h">q</card></pile><pile><card>r</card><card hide="not $h">s</card></pile>"#,
            vec![],
        ),
        // A repeat may make more cards.
        (
            r#"<pile><card>p</card><card hide="$h">q</card><repeat for="1 2" valueName="v"><card>$v</card></repeat></pile>"#,
            vec![],
        ),
    ] {
        assert_eq!(said(cards), kinds, "{cards}");
    }
}
