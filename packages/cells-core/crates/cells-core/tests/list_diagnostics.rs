//! A list's text with brackets that don't balance is split ignoring them,
//! with `doenet-i0058` (LISTS-1.6, DIAGNOSTICS-2.2).

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

/// The level and code of each diagnostic.
fn diagnostics(doc: &Document) -> Vec<(String, &str)> {
    doc.diagnostics()
        .iter()
        .map(|d| (format!("{:?}", d.kind), d.code))
        .collect()
}

/// In a list of maths, unbalanced brackets are ignored, with a warning:
/// `(1, 2` is two entries, the first no valid value.
#[test]
fn unbalanced_brackets_in_a_list_of_maths_are_a_warning() {
    let doc = load(r#"<list name="l">(1, 2</list><p name="p">$l.numItems</p>"#).unwrap();
    assert_eq!(shown(&doc, "l"), "＿, 2");
    assert_eq!(shown(&doc, "p"), "2");
    assert_eq!(diagnostics(&doc), [("Warning".to_string(), "doenet-i0058")]);
}

/// In a list of texts, an unbalanced bracket is valid text: an info.
#[test]
fn unbalanced_brackets_in_a_list_of_texts_are_an_info() {
    let doc =
        load(r#"<list name="l" type="text">a) apple, b) banana</list><p name="p">$l.numItems</p>"#)
            .unwrap();
    assert_eq!(shown(&doc, "p"), "2");
    assert_eq!(diagnostics(&doc), [("Info".to_string(), "doenet-i0058")]);
}

/// Balanced brackets keep their commas: `(1, 2) 3` is two entries.
#[test]
fn balanced_brackets_keep_their_commas() {
    let doc = load(r#"<list name="l">(1, 2) 3</list>"#).unwrap();
    assert_eq!(shown(&doc, "l"), "(1, 2), 3");
    assert_eq!(diagnostics(&doc), []);
}

/// An object or notation with no value (a `<line>`, an `<atom>`, an
/// `<m>`) in a list of points, vectors or intervals is a blank with a
/// warning, as the type's tag makes it: a type mix, not the list's error
/// (#3263).
#[test]
fn a_valueless_entry_in_a_list_of_points_is_a_blank_with_a_warning() {
    for (src, shows) in [
        (
            r#"<setup><line name="k" through="(0,0) (1,1)"/></setup><p name="p"><list type="point">$k (1,2)</list></p>"#,
            "＿, (1, 2)",
        ),
        (
            r#"<p name="p"><list type="point"><atom symbol="H"/> (1,2)</list></p>"#,
            "＿, (1, 2)",
        ),
        (
            r#"<p name="p"><list type="vector"><m>x</m> (1,2)</list></p>"#,
            "＿, (1, 2)",
        ),
        (
            r#"<setup><line name="k" through="(0,0) (1,1)"/></setup><list name="l" type="interval" hide>$k [1,2]</list><p name="p"><math>$l[2]</math></p>"#,
            "[1, 2]",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(shown(&doc, "p"), shows, "{src}");
        assert_eq!(
            diagnostics(&doc),
            [("Warning".to_string(), "doenet-w0203")],
            "{src}"
        );
    }
}

/// A sort or a shuffle named whole in a list gives items of the kind its
/// entries are, as its record tells it (#3855): a sort of numbers beside a
/// text, or a shuffle of texts beside a math, is items of more than one
/// type (`doenet-e0076`); a shuffle of texts beside a text is no error.
#[test]
fn a_sort_or_shuffle_in_a_list_gives_items_of_its_entries_kind() {
    for (src, mixed) in [
        (
            r#"<sort name="so">3 1 2</sort><p><list>$so <text>hi</text></list></p>"#,
            true,
        ),
        (
            r#"<shuffle name="sh" type="text">b a</shuffle><p><list>$sh <math>1</math></list></p>"#,
            true,
        ),
        (
            r#"<shuffle name="sh" type="text">b a</shuffle><p><list>$sh <text>c</text></list></p>"#,
            false,
        ),
        (
            r#"<sort name="so">3 1 2</sort><p><list>$so 4</list></p>"#,
            false,
        ),
    ] {
        let doc = load(src).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        let want: &[&str] = if mixed { &["doenet-e0076"] } else { &[] };
        assert_eq!(codes, want, "{src}");
    }
}

/// A repeat, and a group holding a repeat, in a number are several
/// components, not one value: the blank, with w0203 at the reference, as
/// in a math (LISTS-1.7, #3015).
#[test]
fn a_repeat_or_a_group_holding_one_in_a_number_is_a_type_mismatch() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2"><line through="(0,0) (1,2)"/></repeat><repeat name="q" for="1 2" valueName="v"><number>$v</number></repeat><group name="g"><repeat for="1"><line through="(0,0) (1,2)"/></repeat></group></setup>
        <p name="p"><number>$r</number>|<number>$q</number>|<number>$g</number></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "＿|＿|＿");
    assert_eq!(
        diagnostics(&doc),
        [
            ("Warning".to_string(), "doenet-w0203"),
            ("Warning".to_string(), "doenet-w0203"),
            ("Warning".to_string(), "doenet-w0203")
        ]
    );
}
