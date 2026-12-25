//! A `<boolean>` made from a boolean that names nothing is false, and an
//! award of one is not earned by an unchecked box (VALUES-1.3, #4455).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

fn shows(src: &str, want: &str) {
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), want, "{src}");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_boolean_of_what_names_nothing_is_false() {
    let list = r#"<setup><list name="b" type="boolean">true false</list></setup>"#;
    shows(
        &format!(
            r#"{list}<repeatForSequence name="r" from="1" to="3" valueName="v"><setup><boolean name="x">$b[$v]</boolean><boolean name="y" extend="$b[$v]"/><not name="n">$b[$v]</not></setup></repeatForSequence><p name="p">$r[1].x $r[1].y $r[1].n|$r[2].x $r[2].y $r[2].n|$r[3].x $r[3].y $r[3].n</p>"#
        ),
        "true true false|false false true|false false true",
    );
    shows(
        &format!(
            r#"{list}<setup><mathInput name="i" prefill="3"/></setup><p name="p"><boolean>$b[$i]</boolean> <boolean extend="$b[$i]"/> <boolean>$b[1]</boolean></p>"#
        ),
        "false false true",
    );
}

/// So is a `<boolean>` extending one in a case not shown, where the bare
/// reference is the blank.
#[test]
fn a_boolean_extending_one_not_shown_is_false() {
    let src = r#"<setup><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><boolean name="B">true</boolean></case></conditionalContent></setup><p name="p"><boolean name="e" extend="$cc.B"/>|<text>x <boolean extend="$cc.B"/></text>|<boolean>$cc.B</boolean>|$cc.B</p><booleanInput name="bi" bindValueTo="$e"/>"#;
    shows(src, "false|x false|false|\u{ff3f}");
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        common::set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "true|x true|true|true");
        common::set(&mut doc, "bi", "value", 0.0);
        assert_eq!(text(&doc, "p"), "false|x false|false|false");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), "false|x false|false|\u{ff3f}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// A write reaches the entry the boolean names, and nothing where it names
/// none.
#[test]
fn a_write_reaches_the_entry_a_boolean_names() {
    let mut doc = load(
        r#"<setup><list name="b" type="boolean">true false</list><numberInput name="i" value="2"/><boolean name="x">$b[$i]</boolean></setup><booleanInput name="bi" bindValueTo="$x"/><p name="p">$x|$b</p>"#,
    )
    .unwrap();
    let x = doc.resolve_path("bi").unwrap();
    let cell = doc.prop_cells(x, "value").unwrap()[0];
    let _ = doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    assert_eq!(text(&doc, "p"), "true|true, true");
    let i = doc.resolve_path("i").unwrap();
    let i = doc.prop_cells(i, "value").unwrap()[0];
    let _ = doc.request(&[cells_core::Request {
        cell: i,
        value: 3.0,
    }]);
    assert_eq!(text(&doc, "p"), "false|true, true");
    let _ = doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    assert_eq!(text(&doc, "p"), "false|true, true");
}

#[test]
fn an_award_of_a_missing_boolean_is_not_earned() {
    for award in ["<award>$b[$v]</award>", "$b[$v]"] {
        let mut doc = load(&format!(
            r#"<setup><list name="b" type="boolean">true false</list></setup><repeatForSequence name="r" from="1" to="3" valueName="v"><answer name="a" type="boolean"><booleanInput/>{award}</answer></repeatForSequence><p name="p">$r[1].a.creditAchieved $r[2].a.creditAchieved $r[3].a.creditAchieved</p>"#
        ))
        .unwrap();
        for k in 1..=3 {
            let a = doc.resolve_path(&format!("r[{k}].a")).unwrap();
            doc.submit(a);
        }
        assert_eq!(text(&doc, "p"), "0 1 0", "{award}");
    }
}
