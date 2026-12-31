//! A `target` written as text and references of several pieces
//! (`target="y $e"`) is a list of targets, one position each, a blank
//! among them in no place (#1965).

use cells_core::testing::test_utils::load;

fn p(src: &str) -> String {
    let doc = load(src).unwrap();
    let errs: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-unsupported")
        .map(|d| d.message.clone())
        .collect();
    assert!(errs.is_empty(), "{errs:?}");
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_target_of_a_word_and_a_reference_is_two_targets() {
    assert_eq!(
        p(
            r#"<setup><math name="e"/></setup><p name="p"><indexOf target="y $e">$e y</indexOf></p>"#
        ),
        "2, 0"
    );
    assert_eq!(
        p(
            r#"<setup><math name="f">x</math></setup><p name="p"><indexOf target="y $f">$f y</indexOf></p>"#
        ),
        "2, 1"
    );
}
