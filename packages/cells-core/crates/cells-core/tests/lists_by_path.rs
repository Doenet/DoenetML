//! A list input or a repeat named by a path (`$s.i` of a section's,
//! `$o[2].i` of an iteration's) is the list its name alone gives (LISTS-1.7,
//! LISTS-2.9), and a list among an `<updateValue>`'s `newValue` is its items
//! (ACTIONS-1.4).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

/// A list input `i` of 4, 5 and a repeat `r` of 6, 7, alone, in a section
/// and in the iterations of a repeat, with the path each is named by.
fn places() -> Vec<(String, &'static str)> {
    let inner = r#"<mathInput list name="i" prefill="4,5"/><repeat name="r" for="6 7" valueName="v"><number>$v</number></repeat>"#;
    vec![
        (inner.to_string(), ""),
        (format!(r#"<section name="s">{inner}</section>"#), "s."),
        (
            format!(r#"<repeat name="o" for="1 2" valueName="w">{inner}</repeat>"#),
            "o[2].",
        ),
    ]
}

fn click(doc: &mut Document, name: &str) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_list_named_by_a_path_is_its_items() {
    for (held, at) in places() {
        for (x, items, sum) in [("i", "4, 5", 9), ("r", "6, 7", 13)] {
            let doc = load(&format!(
                r#"{held}<list name="l">${at}{x} 9</list><list name="a">${at}{x}</list><p name="p">$l | $l.numItems | $a.numItems | <sum>${at}{x}</sum></p><math name="m">(${at}{x}, 1)</math>"#
            ))
            .unwrap();
            assert_eq!(
                (text(&doc, "p"), text(&doc, "m")),
                (
                    format!("{items}, 9 | 3 | 2 | {sum}"),
                    format!("({items}, 1)")
                ),
                "${at}{x}"
            );
        }
    }
}

#[test]
fn a_list_as_a_new_value_is_its_items() {
    for (held, at) in places() {
        for (x, items) in [("i", "4, 5"), ("r", "6, 7")] {
            for target in [
                r#"<list name="l" type="number">1 2</list>"#,
                r#"<list name="l">1 2</list>"#,
                r#"<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list>"#,
            ] {
                let mut doc = load(&format!(
                    r#"{held}{target}<updateValue name="u" target="$l" newValue="${at}{x}"/>"#
                ))
                .unwrap();
                click(&mut doc, "u");
                assert_eq!(text(&doc, "l"), items, "${at}{x} into {target}");
            }
            let mut doc = load(&format!(
                r#"{held}<list name="l">1 2</list><updateValue name="u" target="$l" newValue="${at}{x} 8"/>"#
            ))
            .unwrap();
            click(&mut doc, "u");
            assert_eq!(text(&doc, "l"), format!("{items}, 8"), "${at}{x} 8");
        }
    }
}

#[test]
fn a_list_input_as_a_new_value_follows_what_is_typed() {
    let mut doc = load(
        r#"<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><list name="own">1 2</list><mathInput list name="i"/><updateValue name="u" target="$l" newValue="$i"/><updateValue name="w" target="$own" newValue="$i"/>"#,
    )
    .unwrap();
    for (typed, l, own) in [
        ("6, 7", "6, 7", "6, 7"),
        // References take as many as they are, or nothing (ACTIONS-1.4).
        ("8, 9, 10", "6, 7", "8, 9, 10"),
        ("5", "6, 7", "5"),
        // One tuple is one item.
        ("(1, 2)", "6, 7", "(1, 2)"),
    ] {
        type_into(&mut doc, "i", typed);
        click(&mut doc, "u");
        click(&mut doc, "w");
        assert_eq!(
            (text(&doc, "l"), text(&doc, "own")),
            (l.into(), own.into()),
            "{typed}"
        );
    }
}
