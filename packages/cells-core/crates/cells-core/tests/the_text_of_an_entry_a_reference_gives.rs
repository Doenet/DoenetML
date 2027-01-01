//! `$l[1].text` of a list whose first entry a reference gives shows as
//! `$l[1]` does, by what the reference names (LISTS-1.5), unless the list
//! writes a display setting: it was rounded by the list's default.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn it_shows_by_what_the_reference_names() {
    for (list, read, shown) in [
        (
            "<list name=\"l\">$n 0.1</list>",
            "$l[1].text|$l[1].latex|$l[1]|$l[2].text",
            "0.12346|0.12346|0.12346|0.1",
        ),
        (
            "<list name=\"l\">0.1234567 $m</list>",
            "$l[1].text|$l[2].text",
            "0.123|1.23",
        ),
        (
            "<list name=\"l\" displayDigits=\"2\">$n</list>",
            "$l[1].text|$l[1]",
            "0.12|0.12",
        ),
        (
            "<list name=\"l\">$an.creditAchieved 2</list>",
            "$l[1].text|$l[1]",
            "0.1235|0.1235",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<number name="n" displayDigits="5">0.123456789</number><math name="m" displayDecimals="2">1.23456</math>
            <answer name="an" displayDigitsForCreditAchieved="4"><award credit="0.123456789"><when>1=1</when></award></answer>
            <p>{list}</p><p name="p">{read}</p>"#
        ))
        .unwrap();
        let an = doc.resolve_path("an").unwrap();
        doc.act(an, "submitAnswer", &[]);
        assert_eq!(text(&doc, "p"), shown, "{list}");
    }
}
