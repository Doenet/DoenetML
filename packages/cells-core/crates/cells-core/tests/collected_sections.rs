//! A section a `<collect>` gathers is numbered at its own place, and the
//! sections after the collect count it (PROPERTIES-2.2, #5890).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn what_is_made_of_its_number_follows_its_own() {
    assert_eq!(
        shows(
            r#"<div name="g"><problem name="u"/></div><collect name="c" from="$g" componentType="problem"/><problem name="z"/><p name="p">$u.title, $c[1].title, $c[1].ownNumber, $z.title</p>"#
        ),
        "Problem 1, Problem 2, 2, Problem 3"
    );
}

/// Its full number is after that of the section it is gathered in, not of
/// the one it was written in.
#[test]
fn its_full_number_is_from_where_it_is_gathered() {
    assert_eq!(
        shows(
            r#"<section name="s"><section name="i"/></section><collect name="c" from="$s" componentType="section"/><section name="w"><collect name="c2" from="$s" componentType="section"/></section><p name="p">$i.sectionNumber $c[1].sectionNumber $c2[1].sectionNumber $w.sectionNumber $c2[1].title</p>"#
        ),
        "1.1 2 3.1 3 Section 3.1"
    );
}

/// In a list, its place alone.
#[test]
fn in_a_list_it_shows_no_parents_number() {
    assert_eq!(
        shows(
            r#"<div name="g"><subsection/></div><section/><problems><collect name="c" from="$g" componentType="section"/></problems><p name="p">$c[1].sectionNumber</p>"#
        ),
        "1"
    );
}

/// A number that decides how many a collect before it gathers is a loop,
/// found at load and marked where it is read.
#[test]
fn a_number_that_decides_what_is_collected_before_it_is_a_loop() {
    for src in [
        r#"<collect from="$r" componentType="section"/><section name="s"/><repeatForSequence name="r" to="$s.sectionNumber"><section/></repeatForSequence><p name="p">ok</p>"#,
        r#"<conditionalContent condition="$c[1].ownNumber = 2"><section/></conditionalContent><div name="g"><section/></div><collect name="c" from="$g" componentType="section"/><p name="p">ok</p>"#,
    ] {
        let doc = load(src).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-e0005"], "{src}");
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "ok");
    }
}
