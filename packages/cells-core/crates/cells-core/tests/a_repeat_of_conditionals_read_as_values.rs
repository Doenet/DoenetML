//! A repeat whose iterations each show a conditional, read as a list of
//! values by an operator (`<sum>`, `<max>`), as written inside it or by
//! reference (#3822): no value of an iteration follows the case shown yet,
//! so it is refused with what to write instead, not a bare "no default
//! prop"; with each conditional in a `<number>` it is read, and follows
//! the case shown.

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

const CASES: &str =
    r#"<conditionalContent><case condition="$b">$i</case><else>0</else></conditionalContent>"#;

#[test]
fn a_repeat_of_conditionals_in_a_sum_is_refused_with_what_to_write() {
    for reader in [
        format!(
            r#"<p name="p"><sum><repeatForSequence from="1" to="3" valueName="i">{CASES}</repeatForSequence></sum></p>"#
        ),
        format!(
            r#"<repeatForSequence name="r" from="1" to="3" valueName="i">{CASES}</repeatForSequence><p name="p"><max>$r</max></p>"#
        ),
    ] {
        let doc = load(&format!(r#"<booleanInput name="b"/>{reader}"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"
                    && d.message
                        .contains("write each iteration's conditional in a <number>")),
            "{:?}",
            doc.diagnostics()
        );
    }
}

#[test]
fn each_conditional_in_a_number_is_summed_as_its_case_shows() {
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><p name="p"><sum><repeatForSequence from="1" to="3" valueName="i"><number>{CASES}</number></repeatForSequence></sum></p>"#
    ))
    .unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), "0");
    request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), "6");
}
