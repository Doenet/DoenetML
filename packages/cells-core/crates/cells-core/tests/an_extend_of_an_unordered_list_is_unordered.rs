//! An extend and a copy of a list take its `unordered`, written or read
//! from an input, so they compare in any order as it does
//! (REFERENCES-1.5, COPIES-1.1, `boolean.lists`, #5413).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn an_extend_and_a_copy_compare_as_their_source_does() {
    let mut doc = load(
        r#"<booleanInput name="u"/>
        <setup><list name="l" type="number" unordered="$u">1 2</list><list name="le" extend="$l"/><list name="lc" copy="$l"/><list name="m" type="number" unordered>1 2</list><list name="me" extend="$m"/><list name="mw" extend="$m" unordered="$u"/><list name="mc" copy="$m" unordered="$u"/><list name="mwe" extend="$mw"/><list name="r">2 1</list></setup>
        <p name="p"><boolean>$l = $r</boolean> <boolean>$le = $r</boolean> <boolean>$lc = $r</boolean></p><p name="q"><boolean>$m = $r</boolean> <boolean>$me = $r</boolean></p>
        <p name="w"><boolean>$mw = $r</boolean> <boolean>$mc = $r</boolean> <boolean>$mwe = $r</boolean></p>"#,
    )
    .unwrap();
    let shows = |doc: &cells_core::Document| {
        format!("{}|{}|{}", text(doc, "p"), text(doc, "q"), text(doc, "w"))
    };
    assert_eq!(shows(&doc), "false false false|true true|false false false");
    set(&mut doc, "u", "value", 1.0);
    assert_eq!(shows(&doc), "true true true|true true|true true true");
    set(&mut doc, "u", "value", 0.0);
    assert_eq!(shows(&doc), "false false false|true true|false false false");
}
