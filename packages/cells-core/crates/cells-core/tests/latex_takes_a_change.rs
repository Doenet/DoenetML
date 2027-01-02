//! A `<latex>` takes a text written for it: its own, or the one value's it
//! holds (latex.change, INTERACTION-2.2, #5506).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::text;

#[test]
fn a_text_written_to_a_latex_is_read_and_drawn() {
    let mut doc = load(
        r#"<p name="z"><latex name="l">a</latex>|<latex name="e"/>|<latex name="c" copy="$l"/>|<latex name="x" extend="$l"/></p>
        <p name="p">$l|$e|$c|$x|<m>$l $e</m></p>
        <updateValue name="u" target="$l" type="text" newValue="q"/><updateValue name="v" target="$e" type="text" newValue="r"/>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    view.tree(&doc);
    assert_eq!(text(&doc, "p"), "a||a|a|a ");
    for (button, typed) in [("u", "q"), ("v", "r")] {
        let tick = doc.act(doc.resolve_path(button).unwrap(), "updateValue", &[]);
        let sent = serde_json::to_string(&view.after_tick(&doc, &tick)).unwrap();
        assert!(
            sent.contains(&format!(r#""text":"{typed}""#)),
            "{button}: {sent}"
        );
    }
    assert_eq!(text(&doc, "z"), "q|r|a|q");
    assert_eq!(text(&doc, "p"), "q|r|a|q|q r");
    assert_eq!(cells_core::testing::reference::check(&doc), None);
}
