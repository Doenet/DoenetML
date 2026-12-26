//! A list whose item shows a block shows no commas, however deep the block
//! is in the repeats, groups and conditionals of that item (LISTS-2.1).

mod common;

use cells_core::testing::{reference, test_utils::load};
use common::*;

#[test]
fn a_block_in_a_composite_turns_the_commas_off() {
    for (item, shown) in [
        ("$N", "a, b"),
        ("<group><math>1</math></group>", "1, 1"),
        ("<p>$N</p>", "ab"),
        ("<group><p>$N</p></group>", "ab"),
        (
            r#"<conditionalContent><case condition="true"><p>$N</p></case></conditionalContent>"#,
            "ab",
        ),
        (
            r#"<repeat for="c d" type="text" valueName="M"><p>$N$M</p></repeat>"#,
            "acadbcbd",
        ),
        (
            r#"<repeat for="c d" type="text" valueName="M">$N$M</repeat>"#,
            "ac, ad, bc, bd",
        ),
    ] {
        let doc = load(&format!(
            r#"<div name="d"><repeat name="r" for="a b" type="text" valueName="N">{item}</repeat></div>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "d"), shown, "{item}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// Only a block that is shown counts.
#[test]
fn a_block_not_shown_leaves_the_commas() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="1"/><div name="d"><repeat name="r" for="a b" type="text" valueName="N">$N<conditionalContent><case condition="$k > 1"><p>P</p></case></conditionalContent></repeat></div>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "d"), "a, b");
    type_into(&mut doc, "k", "2");
    assert_eq!(text(&doc, "d"), "aPbP");
    type_into(&mut doc, "k", "1");
    assert_eq!(text(&doc, "d"), "a, b");
}
