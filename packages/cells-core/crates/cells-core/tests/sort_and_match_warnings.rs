//! A card sort's empty pile, and a matching's match with a second response
//! or inside another match, are warnings at that pile or match, not at the
//! card sort or the matching (cardSort.warnings, matching.warnings, #4909).

use cells_core::testing::test_utils::load;

/// The nodes the warnings of `code` are at.
fn at(src: &str, code: &str) -> Vec<Option<cells_core::dast::NodeId>> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == code)
        .map(|d| d.node)
        .collect()
}

#[test]
fn an_empty_pile_is_a_warning_at_it() {
    let one = r#"<cardSort><label>a</label><pile><card>p</card><card>q</card></pile><pile></pile></cardSort>"#;
    assert_eq!(at(one, "doenet-w0245").len(), 1);
    // Two empty piles, a warning at each; none at a pile with a card.
    let two = r#"<cardSort><label>a</label><pile/><pile><card>p</card><card>q</card></pile><pile/></cardSort>"#;
    let nodes = at(two, "doenet-w0245");
    assert_eq!(nodes.len(), 2);
    assert_ne!(nodes[0], nodes[1]);
    let none = r#"<cardSort><label>a</label><pile><card>p</card><card>q</card></pile></cardSort>"#;
    assert!(at(none, "doenet-w0245").is_empty());
}

#[test]
fn a_match_with_two_responses_or_inside_another_is_a_warning_at_it() {
    let two = r#"<matching name="m"><label>a</label><match><premise>a</premise><response>1</response><response>2</response></match></matching>"#;
    let doc = load(two).unwrap();
    let w: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0231")
        .collect();
    assert_eq!(w.len(), 1);
    // Not at the matching.
    let m = load(r#"<matching name="m"><label>a</label><match><premise>a</premise><response>1</response></match></matching>"#).unwrap();
    assert!(m.diagnostics().iter().all(|d| d.code != "doenet-w0231"));
    let nested = r#"<matching><label>b</label><match><premise>p1</premise><response>r1</response><match><premise>p2</premise><response>r2</response></match></match></matching>"#;
    assert_eq!(at(nested, "doenet-w0240").len(), 1);
    assert!(at(nested, "doenet-w0231").is_empty());
}
