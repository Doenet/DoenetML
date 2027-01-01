//! A copy of an answer of `<choice>`s that writes choices of its own: its
//! source's, then its own, in one choice input (COPIES-1.10, #5386).

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{Child, Request};
use common::v;

#[test]
fn its_choices_come_after_its_source_s() {
    let doc = load(
        r#"<answer name="a"><label>L</label><choice credit="1">a</choice><choice>d</choice></answer><answer name="c" copy="$a"><label>M</label><choice credit="0.5">b</choice></answer>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("a"), "Lad");
    assert_eq!(text("c"), "Madb");
}

#[test]
fn each_earns_its_credit_in_the_copy_alone() {
    for (chosen, credit) in [(1.0, 1.0), (2.0, 0.0), (3.0, 0.5)] {
        let mut doc = load(
            r#"<answer name="a"><choice credit="1">a</choice><choice>d</choice></answer><answer name="c" copy="$a"><choice credit="0.5">b</choice></answer>"#,
        )
        .unwrap();
        let c = doc.resolve_path("c").unwrap();
        let input = doc
            .children(c)
            .find_map(|k| match k {
                Child::Component(k) => Some(k),
                _ => None,
            })
            .unwrap();
        let cell = doc.prop_cells(input, "selectedIndex").unwrap()[0];
        doc.request(&[Request {
            cell,
            value: chosen,
        }]);
        doc.act(c, "submitAnswer", &[]);
        assert_eq!(v(&doc, "c", "creditAchieved"), credit, "choice {chosen}");
        assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
    }
}
