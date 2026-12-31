//! A boolean attribute written with no reference is a condition as any
//! other (ATTRIBUTES-1.3): what it says holds, and a number in it is a type
//! mix, an error at the attribute, which is read as not written (VALUES-1.4,
//! DIAGNOSTICS-2.8, #4485, #5234).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_hide_of_constants_says_what_its_condition_does() {
    for (hide, hidden, warns) in [
        ("2 > 1", true, false),
        ("not true", false, false),
        ("not false", true, false),
        ("TRUE and 1 = 1", true, false),
        ("not 1", false, true),
        ("1", false, true),
        ("0", false, true),
        ("1 or false", false, true),
    ] {
        let src = format!(
            r#"<p name="z"><text hide="{hide}">a</text><math hide="{hide}">b</math><repeat for="1" valueName="v" hide="{hide}">c</repeat></p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "z"), if hidden { "" } else { "abc" }, "{hide}");
            let said = doc.diagnostics();
            assert_eq!(said.len(), if warns { 3 } else { 0 }, "{hide}: {said:?}");
            assert!(
                said.iter()
                    .all(|d| d.code == "doenet-w0203" && d.attribute.as_deref() == Some("hide"))
            );
        }
    }
}

#[test]
fn other_boolean_attributes_read_one_too() {
    let doc = load(
        r#"<text name="t" draggable="2 > 1">a</text><point name="P" fixed="not false">(1,2)</point>
           <point name="Q" draggable="1">(1,2)</point><p name="z">$t.draggable $P.fixed $Q.draggable</p>"#,
    )
    .unwrap();
    // `draggable="1"` is read as not written: a point's own, true.
    assert_eq!(text(&doc, "z"), "true true true");
}

/// The whole tag, or the attribute, is where a number written as true or
/// false is warned of, not the text in it.
#[test]
fn a_mix_in_a_condition_is_warned_of_at_what_holds_it() {
    for (src, attribute) in [
        ("<boolean>not 1</boolean>", None),
        (
            "<p hide=\"$b and 1\">a</p><boolean name=\"b\"/>",
            Some("hide"),
        ),
        (
            "<conditionalContent><case condition=\"1\">A</case><else>B</else></conditionalContent>",
            Some("condition"),
        ),
    ] {
        let doc = load(src).unwrap();
        let said = doc.diagnostics();
        let [d] = said else { panic!("{src}: {said:?}") };
        assert_eq!(d.code, "doenet-w0203");
        assert_eq!(d.attribute.as_deref(), attribute, "{src}");
    }
}
