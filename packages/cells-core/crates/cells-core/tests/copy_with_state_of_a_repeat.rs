//! A `copyWithState` of a repeat written as its own tag is rebuilt, each
//! iteration starting from its counterpart's state, and is its own from
//! then on (COPIES-1.2, COPIES-1.3, ADR 0128 addendum).

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text, type_into};

const SRC: &str = r#"<repeat name="r" for="1 2" valueName="v"><mathInput name="mi" prefill="$v"/></repeat><repeatForSequence name="s" from="1" to="2"><mathInput name="mj" prefill="1"/></repeatForSequence><booleanInput name="show"/>
<p name="atload"><repeat name="z" copyWithState="$r"/></p>
<conditionalContent condition="$show"><p name="p"><repeat name="rw" copyWithState="$r"/>|<repeat copy="$rw"/>|<repeatForSequence name="sw" copyWithState="$s"/>|<mathInput copy="$rw[1].mi"/></p></conditionalContent>"#;

#[test]
fn is_not_refused() {
    let doc = load(SRC).unwrap();
    let refused: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    assert!(refused.is_empty(), "{refused:?}");
}

#[test]
fn starts_from_the_state_when_made_and_is_its_own_after() {
    let mut doc = load(SRC).unwrap();
    type_into(&mut doc, "r[1].mi", "5");
    type_into(&mut doc, "s[2].mj", "8");
    set(&mut doc, "show", "value", 1.0);
    // Made now: what was typed; a copy of it and a copy of what it holds
    // start as written. The one made at load keeps that snapshot.
    assert_eq!(text(&doc, "p"), "5, 2|1, 2|1, 8|1");
    assert_eq!(text(&doc, "atload"), "1, 2");
    // More typed in the source doesn't reach it, nor the other way round.
    type_into(&mut doc, "r[1].mi", "7");
    assert_eq!(text(&doc, "p"), "5, 2|1, 2|1, 8|1");
    type_into(&mut doc, "rw[2].mi", "9");
    assert_eq!(text(&doc, "p"), "5, 9|1, 2|1, 8|1");
    assert_eq!(text(&doc, "r"), "7, 2");
}

/// The texts the view shows in `name`'s element, in order.
fn shown(doc: &cells_core::Document, name: &str) -> Vec<String> {
    use cells_core::view::{DisplayFlags, View};
    let mut view = View::new(
        doc,
        DisplayFlags::default(),
        std::collections::HashMap::new(),
    );
    let tree: serde_json::Value = serde_json::to_value(view.tree(doc)).unwrap();
    let el = &tree["elements"];
    let at = el
        .as_object()
        .unwrap()
        .values()
        .find(|e| e["htmlId"] == name)
        .unwrap();
    fn walk(el: &serde_json::Value, e: &serde_json::Value, out: &mut Vec<String>) {
        if e["type"] == "text" {
            out.push(e["properties"]["value"].as_str().unwrap_or("").to_string());
        }
        for c in e["children"].as_array().into_iter().flatten() {
            if let Some(id) = c.as_u64() {
                walk(el, &el[id.to_string()], out);
            }
        }
    }
    let mut out = Vec::new();
    walk(el, at, &mut out);
    out
}

/// A copy of a repeat makes iterations of its own: what one writes
/// (`hide="false"`) is shown, though the reader hid the source's, and
/// though the copied repeat is a copyWithState that holds it hidden.
#[test]
fn a_copy_shows_what_its_iterations_write_not_the_hide_of_the_source() {
    let mut doc = load(
        r#"<setup><repeat name="q" for="1 2" valueName="v"><text name="t" hide="false">$v</text></repeat></setup><booleanInput name="b" bindValueTo="$q[1].t.hide"/><booleanInput name="show"/>
<p name="plain"><repeat copy="$q"/></p>
<conditionalContent condition="$show"><p name="p"><repeat name="qw" copyWithState="$q"/>|<repeat copy="$qw"/></p></conditionalContent>"#,
    )
    .unwrap();
    set(&mut doc, "b", "value", 1.0);
    set(&mut doc, "show", "value", 1.0);
    assert_eq!(shown(&doc, "plain"), ["1", "2"]);
    assert_eq!(shown(&doc, "p"), ["2", "1", "2"]);
}

/// A repeat made from a name past an extend of a conditional, whose
/// names are its cases', is no repeat written in the source (`e0071`),
/// by copy and by copyWithState alike.
#[test]
fn one_made_through_an_extend_of_a_conditional_is_e0071() {
    let doc = load(
        r#"<booleanInput name="b"/>
<setup><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat></case><else><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
<conditionalContent name="cc2" extend="$cc"/></setup>
<p><repeat copy="$cc2.r"/>|<repeat copyWithState="$cc2.r"/></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.message.contains("$cc2.r"))
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["doenet-e0071", "doenet-e0071"]);
}
