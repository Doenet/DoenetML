//! A `<group>` holding one component stands for it (LISTS-2.4), however it
//! is written: over several lines, and with a `<setup>` beside the one.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

const SETUP: &str = r#"<setup><number name="k">9</number></setup>"#;

/// `held` in a group `g`, written four ways, each read by a `<number
/// name="n">` of `read`: every way loads with no error and gives `n`.
fn reads(before: &str, held: &str, read: &str, n: f64) {
    for (lead, tail) in [("", ""), ("\n  ", "\n"), (SETUP, ""), ("\n", SETUP)] {
        let src = format!(
            r#"{before}<group name="g">{lead}{held}{tail}</group><number name="n">{read}</number>"#
        );
        let doc = load(&src).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .collect();
        assert!(errors.is_empty(), "{src}: {errors:?}");
        assert_eq!(doc.value("n", "value"), Some(n), "{src}");
    }
}

#[test]
fn a_property_after_the_group_is_the_components() {
    reads("", "<point>(1,2)</point>", "$g.y", 2.0);
    reads("", "<numberList>4 5 6</numberList>", "$g.numItems", 3.0);
}

#[test]
fn so_is_one_after_a_group_of_one_reference() {
    let list = r#"<numberList name="l">4 5 6</numberList>"#;
    reads(list, "$l", "$g.numItems", 3.0);
    reads(list, "$l", "$g[2]", 5.0);
}
