//! A math's `assumptions` and `valueOnBlank` are read by its own
//! `splitSymbols`, as its content is (ATTRIBUTES-1.1, #4428); its
//! `unordered`, not written, is false (VALUES-1.3, #3475).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_maths_attributes_are_read_by_its_split_symbols() {
    let src = r#"<setup><math name="a" splitSymbols="false" assumptions="xy > 0">xy</math><math name="b" assumptions="xy > 0">xy</math></setup>
        <p name="p"><math simplify splitSymbols="false" assumptions="xy > 0">sqrt(xy^2)</math>|<math simplify splitSymbols="false">sqrt(xy^2)</math>|<sum simplify splitSymbols="false" assumptions="xy > 0">sqrt(xy^2)</sum></p>
        <p name="q">$a.assumptions|$b.assumptions|<math splitSymbols="false" valueOnBlank="xy"/></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "xy|sqrt(xy²)|xy");
        assert_eq!(text(&doc, "q"), "xy > 0|x y > 0|xy");
    }
}

#[test]
fn unordered_is_true_or_false() {
    let src = r#"<setup><math name="u" unordered>(2,3)</math><math name="o">(2,3)</math><math name="f" unordered="false">(2,3)</math><math name="k">$u</math></setup>
        <p name="p">$u.unordered|$o.unordered|$f.unordered|$k.unordered|<boolean>$k = (3,2)</boolean>|<boolean>$o = (3,2)</boolean></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "true|false|false|true|true|false");
    }
}

#[test]
fn unordered_not_written_reads_false() {
    let src = r#"<math name="o">(2,3)</math><math name="u" unordered>(2,3)</math><math name="t">$u</math><math name="b">4<math unordered>(2,3)</math></math><sum name="s">1 2</sum>
        <p name="p">$o.unordered|$u.unordered|$t.unordered|$b.unordered|$s.unordered</p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "false|true|true|false|false");
    }
}
