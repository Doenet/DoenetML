//! A size an extend, a copy or a copyWithState of a text input writes that
//! can't be read is an error at it, and the size is the source's
//! (REFERENCES-1.5, #5092).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn an_unreadable_size_on_an_extend_is_the_sources() {
    let doc = load(
        r#"<textInput name="t" expanded width="300px"/>
<textInput name="t1" extend="$t" width="wide"/>
<textInput name="t2" copy="$t" width="-20px"/>
<textInput name="t3" copyWithState="$t" width="300 furlongs"/>
<textInput name="u" width="wide"/>"#,
    )
    .unwrap();
    for n in ["t", "t1", "t2", "t3"] {
        assert_eq!(
            doc.text_value(doc.cell(n, "width").unwrap()),
            "300px",
            "{n}"
        );
    }
    // Written alone, the default.
    assert_ne!(doc.text_value(doc.cell("u", "width").unwrap()), "300px");
    let bad = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-bad-size")
        .count();
    assert_eq!(bad, 4);
}
