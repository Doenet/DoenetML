//! `$u.title` and `$u.caption` of a component whose title or caption each
//! option of a select, or each case of a conditional, writes is that of the
//! one shown (REFERENCES-1.7, PLACEMENT-1.1).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn a_title_in_each_option_is_read_through_the_pick() {
    for (doc, want) in [
        (
            r#"<section name="u"><select><option><title>A</title><p>a</p></option><option><title>A</title></option></select></section><p name="p">$u.title</p>"#,
            "A",
        ),
        (
            r#"<figure name="u"><select><option><group><caption>A</caption><graph/></group></option></select></figure><p name="p">$u.caption</p>"#,
            "A",
        ),
        // Of a section made of what a pick names, and of a copy of that.
        (
            r#"<setup><select name="s"><option><section name="t"><title>A</title></section></option><option><section name="t"><title>A</title></section></option></select></setup>
               <section name="u" extend="$s.t"><p>more</p></section><section name="v" extend="$u"/><p name="p">$u.title $v.title</p>"#,
            "A A",
        ),
        (
            r#"<repeat for="1 2" name="r" valueName="i"><section name="u"><select><option><title>A$i</title></option></select></section></repeat><p name="p">$r[2].u.title</p>"#,
            "A2",
        ),
        // One written after it is the title.
        (
            r#"<section name="u"><select><option><title>A</title></option></select><title>P</title></section><p name="p">$u.title</p>"#,
            "P",
        ),
    ] {
        let doc = load(doc).unwrap();
        assert_eq!(text(&doc, "p"), want);
        let found: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .map(|d| format!("{} {}", d.code, d.message))
            .collect();
        assert!(found.is_empty(), "{want} {found:?}");
    }
}

#[test]
fn a_title_in_each_case_follows_the_one_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><section name="u"><conditionalContent><case condition="$b"><title>A</title></case><else><title>B</title></else></conditionalContent></section><p name="p">$u.title</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "B");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "A");
}

#[test]
fn a_title_only_some_options_write_is_refused() {
    let doc = load(
        r#"<section name="u"><select><option><title>A</title></option><option><p>a</p></option></select></section><p>$u.title</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
}
