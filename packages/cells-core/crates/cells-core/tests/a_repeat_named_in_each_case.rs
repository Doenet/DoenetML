//! A repeat named in every case of a conditional, each iteration showing
//! only its value (`<repeat valueName="v">$v</repeat>`): `$cc.r` shows the
//! iterations of the case shown, as a repeat of maths does (CHOICES-1.5,
//! #3840).

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

fn shows(src: &str, hidden: &str, shown: &str) {
    let mut doc = load(src).unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(p(&doc), hidden, "at the load");
    request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), shown, "once b is checked");
}

#[test]
fn a_repeat_of_its_values_in_each_case_is_the_shown_case_s() {
    shows(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="3 4 5" valueName="v">$v</repeat></case><else><repeat name="r" for="1 2" valueName="v">$v</repeat></else></conditionalContent>
        <p name="p">$cc.r</p>"#,
        "1, 2",
        "3, 4, 5",
    );
    shows(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="a b" valueName="v">$v</repeat></case><else><repeat name="r" for="c" valueName="v">$v</repeat></else></conditionalContent>
        <p name="p">$cc.r</p>"#,
        "c",
        "a, b",
    );
}

/// A conditional in each case whose cases hold bare text shows no one
/// component a reference through the outer one could stand for: refused
/// at the reference, not a blank (#3840). With a `<text>` in each case it
/// shows the case shown.
#[test]
fn a_conditional_of_text_in_each_case_is_refused_at_the_reference() {
    let outer = |inner: [&str; 4]| {
        format!(
            r#"<booleanInput name="b"/><booleanInput name="c"/><conditionalContent name="cc"><case condition="$b"><conditionalContent name="x"><case condition="$c">{}</case><else>{}</else></conditionalContent></case><else><conditionalContent name="x"><case condition="$c">{}</case><else>{}</else></conditionalContent></else></conditionalContent>
            <p name="p">$cc.x</p>"#,
            inner[0], inner[1], inner[2], inner[3]
        )
    };
    let doc = load(&outer(["1", "2", "3", "4"])).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" && d.message.contains("whose cases hold text")),
        "{:?}",
        doc.diagnostics()
    );
    let mut doc = load(&outer([
        "<text>1</text>",
        "<text>2</text>",
        "<text>3</text>",
        "<text>4</text>",
    ]))
    .unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), "4");
    request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), "2");
    request_prop(&mut doc, "c.value", 1.0);
    assert_eq!(p(&doc), "1");
}
