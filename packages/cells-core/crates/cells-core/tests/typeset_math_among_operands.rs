//! An `<m>` among an operator's operands (LISTS-2.5): content, which a
//! shuffle moves whole and a sort can't compare; the math it shows where a
//! `type` or the arithmetic reads a value (LISTS-2.8).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_shuffle_moves_an_m_whole() {
    let src = r#"<p name="p"><shuffle name="s"><m>x</m><m>x</m></shuffle>|<shuffle><me>y</me></shuffle></p><p name="n">$s.numItems</p>
        <p name="b"><shuffle><p>a</p><p>a</p></shuffle></p>
        <p name="by"><sort sortByProp="latex"><m>y</m><m>x</m></sort></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "x, x|y");
        assert_eq!(text(&doc, "n"), "2");
        // Blocks have no commas between them (LISTS-2.1).
        assert_eq!(text(&doc, "b"), "aa");
        assert_eq!(text(&doc, "by"), "x, y");
    }
}

#[test]
fn an_m_read_as_a_value_is_its_math() {
    let src = r#"<p name="p"><sort type="math"><m>y</m><m>x</m></sort>|<sort type="number"><m>3</m><m>2</m></sort>|<shuffle type="text"><m>x</m><m>x</m></shuffle>|<indexOf type="math" target="y"><m>x</m><m>y</m></indexOf></p>
        <p name="q"><sum><m>1</m><m>2</m></sum>|<max><m>1</m><m>2</m></max>|<sum><math>1</math><m>2</m></sum>|<mean><m>1</m><m>2</m></mean></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "x, y|2, 3|x, x|2");
        assert_eq!(text(&doc, "q"), "3|2|3|1.5");
    }
}

#[test]
fn an_m_beside_a_value_or_compared_as_it_is_is_an_error() {
    for (src, code) in [
        ("<shuffle><m>x</m><math>x</math></shuffle>", "doenet-e0076"),
        ("<sort><m>x</m><math>x</math></sort>", "doenet-e0076"),
        (
            r#"<indexOf target="x"><m>x</m></indexOf>"#,
            "cells-unsupported",
        ),
        ("<sort><m>x</m><m>y</m></sort>", "cells-unsupported"),
    ] {
        let doc = load(&format!(r#"<p name="p">{src}</p>"#)).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == code),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}
