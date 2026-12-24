//! A text's `characters`, `words` and `list` (#2988): a `$ref` child of
//! one shows its pieces, a structure whose count follows the text, so the
//! document rebuilds when the count changes and only then (ADR 0032); an
//! index takes one piece; a text of one reads its pieces joined by `, `,
//! as the current core's list of texts shows.

mod common;
use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_text_shows_its_pieces_and_an_index_takes_one() {
    let doc = load(
        r#"<text name="t">Hello there, friend!</text>
           <p name="w">$t.words</p><p name="c">$t.characters</p><p name="l">$t.list</p>
           <p name="i">$t.words[2]|$t.characters[6]|$t.list[2]|$t.words[9]</p>
           <p name="v"><text>$t.words</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "w"), "Hello, there,, friend!");
    assert!(text(&doc, "c").starts_with("H, e, l, l, o"));
    assert_eq!(text(&doc, "l"), "Hello there, friend!");
    assert_eq!(text(&doc, "i"), "there,| |friend!|＿");
    assert_eq!(text(&doc, "v"), "Hello, there,, friend!");
}

/// What is typed in a text input changes its words; a rebuild comes only
/// with a change of how many there are.
#[test]
fn a_text_inputs_words_rebuild_only_when_their_count_changes() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="a b"><label>x</label></textInput><p name="w">$ti.words</p>"#,
    )
    .unwrap();
    let ti = doc.resolve_path("ti").unwrap();
    let typed = |doc: &mut cells_core::Document, what: &str| {
        let id = doc.typed_text(what);
        let a = doc.act(ti, "updateImmediateValue", &[id]).rebuilt;
        let b = doc.act(ti, "updateValue", &[]).rebuilt;
        a || b
    };
    assert_eq!(text(&doc, "w"), "a, b");
    assert!(!typed(&mut doc, "c d"), "the same count: no rebuild");
    assert_eq!(text(&doc, "w"), "c, d");
    assert!(typed(&mut doc, "c d e"), "a count that changes rebuilds");
    assert_eq!(text(&doc, "w"), "c, d, e");
    assert!(!typed(&mut doc, "x y z"));
    assert_eq!(text(&doc, "w"), "x, y, z");
}
