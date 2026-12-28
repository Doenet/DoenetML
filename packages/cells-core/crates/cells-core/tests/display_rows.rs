//! The rows of an `<md>` or an `<mdn>` a viewer is sent: those written in it
//! and those a repeat, a group, a conditional or a reference gives, aligned
//! as the current core aligns them (CORE-REQUESTS row 245).

use std::collections::HashMap;

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, Request};

/// The display named `d`, as sent: its `renderMode`, its `latex` and how
/// many children it has.
fn display(doc: &Document) -> (String, String, usize) {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.flat_dast(doc)).unwrap();
    let id = view.id_of(doc.resolve_path("d").unwrap()).unwrap();
    let d = &root["elements"][id.to_string()];
    let prop = |name: &str| d["data"]["props"][name].as_str().unwrap().to_string();
    let children = d["children"].as_array().map_or(0, Vec::len);
    (prop("renderMode"), prop("latex"), children)
}

/// `source`'s display `d` is `mode` and `latex`, however it is loaded.
fn sends(source: &str, mode: &str, latex: &str) {
    for doc in [load(source).unwrap(), load_unpruned(source).unwrap()] {
        let (m, l, _) = display(&doc);
        assert_eq!((m.as_str(), l.as_str()), (mode, latex), "{source}");
    }
}

