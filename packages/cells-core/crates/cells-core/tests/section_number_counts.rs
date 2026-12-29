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

/// A count inside a repeat over sections that reads a later section's
/// number is the same loop, marked at the reference, not at the repeat
/// whose iterations close it too (#4346).
#[test]
fn a_count_inside_a_repeat_of_sections_is_marked_at_the_reference() {
    let doc = load(
        r#"<section/><repeat for="$a" valueName="v"><repeatForSequence to="$s.sectionNumber">$v</repeatForSequence></repeat><section name="a"/>
           <section name="s"><p name="p">hi</p></section>"#,
    )
    .unwrap();
    let cycles: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert_eq!(cycles.len(), 1, "{cycles:?}");
    assert_eq!(cycles[0].code, "doenet-e0005");
    assert!(
        cycles[0].message.contains("$s.sectionNumber"),
        "{}",
        cycles[0].message
    );
    let shown = doc.resolve_path("p").map(|c| doc.rendered_text(c));
    assert_eq!(shown.as_deref(), Some("hi"));
}

/// A repeat over sections numbers what `$v` shows of each item, once per
/// iteration, as the current core does; the item, never drawn, takes no
/// place (ADR 0144, #4346).
#[test]
fn a_repeat_over_sections_numbers_each_iteration_once() {
    let doc = load(
        r#"<section name="a"><p>x</p></section><section name="c"/><repeat for="$a $c $a" valueName="v">$v</repeat><section name="b"/>
           <p name="p">$a.sectionNumber $c.sectionNumber $b.sectionNumber</p>"#,
    )
    .unwrap();
    let shown = doc.resolve_path("p").map(|c| doc.rendered_text(c));
    assert_eq!(shown.as_deref(), Some("1 2 6"));
}

/// The answers of a repeat over sections are scored once per iteration,
/// as what `$v` shows; the hidden item adds no weight (ADR 0144, #4346).
/// The current core gives 1/3 here: credit 1+1 of weight 1+3+1+1+3.
#[test]
fn a_repeat_over_sections_scores_each_iteration_once() {
    let mut doc = load(
        r#"<section name="a"><answer name="q"><mathInput prefill="x"/>x</answer></section>
           <section name="c"><answer name="q2" weight="3"><mathInput prefill="y"/>x</answer></section>
           <repeat for="$a $c $a" valueName="v">$v</repeat><p name="p">$_document1.creditAchieved</p>"#,
    )
    .unwrap();
    let q = doc.resolve_path("q").unwrap();
    doc.act(q, "submitAnswer", &[]);
    let shown = doc.resolve_path("p").map(|c| doc.rendered_text(c));
    assert_eq!(shown.as_deref(), Some("0.333"));
}
