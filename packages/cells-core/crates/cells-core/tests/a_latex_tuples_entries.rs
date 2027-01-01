//! Each entry of a tuple written in LaTeX takes a change on its own, beside
//! a LaTeX command too (INTERACTION-1.3, #5597), as in text.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn what_is_no_tuple_is_read_as_before() {
    for (latex, want) in [
        (r"($b, \frac{1}{2})", "(3, 1/2)"),
        (r"\left($b, \sqrt{$b}\right)", "(3, sqrt(3))"),
        (r"($b, \frac{1}{2})+1", "(3, 1/2) + 1"),
        (r"(\frac{$b}{2}+1)", "3/2 + 1"),
    ] {
        let doc = load(&format!(
            r#"<number name="b">3</number><p name="p"><math format="latex">{latex}</math></p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), want, "{latex}");
    }
}
