//! A value of a repeat's `for` takes what is written to it through a math
//! that names it, in a list too, and where it is no number (`for="x y"`), as
//! a number written there does (INTERACTION-1.7): each was lost, through a
//! list with no diagnostic.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn it_takes_a_write() {
    for (values, [first, second]) in [("1 4", ["1", "4"]), ("x y", ["x", "y"])] {
        for body in [
            r#"<list name="l"><math>$v</math> 2</list>"#,
            r#"<mathList name="l"><math>$v</math> 2</mathList>"#,
            r#"<math name="m">$v</math><list name="l">$m 2</list>"#,
            r#"<list name="l">$v 2</list>"#,
        ] {
            let mut doc = load(&format!(
                r#"<repeat name="r" for="{values}" valueName="v">{body}</repeat><mathInput list name="i" bindValueTo="$r[1].l"/><p name="p">$r[1].l|$r[2].l</p>"#
            ))
            .unwrap();
            let p = doc.resolve_path("p").unwrap();
            assert_eq!(doc.rendered_text(p), format!("{first}, 2|{second}, 2"));
            common::type_into(&mut doc, "i", "7, 8");
            assert_eq!(doc.rendered_text(p), format!("7, 8|{second}, 2"), "{body}");
        }
    }
}

#[test]
fn a_math_among_other_values_does() {
    let mut doc = load(
        r#"<repeat name="r" for="x 4 (1,2) x+x" valueName="v" type="math"><math name="m">$v</math></repeat><mathInput name="i" bindValueTo="$r[1].m"/><mathInput name="j" bindValueTo="$r[2].m"/><mathInput name="k" bindValueTo="$r[4].m"/><p name="p">$r[1].m|$r[2].m|$r[3].m|$r[4].m</p>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).all(|d| d.code != "cells-request-lands-nowhere"));
    let p = doc.resolve_path("p").unwrap();
    for (to, typed, shown) in [
        ("i", "7", "7|4|(1, 2)|x + x"),
        ("j", "x+x", "7|x + x|(1, 2)|x + x"),
        ("k", "y", "7|x + x|(1, 2)|y"),
    ] {
        common::type_into(&mut doc, to, typed);
        assert_eq!(doc.rendered_text(p), shown, "{typed} into {to}");
    }
}
