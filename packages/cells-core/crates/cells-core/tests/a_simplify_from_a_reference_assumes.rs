//! `assumptions` are assumed while a `simplify` read from a reference says
//! `full`, as where it is written (ADR 0102, ATTRIBUTES-1.2). They were
//! ignored by a math and an interval, and a matrix refused the reference.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn while_it_says_full() {
    for (tag, content, assumed, as_written) in [
        ("math", "sqrt(x^2)", "x", "sqrt(x²)"),
        ("interval", "(0,sqrt(x^2))", "(0, x)", "(0, sqrt(x²))"),
        ("matrix", "[[0,sqrt(x^2)]]", "[[0, x]]", "[[0, sqrt(x²)]]"),
    ] {
        let mut doc = load(&format!(
            r#"<text name="t">full</text><textInput name="i" prefill="full"/>
            <p name="p"><{tag} simplify="$t" assumptions="x>0">{content}</{tag}></p>
            <p name="q"><{tag} simplify="$i" assumptions="x>0">{content}</{tag}></p>"#
        ))
        .unwrap();
        assert!(
            text(&doc, "p").contains(assumed),
            "{tag}: {}",
            text(&doc, "p")
        );
        for (level, shown) in [
            ("none", as_written),
            ("FULL", assumed),
            ("numbers", as_written),
            ("full", assumed),
        ] {
            let value = doc.typed_text(level);
            common::set(&mut doc, "i", "value", value);
            let now = text(&doc, "q");
            assert!(now.contains(shown), "{tag} {level}: {now}");
        }
    }
}

/// One expanded while a value says so is assumed to either way.
#[test]
fn expanded_while_a_value_says() {
    let mut doc = load(
        r#"<booleanInput name="b"/><text name="t">full</text>
        <p name="p"><math simplify="$t" expand="$b" assumptions="x>0">sqrt(x^2)(x+1)</math></p>"#,
    )
    .unwrap();
    assert!(!text(&doc, "p").contains("sqrt"), "{}", text(&doc, "p"));
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "x² + x");
}
