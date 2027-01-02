//! An extend of an answer counts its attempts as its source does; where
//! another `maxNumAttempts` applies at the extend than at its source, it
//! stops at that one (`an_answer_in_another_section_s_attempts.rs`), but
//! where more than the limit decides when either stops, as its section's
//! check work, it is refused (#3221).

mod common;

use cells_core::testing::test_utils::load;

const ANSWER: &str =
    r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>"#;

#[test]
fn one_under_a_section_s_own_check_work_is_refused() {
    let doc = load(&format!(
        r#"<section maxNumAttempts="1">{ANSWER}</section><section maxNumAttempts="3" sectionWideCheckWork><answer name="e" extend="$a"/></section>"#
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
