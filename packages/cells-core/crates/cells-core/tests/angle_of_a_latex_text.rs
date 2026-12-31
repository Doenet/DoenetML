//! A math or an angle of a text that holds LaTeX with no `isLatex` is
//! missing, with an info at it; with `isLatex`, an angle of it is the
//! measure its LaTeX writes, as a math of it is (REFERENCES-2.2,
//! VALUES-2.7, #4336).

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn an_angle_of_a_latex_text() {
    let doc = load(
        r#"<setup><text name="t">\frac{\pi}{2}</text><text name="u" isLatex>\frac{\pi}{2}</text></setup><p name="p"><angle extend="$t"/>|<math extend="$t"/>|<angle name="a" extend="$u"/>|$a.radians</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "＿|＿|π/2|π/2");
    let infos: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0053")
        .collect();
    assert_eq!(infos.len(), 2, "{infos:?}");
}
