//! The text of a paragraph (`$p.text`, #3837) that holds a list of items
//! (LISTS-1.1): a `<group displayWithCommas>`, a repeat of several values
//! or of lists, a reference to an `<m>`.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::{set, type_into};

/// What `$p.text` is in `doc`, and what `<p name="p">` shows.
fn texts(doc: &str) -> (String, String) {
    let d = load(&format!("{doc}<text name=\"zt\">$p.text</text>")).unwrap();
    assert!(
        d.diagnostics()
            .iter()
            .all(|w| w.code != "cells-unsupported")
    );
    let text = |name| d.rendered_text(d.resolve_path(name).unwrap());
    (text("zt"), text("p"))
}

#[test]
fn a_listing_group_has_commas_in_the_text() {
    for (doc, text) in [
        (
            r#"<p name="p"><group displayWithCommas><group><number>1</number><number>2</number></group> <number>3</number></group></p>"#,
            "12, 3",
        ),
        (
            r#"<p name="p"><group displayWithCommas><number hide>1</number><number>2</number><number>3</number></group>|<list hide>1 2</list>after</p>"#,
            "2, 3|after",
        ),
        // A block turns the commas off, an <em> doesn't.
        (
            r#"<p name="p">lead <group displayWithCommas><list>1 2</list><me>x</me></group></p>"#,
            "lead 1, 2x",
        ),
        (
            r#"<p name="p"><group displayWithCommas><em>x</em><m>y</m></group></p>"#,
            "x, y",
        ),
    ] {
        assert_eq!(texts(doc), (text.into(), text.into()), "{doc}");
    }
}

#[test]
fn an_iteration_of_several_pieces_is_one_item_of_the_text() {
    for (doc, text) in [
        (
            r#"<p name="p"><repeatForSequence from="1" to="2" valueName="v"><list>$v 9</list></repeatForSequence></p>"#,
            "1, 9, 2, 9",
        ),
        (
            r#"<p name="p"><repeatForSequence length="2" valueName="v">$v and </repeatForSequence></p>"#,
            "1 and, 2 and",
        ),
        (
            r#"<numberList name="l">4 5</numberList><p name="p"><repeatForSequence length="2" valueName="v" indexName="i">$l[$i]:<number>$v</number>;</repeatForSequence></p>"#,
            "4:1;, 5:2;",
        ),
        (
            r#"<p name="p"><repeatForSequence displayWithCommas="false" length="2" valueName="v">a<m>$v</m></repeatForSequence></p>"#,
            "a1a2",
        ),
    ] {
        assert_eq!(texts(doc), (text.into(), text.into()), "{doc}");
    }
}

#[test]
fn the_text_follows_a_count_and_a_hide() {
    let mut d = load(
        r#"<mathInput name="n" prefill="2"/><booleanInput name="b"/>
        <p name="p"><repeatForSequence length="$n" valueName="v"><number hide="$b">$v</number>b$v</repeatForSequence></p>
        <text name="t">$p.text</text>"#,
    )
    .unwrap();
    let mut after = |input: &str, value: &str, want: &str| {
        let _ = match input {
            "b" => set(&mut d, "b", "value", 1.0),
            _ => type_into(&mut d, input, value),
        };
        for name in ["t", "p"] {
            assert_eq!(d.rendered_text(d.resolve_path(name).unwrap()), want);
        }
        assert_eq!(reference::check(&d), None);
    };
    after("n", "3", "1b1, 2b2, 3b3");
    after("n", "0", "");
    after("n", "2", "1b1, 2b2");
    after("b", "true", "b1, b2");
    after(
        "n",
        "40",
        &(1..=40)
            .map(|k| format!("b{k}"))
            .collect::<Vec<_>>()
            .join(", "),
    );
}

#[test]
fn a_reference_to_notation_is_in_the_text() {
    for (doc, text) in [
        (r#"<m name="m">x</m><p name="p">see $m.</p>"#, "see x."),
        (
            r#"<m name="m">x</m><p name="p"><repeatForSequence length="2" valueName="v">$v: $m</repeatForSequence></p>"#,
            "1: x, 2: x",
        ),
    ] {
        assert_eq!(texts(doc), (text.into(), text.into()), "{doc}");
    }
}

/// The references a copied group holds name what they name where the group
/// is written (REFERENCES-1.9).
#[test]
fn a_reference_to_a_group_is_its_content_in_the_text() {
    for (doc, text) in [
        (
            r#"<group name="g" displayWithCommas><number>1</number><text>b</text></group><p name="p">a$g</p>"#,
            "a1, b",
        ),
        (
            r#"<section name="s"><number name="x">5</number><group name="g">v <number>$x</number>$x</group></section><number name="x">7</number><p name="p">a$s.g</p>"#,
            "av 55",
        ),
        (
            r#"<shuffle name="m"><number>2</number><math>2</math></shuffle><group name="g">$m</group><p name="p">a$g|$m|</p>"#,
            "a2, 2|2, 2|",
        ),
    ] {
        assert_eq!(texts(doc), (text.into(), text.into()), "{doc}");
    }
}
