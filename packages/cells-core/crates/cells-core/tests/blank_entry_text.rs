//! The LaTeX and text of a list's entry that is a blank are the blank, not
//! `NaN` (VALUES-1.3, LISTS-1.2).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_blank_entrys_latex_and_text_are_the_blank() {
    let src = r#"<mathInput name="mi"/><setup><list name="l">$mi 2</list><list name="k" type="math">$mi x</list><number name="u">0/0</number><list name="h" type="math">$u 0/0</list></setup>
        <p name="p">$l[1].latex|$l[1].text|$k[1].latex|$k[1].text|$l[2].latex|$k[2].latex|$h[1].latex|$h[2].text</p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "＿|＿|＿|＿|2|x|NaN|0/0");
        let cell = doc.cell("mi", "value").unwrap();
        doc.request(&[cells_core::Request { cell, value: 5.0 }]);
        assert_eq!(text(&doc, "p"), "5|5|5|5|2|x|NaN|0/0");
    }
}
