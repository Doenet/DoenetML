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

/// A conditional in each case shows, named through the outer one, the text
/// of the case shown, whether its cases write it bare or in a `<text>`
/// (CHOICES-1.8, #5628).
#[test]
fn a_conditional_of_text_in_each_case_shows_the_case_shown() {
    let outer = |inner: [&str; 4]| {
        format!(
            r#"<booleanInput name="b"/><booleanInput name="c"/><conditionalContent name="cc"><case condition="$b"><conditionalContent name="x"><case condition="$c">{}</case><else>{}</else></conditionalContent></case><else><conditionalContent name="x"><case condition="$c">{}</case><else>{}</else></conditionalContent></else></conditionalContent>
            <p name="p">$cc.x</p>"#,
            inner[0], inner[1], inner[2], inner[3]
        )
    };
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let bare = ["1", "2", "3", "4"];
    let wrapped = bare.map(|n| format!("<text>{n}</text>"));
    for cases in [bare, wrapped.each_ref().map(String::as_str)] {
        let mut doc = load(&outer(cases)).unwrap();
        assert_eq!(p(&doc), "4");
        request_prop(&mut doc, "b.value", 1.0);
        assert_eq!(p(&doc), "2");
        request_prop(&mut doc, "c.value", 1.0);
        assert_eq!(p(&doc), "1");
    }
}
