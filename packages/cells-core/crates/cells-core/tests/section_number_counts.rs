//! A count that reads a section's number its own count decides is a
//! cycle, an error at the reference, with the rest shown (NAMES-1.7,
//! DIAGNOSTICS-2.5, #4346); a text read whole where a count is wanted is
//! the number it writes.

use cells_core::testing::test_utils::load;

fn cycle_codes(src: &str) -> (Vec<String>, Option<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a") && c != "doenet-i0023")
        .collect();
    let p = doc.resolve_path("p").map(|c| doc.rendered_text(c));
    (codes, p)
}

#[test]
fn a_selection_count_from_a_later_section_number_is_a_cycle() {
    let (codes, p) = cycle_codes(
        r#"<select numToSelect="$s.sectionNumber"><option><section/></option><option><p/></option></select><section name="s"><p name="p">hi</p></section>"#,
    );
    assert_eq!(codes, ["doenet-e0005"]);
    assert_eq!(p.as_deref(), Some("hi"));
}

#[test]
fn a_repeat_count_from_a_later_problem_number_is_a_cycle() {
    let (codes, p) = cycle_codes(
        r#"<problems><repeatForSequence to="$b.sectionNumber"><problem/></repeatForSequence><problem name="b"><p name="p">hi</p></problem></problems>"#,
    );
    assert_eq!(codes, ["doenet-e0005"]);
    assert_eq!(p.as_deref(), Some("hi"));
}

#[test]
fn a_repeat_count_from_an_earlier_section_number_is_its_number() {
    let doc = load(
        r#"<section name="s"/><section name="t"/><repeatForSequence name="r" to="$t.sectionNumber"><section/></repeatForSequence><p name="p">$r</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-") || d.code == "doenet-e0005")
        .map(|d| d.code.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(doc.value("r", "length"), Some(2.0));
}

#[test]
fn a_select_boxed_by_the_cycle_keeps_its_variants_info() {
    let doc = load(
        r#"<select numToSelect="$s.ownNumber"><option><section/></option><option><section/></option></select><section name="s"><p name="p">hi</p></section>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, ["doenet-e0005", "doenet-i0023"]);
}

#[test]
fn a_cycle_through_a_copy_of_a_group_is_marked_where_its_original_is_written() {
    let doc = load(
        r#"$g<section name="s"><p name="p">hi</p></section><group name="g"><conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent></group>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0005")
        .collect();
    assert_eq!(errors.len(), 1);
    // At the reference the condition writes, the section shown.
    let shown = doc.resolve_path("p").map(|c| doc.rendered_text(c));
    assert_eq!(shown.as_deref(), Some("hi"));
}
