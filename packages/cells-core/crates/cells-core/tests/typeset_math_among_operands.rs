//! An `<m>` among an operator's operands (LISTS-2.5): content, which a
//! shuffle moves whole; the math it shows where arithmetic reads a value.

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_shuffle_moves_an_m_whole() {
    let src = r#"<p name="p"><shuffle name="s"><m>x</m><m>x</m></shuffle>|<shuffle><me>y</me></shuffle>|<shuffle><q>a</q><q>a</q></shuffle></p><p name="n">$s.numItems</p>
        <p name="b"><shuffle><p>a</p><p>a</p></shuffle></p>
        <p name="by"><sort sortByProp="latex"><m>y</m><m>x</m></sort></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "x, x|y|\"a\", \"a\"");
        assert_eq!(text(&doc, "n"), "2");
        // Blocks have no commas between them (LISTS-2.1).
        assert_eq!(text(&doc, "b"), "aa");
        assert_eq!(text(&doc, "by"), "x, y");
    }
}

#[test]
fn an_m_read_as_a_value_is_its_math() {
    let src = r#"<p name="q"><sum><m>1</m><m>2</m></sum>|<max><m>1</m><m>2</m></max>|<sum><math>1</math><m>2</m></sum>|<mean><m>1</m><m>2</m></mean></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "q"), "3|2|3|1.5");
    }
}
