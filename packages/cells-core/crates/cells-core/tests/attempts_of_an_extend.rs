//! An extend of an answer counts its attempts as its source does; where
//! another `maxNumAttempts` applies at the extend than at its source, it
//! would silently stop at its source's, so it is refused (#3221).

mod common;

use cells_core::testing::test_utils::load;

const ANSWER: &str =
    r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>"#;

#[test]
fn an_extend_in_a_section_with_another_max_num_attempts_is_refused() {
    let doc = load(&format!(
        r#"<section maxNumAttempts="1">{ANSWER}</section><section maxNumAttempts="3"><answer name="e" extend="$a"/></section>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" && d.message.contains("maxNumAttempts")),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn an_extend_where_the_same_max_num_attempts_applies_is_built() {
    for doc in [
        format!(r#"<section maxNumAttempts="1">{ANSWER}<answer name="e" extend="$a"/></section>"#),
        format!(r#"{ANSWER}<answer name="e" extend="$a"/>"#),
    ] {
        let doc = load(&doc).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-unsupported"),
            "{:?}",
            doc.diagnostics()
        );
    }
}
