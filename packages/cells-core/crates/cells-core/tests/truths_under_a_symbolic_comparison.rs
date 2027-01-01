//! `$b = true` with `symbolicEquality`, or an allowed error, compares two
//! truth values, as it does without (VALUES-1.4): the word was read as a
//! symbol, and a true boolean was never equal to it, with no diagnostic.

use cells_core::testing::test_utils::load;

#[test]
fn a_truth_equals_the_word_for_it() {
    for setting in ["symbolicEquality", r#"allowedErrorInNumbers="0.1""#, ""] {
        for (condition, holds) in [
            ("$t = true", "true"),
            ("true = $t", "true"),
            ("$t = false", "false"),
            ("$t != true", "false"),
            ("$t != false", "true"),
            ("$t = $u", "false"),
        ] {
            let doc = load(&format!(
                r#"<boolean name="t">true</boolean><boolean name="u">false</boolean><boolean name="b" {setting}>{condition}</boolean>"#
            ))
            .unwrap();
            let shown = doc.rendered_text(doc.resolve_path("b").unwrap());
            assert_eq!(shown, holds, "{setting} {condition}");
        }
    }
}
