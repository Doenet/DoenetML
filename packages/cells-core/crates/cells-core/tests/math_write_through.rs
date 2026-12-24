//! A `<math>` of maths and references, asked for a new value (a math input
//! bound to it), writes each part where it stands: `x + y`, its `y` a
//! `<math>`, set to `x + 2` writes `2` to it, as the current core does
//! (CORE-REQUESTS row 77). A value of another shape is solved for the
//! formula's one changeable value, the rest of the formula a constant
//! (INTERACTION-1.3). A number's part that is no number writes nothing and
//! the input snaps back.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn enter_math(doc: &mut Document, name: &str, s: &str) {
    let h = doc.parse_math(s).unwrap();
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_math_of_a_math_writes_the_part_through() {
    let mut doc = load(
        r#"<p><math name="m2">x + <math name="m3">y</math></math></p>
           <mathInput name="mi" bindValueTo="$m2"/>"#,
    )
    .unwrap();
    enter_math(&mut doc, "mi", "x+2");
    assert_eq!(shown(&doc, "m2"), "x + 2");
    assert_eq!(shown(&doc, "m3"), "2");
    assert_eq!(shown(&doc, "mi"), "x + 2");
    // Another shape is solved for it: `x` is a constant.
    enter_math(&mut doc, "mi", "x*3");
    assert_eq!(shown(&doc, "m3"), "2 x");
    assert_eq!(shown(&doc, "m2"), "x + 2 x");
}

#[test]
fn a_math_of_a_reference_writes_the_referent() {
    let mut doc = load(
        r#"<number name="n">3</number><math name="m">x + $n</math>
           <mathInput name="mi" bindValueTo="$m"/>"#,
    )
    .unwrap();
    enter_math(&mut doc, "mi", "x+5");
    assert_eq!(shown(&doc, "n"), "5");
    assert_eq!(shown(&doc, "m"), "x + 5");
    // A number's part that is no number writes nothing.
    enter_math(&mut doc, "mi", "x+z");
    assert_eq!(shown(&doc, "n"), "5");
    assert_eq!(shown(&doc, "mi"), "x + 5");
}

/// What the math `a` is once `entry` is typed into a math input of `formula`,
/// `a` a math input that starts as `3` and `b` one that starts as `4`.
fn solved(formula: &str, entry: &str) -> (String, String) {
    let mut doc = load(&format!(
        r#"<mathInput name="a" prefill="3"/><mathInput name="b" prefill="4"/>
           <math name="k" fixed>5</math><mathInput name="mi">{formula}</mathInput>"#
    ))
    .unwrap();
    enter_math(&mut doc, "mi", entry);
    (shown(&doc, "a"), shown(&doc, "b"))
}

#[test]
fn a_formula_is_solved_for_its_one_changeable_value() {
    let a = |formula: &str, entry: &str| {
        let (a, b) = solved(formula, entry);
        assert_eq!(b, "4", "{formula} set to {entry}");
        a
    };
    assert_eq!(a("2$a+1", "11"), "5");
    assert_eq!(a("2$a+1", "2.5"), "0.75");
    assert_eq!(a("2$a+1", "y"), "y/2 - 1/2");
    assert_eq!(a("$a+1", "y"), "y - 1");
    assert_eq!(a("1-$a/2", "11"), "-20");
    assert_eq!(a("3(2$a-1)", "11"), "7/3");
    assert_eq!(a("z$a+1", "11"), "10/z");
    // A fixed value is a constant.
    assert_eq!(a("$k+2$a", "12"), "7/2");
}

#[test]
fn a_formula_not_of_one_changeable_value_takes_no_entry() {
    for formula in ["$a+$b", "$a+2$b", "$a+2$a", "$a^2", "6/$a", "0$a", "2$k"] {
        let kept = ("3".to_string(), "4".to_string());
        assert_eq!(solved(formula, "12"), kept, "{formula}");
    }
}

#[test]
fn a_tuple_solves_each_entry_on_its_own() {
    let both = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(solved("(2$a+1,$b)", "(11,5)"), both("5", "5"));
    assert_eq!(solved("(2$a+1,$b^2)", "(11,5)"), both("5", "4"));
    assert_eq!(solved("($a+$b,$b)", "(11,5)"), both("3", "5"));
    // Another count of entries is not taken.
    assert_eq!(solved("(2$a+1,$b)", "(11,5,6)"), both("3", "4"));
}
