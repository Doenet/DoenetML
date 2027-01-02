//! A list of texts whose length follows a value is compared, and looked in,
//! as it is now (boolean.lists, LISTS-2.8): never as its first entries alone.

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

/// `tl`: the first `n` letters.
fn of(n: u32, content: &str) -> String {
    format!(
        r#"<mathInput name="n" prefill="{n}"/><setup><list type="text" name="tl"><repeatForSequence length="$n" type="letters" valueName="i"><text>$i</text></repeatForSequence></list><list type="text" name="w">a b</list></setup><p name="p">{content}</p>"#
    )
}

#[test]
fn a_boolean_follows_the_entries_there_are() {
    let mut doc = load(&of(
        2,
        "<boolean>c elementof $tl</boolean>|<boolean>$tl = $w</boolean>|<boolean>$w subset $tl</boolean>|<boolean>$tl subset $w</boolean>|<boolean>$tl != $w</boolean>|<boolean>$tl = a</boolean>",
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "false|true|true|true|false|false");
    for (n, want) in [
        (3.0, "true|false|true|false|true|false"),
        (1.0, "false|false|false|true|true|true"),
        (0.0, "false|false|false|true|true|false"),
        (40.0, "true|false|true|false|true|false"),
    ] {
        set(&mut doc, "n", "value", n);
        assert_eq!(text(&doc, "p"), want, "{n}");
    }
}

/// The 40th is `an`. A list too long to compare is an error, not a wrong
/// value.
#[test]
fn a_long_list_is_read_whole_or_refused() {
    let doc = load(&of(40, "<boolean>an elementof $tl</boolean>")).unwrap();
    assert_eq!(text(&doc, "p"), "true");
    let doc = load(&of(200, "<boolean>an elementof $tl</boolean>")).unwrap();
    let said = doc.diagnostics();
    assert!(
        said.iter().any(|d| d.code == "cells-unsupported"),
        "{said:?}"
    );
}

#[test]
fn an_award_looks_in_one() {
    for (typed, want) in [("an", "1"), ("ao", "0")] {
        let mut doc = load(&of(
            40,
            &format!(
                r#"<answer name="a" type="text"><textInput name="t" prefill="{typed}"/><award><when>$t elementof $tl</when></award></answer>|$a.creditAchieved"#
            ),
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert!(text(&doc, "p").ends_with(&format!("|{want}")), "{typed}");
    }
}
