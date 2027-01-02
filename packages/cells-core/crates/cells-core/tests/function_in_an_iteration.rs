//! A function in a repeat's iteration, read from outside by its index, is
//! in its own variables and on its own domain (functions as any other's).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// What `read` shows beside a repeat of `f` over `v` 2 and 3.
fn shows(f: &str, read: &str) -> String {
    let doc = load(&format!(
        r#"<repeat name="r" for="2 3" valueName="v">{f}</repeat><text name="t">{read}</text>"#
    ))
    .unwrap();
    text(&doc, "t")
}

#[test]
fn it_is_evaluated_in_its_own_variable() {
    let f = r#"<function name="g" variables="t" domain="[0,5]">$v t^2</function>"#;
    assert_eq!(shows(f, "$$r[2].g(3) $$r[1].g(3)"), "27 18");
    assert_eq!(shows(f, "$$r[2].g(6)"), "\u{ff3f}");
    let f = r#"<function name="g" variables="s t">$v s+t</function>"#;
    assert_eq!(shows(f, "$$r[2].g(3,4)"), "13");
}

#[test]
fn a_function_made_of_it_is_in_its_variable() {
    let f = r#"<function name="g" variables="t">$v t^2</function>"#;
    let doc = load(&format!(
        r#"<repeat name="r" for="2 3" valueName="v">{f}</repeat><function name="h">$r[2].g</function><text name="t">$$h(3) $h.variable</text>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "t"), "27 t");
}
