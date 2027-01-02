//! A number made from the `latex` or the `text` of what a reader enters is
//! missing while that is no number: an info at load (DIAGNOSTICS-2.9, #2852).

use cells_core::testing::test_utils::load;

/// The infos of `doenetml`, each with the reference it names.
fn told(doenetml: &str) -> Vec<String> {
    let doc = load(doenetml).unwrap();
    let list = doc.diagnostics().iter();
    list.filter(|d| d.code == "doenet-i0053")
        .map(|d| d.message.split('`').nth(1).unwrap().to_string())
        .collect()
}

#[test]
fn what_a_reader_enters_is_told_at_load() {
    assert_eq!(
        told(
            r#"<mathInput name="mi" prefill="1"/><math name="m">$mi+1</math><point name="v">($mi, 2)</point><p><number extend="$mi.latex"/><number extend="$m.text"/><number extend="$v.x.latex"/></p>"#
        ),
        ["$mi.latex", "$m.text", "$v.x.latex"]
    );
}

#[test]
fn what_is_always_a_number_is_not() {
    let none: [&str; 0] = [];
    assert_eq!(
        told(
            r#"<mathInput name="mi" prefill="1"/><number name="n">$mi</number><math name="m">3</math><p><number extend="$n.latex"/><number extend="$m.latex"/><number>$mi.latex</number></p>"#
        ),
        none
    );
}
