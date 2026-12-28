//! `referencesAreFunctionSymbols` on the types the current core makes
//! maths of (#2986, #2866): a `<math>` written in one that writes none
//! reads the one it is in, as the current core's maths fall back to their
//! parent's; a `<convertSetToList>` and a `<matrix>` read their own text
//! with it.

use cells_core::testing::test_utils::load;

/// The text element `name` shows, and the codes of the document's
/// diagnostics.
fn shown(src: &str, name: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    let at = doc.resolve_path(name).expect("the element");
    (doc.rendered_text(at), codes)
}

const F: &str = r#"<math name="f">x^2</math>"#;

#[test]
fn a_math_in_an_operator_reads_the_operators_function_references() {
    let (text, codes) = shown(
        &format!(
            r#"{F}<product name="p" referencesAreFunctionSymbols="$f"><math>$f(2)</math> 3</product>"#
        ),
        "p",
    );
    assert_eq!(text, "x²(2) * 3");
    assert!(codes.is_empty(), "{codes:?}");
    // Its own, where it writes one: here none.
    let (text, _) = shown(
        &format!(
            r#"{F}<product name="p" referencesAreFunctionSymbols="$f"><math referencesAreFunctionSymbols="">$f(2)</math> 3</product>"#
        ),
        "p",
    );
    assert_eq!(text, "x² * 2 * 3");
}

#[test]
fn a_math_in_a_list_reads_the_lists_function_references() {
    let (text, codes) = shown(
        &format!(
            r#"{F}<list name="l" referencesAreFunctionSymbols="$f"><math>$f(2)</math> 3</list>"#
        ),
        "l",
    );
    assert_eq!(text, "x²(2), 3");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn a_set_converted_and_a_matrix_read_their_text_with_function_references() {
    let (text, codes) = shown(
        &format!(
            r#"{F}<convertSetToList name="c" referencesAreFunctionSymbols="$f">{{$f(2), 3}}</convertSetToList>"#
        ),
        "c",
    );
    assert_eq!(text, "x²(2), 3");
    assert!(codes.is_empty(), "{codes:?}");
    let (text, _) = shown(
        &format!(r#"{F}<convertSetToList name="c">{{$f(2), 3}}</convertSetToList>"#),
        "c",
    );
    assert_eq!(text, "x² * 2, 3");
    let (text, codes) = shown(
        &format!(r#"{F}<matrix name="m" referencesAreFunctionSymbols="$f">$f(2)</matrix>"#),
        "m",
    );
    assert_eq!(text, "[[x²(2)]]");
    assert!(codes.is_empty(), "{codes:?}");
    let (text, codes) = shown(
        &format!(
            r#"{F}<matrix name="m" numRows="1" referencesAreFunctionSymbols="$f">$f(2)</matrix>"#
        ),
        "m",
    );
    assert_eq!(text, "[[x²(2)]]");
    assert!(codes.is_empty(), "{codes:?}");
}
