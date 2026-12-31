//! A list holding a named conditional alone, whose cases are lists or
//! sequences by reference, is the items of the case shown (CHOICES-1.8,
//! LISTS-2.5, #4273). It was an error, cells-no-default-prop.

use cells_core::testing::test_utils::load;

const HEAD: &str = r#"<mathInput name="n" prefill="1"/><list name="m1" type="math">1 2</list><mathInput list name="mi" prefill="3, 4, 5"/><sequence name="s" length="2"/><list name="m4" type="math">8 9 10</list>"#;

fn shows(cases: &str, n: &str) -> (String, Vec<String>) {
    let src = format!(
        r#"{HEAD}<conditionalContent name="cc">{cases}</conditionalContent><list name="w">$cc</list><p name="p">$w</p>"#
    );
    let mut doc = load(&src).unwrap();
    if n != "1" {
        let i = doc.resolve_path("n").unwrap();
        let h = doc.parse_math_for(i, n).unwrap();
        doc.act(i, "updateImmediateValue", &[h]);
        doc.act(i, "updateValue", &[]);
    }
    let errors = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

#[test]
fn the_items_of_the_case_shown() {
    let three = r#"<case condition="$n=1">$m1</case><case condition="$n=2">$mi</case><case condition="$n=3">$s</case>"#;
    assert_eq!(shows(three, "1"), ("1, 2".into(), vec![]));
    assert_eq!(shows(three, "2").0, "3, 4, 5");
    assert_eq!(shows(three, "3").0, "1, 2");
    assert_eq!(shows(three, "4").0, "");
    let with_else = r#"<case condition="$n=1">$m1</case><else>$m4</else>"#;
    assert_eq!(shows(with_else, "1"), ("1, 2".into(), vec![]));
    assert_eq!(shows(with_else, "2").0, "8, 9, 10");
}
