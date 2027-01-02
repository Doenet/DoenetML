//! A property after an index into a list, a sort or a shuffle written with
//! words (LISTS-2.3, #4378): nothing past the end, and `fixed` of a sort's
//! words the sort's.

use cells_core::testing::test_utils::load;

mod common;
use common::text;

#[test]
fn past_the_end_it_is_a_blank() {
    for list in [
        r#"<list name="l" fixed>1 2</list>"#,
        r#"<list name="l" type="text">a b</list>"#,
        r#"<sort name="l">2 1</sort>"#,
        r#"<shuffle name="l" fixed>1 1</shuffle>"#,
    ] {
        let doc = load(&format!(
            r#"<p>{list}</p><p name="p">[$l[3].hidden|$l[3].hide|$l[3].fixed|$l[3].fixLocation|$l[3].styleNumber]</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "[＿|＿|＿|＿|＿]", "{list}");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        let of_end = codes.iter().filter(|&&c| c == "cells-no-entry").count();
        assert_eq!(of_end, 5, "{list} {codes:?}");
    }
}

#[test]
fn a_sorts_words_are_fixed_as_it_is() {
    for (attrs, fixed) in [
        ("", "false false"),
        ("fixed", "true false"),
        ("fixLocation", "false true"),
    ] {
        let doc = load(&format!(
            r#"<p><sort name="s" {attrs}>3 1</sort></p><p name="p">$s[2].fixed $s[2].fixLocation</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), fixed, "{attrs}");
    }
}
