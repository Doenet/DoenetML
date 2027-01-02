//! A container extending a repeat's iteration by an index a value gives
//! (`<p extend="$r[$n]">!</p>`, REFERENCES-1.1, #3811) holds the iteration
//! the index names, then what it writes; while the index names none it is
//! a blank, without what it writes, and a group shows nothing. Names in
//! it follow the index. An info says at compile that the index may name
//! nothing (#3949). A group extending an item of a shuffle of elements
//! holds the one the shuffle puts there.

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

/// A group extending an item of a shuffle of groups (`$sh[1]`) holds the
/// group the shuffle puts there, in every variant (#4176).
#[test]
fn a_group_of_a_shuffle_s_item_is_the_one_it_puts_there() {
    let src = r#"<shuffle name="sh"><group><text>a</text><text>b</text></group><group><text>c</text><text>d</text></group></shuffle><p name="p1"><group extend="$sh[1]"/>|<group extend="$sh[2]"/></p><p name="p2">$sh</p>"#;
    let mut seen = Vec::new();
    for seed in 0..6 {
        let doc = cells_core::testing::test_utils::load_with_seed(src, seed).unwrap();
        assert_eq!(codes(&doc), [""; 0]);
        let shown = text(&doc, "p2").replace(", ", "|");
        assert_eq!(text(&doc, "p1"), shown, "seed {seed}");
        seen.push(shown);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen, ["ab|cd", "cd|ab"]);
}

/// A bare `$r[$n]` whose iterations hold a list of values shows the
/// iteration the index names, as a group extending it does; while it
/// names none it is a blank, and the info is there beside text too (#3794).
#[test]
fn a_bare_reference_to_an_iteration_by_an_index_follows_it() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><repeat name="r" for="1 2" valueName="v"><sequence from="1" to="$v"/></repeat><p name="pr">$r[$n]</p><p name="pt">|$r[$n]</p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), ["doenet-i0054", "doenet-i0054"]);
    assert_eq!(text(&doc, "pr"), "1, 2");
    for (typed, shows) in [("1", "1"), ("3", "＿"), ("2", "1, 2")] {
        type_into(&mut doc, "n", typed);
        assert_eq!(text(&doc, "pr"), shows, "n = {typed}");
        assert_eq!(text(&doc, "pt"), format!("|{shows}"), "n = {typed}");
    }
}

/// A copy of a value with content of its own, by an index a value gives
/// (`<text copy="$r[$n]">!</text>`), holds what the index names at load:
/// the copy with its content where it names an iteration, else a blank,
/// whatever the index names later (COPIES-2.2, REFERENCES-1.1).
#[test]
fn a_value_copied_by_an_index_with_content_holds_what_it_named_at_load() {
    for (prefill, shows) in [("", "[＿]"), (r#" prefill="2""#, "[!]")] {
        let mut doc = load(&format!(
            r#"<mathInput name="n"{prefill}/><repeat name="r" for="a b" valueName="v"><text>$v</text></repeat><p name="p1">[<text copy="$r[$n]">!</text>]</p>"#
        ))
        .unwrap();
        assert_eq!(codes(&doc), ["doenet-i0054"]);
        assert_eq!(text(&doc, "p1"), shows);
        for typed in ["1", "5"] {
            type_into(&mut doc, "n", typed);
            assert_eq!(text(&doc, "p1"), shows, "n = {typed}");
        }
    }
}

/// An extend of a sequence, the iteration an index picks, is a blank while
/// the index names none. Where the index is a number nothing writes, past
/// the end, a warning says so at compile (DIAGNOSTICS-2.2, #3949); where
/// an action writes it, nothing does.
#[test]
fn a_sequence_extending_an_iteration_by_an_index_past_the_end_is_one_blank() {
    let repeat = r#"<repeat name="rs" for="1 2"><sequence from="1" to="3"/></repeat>"#;
    for (n, writer, shows, warned) in [
        ("5", "", "＿|after", true),
        ("2", "", "1, 2, 3|after", false),
        (
            "5",
            r#"<updateValue target="$n" newValue="1"/>"#,
            "＿|after",
            false,
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><number name="n">{n}</number>{repeat}</setup>{writer}<p name="p"><sequence extend="$rs[$n]"/>|after</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "n = {n}, {writer}");
        let expected: &[&str] = if warned { &["doenet-w0181"] } else { &[] };
        assert_eq!(codes(&doc), expected, "n = {n}, {writer}");
    }
}
