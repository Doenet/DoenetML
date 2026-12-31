//! A row of an `<md>` or an `<mdn>` that is hidden, by its own `hide` or by
//! what holds it, is in nothing the reader is sent and in no value of the
//! display, all of them hidden as well as some (an answer an author keeps
//! for later). It counts on in the numbering, as on the current core.

use std::collections::HashMap;

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, Request};

/// Rows that show while `$shown` is on, and only then.
const LIVE: [&str; 9] = [
    r#"<mdn name="d"><mrow hide="not $shown">SECRET</mrow></mdn>"#,
    r#"<md name="d"><mrow hide="not $shown">SECRET</mrow><mrow hide="not $shown">SECRET</mrow></md>"#,
    r#"<md name="d"><mrow>k</mrow><mrow hide="not $shown">SECRET</mrow></md>"#,
    r#"<mdn name="d"><group hide="not $shown"><mrow>SECRET</mrow></group></mdn>"#,
    r#"<mdn name="d"><conditionalContent><case condition="$shown"><mrow>SECRET</mrow></case></conditionalContent></mdn>"#,
    r#"<mdn name="d"><conditionalContent hide="not $shown"><case condition="true"><mrow>SECRET</mrow></case></conditionalContent></mdn>"#,
    r#"<mdn name="d"><repeatForSequence length="2" hide="not $shown"><mrow>SECRET</mrow></repeatForSequence></mdn>"#,
    r#"<mdn name="d"><repeatForSequence length="2"><mrow hide="not $shown">SECRET</mrow></repeatForSequence></mdn>"#,
    r#"<md name="d"><mrow hide="not $shown">SECRET + <mathInput prefill="SECRET"/></mrow></md>"#,
];

const NEVER: [&str; 5] = [
    r#"<md name="d"><mrow hide>SECRET</mrow></md>"#,
    r#"<mdn name="d"><mrow hide>SECRET</mrow><mrow hide="true">SECRET</mrow></mdn>"#,
    r#"<md name="d"><mrow>k</mrow><mrow hide>SECRET</mrow></md>"#,
    r#"<mdn name="d"><group hide><mrow>SECRET</mrow></group></mdn>"#,
    r#"<mdn name="d"><repeatForSequence length="2" hide><mrow>SECRET</mrow></repeatForSequence></mdn>"#,
];

/// Ways to read the display: beside it, none among them.
const READS: [&str; 8] = [
    "",
    "<p>$d $d.latex $d.text</p>",
    "<m>$d</m><m>$d.latex</m>",
    "<math>$d</math><math extend=\"$d.math\"/><math>$d.latex</math>",
    "<text>$d</text><text>$d.text</text>",
    r#"<choiceInput><choice>$d</choice></choiceInput>"#,
    r#"<MD extend="$d" name="e"/><p>$e.latex $e.text</p><m>$e</m>"#,
    r#"<MD copy="$d" name="e"/><p>$e.latex $e.text</p><m>$e</m>"#,
];

fn documents(display: &str) -> Vec<String> {
    let tag = if display.starts_with("<mdn") {
        "mdn"
    } else {
        "md"
    };
    READS
        .map(|read| {
            let read = read.replace("MD", tag);
            format!(r#"<booleanInput name="shown"/>{display}{read}"#)
        })
        .into()
}

/// Whether what a reader is sent of `doc` holds the hidden row.
fn sent(view: &mut View, doc: &Document) -> bool {
    let tree = format!("{:?}", view.tree(doc));
    tree.contains("SECRET") || tree.contains("S E C R E T")
}

fn new_view(doc: &Document) -> View {
    View::new(doc, DisplayFlags::default(), HashMap::new())
}

#[test]
fn rows_never_shown() {
    for source in NEVER.into_iter().flat_map(documents) {
        for load in [load, load_unpruned] {
            let doc = load(&source).unwrap();
            assert!(!sent(&mut new_view(&doc), &doc), "{source}");
        }
    }
}

#[test]
fn rows_a_reader_shows_and_hides_again() {
    for source in LIVE.into_iter().flat_map(documents) {
        for load in [load, load_unpruned] {
            let mut doc = load(&source).unwrap();
            let mut view = new_view(&doc);
            assert!(!sent(&mut view, &doc), "{source}");
            let shown = doc.resolve_path("shown").unwrap();
            let cell = doc.prop_cells(shown, "value").unwrap()[0];
            for value in [1.0, 0.0] {
                let ticked = doc.request(&[Request { cell, value }]);
                let updates = format!("{:?}", view.after_tick(&doc, &ticked));
                let on = value == 1.0;
                assert_eq!(updates.contains("SECRET"), on, "{source} {updates}");
                assert_eq!(sent(&mut new_view(&doc), &doc), on, "{source}");
            }
        }
    }
}

/// The number of a hidden row is taken, and is not shown.
#[test]
fn a_hidden_row_keeps_its_number() {
    let doc = load(
        r#"<mdn name="d"><mrow hide>x</mrow></mdn><men name="e">y</men><p name="p">$e.equationTag|$d.latex|$d.text</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "2||＿");
}
