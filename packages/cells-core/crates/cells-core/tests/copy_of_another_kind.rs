//! A copy (`copy=`) holds the value its referent has when it is made, as
//! that value is held. A number's copy of a text seeds from the number
//! the text reads as, not the text's string id (a debug build panicked in
//! the seal's type check on that); a math's copy of a text is refused
//! until a seed of the converted value is made. A text's copy of a value
//! shows it (COPIES-1.8), and a copy of the same type is unchanged.

mod common;
use cells_core::testing::test_utils::load;
use common::text;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_copy_of_another_kind_is_refused() {
    let src = r#"<text name="t">x</text><math copy="$t"/>"#;
    let codes = codes(src);
    assert!(codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
}

#[test]
fn a_number_copy_of_a_text_is_the_number_it_reads_as() {
    let doc = load(r#"<text name="t">3</text><p name="p"><number copy="$t"/></p>"#).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "3");
}

#[test]
fn a_copy_of_the_same_kind_is_unchanged() {
    for src in [
        r#"<number name="n">3</number><number copy="$n"/>"#,
        r#"<text name="t">a</text><text copy="$t"/>"#,
        r#"<number name="n">3</number><text copy="$n"/>"#,
        r#"<math name="m">1</math><text copy="$m"/>"#,
    ] {
        let codes = codes(src);
        assert!(!codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
    }
}

/// An extend of a one-pick `<selectFromSequence>` as the type it picks is
/// its pick (tests/choice.rs); as another type, or of several picks, it is
/// refused where it is built (`doenet-e0065`), and its props are not
/// aliased by position to the selection's, whose table is another, so a
/// debug build no longer panicked in the seal's type check on the way.
#[test]
fn an_extend_of_a_select_from_sequence_as_another_type_is_refused_not_misread() {
    for src in [
        r#"<selectFromSequence type="letters" name="r" from="u" to="y"/><boolean extend="$r" name="t"/>"#,
        r#"<selectFromSequence name="r" from="1" to="5" numToSelect="2"/><number extend="$r" name="t"/>"#,
    ] {
        assert_eq!(codes(src).len(), 1, "{src}: {:?}", codes(src));
    }
    for src in [
        r#"<selectFromSequence type="letters" name="r" from="u" to="y"/><text extend="$r" name="t"/>"#,
        r#"<selectFromSequence name="r" from="1" to="5"/><number extend="$r" name="t"/>"#,
    ] {
        assert!(codes(src).is_empty(), "{src}: {:?}", codes(src));
    }
}

/// Coordinates written in a copy of a list's entry are the copy's own; the
/// list keeps its entry (#3844).
#[test]
fn coordinates_written_in_a_copy_of_a_list_s_entry_replace_it() {
    let doc = cells_core::testing::test_utils::load(
        r#"<setup><list type="point" name="pl">(1,2) (3,4)</list></setup><p name="p"><point name="P" copy="$pl[1]">(7,8)</point>|$P.x|$pl</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error)
    );
    assert_eq!(text(&doc, "p"), "(7, 8)|7|(1, 2), (3, 4)");
}
