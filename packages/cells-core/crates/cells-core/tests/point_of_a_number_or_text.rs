//! A point holding a number is one coordinate, the number, and one
//! holding a text the math it writes, written there or named, in a copy
//! too (COPIES-1.10, #4969).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_point_of_a_number_or_a_text_is_its_value() {
    for (body, shows) in [
        (r#"<point><number>3</number></point>"#, "3"),
        (r#"<point>$n</point>"#, "3"),
        (r#"<point copy="$P"><number>3</number></point>"#, "3"),
        (r#"<point><text>(5,6)</text></point>"#, "(5, 6)"),
        (r#"<point>$t</point>"#, "(5, 6)"),
        (r#"<point copy="$P"><text>(5,6)</text></point>"#, "(5, 6)"),
    ] {
        let doc = load(&format!(
            r#"<setup><point name="P">(1,2)</point><number name="n">3</number><text name="t">(5,6)</text></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells-")),
            "{body}: {:?}",
            doc.diagnostics()
        );
    }
}
