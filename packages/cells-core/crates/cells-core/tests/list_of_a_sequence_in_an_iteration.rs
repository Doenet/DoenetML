//! A list made from a `<sequence>` whose bounds follow a value, by its name
//! or as the one thing an iteration holds, lists that one's entries
//! (COPIES-1.1, LISTS-2.5, REPEATS-1.2).
mod common;

use cells_core::testing::test_utils::load;

const SOURCES: &str = r#"<mathInput name="n" prefill="2"/><setup>
    <sequence name="s" from="$n" to="3"/>
    <repeat name="r" for="1 2" valueName="v"><sequence name="q" from="$v" to="3"/></repeat></setup>"#;

/// What the list `made` named `a` shows and counts, at `n` of 2, of 1 and
/// of 5.
#[track_caller]
fn shows(made: &str, two: &str, one: &str, five: &str) {
    let mut doc = load(&format!(r#"{SOURCES}<p name="p">{made}|$a.numItems</p>"#)).unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), two, "{made}");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(p(&doc), one, "{made} at 1");
    common::type_into(&mut doc, "n", "5");
    assert_eq!(p(&doc), five, "{made} at 5");
}

#[test]
fn a_copy_of_a_sequence_loads() {
    // The whole document failed to load.
    shows(r#"<list name="a" copy="$s"/>"#, "2, 3|2", "1, 2, 3|3", "|0");
    shows(
        r#"<list name="a" type="number" copy="$s"/>"#,
        "2, 3|2",
        "1, 2, 3|3",
        "|0",
    );
}

#[test]
fn an_iteration_of_one_sequence_is_its_entries() {
    for made in [
        r#"<list name="a" extend="$r[$n]"/>"#,
        r#"<list name="a">$r[$n]</list>"#,
        r#"<list name="a">$r[$n].q</list>"#,
        r#"<list name="a" type="number">$r[$n]</list>"#,
    ] {
        shows(made, "2, 3|2", "1, 2, 3|3", "＿|1");
    }
    shows(
        r#"<list name="a">$r[$n] 7</list>"#,
        "2, 3, 7|3",
        "1, 2, 3, 7|4",
        "＿, 7|2",
    );
    let first = "1, 2, 3|3";
    shows(r#"<list name="a" extend="$r[1]"/>"#, first, first, first);
    shows(r#"<list name="a" copy="$r[1]"/>"#, first, first, first);
}

#[test]
fn a_list_input_in_an_iteration_takes_a_list_of_another_count() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><setup><repeat name="r" for="1 2"><mathInput list name="l" prefill="1,2,3"/></repeat></setup><p name="p"><list name="a">$r[$n].l</list>|$a.numItems</p><mathInput list name="u" bindValueTo="$a"/>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "u", "4,5");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "4, 5|2");
}

/// What `p`, holding `body`, shows at `n` of 2, of 1 and of 5.
#[track_caller]
fn reads(body: &str, two: &str, one: &str, five: &str) {
    let mut doc = load(&format!(r#"{SOURCES}<p name="p">{body}</p>"#)).unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), two, "{body}");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(p(&doc), one, "{body} at 1");
    common::type_into(&mut doc, "n", "5");
    assert_eq!(p(&doc), five, "{body} at 5");
}

#[test]
fn a_repeat_over_one_has_an_item_for_each_entry() {
    for of in ["$r[$n]", "$r[$n].q"] {
        reads(
            &format!(
                r#"<repeat name="w" for="{of}" valueName="v" indexName="i">$i:<number>$v</number></repeat>|$w.numItems"#
            ),
            "1:2, 2:3|2",
            "1:1, 2:2, 3:3|3",
            "1:＿|1",
        );
    }
}

#[test]
fn one_named_by_a_changing_index_shows_its_entries() {
    reads("$r[$n].q", "2, 3", "1, 2, 3", "＿");
}
