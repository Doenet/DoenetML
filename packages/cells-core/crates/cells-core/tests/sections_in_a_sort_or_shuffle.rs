//! The sections a sort or a shuffle orders are numbered in the order it
//! shows them, and the sections after it go on counting them (#5786,
//! #5787).

use cells_core::testing::test_utils::load;

fn shown(src: &str, names: &[&str]) -> Vec<String> {
    let doc = load(src).unwrap();
    (names.iter())
        .map(|n| doc.rendered_text(doc.resolve_path(n).unwrap()))
        .collect()
}

fn section(c: char, title: &str) -> String {
    format!(r#"<section name="{c}"><title>{title}</title><p>${c}.sectionNumber</p></section>"#)
}

#[test]
fn a_shuffle_numbers_them_in_the_order_shown() {
    let secs: String = "abcfg"
        .chars()
        .map(|c| section(c, &c.to_uppercase().to_string()))
        .collect();
    let src = format!(
        r#"<section/><div name="w"><shuffle>{secs}</shuffle></div><section name="s"/><p name="p">$s.sectionNumber</p>"#
    );
    let [w, p] = <[String; 2]>::try_from(shown(&src, &["w", "p"])).unwrap();
    // Whatever the order drawn, the numbers shown are 2 to 6 in turn.
    let numbers: String = w.chars().filter(char::is_ascii_digit).collect();
    assert_eq!(numbers, "23456", "{w}");
    assert_eq!(p, "7");
}

#[test]
fn a_sort_numbers_them_in_its_order() {
    let src = format!(
        r#"<section/><div name="w"><sort sortByProp="title">{}{}</sort></div><section name="s"/><p name="p">$s.sectionNumber</p>"#,
        section('x', "C"),
        section('y', "A")
    );
    assert_eq!(shown(&src, &["w", "p"]), ["A2C3", "4"]);
}

#[test]
fn a_select_after_a_shuffle_goes_on() {
    let src = format!(
        r#"<section/><div name="d"><shuffle>{}{}{}</shuffle></div><div name="e"><select numToSelect="2"><option>{}</option><option>{}</option></select></div><section name="s"/><p name="p">$s.sectionNumber</p>"#,
        section('x', "X"),
        section('y', "X"),
        section('z', "X"),
        section('u', "X"),
        section('v', "X")
    );
    assert_eq!(shown(&src, &["d", "e", "p"]), ["X2X3X4", "X5X6", "7"]);
}
