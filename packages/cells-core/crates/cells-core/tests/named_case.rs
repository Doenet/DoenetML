//! A case's name keys its saved state and names no component: a reference
//! to it, or an extend of it, is the error where it is written
//! (`doenet-e0061`), and the name alone raises nothing.

use cells_core::testing::test_utils::load;

/// The codes of the document's diagnostics.
fn codes(src: &str) -> Vec<&'static str> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .collect()
}

/// A named case nothing reaches loads with no diagnostic.
#[test]
fn a_named_case_alone_raises_nothing() {
    assert_eq!(
        codes(
            r#"<conditionalContent><case name="c" condition="true">a</case></conditionalContent>"#
        ),
        Vec::<&str>::new()
    );
}

/// A bare reference to it, and an extend of it, are each one error.
#[test]
fn a_reference_or_an_extend_of_a_case_is_one_error() {
    for src in [
        r#"<conditionalContent><case name="c" condition="true">a</case></conditionalContent><p>$c</p>"#,
        r#"<conditionalContent><case name="c" condition="true">a</case></conditionalContent><case extend="$c"/>"#,
    ] {
        assert_eq!(codes(src).len(), 1, "{src}: {:?}", codes(src));
    }
}
