//! One list of several, by an index into the repeat that makes them or the
//! collect that gathers them (`$r[2]`, `$c[2]`), read as that list wherever
//! a list is (LISTS-2.4); the whole of them, a list of lists, an error
//! (LISTS-2.11, REPEATS-2.1).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

const REPEAT: &str = r#"<setup><repeat name="c" for="1 2" valueName="i"><list type="number" name="l">$i 5</list></repeat></setup>"#;
const NUMBERS: &str = r#"<setup><group name="g"><list type="number">1 2</list><list type="number">3 4 5</list></group><collect name="c" componentType="numberList" from="$g"/></setup>"#;

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// What `<p name="p">` of `body` after `before` shows, with no error.
fn clean(before: &str, body: &str) -> String {
    let doc = load(&format!("{before}<p name=\"p\">{body}</p>")).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{body}: {errors:?}");
    shown(&doc)
}

#[test]
fn one_list_is_its_entries() {
    let every = "<sum>$c[2]</sum>|<max>$c[2] 3</max>|<count>$c[2]</count>|<list>$c[2] 7</list>|<sort>$c[2] 1</sort>|<text>$c[2]</text>|<repeat for=\"$c[2]\" valueName=\"v\"><number>$v+1</number></repeat>";
    assert_eq!(clean(REPEAT, every), "7|5|2|2, 5, 7|1, 2, 5|2, 5|3, 6");
    assert_eq!(
        clean(
            REPEAT,
            "<sum>$c[2].l</sum>|<list>$c[2].l 7</list>|<count>$c[2].l</count>"
        ),
        "7|2, 5, 7|2"
    );
    assert_eq!(
        clean(NUMBERS, every),
        "12|5|3|3, 4, 5, 7|1, 3, 4, 5|3, 4, 5|4, 5, 6"
    );
}

/// By an index only the run knows: past the count, one blank item.
#[test]
fn one_list_by_a_live_index() {
    let mut doc = load(&format!(
        r#"{REPEAT}<mathInput name="i" prefill="2"/><p name="p"><sum>$c[$i]</sum>|<count>$c[$i]</count>|<count>$c[$i] 7</count></p>"#
    ))
    .unwrap();
    assert_eq!(shown(&doc), "7|2|3");
    common::type_into(&mut doc, "i", "1");
    assert_eq!(shown(&doc), "6|2|3");
    common::type_into(&mut doc, "i", "3");
    assert_eq!(shown(&doc), "\u{ff3f}|1|2");
}

/// An iteration that holds a repeat is that repeat's items.
#[test]
fn an_iteration_s_repeat_is_its_items() {
    let before = r#"<setup><mathInput name="n" prefill="2"/><repeat name="c" for="1 2" valueName="i"><repeatForSequence from="1" to="$n" valueName="k"><number>$i+$k</number></repeatForSequence></repeat></setup>"#;
    assert_eq!(
        clean(
            before,
            r#"<sum>$c[2]</sum>|<count>$c[2]</count>|<sort>$c[2] 0</sort>|<indexOf target="4">$c[2]</indexOf>"#
        ),
        "7|2|0, 3, 4|2"
    );
}

/// An item a collect gathers beside others in a list, its style and hide
/// found once the collects have gathered.
#[test]
fn a_gathered_component_is_an_item() {
    let before = r#"<setup><group name="g"><math>x</math><math>y</math></group><collect name="c" componentType="math" from="$g"/></setup>"#;
    assert_eq!(
        clean(before, "<list>$c[1] 7</list>|<list>$c[2]</list>"),
        "x, 7|y"
    );
}

#[test]
fn the_lists_whole_are_a_list_of_lists() {
    for (before, body) in [
        (REPEAT, "<sum>$c</sum>"),
        (
            REPEAT,
            "<repeat for=\"$c\" valueName=\"v\"><number>$v</number></repeat>",
        ),
        (NUMBERS, "<sum>$c</sum>"),
        (NUMBERS, "<sort>$c</sort>"),
        (NUMBERS, "<list>$c</list>"),
        (
            NUMBERS,
            "<list><collect componentType=\"numberList\" from=\"$g\"/></list>",
        ),
        (NUMBERS, "<list type=\"number\">0 $c</list>"),
        (NUMBERS, "<count>$c</count>"),
        (
            NUMBERS,
            "<repeat for=\"$c\" valueName=\"v\"><number>$v</number></repeat>",
        ),
    ] {
        let doc = load(&format!("{before}<p name=\"p\">{body}</p>")).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-list-of-lists"),
            "{before}{body}: {:?}",
            doc.diagnostics()
        );
    }
}
