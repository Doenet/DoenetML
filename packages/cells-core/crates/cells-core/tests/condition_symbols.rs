//! What a condition writes in symbols: `≤`, `≥` and `≠` are `<=`, `>=` and
//! `!=`, and the `!` after a value is a factorial, not a not.

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn symbols_and_factorials_are_read_in_conditions() {
    let escaped = |c: &str| c.replace('<', "&lt;");
    for (condition, holds) in [
        ("$n ≥ 3", true),
        ("$n ≤ 2", false),
        ("1 ≤ $n ≤ 3", true),
        ("$n ≠ 3", false),
        ("$n ≠ 2", true),
        ("$t ≠ ho", true),
        ("$t ≠ hi", false),
        ("$n! = 6", true),
        ("$n! = 3", false),
        ("$n!=6", true),
        ("$n!=3", false),
        ("6 = $n!", true),
        ("($n!) = 6", true),
        ("($n! = 6)", true),
        ("$n! + 1 = 7 and $n = 3", true),
        ("(1+$n)! = 24", true),
        ("!$b", false),
        ("$b and !$b", false),
        ("!$n! = 6", false),
        ("!($n = 2)", true),
        ("|$n| = 3", true),
        ("|$n - 5| > 1", true),
        ("|$n - 5| > 2", false),
        ("|-$n|+1 = 4", true),
        ("|$n| = 4 or |$n - 5| = 2", true),
        ("|$n| = 4 || |$n - 5| = 2", true),
        ("($n = 4 | $n = 3)", true),
        ("|1 + |1 - $n|| = 3", true),
        ("$n · 2 = 6", true),
        ("$n × 2 = 7", false),
        ("$b ∧ $n = 3", true),
        ("$n = 4 ∨ $b", true),
        ("¬$b", false),
    ] {
        let src = format!(
            r#"<setup><number name="n">3</number><text name="t">hi</text><boolean name="b">true</boolean></setup><p name="p"><boolean>{condition}</boolean>|<conditionalContent condition="{condition}">yes</conditionalContent></p>"#,
            condition = escaped(condition)
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(
                text(&doc, "p"),
                if holds { "true|yes" } else { "false|" },
                "{condition}"
            );
            assert!(
                doc.diagnostics().is_empty(),
                "{condition}: {:?}",
                doc.diagnostics()
            );
        }
    }
}

/// In math the symbols and the factorial stay what they are.
#[test]
fn symbols_and_factorials_in_math() {
    let doc = load(
        r#"<setup><number name="n">3</number></setup><p name="p"><math>$n!</math>|<math>x ≤ $n</math>|<math>x ≠ $n</math>|<math simplify>$n!+1</math>|<number>$n! + 1</number></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3!|x ≤ 3|x ≠ 3|7|7");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
