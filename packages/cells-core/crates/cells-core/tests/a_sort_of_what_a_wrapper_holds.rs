//! A `<group>` or a `<conditionalContent>` that always holds one component
//! is that component among those a `<sort>` orders by a property
//! (LISTS-2.5, #5316).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
mod common;
use common::{set, text};

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

#[test]
fn it_is_sorted_by_what_it_holds() {
    for wrapped in [
        r#"<group><atom symbol="C"/></group>"#,
        r#"<conditionalContent condition="true"><atom symbol="C"/></conditionalContent>"#,
    ] {
        let doc = load(&format!(
            r#"<p name="p"><sort sortByProp="atomicNumber"><atom symbol="N"/>{wrapped}<atom symbol="H"/></sort></p>"#
        ))
        .unwrap();
        assert_eq!(errors(&doc), [""; 0], "{wrapped}");
        assert_eq!(
            text(&doc, "p"),
            r"\text{H}, \text{C}, \text{N}",
            "{wrapped}"
        );
    }
}

/// The order follows the case shown, in the document and in what a reader
/// is sent.
#[test]
fn it_is_sorted_again_as_the_case_changes() {
    let mut doc = load(
        r#"<booleanInput name="b"/><p name="p"><sort sortByProp="atomicNumber"><atom symbol="Be"/><conditionalContent><case condition="$b"><atom symbol="C"/></case><else><atom symbol="He"/></else></conditionalContent></sort></p>"#,
    )
    .unwrap();
    let sent = |doc: &cells_core::Document| {
        let mut view = View::new(doc, DisplayFlags::default(), Default::default());
        let tree = format!("{:?}", view.tree(doc));
        ["He", "Be", "C"].map(|s| tree.contains(&format!("text{{{s}}}")))
    };
    assert_eq!(errors(&doc), [""; 0]);
    assert_eq!(text(&doc, "p"), r"\text{He}, \text{Be}");
    assert_eq!(sent(&doc), [true, true, false]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), r"\text{Be}, \text{C}");
    assert_eq!(sent(&doc), [false, true, true]);
}

/// One that may hold none, several, or a list is no one component: an error.
#[test]
fn one_that_may_hold_another_number_is_an_error() {
    for wrapped in [
        r#"<conditionalContent condition="$b"><atom symbol="C"/></conditionalContent>"#,
        r#"<group><atom symbol="C"/><atom symbol="H"/></group>"#,
        r#"<group><list><atom symbol="C"/><atom symbol="H"/></list></group>"#,
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><p><sort sortByProp="atomicNumber"><atom symbol="N"/>{wrapped}</sort></p>"#
        ))
        .unwrap();
        assert_eq!(errors(&doc).len(), 1, "{wrapped}");
    }
}

/// A select's picks are each an item, written there or named, and so is
/// what a group of one reference names (LISTS-2.5).
#[test]
fn a_selects_picks_and_a_reference_in_a_group_are_items() {
    let source = r#"<setup><atom name="a" symbol="C"/><select name="s" numToSelect="2" withReplacement><option><atom symbol="C"/></option></select><select name="o"><option><atom name="k" symbol="C"/></option></select></setup>"#;
    let (c, h, n) = (r"\text{C}", r"\text{H}", r"\text{N}");
    for (items, shown) in [
        (r#"<group>$a</group>"#, format!("{h}, {c}, {n}")),
        (
            r#"<select><option><atom symbol="C"/></option></select>"#,
            format!("{h}, {c}, {n}"),
        ),
        (
            r#"<select numToSelect="2"><option><atom symbol="C"/></option><option><atom symbol="C"/></option></select>"#,
            format!("{h}, {c}, {c}, {n}"),
        ),
        ("$s", format!("{h}, {c}, {c}, {n}")),
        ("$s[2]", format!("{h}, {c}, {n}")),
        ("$o", format!("{h}, {c}, {n}")),
        ("$o.k", format!("{h}, {c}, {n}")),
    ] {
        let doc = load(&format!(
            r#"{source}<p name="p"><sort name="t" sortByProp="atomicNumber"><atom symbol="N"/>{items}<atom symbol="H"/></sort></p><p name="q">$t.numItems</p><p name="r"><shuffle>{items}<atom symbol="H"/></shuffle></p>"#
        ))
        .unwrap();
        let count = shown.split(", ").count();
        assert_eq!(text(&doc, "p"), shown, "{items}");
        assert_eq!(text(&doc, "q"), count.to_string(), "{items}");
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let tree = format!("{:?}", view.tree(&doc));
        assert!(tree.contains("text{C}"), "{items}");
        // A shuffle loses none of them. It reads a group's reference as it
        // did.
        if !items.starts_with("<group>") {
            assert_eq!(errors(&doc), [""; 0], "{items}");
            let drawn = text(&doc, "r");
            assert_eq!(drawn.split(", ").count(), count - 1, "{items}: {drawn}");
            assert!(drawn.contains(h) && drawn.contains(c), "{items}: {drawn}");
        }
    }
}
