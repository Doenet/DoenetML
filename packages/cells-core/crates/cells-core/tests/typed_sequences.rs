//! Draws from sequences of letters and of math (ADR 0074), over seeds: a
//! `<selectFromSequence>` of that type draws distinct values of the
//! sequence, and a copy draws what its referent drew. What a `<sequence
//! type="letters|math">` lists is in `sequence.spec.rs` and
//! `structural_sequence.spec.rs`; a draw too large for the letters is in
//! `select_from_sequence.spec.rs`.

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load_with_seed;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_select_from_letters_draws_distinct_letters_of_the_sequence() {
    for seed in 0..8 {
        let doc = load_with_seed(
            r#"<selectFromSequence name="s" type="letters" from="c" to="h"/>
               <selectFromSequence name="all" type="letters" from="a" to="e" numToSelect="5"/>
               <p name="sorted"><selectFromSequence type="letters" numToSelect="20" sort="increasing" withReplacement from="a" to="bz"/></p>
               <p name="down"><selectFromSequence type="letters" numToSelect="3" sort from="e" to="a" step="-1"/></p>
               <text name="t">$s</text>"#,
            seed,
        )
        .unwrap();
        let s = text(&doc, "s");
        assert!(["c", "d", "e", "f", "g", "h"].contains(&s.as_str()), "{s}");
        assert_eq!(text(&doc, "t"), s);
        let mut all: Vec<String> = text(&doc, "all").split(", ").map(String::from).collect();
        all.sort();
        assert_eq!(all, ["a", "b", "c", "d", "e"]);
        let sorted: Vec<String> = text(&doc, "sorted").split(", ").map(String::from).collect();
        assert_eq!(sorted.len(), 20);
        let key = |s: &String| (s.len(), s.clone());
        assert!(
            sorted.windows(2).all(|w| key(&w[0]) <= key(&w[1])),
            "{sorted:?}"
        );
        let down: Vec<String> = text(&doc, "down").split(", ").map(String::from).collect();
        assert!(down.windows(2).all(|w| w[0] < w[1]), "{down:?}");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_select_from_math_draws_expressions_of_the_sequence() {
    for seed in 0..4 {
        let doc = load_with_seed(
            r#"<selectFromSequence name="s" type="math" from="x" step="y" length="3" numToSelect="3"/>"#,
            seed,
        )
        .unwrap();
        let mut got: Vec<String> = (1..=3)
            .map(|k| doc.math_text(doc.cell("s", &format!("number{k}")).unwrap()))
            .collect();
        got.sort();
        assert_eq!(got, ["x", "x + 2 y", "x + y"]);
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_copy_draws_what_its_referent_drew() {
    for seed in 0..4 {
        let doc = load_with_seed(
            r#"<selectFromSequence name="s" type="letters" from="a" to="z" numToSelect="3"/>
               <p name="p">$s</p>"#,
            seed,
        )
        .unwrap();
        assert_eq!(text(&doc, "p"), text(&doc, "s"));
    }
}
