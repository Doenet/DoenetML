//! An edit typed and not entered is gone once its input's value changes
//! from elsewhere, whatever the value becomes after (INTERACTION-1.8,
//! #4434): shown, withheld, or through a reload.
mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

/// Type `s` into input `name`, a math or a text input, without entering it.
fn edit(doc: &mut Document, name: &str, s: &str) {
    let c = doc.resolve_path(name).unwrap();
    let typed = match doc.cell(name, "expr") {
        Some(_) => doc.parse_math_for(c, s).unwrap(),
        None => doc.typed_text(s),
    };
    doc.act(c, "updateImmediateValue", &[typed]);
}

fn enter(doc: &mut Document, name: &str, s: &str) {
    edit(doc, name, s);
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateValue", &[]);
}

fn document(tag: &str, prefill: &str) -> String {
    format!(
        r#"<{tag} name="x" prefill="{prefill}"/><{tag} name="w" bindValueTo="$x"/><p name="p">$x $w $w.immediateValue</p>"#
    )
}

#[test]
fn it_does_not_come_back_with_the_value() {
    for tag in ["textInput", "mathInput"] {
        // The value goes elsewhere, or to the edit itself.
        for other in ["8", "6", ""] {
            let source = document(tag, "1");
            let mut doc = load(&source).unwrap();
            edit(&mut doc, "w", "6");
            assert_eq!(text(&doc, "p"), "1 1 6", "{tag}");
            enter(&mut doc, "x", other);
            let shown = text(&doc, "p");
            assert!(
                !shown.ends_with(if other == "6" { "1" } else { "6" }),
                "{tag} {shown}"
            );
            enter(&mut doc, "x", "1");
            assert_eq!(text(&doc, "p"), "1 1 1", "{tag} by {other}");
            let saved = doc.save_state();
            let mut again = load(&source).unwrap();
            again.restore_state(&saved).unwrap();
            assert_eq!(text(&again, "p"), "1 1 1", "{tag} by {other}, reloaded");
        }
    }
}

#[test]
fn an_edit_is_kept_while_its_value_stays() {
    for tag in ["textInput", "mathInput"] {
        for prefill in ["1", "", "y"] {
            let source = format!(r#"{}<{tag} name="other"/>"#, document(tag, prefill));
            let mut doc = load(&source).unwrap();
            edit(&mut doc, "w", "6");
            enter(&mut doc, "other", "9");
            assert!(text(&doc, "p").ends_with('6'), "{tag} over {prefill:?}");
            let w = doc.resolve_path("w").unwrap();
            doc.act(w, "updateValue", &[]);
            assert_eq!(text(&doc, "p"), "6 6 6", "{tag} over {prefill:?}");
            // Over the value entered, it is entered at a reload (SAVING-2.4).
            edit(&mut doc, "w", "7");
            let saved = doc.save_state();
            let mut again = load(&source).unwrap();
            again.restore_state(&saved).unwrap();
            assert_eq!(text(&again, "p"), "7 7 7", "{tag} over {prefill:?}");
        }
    }
}

/// Entering what another input shows as typed gives it the same value again,
/// which replaces no edit.
#[test]
fn the_same_value_again_keeps_an_edit() {
    for tag in ["textInput", "mathInput"] {
        let source = format!(
            r#"<{tag} name="p" prefill="a"/><{tag} name="q">$p.immediateValue</{tag}><p name="t">$p $q $q.immediateValue</p>"#
        );
        let mut doc = load(&source).unwrap();
        edit(&mut doc, "p", "c");
        edit(&mut doc, "q", "e");
        assert_eq!(text(&doc, "t"), "a c e", "{tag}");
        let mut again = load(&source).unwrap();
        again.restore_state(&doc.save_state()).unwrap();
        assert_eq!(text(&again, "t"), "e e e", "{tag}, reloaded");
        let p = doc.resolve_path("p").unwrap();
        doc.act(p, "updateValue", &[]);
        assert_eq!(text(&doc, "t"), "c c e", "{tag}");
        let q = doc.resolve_path("q").unwrap();
        doc.act(q, "updateValue", &[]);
        assert_eq!(text(&doc, "t"), "e e e", "{tag}");
    }
}

/// A typed text is dropped once its input's next is typed: an edit over it is
/// not over the emptied input.
#[test]
fn an_edit_over_a_typed_text_is_gone_when_the_input_is_emptied() {
    let mut doc = load(&document("textInput", "1")).unwrap();
    enter(&mut doc, "x", "4");
    edit(&mut doc, "w", "6");
    assert!(text(&doc, "p").ends_with('6'));
    enter(&mut doc, "x", "");
    assert!(!text(&doc, "p").contains('6'));
}
