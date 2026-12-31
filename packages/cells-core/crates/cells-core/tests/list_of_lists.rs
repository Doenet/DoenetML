//! A list is one-dimensional (LISTS-2.11): an item that would make a list
//! of lists is an error at the item, which shows `＿`, while the rest of
//! the list stands; a wrapper of one component is that component
//! (LISTS-2.5).

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

/// The codes of the document's errors: the cells core's own and the
/// current core's (`doenet-e…`).
fn errors(doc: &Document) -> Vec<&str> {
    doc.diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| c.starts_with("cells-") || c.starts_with("doenet-e"))
        .collect()
}

/// A group holding a selection of several, as an item, is an error at the
/// group; the list keeps its other items.
#[test]
fn a_group_holding_a_collection_is_an_error_at_the_item() {
    let doc = load(
        r#"<list name="l"><group><select numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></group> 3</list>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["cells-list-of-lists"]);
    assert_eq!(shown(&doc, "l"), "＿, 3");
}

/// A reference to a repeat of repeats is an error at the reference.
#[test]
fn a_reference_to_a_repeat_of_repeats_is_an_error_at_it() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="i"><repeat for="3 4" valueName="j"><number>$i+$j</number></repeat></repeat><list name="l">$r</list>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["cells-list-of-lists"]);
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "cells-list-of-lists")
        .unwrap();
    assert!(d.message.contains("`$r`"), "{}", d.message);
    assert_eq!(shown(&doc, "l"), "＿");
}

/// A group of several is an error in a list whose `type` converts its
/// entries, and one content item elsewhere: a sort of it beside a math is
/// no list of lists.
#[test]
fn a_group_of_several_is_an_error_only_where_entries_are_converted() {
    let typed =
        load(r#"<list name="l" type="math"><group><math>1</math><math>x</math></group></list>"#)
            .unwrap();
    assert_eq!(errors(&typed), ["cells-list-of-lists"]);
    let sort = load(r#"<sort><group><math>1</math><math>2</math></group><math>3</math></sort>"#);
    if let Ok(doc) = sort {
        assert!(
            !errors(&doc).contains(&"cells-list-of-lists"),
            "{:?}",
            errors(&doc)
        );
    }
}

/// A wrapper of one input, as an item, is the input's value.
#[test]
fn a_wrapper_of_one_input_is_its_value() {
    let doc = load(
        r#"<group name="g"><mathInput name="mi" prefill="2"/></group><list name="l">$g 1</list>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(shown(&doc, "l"), "2, 1");
}

/// A reference to a repeat whose iterations each hold a `<list>` is an
/// error at the reference (LISTS-2.11).
#[test]
fn a_reference_to_a_repeat_of_lists_is_an_error_at_it() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><list>$v 9</list></repeat><list>$r</list><p>c</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["cells-list-of-lists"]);
}

/// A group that is a list (text that splits, one reference to a repeat),
/// written as an item of a `<list>`, and a reference to a list of
/// components holding a group of several, in a list with a value type,
/// are each a list of lists (LISTS-2.11, #3163): an error.
#[test]
fn a_group_that_is_a_list_is_no_item() {
    for src in [
        r#"<list><group>a, b, c</group></list>"#,
        r#"<repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><list><group>$r</group> 3</list>"#,
        r#"<list name="l"><group><math>1</math><math>x</math></group></list><list type="math">$l</list>"#,
    ] {
        let doc = cells_core::testing::test_utils::load_unpruned(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-list-of-lists"),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A value made from a `<group>` that holds nothing is missing, with an
/// info at it (doenet-i0055), not refused (#3163).
#[test]
fn a_value_made_from_an_empty_group_is_missing() {
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<group name="g"></group><math name="m" extend="$g"/>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-i0055"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("m").unwrap()), "＿");
}

/// A repeat whose iterations each hold several components is no list of
/// values: read as a value it is refused, as before #3822 made a repeat of
/// one component an iteration its values' list (lists.md, a sort of a
/// repeat's iterations of several).
#[test]
fn a_repeat_of_several_components_an_iteration_is_no_value() {
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<p><sort name="s"><repeat for="1 2" valueName="v"><math>$v</math><math>2$v</math></repeat></sort></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-no-default-prop"),
        "{:?}",
        doc.diagnostics()
    );
}

/// An index into a list of components naming a group of several is a
/// copy of the group, whole (#3163 A, LISTS-2.5).
#[test]
fn an_index_naming_a_group_copies_it() {
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<list name="l"><group><math>1</math><math>x</math></group></list><p name="p">$l[1]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1x");
}

/// A group of several by reference in a list of points is an error at the
/// reference, a missing point.
#[test]
fn a_group_of_several_in_a_list_of_points_is_an_error_at_it() {
    let doc = load(
        r#"<group name="g"><math>1</math><math>2</math></group><list name="l" type="point">$g</list>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["cells-list-of-lists"]);
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "cells-list-of-lists")
        .unwrap();
    assert!(d.message.contains("<group>"), "{}", d.message);
}

/// A shuffle keeps a group of several whole, written in it or an item of
/// a list of components it reads.
#[test]
fn a_shuffle_keeps_a_group_of_several_whole() {
    let written = load(
        r#"<shuffle name="s"><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group></shuffle>"#,
    )
    .unwrap();
    assert!(errors(&written).is_empty(), "{:?}", errors(&written));
    assert_eq!(shown(&written, "s"), "12, 12");
    let listed = load(
        r#"<list name="l"><group><math>1</math><math>x</math></group></list><shuffle name="s">$l</shuffle>"#,
    )
    .unwrap();
    assert!(errors(&listed).is_empty(), "{:?}", errors(&listed));
    assert_eq!(shown(&listed, "s"), "1x");
}
