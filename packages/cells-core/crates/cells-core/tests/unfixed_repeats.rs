//! `fixed="false"` on a repeat, or on a container around it, makes the
//! values and indices it generates take a change, which a reload keeps
//! (INHERITANCE-2.3, SAVING-2.1, #4847); without it they are fixed.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

fn reloaded(src: &str, doc: &Document) -> Document {
    let mut again = load(src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    again
}

/// What is typed into an input bound to an iteration reaches the value it
/// computes from, in a repeat over numbers or over math, written
/// `fixed="false"` itself or in a group that is.
#[test]
fn a_value_takes_what_is_typed_with_fixed_false_on_it_or_around_it() {
    let number = r#"from="1" to="3" valueName="v""#;
    let math = r#"type="math" from="x" step="y" length="3" valueName="v""#;
    for (attrs, body, typed, shown) in [
        (number, "$v+1", "8", "1 + 1, 7 + 1, 3 + 1"),
        (math, "$v", "z", "x, z, x + 2 y"),
    ] {
        for (open, close) in [
            (
                format!(r#"<repeatForSequence name="r" {attrs} fixed="false">"#),
                "",
            ),
            (
                format!(r#"<group fixed="false"><repeatForSequence name="r" {attrs}>"#),
                "</group>",
            ),
        ] {
            let src = format!(
                r#"<p name="p">{open}<math>{body}</math></repeatForSequence>{close}</p><mathInput name="i" bindValueTo="$r[2]"/>"#
            );
            let mut doc = load(&src).unwrap();
            let t = type_into(&mut doc, "i", typed);
            assert!(t.dropped.is_empty(), "{src}");
            assert_eq!(text(&doc, "p"), shown, "{src}");
            assert_eq!(text(&reloaded(&src, &doc), "p"), shown, "{src}");
        }
    }
}

/// Without `fixed="false"`, and in a group written `fixed="true"`, the
/// value is fixed: what is typed changes nothing.
#[test]
fn a_value_is_fixed_without_fixed_false() {
    for (open, close) in [("", ""), (r#"<group fixed="true">"#, "</group>")] {
        let src = format!(
            r#"<p name="p">{open}<repeatForSequence name="r" type="math" from="x" step="y" length="3" valueName="v"><math>$v</math></repeatForSequence>{close}</p><mathInput name="i" bindValueTo="$r[2]"/>"#
        );
        let mut doc = load(&src).unwrap();
        type_into(&mut doc, "i", "z");
        assert_eq!(text(&doc, "p"), "x, x + y, x + 2 y", "{src}");
    }
}

/// An index takes a drag with `fixed="false"` on its repeat or around it,
/// each iteration's its own, and a reload keeps it; without, it is fixed.
#[test]
fn an_index_takes_a_drag_with_fixed_false() {
    for (repeat, fixed) in [
        (
            r#"<repeatForSequence name="r" from="1" to="3" indexName="i" fixed="false">"#,
            false,
        ),
        (
            r#"<repeat name="r" for="5 6 7" indexName="i" fixed="false">"#,
            false,
        ),
        (
            r#"<group fixed="false"><repeatForSequence name="r" from="1" to="3" indexName="i">"#,
            false,
        ),
        (
            r#"<repeatForSequence name="r" from="1" to="3" indexName="i">"#,
            true,
        ),
    ] {
        let close = if repeat.starts_with("<group") {
            "</repeatForSequence></group>"
        } else if repeat.starts_with("<repeat ") {
            "</repeat>"
        } else {
            "</repeatForSequence>"
        };
        let src = format!(
            r#"<graph>{repeat}<point name="P">($i,1)</point>{close}</graph><p name="p">$r[1].P $r[2].P $r[3].P</p>"#
        );
        let mut doc = load(&src).unwrap();
        doc.request(&[req(&doc, "r[2].P", "x", 7.0), req(&doc, "r[2].P", "y", 8.0)]);
        let shown = if fixed {
            "(1, 1) (2, 8) (3, 1)"
        } else {
            "(1, 1) (7, 8) (3, 1)"
        };
        assert_eq!(text(&doc, "p"), shown, "{src}");
        assert_eq!(text(&reloaded(&src, &doc), "p"), shown, "{src}");
    }
}
