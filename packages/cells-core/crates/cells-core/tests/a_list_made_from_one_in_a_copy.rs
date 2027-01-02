//! A `<list>` made from a list in a copy or an extend of what holds it
//! (`<list extend="$c.l"/>`) is of that list's type, whatever it is
//! (LISTS-2.8, COPIES-1.9, #2978): it was read as a list of maths, and
//! refused.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{move_point, text};

fn no_errors(doc: &Document) {
    let told: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (&d.code, &d.message))
        .collect();
    assert!(told.is_empty(), "{told:?}");
}

#[test]
fn in_a_copied_or_extended_section() {
    for how in ["copy", "extend"] {
        let doc = load(&format!(
            r#"<section name="s"><section name="i"><list name="l" type="text">b c</list><list name="t" type="boolean">true false</list></section></section><section {how}="$s" name="c"/><section {how}="$c" name="d"/><p name="p"><list extend="$c.i.l"/>|<list copy="$c.i.l"/>|<list extend="$d.i.t"/>|<list>$c.i.l</list>|<list name="z" extend="$d.i.l"/>|<list extend="$z"/></p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "b, c|b, c|true, false|b, c|b, c|b, c");
        no_errors(&doc);
    }
}

#[test]
fn a_modules_attribute() {
    let doc = load(
        r#"<setup><module name="m"><moduleAttributes><list name="l" type="text">a</list><list name="t" type="boolean">true</list><list name="e">x</list></moduleAttributes></module></setup><module copy="$m" name="c" l="b c" t="false true" e="y z^2"/><p name="p"><list extend="$c.l"/>|<list copy="$c.l"/>|<list copy="$c.t"/>|<list copy="$c.e"/>|<list type="text">$c.l d</list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "b, c|b, c|false, true|y, z²|b, c, d");
    no_errors(&doc);
}

/// Of points, the copy's own, not the source's.
#[test]
fn a_list_of_points_is_the_copys() {
    let mut doc = load(
        r#"<section name="s"><graph><list name="l"><point name="A">(1,2)</point><point>(3,4)</point></list></graph></section><section copy="$s" name="c"/><p name="p"><list extend="$c.l"/>|<list copy="$c.l"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4)|(1, 2), (3, 4)");
    move_point(&mut doc, "s.A", 7.0, 7.0);
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4)|(1, 2), (3, 4)");
    move_point(&mut doc, "c.A", 5.0, 6.0);
    assert_eq!(text(&doc, "p"), "(5, 6), (3, 4)|(1, 2), (3, 4)");
}