#[test]
fn rows_are_aligned_wherever_they_come_from() {
    let two = r"\notag x \amp = 1\\\notag x \amp = 2";
    for source in [
        r#"<md name="d"><mrow>x \amp = 1</mrow><mrow>x \amp = 2</mrow></md>"#,
        r#"<md name="d"><repeat for="1 2" valueName="x"><mrow>x \amp = $x</mrow></repeat></md>"#,
        r#"<mathInput name="n" prefill="2"/><md name="d"><repeatForSequence length="$n" valueName="x"><mrow>x \amp = $x</mrow></repeatForSequence></md>"#,
        r#"<md name="d"><group><repeat for="1" valueName="x"><mrow>x \amp = $x</mrow></repeat><mrow>x \amp = 2</mrow></group></md>"#,
        r#"<md name="d"><conditionalContent><case condition="false"><mrow>no</mrow></case><else><mrow>x \amp = 1</mrow><mrow>x \amp = 2</mrow></else></conditionalContent></md>"#,
        r#"<md name="o"><mrow name="r">x \amp = 1</mrow></md><md name="d">$r<mrow>x \amp = 2</mrow></md>"#,
        r#"<setup><group name="g"><mrow>x \amp = 1</mrow><mrow>x \amp = 2</mrow></group></setup><md name="d">$g</md>"#,
        r#"<md name="o"><repeat for="1 2" valueName="x"><mrow>x \amp = $x</mrow></repeat></md><md name="d" extend="$o"/>"#,
    ] {
        sends(source, "align", two);
    }
    // One row too: it may hold a `\amp`.
    sends(
        r#"<md name="d"><mrow>x \amp = 1</mrow></md>"#,
        "align",
        r"\notag x \amp = 1",
    );
    sends(r#"<me name="d">x = 1</me>"#, "display", "x = 1");
}

#[test]
fn numbered_rows_of_a_repeat_carry_their_tags() {
    sends(
        r#"<mdn name="d"><repeat for="1 2" valueName="x"><mrow>x \amp = $x</mrow></repeat><mrow number="false">q</mrow><mrow>e</mrow></mdn>"#,
        "align",
        r"\tag{1}x \amp = 1\\\tag{2}x \amp = 2\\\notag q\\\tag{3}e",
    );
}

#[test]
fn a_hidden_row_is_left_out() {
    let x = r"\notag x";
    for source in [
        r#"<md name="d"><mrow>x</mrow><mrow hide>y</mrow></md>"#,
        r#"<md name="d"><mrow>x</mrow><group hide><mrow>y</mrow></group></md>"#,
        r#"<booleanInput name="b"/><md name="d"><mrow>x</mrow><mrow hide="!$b">y</mrow></md>"#,
    ] {
        sends(source, "align", x);
    }
}

#[test]
fn an_input_in_a_repeats_row_is_sent_and_a_row_without_one_is_not() {
    let doc = load(
        r#"<md name="d"><mrow>k</mrow><repeat for="1 2" valueName="x"><mrow>x \amp = <mathInput/></mrow><mrow>$x</mrow></repeat></md>"#,
    )
    .unwrap();
    // The two rows that hold one, and no commas between them.
    assert_eq!(display(&doc).2, 2);
}

/// `$d.latex` holds the rows a repeat or a group gives among those written,
/// each with its number, and none that is hidden (#4266).
#[test]
fn the_latex_named_holds_the_rows_of_a_repeat() {
    for (source, latex) in [
        (
            r#"<md name="d"><mrow>a</mrow><repeat for="1 2" valueName="x"><mrow>$x</mrow></repeat><mrow>c</mrow></md>"#,
            r"\notag a\\\notag 1\\\notag 2\\\notag c",
        ),
        (
            r#"<mdn name="d"><mrow>a</mrow><repeat for="1 2" valueName="x"><mrow>b_$x</mrow><mrow number="false">$x</mrow></repeat><mrow>c</mrow></mdn>"#,
            r"\tag{1}a\\\tag{2}b_1\\\notag 1\\\tag{3}b_2\\\notag 2\\\tag{4}c",
        ),
        (
            r#"<mdn name="d"><group><mrow>a</mrow><repeat for="1" valueName="x"><mrow>$x</mrow></repeat></group><mrow>c</mrow></mdn>"#,
            r"\tag{1}a\\\tag{2}1\\\tag{3}c",
        ),
        (
            r#"<md name="d"><repeat for="1 2 3" valueName="x"><mrow hide="$x=2">$x</mrow></repeat></md>"#,
            r"\notag 1\\\notag 3",
        ),
        (
            r#"<booleanInput name="h" prefill="true"/><mdn name="d"><mrow>a</mrow><mrow hide="$h">b</mrow><mrow>c</mrow></mdn>"#,
            r"\tag{1}a\\\tag{3}c",
        ),
        // As many rows as an input asks for, past a first cap too.
        (
            r#"<mathInput name="n" prefill="0"/><md name="d"><repeatForSequence length="$n" valueName="x"><mrow>$x</mrow></repeatForSequence><mrow>c</mrow></md>"#,
            r"\notag c",
        ),
    ] {
        let source = format!(r#"{source}<text name="t">$d.latex</text>"#);
        for doc in [load(&source).unwrap(), load_unpruned(&source).unwrap()] {
            let t = doc.resolve_path("t").unwrap();
            assert_eq!(doc.rendered_text(t), latex, "{source}");
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
    let doc = load(r#"<mathInput name="n" prefill="70"/><md name="d"><repeatForSequence length="$n" valueName="x"><mrow>$x</mrow></repeatForSequence></md><text name="t">$d.latex</text>"#).unwrap();
    let text = doc.rendered_text(doc.resolve_path("t").unwrap());
    assert!(text.ends_with(r"\notag 70"), "{text}");
}

#[test]
fn the_latex_of_rows_only_a_build_knows_is_refused_aloud() {
    let refused = |source: &str| {
        let doc = load(source).unwrap();
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("LaTeX is not known"))
    };
    let read = r#"<text name="t">$d.latex</text>"#;
    assert!(refused(&format!(
        r#"<booleanInput name="b"/><md name="d"><mrow>a</mrow><conditionalContent condition="$b"><mrow>b</mrow></conditionalContent></md>{read}"#
    )));
    // A hidden row is not in it, as in the display.
    let source = format!(r#"<md name="d"><mrow hide>a</mrow><mrow>b</mrow></md>{read}"#);
    assert!(!refused(&source));
    let doc = load(&source).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("t").unwrap()),
        r"\notag b"
    );
}

#[test]
fn a_row_shown_by_an_input_joins_its_display_when_it_is() {
    let mut doc = load(
        r#"<booleanInput name="b"/><md name="d"><mrow>x</mrow><mrow hide="!$b">y</mrow></md>"#,
    )
    .unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    view.flat_dast(&doc);
    let id = view.id_of(doc.resolve_path("d").unwrap()).unwrap();
    let cell = doc
        .prop_cells(doc.resolve_path("b").unwrap(), "value")
        .unwrap()[0];
    let tick = doc.request(&[Request { cell, value: 1.0 }]);
    let sent = view.after_tick(&doc, &tick);
    let changed = sent.elements[&id].changed_state.as_ref().unwrap();
    assert_eq!(changed["latex"], r"\notag x\\\notag y");
}
