//! A `<functionIterates>` in a container copied or extended is iterated
//! again there (COPIES-1.1, INHERITANCE-1.1): from the copy's own function
//! and initial value, where those are in the container too.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{Child, Request};
use common::type_into;

fn shows(doc: &cells_core::Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn each_copy_iterates_its_own() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><section name="s"><mathInput name="a" prefill="2"/><function name="f">x^2+$a</function><functionIterates name="i" function="$f" initialValue="$a" numIterates="$n"/><p name="p">$i[2]; $i.finalIterate; $i.allIterates; $i</p></section><section copy="$s" name="t"/><section extend="$s" name="u"/><section copy="$t" name="v"/>"#,
    )
    .unwrap();
    let all = "38; 38; 6, 38; 6, 38";
    for p in ["s.p", "t.p", "u.p", "v.p"] {
        assert_eq!(shows(&doc, p), all, "{p}");
    }
    type_into(&mut doc, "t.a", "1");
    assert_eq!(shows(&doc, "t.p"), "5; 5; 2, 5; 2, 5");
    for p in ["s.p", "u.p", "v.p"] {
        assert_eq!(shows(&doc, p), all, "{p}");
    }
    type_into(&mut doc, "s.a", "0");
    type_into(&mut doc, "n", "3");
    assert_eq!(shows(&doc, "s.p"), "0; 0; 0, 0, 0; 0, 0, 0");
    assert_eq!(shows(&doc, "u.p"), "0; 0; 0, 0, 0; 0, 0, 0");
    assert_eq!(shows(&doc, "t.p"), "5; 26; 2, 5, 26; 2, 5, 26");
}

#[test]
fn a_repeat_over_the_iterates_is_copied() {
    let doc = load(
        r#"<function name="f" variables="x y">(x+y,y)</function><section name="s"><functionIterates name="i" function="$f" initialValue="(1,2)" numIterates="2"/><p name="p"><repeat for="$i.iterates" valueName="v">$v</repeat>; <repeat for="$i" valueName="v">$v</repeat></p></section><section copy="$s" name="t"/>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(shows(&doc, "s.p").starts_with("(3, 2)"));
    assert_eq!(shows(&doc, "t.p"), shows(&doc, "s.p"));
}

#[test]
fn a_copied_answer_grades_by_them() {
    let mut doc = load(
        r#"<function name="f">x^2</function><answer name="a"><functionIterates function="$f" initialValue="2" numIterates="2"/></answer><answer name="c" copy="$a"/><p name="p">$a.creditAchieved $c.creditAchieved</p>"#,
    )
    .unwrap();
    let c = doc.resolve_path("c").unwrap();
    let input = doc
        .children(c)
        .find_map(|k| match k {
            Child::Component(k) => Some(k),
            _ => None,
        })
        .unwrap();
    let value = doc.parse_math_for(input, "4, 16").unwrap();
    let cell = doc.prop_cells(input, "expr").unwrap()[0];
    doc.request(&[Request { cell, value }]);
    doc.act(c, "submitAnswer", &[]);
    assert_eq!(shows(&doc, "p"), "0 1");
}
