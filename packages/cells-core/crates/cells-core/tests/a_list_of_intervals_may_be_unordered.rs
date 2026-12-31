//! A list of intervals has `unordered`, written or read from an input,
//! which its extend and its copy take, and compares in any order while it
//! is true (LISTS-2.3, `boolean.lists`, #5468).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn a_list_of_intervals_follows_its_unordered() {
    let mut doc = load(
        r#"<booleanInput name="u" prefill="true"/>
        <p name="p"><boolean><list type="interval" name="a" unordered="$u">(1,-4) (-8,3) (0,0)</list> = <list type="interval" name="b">(0,0) (1,-4) (-8,3)</list></boolean> <boolean>$a = $b</boolean> <boolean><list extend="$a" name="c"/> = $b</boolean> <boolean><list copy="$a" name="d"/> = $b</boolean> <boolean><list type="number" unordered="$u">1 2 3</list> = <list type="number">3 1 2</list></boolean></p>
        <p name="q">$a.unordered $c.unordered $d.unordered</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(text(&doc, "p"), "true true true true true");
    assert_eq!(text(&doc, "q"), "true true true");
    set(&mut doc, "u", "value", 0.0);
    assert_eq!(text(&doc, "p"), "false false false false false");
    assert_eq!(text(&doc, "q"), "false false false");
}

#[test]
fn a_list_of_points_says_it_is_unordered() {
    let doc = load(
        r#"<setup><list name="c" type="point" unordered>(1,2) (3,4)</list><list name="o" type="point">(3,4) (1,2)</list></setup><p name="p">$c.unordered <boolean>$c = $o</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true true");
}
