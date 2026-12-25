//! A number made from a `<latex>` is what its LaTeX writes, and missing,
//! with an info at it, for one that writes no number (VALUES-2.7, #4516).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_number_of_latex_that_writes_none_is_missing() {
    let src = r#"<setup><latex name="a">2^{3}</latex><latex name="b">hello</latex><latex name="c">\frac{x}{2}</latex></setup><p name="z"><number extend="$a"/>|<number extend="$b"/>|<number extend="$c"/>|<number>$a</number></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "z"), "8|＿|＿|8");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-i0053", "doenet-i0053"]);
    }
}
