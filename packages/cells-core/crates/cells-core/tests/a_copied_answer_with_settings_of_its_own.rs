//! A copy of an answer that writes an attribute deciding how it grades is not
//! supported yet: refused at the copy, and neither a crash nor an answer that
//! earns nothing.

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};

fn refused(doc: &Document) -> usize {
    (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-unsupported" && d.message.contains("how it grades"))
        .count()
}

#[test]
fn a_copy_that_writes_how_it_grades_is_refused_and_the_page_loads() {
    for answer in [
        "<answer name=\"a\"><mathInput name=\"i\"/><award>1</award></answer>",
        "<answer name=\"a\"><award>1</award></answer>",
        "<answer name=\"a\">1</answer>",
        "<answer name=\"a\"><textInput name=\"i\"/><award>x</award></answer>",
        "<answer name=\"a\" type=\"boolean\">true</answer>",
        "<answer name=\"a\"><choice credit=\"1\">x</choice><choice>y</choice></answer>",
    ] {
        for setting in ["symbolicEquality", "displayDigitsForResponses=\"3\""] {
            let source = format!("{answer}<answer name=\"c\" copy=\"$a\" {setting}/>");
            for load in [load, load_unpruned] {
                assert_eq!(refused(&load(&source).unwrap()), 1, "{source}");
            }
        }
        let plain = format!("{answer}<answer name=\"c\" copy=\"$a\"/>");
        assert_eq!(refused(&load(&plain).unwrap()), 0, "{plain}");
    }
}
