//! An evaluation shows its value as its function says (ADR 0095): its
//! `displayDigits` and `displayDecimals`, or its own, what a paragraph
//! shows. The numbers themselves are in `src/components/values/`'s
//! `number.spec.rs`, `evaluate.spec.rs` and `curve.spec.rs`.

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn an_evaluation_shows_its_value_as_its_function_says() {
    let doc = load(
        r#"<function displayDigits="5" name="f1" symbolic="false">100sin(x)</function>
           <function displayDecimals="4" name="f2" symbolic="false">100sin(x)</function>
           <function name="f4" symbolic="false">100sin(x)</function>
           <p name="p1"><evaluate function="$f1" input="1" /></p>
           <p name="p2"><evaluate function="$f2" input="1" /></p>
           <p name="p4"><evaluate function="$f4" input="1" /></p>
           <p name="p6"><evaluate function="$f1" input="1" displayDigits="6" /></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "84.147");
    assert_eq!(text(&doc, "p2"), "84.1471");
    assert_eq!(text(&doc, "p4"), "84.15");
    assert_eq!(text(&doc, "p6"), "84.1471");
    assert_eq!(reference::check(&doc), None);
}

/// A running sum or product shows its entries by its own display settings,
/// as the current core's scan operators pass them to the numbers they make.
#[test]
fn a_running_sum_shows_its_entries_by_its_display_settings() {
    let doc = load(
        r#"<cumulativeSum name="s" displayDigits="5">
             <number>1</number><number>1/4</number><number>1/9</number>
           </cumulativeSum>
           <cumulativeProduct name="c" displayDecimals="2">1.05 1.03 1.08</cumulativeProduct>
           <p name="ps">$s</p><p name="pc">$c</p><p name="p3">$s[3]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s"), "1, 1.25, 1.3611");
    assert_eq!(text(&doc, "ps"), "1, 1.25, 1.3611");
    assert_eq!(text(&doc, "c"), "1.05, 1.08, 1.17");
    assert_eq!(text(&doc, "pc"), "1.05, 1.08, 1.17");
    assert_eq!(text(&doc, "p3"), "1.3611");
    assert_eq!(reference::check(&doc), None);
}
