//! The entries of an `exclude`, split as a list's text (LISTS-1.6), each a
//! number (DIAGNOSTICS-2.8).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

const TAGS: [&str; 2] = [
    r#"<sequence from="1" to="5" exclude="{}"/>"#,
    r#"<repeatForSequence from="1" to="5" exclude="{}" valueName="v">$v</repeatForSequence>"#,
];

fn shown(tag: &str, exclude: &str) -> (String, Vec<String>) {
    let tag = tag.replace("{}", exclude);
    let doc = load(&format!(
        r#"<number name="a">3</number><number name="b">4</number><p name="p">{tag}</p>"#
    ))
    .unwrap();
    let said = doc.diagnostics().iter().map(|d| d.message.to_string());
    (text(&doc, "p"), said.collect())
}

#[test]
fn entries_are_parted_at_commas_or_spaces() {
    for tag in TAGS {
        for (exclude, want) in [
            ("1,2", "3, 4, 5"),
            ("1, 2", "3, 4, 5"),
            ("1 2", "3, 4, 5"),
            ("4/2 1+2", "1, 4, 5"),
            ("$b-$a 5", "2, 3, 4"),
        ] {
            assert_eq!(
                shown(tag, exclude),
                (want.to_string(), vec![]),
                "{tag} {exclude}"
            );
        }
    }
    let typed = r#"<repeatForSequence type="letters" from="a" to="e" exclude="{}" valueName="v">$v</repeatForSequence>"#;
    assert_eq!(shown(typed, "b, c").0, "a, d, e");
}

/// #5957.
#[test]
fn an_entry_that_is_no_number_is_an_error() {
    for tag in TAGS {
        for (exclude, wrong) in [("$a - $b", "-"), ("3 abc", "abc"), ("abc", "abc")] {
            let (_, said) = shown(tag, exclude);
            assert!(
                matches!(&said[..], [one] if one.contains(&format!("'{wrong}'"))),
                "{tag} {exclude}: {said:?}"
            );
        }
    }
}
