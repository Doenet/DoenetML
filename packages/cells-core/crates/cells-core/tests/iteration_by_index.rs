//! A container extending a repeat's iteration by an index a value gives
//! (`<p extend="$r[$n]">!</p>`, REFERENCES-1.1, #3811) holds the iteration
//! the index names, then what it writes; while the index names none it is
//! a blank, without what it writes, and a group shows nothing. Names in
//! it follow the index. An info says at compile that the index may name
//! nothing (#3949).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn codes(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_paragraph_by_an_index_follows_it_and_is_a_blank_past_the_end() {
    let mut doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><mathInput name="i" prefill="3"/><section name="s"><p extend="$r[$i]" name="z">note</p></section><p name="e">end $z</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s"), "＿");
    assert_eq!(text(&doc, "e"), "end ＿");
    assert_eq!(codes(&doc), ["doenet-i0054"]);
    for (typed, shows) in [
        ("1", "1note"),
        ("2", "2note"),
        ("7", "＿"),
        ("1.5", "＿"),
        ("2", "2note"),
    ] {
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "s"), shows, "after {typed}");
        assert_eq!(text(&doc, "e"), format!("end {shows}"), "after {typed}");
    }
}

#[test]
fn names_in_a_group_by_an_index_follow_it() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><repeatForSequence name="r" length="2" valueName="v"><group name="g"><p name="p1">v: <number name="n1">3$v</number></p><section name="s"><p extend="$p1" name="p2"/></section></group></repeatForSequence><div name="d"><group extend="$r[$n]" name="t"/></div><p name="q">$t.g.p1.n1|$t.g.s.p2.n1</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "3|3");
    type_into(&mut doc, "n", "2");
    assert_eq!(text(&doc, "q"), "6|6");
    type_into(&mut doc, "n", "3");
    assert_eq!(text(&doc, "q"), "＿|＿");
    assert_eq!(text(&doc, "d"), "");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "q"), "3|3");
}
