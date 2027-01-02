//! A list input bound to what a conditional shows is bound to its list while
//! a case is shown, which takes what is typed whole, and has its own entry
//! while none is (INTERACTION-1.1, INTERACTION-1.7, CHOICES-1.8, #5970).

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text, type_into};

/// What `p` shows after the load, and after each step: a text typed, or
/// whether the case is shown.
fn steps(source: &str, shows: &str, steps: &[(&str, &str)]) {
    let mut doc = load(source).unwrap();
    assert_eq!(text(&doc, "p"), shows, "{source}");
    for (step, shows) in steps {
        match *step {
            "show" => set(&mut doc, "c", "value", 1.0),
            "hide" => set(&mut doc, "c", "value", 0.0),
            typed => type_into(&mut doc, "i", typed),
        };
        assert_eq!(text(&doc, "p"), *shows, "{source} after {step}");
    }
}

#[test]
fn it_keeps_its_own_entry_while_no_case_is_shown() {
    for (list, binding, infos) in [
        ("math", r#">$cc</mathInput>"#, 0),
        ("number", r#">$cc</mathInput>"#, 0),
        ("math", r#" bindValueTo="$cc"/>"#, 1),
        ("math", r#"><label>L</label>$cc</mathInput>"#, 0),
    ] {
        let source = format!(
            r#"<booleanInput name="c"/><list name="l" type="{list}">1 2</list><conditionalContent name="cc" condition="$c">$l</conditionalContent><mathInput list name="i" prefill="7, 8"{binding}<p name="p">$i|$l</p>"#
        );
        let doc = load(&source).unwrap();
        let told: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .map(|d| (d.code, d.attribute.as_deref()))
            .collect();
        let info = ("doenet-i0055", Some("bindValueTo"));
        assert_eq!(told, vec![info; infos], "{source}");
        steps(
            &source,
            "7, 8|1, 2",
            &[
                ("3, 4, 5", "3, 4, 5|1, 2"),
                ("show", "1, 2|1, 2"),
                ("6, 7, 8", "6, 7, 8|6, 7, 8"),
                ("hide", "3, 4, 5|6, 7, 8"),
                ("2", "2|6, 7, 8"),
                ("show", "6, 7, 8|6, 7, 8"),
            ],
        );
    }
}

#[test]
fn of_one_value_it_sees_a_list_of_one() {
    for value in ["math", "number"] {
        steps(
            &format!(
                r#"<booleanInput name="c"/><{value} name="l">1</{value}><conditionalContent name="cc" condition="$c">$l</conditionalContent><mathInput list name="i" prefill="7, 8">$cc</mathInput><p name="p">$i|$l</p>"#
            ),
            "7, 8|1",
            &[
                ("3, 4, 5", "3, 4, 5|1"),
                ("show", "1|1"),
                ("6", "6|6"),
                ("6, 7", "6|6"),
                ("hide", "3, 4, 5|6"),
            ],
        );
    }
}

#[test]
fn its_content_comes_before_its_prefill() {
    steps(
        r#"<list name="l" type="math">1 2</list><mathInput list name="i" prefill="7, 8">$l</mathInput><p name="p">$i|$l</p>"#,
        "1, 2|1, 2",
        &[("3, 4, 5", "3, 4, 5|3, 4, 5")],
    );
}

/// A list of what a conditional shows passes an entry to the list its case
/// names, whose own rule decides: a list input's takes any count, a
/// sequence's snaps back (ACTIONS-1.4, CHOICES-1.8, #4273, #5180).
#[test]
fn a_list_of_a_conditional_passes_it_to_the_list_its_case_shows() {
    let source = r#"<mathInput name="n" prefill="1"/><list name="m1" type="math">1 2</list><mathInput list name="mi" prefill="3, 4, 5"/><sequence name="s" length="2"/><conditionalContent name="cc"><case condition="$n=1">$m1</case><case condition="$n=2">$mi</case><case condition="$n=3">$s</case></conditionalContent><list name="w">$cc</list><mathInput list name="i">$w</mathInput><p name="p">$i|$w|$m1|$mi</p>"#;
    let mut doc = load(source).unwrap();
    let mut step = |n: f64, typed: &str, shows: &str| {
        set(&mut doc, "n", "value", n);
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "p"), shows, "case {n}, {typed}");
    };
    step(1.0, "5, 6, 7", "5, 6, 7|5, 6, 7|5, 6, 7|3, 4, 5");
    step(2.0, "8", "8|8|5, 6, 7|8");
    step(3.0, "9, 9, 9", "1, 2|1, 2|5, 6, 7|8");
    step(3.0, "9, 9", "1, 2|1, 2|5, 6, 7|8");
    step(4.0, "1", "||5, 6, 7|8");
    step(1.0, "2", "2|2|2|8");
}

/// A case's math that is a number takes what is typed through the list of
/// the conditional, as it does typed into `<mathInput>$cc</mathInput>`: a
/// number or a symbol (ACTIONS-1.4, CHOICES-1.8).
#[test]
fn one_math_takes_an_entry_through_the_list_of_its_conditional() {
    for (list, binding) in [
        (r#"<list name="w">$cc</list>"#, "$w"),
        (r#"<list name="w" type="math">$cc</list>"#, "$w"),
        (r#"<list name="w">$cc</list>"#, "$cc"),
    ] {
        steps(
            &format!(
                r#"<booleanInput name="c">true</booleanInput><math name="m">3</math><conditionalContent name="cc" condition="$c">$m</conditionalContent>{list}<mathInput list name="i">{binding}</mathInput><p name="p">$w|$m</p>"#
            ),
            "3|3",
            &[
                ("4", "4|4"),
                ("x", "x|x"),
                ("5, 6", "x|x"),
                ("7", "7|7"),
                ("hide", "|7"),
            ],
        );
    }
}

/// So does one among other items: all of an entry is taken, not its other
/// items alone.
#[test]
fn a_case_among_other_items_takes_its_entry_with_them() {
    for ty in ["", r#" type="number""#] {
        steps(
            &format!(
                r#"<booleanInput name="c">true</booleanInput><math name="m">3</math><conditionalContent name="cc" condition="$c">$m</conditionalContent><list name="w"{ty}>$cc 7</list><mathInput list name="i">$w</mathInput><p name="p">$w|$m</p>"#
            ),
            "3, 7|3",
            &[("6, 8", "6, 8|6")],
        );
    }
}

/// A case that names a list and one that writes its own each take any count
/// (ACTIONS-1.4).
#[test]
fn a_list_written_in_an_else_takes_another_count() {
    let cases = r#"<case condition="$c">$l</case><else><list type="math">8 9</list></else>"#;
    for list in [
        format!(
            r#"<conditionalContent name="cc">{cases}</conditionalContent><list name="w">$cc</list>"#
        ),
        format!(
            r#"<list name="w" type="math"><conditionalContent>{cases}</conditionalContent></list>"#
        ),
    ] {
        steps(
            &format!(
                r#"<booleanInput name="c">true</booleanInput><list name="l" type="math">1 2</list>{list}<mathInput list name="i">$w</mathInput><p name="p">$w|$l</p>"#
            ),
            "1, 2|1, 2",
            &[
                ("5, 6, 7", "5, 6, 7|5, 6, 7"),
                ("hide", "8, 9|5, 6, 7"),
                ("3", "3|5, 6, 7"),
                ("show", "5, 6, 7|5, 6, 7"),
            ],
        );
    }
}

/// So in a repeat, each iteration its own list, read by `$r[1].w`.
#[test]
fn each_iteration_of_a_repeat_takes_another_count() {
    for list in [
        r#"<conditionalContent name="cc" condition="$c"><list type="math">1 2</list></conditionalContent><list name="w">$cc</list>"#,
        r#"<list name="w" type="math"><conditionalContent><case condition="$c"><list type="math">1 2</list></case><else><list type="math">8 9</list></else></conditionalContent></list>"#,
    ] {
        let source = format!(
            r#"<booleanInput name="c">true</booleanInput><repeat name="r" for="1 2">{list}<mathInput list name="i">$w</mathInput></repeat><p name="p">$r[1].w|$r[2].w</p>"#
        );
        let mut doc = load(&source).unwrap();
        assert_eq!(text(&doc, "p"), "1, 2|1, 2", "{source}");
        type_into(&mut doc, "r[1].i", "5, 6, 7");
        assert_eq!(text(&doc, "p"), "5, 6, 7|1, 2", "{source}");
        type_into(&mut doc, "r[2].i", "8");
        assert_eq!(text(&doc, "p"), "5, 6, 7|8", "{source}");
    }
}

/// A fraction typed stays exact in the case's math, as typed into an input
/// bound to the math itself (ACTIONS-1.4, ADR 0141), by either case, in a
/// list and among its items; a decimal stays one.
#[test]
fn a_fraction_typed_through_a_conditional_stays_exact() {
    let cases = r#"<math name="m">3</math><math name="k">5</math><conditionalContent name="cc"><case condition="$c">$m</case><else>$k</else></conditionalContent>"#;
    for (input, seven) in [
        (r#"<mathInput name="i">$cc</mathInput>"#, ""),
        (
            r#"<list name="w">$cc</list><mathInput list name="i">$w</mathInput>"#,
            "",
        ),
        (
            r#"<list name="w">$cc 7</list><mathInput list name="i">$w</mathInput>"#,
            ", 7",
        ),
    ] {
        let source = format!(
            r#"<booleanInput name="c">true</booleanInput>{cases}{input}<p name="p">$m|$k|$cc</p>"#
        );
        let typed = |x: &str| format!("{x}{seven}");
        steps(
            &source,
            "3|5|3",
            &[
                (&typed("3/4"), "3/4|5|3/4"),
                (&typed("0.75"), "0.75|5|0.75"),
                (&typed("6/8"), "6/8|5|6/8"),
                (&typed("1/3"), "1/3|5|1/3"),
                ("hide", "1/3|5|5"),
                (&typed("2/3"), "1/3|2/3|2/3"),
                ("show", "1/3|2/3|1/3"),
            ],
        );
    }
}
