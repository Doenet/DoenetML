//! An operand that is half an expression keeps its blank, with a warning at
//! it, as an entry of a list does (LISTS-1.6, #5724).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn half_an_expression_among_operands_is_a_warning() {
    for (body, shown, warned) in [
        ("<sum><number>7</number>/2</sum>", "7 + ＿/2", 1),
        ("<sum>3 / 4</sum>", "3 + ＿/＿ + 4", 1),
        ("<sum><number>7</number>^2</sum>", "7 + ＿²", 1),
        ("<sum>1/ 2</sum>", "1/＿ + 2", 1),
        ("<sum><number>7</number>-2</sum>", "5", 0),
    ] {
        let doc = load(&format!(r#"<p name="p">{body}</p>"#)).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, vec!["cells-missing-operand"; warned], "{body}");
        assert_eq!(common::text(&doc, "p"), shown, "{body}");
    }
    // Text that is no math at all is still refused.
    let doc = load("<p><sum>@ 3</sum></p>").unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "cells-bad-math"));
}

#[test]
fn half_an_expression_among_entries_is_a_warning() {
    // LISTS-1.6, #4704: in a list and in a sort, which splits as one does.
    for (body, shown, warned) in [
        ("<list>3 / 4</list>", "3, ＿/＿, 4", 1),
        ("<list><math>7</math>-<math>2</math></list>", "7, -, 2", 1),
        ("<list type=\"number\">-3 1+1</list>", "-3, 2", 0),
        ("<list type=\"text\">3 / 4</list>", "3, /, 4", 0),
        ("<sort>10 * 2</sort>", "2, 10, ＿ ＿", 1),
        ("<sort>-3 -x</sort>", "-3, -x", 0),
    ] {
        let doc = load(&format!(r#"<p name="p">{body}</p>"#)).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, vec!["cells-missing-operand"; warned], "{body}");
        assert_eq!(common::text(&doc, "p"), shown, "{body}");
    }
}
