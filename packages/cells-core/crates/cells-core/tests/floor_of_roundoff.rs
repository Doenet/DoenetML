//! `floor` and `ceil` of a value within roundoff of a whole number are
//! that number, wherever they are computed (math.functions, #4736, #4738).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_floor_or_ceil_counts_roundoff_as_the_whole_number() {
    for (content, shows) in [
        ("<number>floor(0.29*100)</number>", "29"),
        ("<number>ceil(0.07*100)</number>", "7"),
        ("<boolean>floor(0.29*100) = 29</boolean>", "true"),
        ("<math simplify>floor(0.29*100)</math>", "29"),
        ("<math simplify>ceil(0.07*100) + x</math>", "x + 7"),
        ("<math simplify>floor($a*100)</math>", "29"),
        ("<number>$$f(0.29)</number>", "29"),
        (
            r#"<evaluate function="$g" input="0.07" simplify/>"#,
            "c + 7",
        ),
        // As written, and where only plain numbers are worked out.
        ("<math>floor(0.29*100)</math>", "floor(0.29 * 100)"),
        (
            r#"<math simplify="numbers">floor(2.5) x</math>"#,
            "x floor(2.5)",
        ),
        // Further away than roundoff.
        ("<number>floor(28.999999999)</number>", "28"),
        ("<math simplify>ceil(7.000000001)</math>", "8"),
        ("<number>floor(0)</number>", "0"),
    ] {
        let functions = match content.contains("$$f") || content.contains("$g") {
            true => {
                r#"<function name="f">floor(100x)</function><function name="g">ceil(100x)+c</function>"#
            }
            false => "",
        };
        let src = format!(
            r#"<setup><mathInput name="a" prefill="0.29"/>{functions}</setup><p name="p">{content}</p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), shows, "{content}");
        }
    }
}
