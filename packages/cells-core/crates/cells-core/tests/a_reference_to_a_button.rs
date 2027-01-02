//! ACTIONS-2.2: `$ca` shows the same button, whichever kind of button it
//! is: pressing it does what pressing `ca` does, and sets off what waits
//! on `ca` (#3347: a button written outside a graph, drawn in it by a
//! reference).

use cells_core::testing::test_utils::load;

const BUTTONS: [(&str, &str); 3] = [
    (
        "updateValue",
        r#"<updateValue name="b" target="$n" newValue="$n+1"><label>go</label></updateValue>"#,
    ),
    (
        "callAction",
        r#"<setup><updateValue name="u" target="$n" newValue="$n+1"/></setup><callAction name="b" target="$u" actionName="updateValue"><label>go</label></callAction>"#,
    ),
    (
        "triggerSet",
        r#"<triggerSet name="b"><label>go</label><updateValue target="$n" newValue="$n+1"/></triggerSet>"#,
    ),
];

#[test]
fn it_acts_as_the_button_does() {
    for (tag, button) in BUTTONS {
        let src = format!(
            r#"<number name="n">0</number><number name="m">0</number>{button}<updateValue name="w" target="$m" newValue="$m+1" triggerWith="$b"/><p name="p">$b</p><graph name="g" decorative>$b</graph>"#
        );
        let mut doc = load(&src).unwrap();
        assert_eq!(doc.diagnostics().len(), 0, "{tag}: {:?}", doc.diagnostics());
        let value = |doc: &cells_core::Document, name: &str| doc.value(name, "value").unwrap();
        for (k, at) in ["p", "g"].into_iter().enumerate() {
            let at = doc.resolve_path(at).unwrap();
            let shown = doc
                .children(at)
                .find_map(|c| match c {
                    cells_core::Child::Component(c) => Some(c),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{tag}: no button"));
            assert_eq!(doc.component_type(shown).tag(), tag);
            doc.act(shown, tag_action(tag), &[]);
            assert_eq!(value(&doc, "n"), k as f64 + 1.0, "{tag}");
            assert_eq!(value(&doc, "m"), k as f64 + 1.0, "{tag}: what waits on it");
        }
    }
}

fn tag_action(tag: &str) -> &str {
    if tag == "triggerSet" {
        "triggerActions"
    } else {
        tag
    }
}

/// A reference in a copied container is to the copy's button, and acts on
/// the copy's target (COPIES-1.1); one in an extended container, on the
/// one target both show.
#[test]
fn in_a_copied_container_it_acts_in_the_copy() {
    for (tag, button) in BUTTONS {
        let src = format!(
            r#"<group name="g"><number name="n">0</number>{button}<p name="p">$b</p></group><group name="c" copy="$g"/><group name="e" extend="$g"/>"#
        );
        let mut doc = load(&src).unwrap();
        let mut press = |p: &str, expected: [f64; 3]| {
            let at = doc.resolve_path(p).unwrap();
            let shown = doc
                .children(at)
                .find_map(|c| match c {
                    cells_core::Child::Component(c) => Some(c),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{tag}: no button in {p}"));
            doc.act(shown, tag_action(tag), &[]);
            let values = ["g.n", "c.n", "e.n"].map(|n| doc.value(n, "value").unwrap());
            assert_eq!(values, expected, "{tag}: {p}");
        };
        press("c.p", [0.0, 1.0, 0.0]);
        press("e.p", [1.0, 1.0, 1.0]);
        press("g.p", [2.0, 1.0, 2.0]);
    }
}
