//! What reads its children as text shows a math input's number with the
//! digits an input shows, whatever else the document reads (LISTS-1.5,
//! INHERITANCE-1.8).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn each_tag_shows_an_inputs_ten_digits() {
    for (tag, want) in [
        ("<text>$n</text>", "3.142"),
        ("<split>$n</split>", "3, ., 1, 4, 2"),
        ("<intComma>$n</intComma>", "3.142"),
        (
            r#"<substitute type="text" match="1" replacement="7">$n</substitute>"#,
            "3.742",
        ),
        (r#"<list type="text">$n</list>"#, "3.142"),
        ("<label name=\"l\">a $n</label>$l", "a 3.142a 3.142"),
        ("$c.choiceTexts", "a 3.142, b"),
    ] {
        let choices = if tag.contains("$c") {
            r#"<setup><choiceInput name="c"><choice>a $n</choice><choice>b</choice></choiceInput></setup>"#
        } else {
            ""
        };
        let src = format!(
            r#"<setup><mathInput name="n" prefill="3.142"/></setup>{choices}<p name="p">{tag}</p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), want, "{src}");
        }
    }
}
