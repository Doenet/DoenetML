//! A list copied in the children an `addChildren` adds, to a target that
//! is extended elsewhere, while an action writes the list it copies: the
//! core loads, and the extend shows what is added as the target does
//! (#5178, ADR 0128, ADR 0138).

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::text;

fn press(doc: &mut Document, name: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    doc.act(c, "trigger", &[]);
    assert_eq!(reference::check(doc), None);
}

fn src(copy: &str) -> String {
    format!(
        r#"<section name="g"><p>a</p></section>
<section name="h" extend="$g"/>
<list name="l" type="number">1 2</list>
<updateValue name="u" target="$l" newValue="3 4"/>
<callAction name="add" target="$g" actionName="addChildren">
  <label>add</label>
  <list name="s" type="number" {copy}="$l"/>
</callAction>"#
    )
}

#[test]
fn the_extend_shows_the_list_added_with_state() {
    for copy in ["copyWithState", "copy"] {
        let s = src(copy);
        let mut doc = load(&s).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|x| x.code.starts_with("doenet-a")),
            "{copy}: {:?}",
            doc.diagnostics()
        );
        press(&mut doc, "add");
        let (g, h) = (text(&doc, "g"), text(&doc, "h"));
        assert!(g.contains("1, 2"), "{copy}: {g:?}");
        assert_eq!(g, h, "{copy}");
        press(&mut doc, "u");
        assert_eq!(text(&doc, "g"), text(&doc, "h"), "{copy}");
        // A `copy`'s list is read again at a reload, extended or not: not
        // this issue's.
        if copy == "copy" {
            continue;
        }
        let mut fresh = load(&s).unwrap();
        fresh.restore_state(&doc.save_state()).unwrap();
        assert_eq!(text(&fresh, "g"), text(&doc, "g"), "{copy}");
        assert_eq!(text(&fresh, "h"), text(&doc, "h"), "{copy}");
    }
}
