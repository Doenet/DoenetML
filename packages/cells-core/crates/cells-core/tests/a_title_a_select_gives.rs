//! `$u.title` and `$u.caption` of a component whose title or caption each
//! option of a select, or each case of a conditional, writes is that of the
//! one shown (REFERENCES-1.7, PLACEMENT-1.1).

mod common;

use cells_core::testing::test_utils::{load, load_with_seed};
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

/// In an option or a case that writes none, it is what the component's is
/// with none: its default, or blank for a caption (REFERENCES-1.7).
#[test]
fn a_title_only_some_write_is_the_default_in_the_others() {
    for (doc, wants) in [
        (
            r#"<section name="u"><select><option><title>A</title></option><option><p>a</p></option></select></section><p name="p">$u.title</p>"#,
            ["A", "Section 1"],
        ),
        (
            r#"<figure name="u"><select><option><caption>A</caption></option><option><p>a</p></option></select></figure><p name="p">$u.caption</p>"#,
            ["A", ""],
        ),
        // A copy's default is its own.
        (
            r#"<section name="u"><group><select><option><title>A</title></option><option><p>a</p></option></select></group></section><section name="v" extend="$u"/><p name="p">$u.title $v.title</p>"#,
            ["A A", "Section 1 Section 2"],
        ),
    ] {
        let mut seen = [false; 2];
        for seed in 1..=20 {
            let doc = load_with_seed(doc, seed).unwrap();
            let shown = text(&doc, "p");
            let k = wants.iter().position(|w| *w == shown);
            seen[k.unwrap_or_else(|| panic!("{shown}"))] = true;
        }
        assert_eq!(seen, [true; 2], "{wants:?}");
    }
    let mut doc = load(
        r#"<booleanInput name="b"/><problem name="u"><conditionalContent><case condition="$b"><title>A</title></case><else><p>a</p></else></conditionalContent></problem><p name="p">$u.title</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "Problem 1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "A");
}

/// Refused where one written before the choice would show instead, and where
/// a conditional may show no case.
#[test]
fn a_title_that_may_be_another_s_is_refused() {
    for doc in [
        r#"<section name="u"><title>P</title><select><option><title>A</title></option><option><p>a</p></option></select></section><p>$u.title</p>"#,
        r#"<booleanInput name="b"/><section name="u"><conditionalContent condition="$b"><title>A</title></conditionalContent></section><p>$u.title</p>"#,
    ] {
        let doc = load(doc).unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"),
            "{doc:?}",
            doc = doc.diagnostics()
        );
    }
}
