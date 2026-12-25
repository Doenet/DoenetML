//! `<pluralize>` of a reference and a word (`$n mouse`): the noun follows
//! the number as it changes.

use cells_core::testing::test_utils::{load, load_unpruned};

mod common;
use common::{set, text};

/// `content` in a paragraph beside a text input `n` of 3, loaded pruned and
/// not, then with each of `entries` typed.
fn shows(content: &str, at_three: &str, entries: &[(&str, &str)]) {
    let source = format!(
        r#"<textInput name="n" prefill="3"/><text name="a">two</text><number name="one">1</number><p name="z">{content}</p>"#
    );
    for doc in [load(&source), load_unpruned(&source)] {
        let mut doc = doc.unwrap();
        assert_eq!(text(&doc, "z"), at_three, "{content}");
        for (typed, shown) in entries {
            let id = doc.typed_text(typed);
            set(&mut doc, "n", "value", id);
            assert_eq!(text(&doc, "z"), *shown, "{content} with {typed}");
        }
    }
}

#[test]
fn the_noun_follows_the_number() {
    shows(
        "<pluralize>$n mouse</pluralize>",
        "3 mice",
        &[
            ("1", "1 mouse"),
            ("0", "0 mice"),
            ("1/2", "1/2 mice"),
            ("NaN", "NaN mouse"),
            ("one", "one mouse"),
            ("twenty-one", "twenty-one mice"),
        ],
    );
    shows("<pluralize>$n Mouse.</pluralize>", "3 Mice.", &[]);
    shows("<pluralize>2 mouse.</pluralize>", "2 mice.", &[]);
    shows("<pluralize>$a dog</pluralize>", "two dogs", &[]);
    shows("<pluralize>$one dog</pluralize>", "1 dog", &[]);
}

#[test]
fn a_plural_form_and_a_number_given() {
    shows(
        r#"<pluralize pluralForm="meece">$n mouse</pluralize>"#,
        "3 meece",
        &[("1", "1 mouse")],
    );
    shows(
        r#"<pluralize basedOnNumber="$n">$a mouse</pluralize>"#,
        "two mice",
        &[("1", "two mouse"), ("5", "two mice")],
    );
}
