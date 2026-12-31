//! A `<boolean>` or a `<booleanInput>` holding a `<conditionalContent>`
//! is what the case shown holds, and false while none is: not what a case
//! holds back (CHOICES-1.8, VALUES-1.3, #5217).

mod common;
use cells_core::testing::test_utils::load;

fn shows(b: &str) -> String {
    let src = format!(
        r#"<boolean name="y">true</boolean><boolean name="f">false</boolean><booleanInput name="b" prefill="{b}"/><p name="v"><boolean><conditionalContent condition="$b">$y</conditionalContent></boolean> <boolean><conditionalContent condition="$b">$f</conditionalContent></boolean> <boolean><conditionalContent condition="$b">true</conditionalContent></boolean> <boolean><conditionalContent><case condition="$b">$y</case><else>true</else></conditionalContent></boolean> <boolean><conditionalContent><case condition="$b">$f</case><else>true</else></conditionalContent></boolean> <boolean><conditionalContent><case condition="$b">$f or $y</case></conditionalContent></boolean></p><p name="u"><booleanInput name="z" disabled><conditionalContent condition="$b">$y</conditionalContent></booleanInput> $z</p>"#
    );
    let doc = load(&src).unwrap();
    format!("{} / {}", common::text(&doc, "v"), common::text(&doc, "u"))
}

#[test]
fn the_case_shown_and_false_while_none_is() {
    assert_eq!(
        shows("false"),
        "false false false true true false / false false"
    );
    assert_eq!(shows("true"), "true false true true false true / true true");
}
