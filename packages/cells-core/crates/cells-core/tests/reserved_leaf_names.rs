//! A reference inside math is spelled for the engine as a leaf symbol,
//! `cellN<i>` or `cellM<i>` (`sym::engine::leaf_name`). An author's or a
//! student's own word of that spelling would be read back as a reference
//! the math does not have, so it is refused: a located `cells-bad-math` in
//! the source, the blank in a student's input. Found by stream B's fuzzer.

use cells_core::testing::test_utils::load;

fn codes(source: &str) -> Vec<&'static str> {
    let doc = load(source).unwrap();
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_word_spelled_as_a_leaf_is_refused_where_it_is_written() {
    for source in [
        "<math name=\"m\">cellM0</math>",
        "<math name=\"m\">x + cellN0</math>",
        "<math name=\"m\">3cellM3-33333std</math>",
        "<number name=\"n\">cellN5 + 1</number>",
        "<number name=\"a\">2</number><math name=\"m\">$a + cellN0</math>",
        "<math name=\"m\" format=\"latex\">\\frac{cellM1}{2}</math>",
        "<point name=\"p\">(cellN0, 1)</point>",
        // After a letter the parser splits off (found by the fuzzer: the
        // build indexed a reference the math did not have).
        "<math name=\"m\">lωcellN1</math>",
        "<math name=\"m\">xcellN0</math>",
    ] {
        let codes = codes(source);
        assert!(codes.contains(&"cells-bad-math"), "{source}: {codes:?}");
    }
}

#[test]
fn a_word_merely_like_a_leaf_is_math_as_usual() {
    for source in [
        "<math name=\"m\">cell + N0</math>",
        "<math name=\"m\">cellN</math>",
        "<number name=\"n\">2</number>",
    ] {
        assert_eq!(codes(source), Vec::<&str>::new(), "{source}");
    }
}

#[test]
fn a_student_typing_a_leaf_spelling_is_refused_as_invalid_input() {
    let mut doc = load(r#"<mathInput name="mi"/><math name="m">$mi + 1</math>"#).unwrap();
    for typed in ["cellM0", "x + cellN0", "3cellM3-33333std"] {
        assert!(doc.parse_math(typed).is_err(), "{typed}");
    }
    assert!(doc.parse_math("cell N0").is_ok());
}

#[test]
fn a_prefill_spelled_as_a_leaf_loads() {
    // What a mathInput shows before it is typed in is read as a student's
    // text would be, or refused; either way the document loads.
    let doc = load(r#"<mathInput name="mi" prefill="cellM0"/><math name="m">$mi + 1</math>"#);
    assert!(doc.is_ok());
}
