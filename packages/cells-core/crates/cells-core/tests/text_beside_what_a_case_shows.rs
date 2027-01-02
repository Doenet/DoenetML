//! What stands for a conditional read as a value is the one component a case
//! shows only where no text is beside it: that is part of the value.

use cells_core::testing::test_utils::load;
mod common;
use common::text;

#[test]
fn text_beside_what_a_case_shows_is_never_left_out() {
    for cases in [
        r#"<case condition="true">3+<number>4</number></case>"#,
        r#"<case condition="$b">1</case><case condition="true">3+<number>4</number></case>"#,
        r#"<case condition="true">3+<number>4</number></case><else><number>5</number></else>"#,
        r#"<case condition="true"><group>3+<number>4</number></group></case><else><number>5</number></else>"#,
    ] {
        for reads in ["<math>$c</math>", "<number>$c</number>", "<sum>$c</sum>"] {
            let doc = load(&format!(
                r#"<booleanInput name="b"/><setup><conditionalContent name="c">{cases}</conditionalContent></setup><p name="p">{reads}</p>"#
            ))
            .unwrap();
            let shown = text(&doc, "p");
            assert!(
                shown != "4" && (shown == "7" || shown == "3 + 4" || !doc.diagnostics().is_empty()),
                "{cases} {reads}: {shown}"
            );
        }
    }
}
