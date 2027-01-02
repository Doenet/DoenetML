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

#[test]
fn a_section_a_select_or_a_conditional_makes_is_shown_through_its_copy() {
    // Which one is copied only the build knows, and its tag with it.
    for (body, shown) in [
        (
            r#"<select name="s"><option><section name="x"><p>one</p></section></option></select><p name="p"/><section extend="$s.x"><p name="q">two</p></section>"#,
            "",
        ),
        (
            r#"<section/>$sel<section name="s"/><select name="sel"><option><section name="k"><p>see $s.title</p></section></option></select><p name="p">$sel.k.title</p>"#,
            "Section 4",
        ),
        (
            r#"<div name="g"><conditionalContent><case condition="true"><section name="q"/><figure name="f"/></case></conditionalContent></div><div extend="$g" name="h"/><p name="p">$h.q.title $g.q.title $h.f.figureName $g.f.figureName</p>"#,
            "Section 2 Section 1 Figure 2 Figure 1",
        ),
    ] {
        let doc = load(body).unwrap();
        assert!(
            !doc.diagnostics().iter().any(|d| d.code == "doenet-e0002"),
            "{body}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(common::text(&doc, "p"), shown, "{body}");
    }
}
