//! A section, a titled block or a figure in an extend of what holds it is
//! numbered where it is shown, and says that number (PROPERTIES-2.2, #4377).

mod common;

use cells_core::testing::test_utils::load;

fn shows(source: &str) -> String {
    common::text(&load(source).unwrap(), "p")
}

#[test]
fn in_an_extend_of_a_div() {
    let section = r#"<div extend="$d" name="e"/><section name="s"/><div name="d"><section name="y"><section name="z"/></section></div>"#;
    assert_eq!(
        shows(&format!(
            r#"{section}<p name="p">$e.y.sectionNumber, $e.y.title, $e.y.z.title, $s.title, $d.y.title</p>"#
        )),
        "1, Section 1, Section 1.1, Section 2, Section 3"
    );
    let blocks = r#"<div name="d"><theorem name="t"/><figure name="f"><caption>c</caption></figure></div><div extend="$d" name="e"/>"#;
    assert_eq!(
        shows(&format!(
            r#"{blocks}<p name="p">$d.t.title, $e.t.title, $d.f.figureName, $e.f.figureName</p>"#
        )),
        "Theorem 1, Theorem 2, Figure 1, Figure 2"
    );
}

#[test]
fn in_an_extend_of_an_extend_and_in_a_repeat() {
    assert_eq!(
        shows(
            r#"<div name="d"><problem name="y"/><section name="z"/><figure name="f"><caption>c</caption></figure></div><div extend="$d" name="e"/><div extend="$e" name="g"/><p name="p">$g.y.title, $g.z.title, $g.f.figureName</p>"#
        ),
        "Problem 3, Section 3, Figure 3"
    );
    assert_eq!(
        shows(
            r#"<repeat name="r" for="1 2"><div name="q"><section name="y"/></div><div extend="$q" name="w"/></repeat><p name="p">$r[1].w.y.title, $r[2].q.y.title, $r[2].w.y.title</p>"#
        ),
        "Section 2, Section 3, Section 4"
    );
}
