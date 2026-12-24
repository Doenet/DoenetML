//! A math the build lowers to numbers keeps its text as written wherever
//! it is read as math (math.content, VALUES-1.1): in a list, in a math
//! input bound to it or holding a formula, in a prefill. What is typed
//! there runs back through the formula (INTERACTION-1.3).

mod common;

use cells_core::Document;
use cells_core::testing::{reference, test_utils::load};
use common::{text, type_into};

const M: &str = r#"<setup><math name="m">2/4</math><math name="a">3</math><number name="n">2</number><math name="q">$n^2</math><math name="s">$n+$a</math></setup>"#;

fn with(src: &str) -> Document {
    load(&format!("{M}{src}")).unwrap()
}

#[test]
fn a_list_shows_its_maths_as_written() {
    for (src, shows) in [
        (
            r#"<list type="math">$m $a $q $s</list>"#,
            "2/4, 3, 2², 2 + 3",
        ),
        ("<list>$m</list>", "2/4"),
        (
            r#"<list name="l" type="math">$m $s</list>|$l[1]|$l[2]|$l"#,
            "2/4, 2 + 3|2/4|2 + 3|2/4, 2 + 3",
        ),
        (r#"<list type="number">$m $s</list>"#, "0.5, 5"),
    ] {
        let doc = with(&format!(r#"<p name="p">{src}</p>"#));
        assert_eq!(text(&doc, "p"), shows, "{src}");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_math_input_shows_the_formula_it_is_bound_to() {
    for (input, shows, typed, then) in [
        (
            r#"<mathInput name="i">$a+1</mathInput>"#,
            "3 + 1|3|2",
            "10",
            "9 + 1|9|2",
        ),
        (
            r#"<mathInput name="i" bindValueTo="$n+1"/>"#,
            "2 + 1|3|2",
            "10",
            "9 + 1|3|9",
        ),
        (
            r#"<mathInput name="i" bindValueTo="$s"/>"#,
            "2 + 3|3|2",
            "x y",
            "2 + 3|3|2",
        ),
        (
            r#"<mathInput name="i" prefill="$a+1"/>"#,
            "3 + 1|3|2",
            "10",
            "10|3|2",
        ),
    ] {
        let mut doc = with(&format!(r#"{input}<p name="p">$i|$a|$n</p>"#));
        assert_eq!(text(&doc, "p"), shows, "{input}");
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "p"), then, "{input}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// What is typed over a fraction written is what is there, not the text.
#[test]
fn an_entry_replaces_a_fraction_written() {
    let mut doc = with(
        r#"<mathInput name="i" bindValueTo="$m"/><p name="p">$i|$m|<list type="math">$m</list></p>"#,
    );
    assert_eq!(text(&doc, "p"), "2/4|2/4|2/4");
    type_into(&mut doc, "i", "7");
    assert_eq!(text(&doc, "p"), "7|7|7");
    type_into(&mut doc, "i", "x");
    assert_eq!(text(&doc, "p"), "x|x|x");
    assert_eq!(reference::check(&doc), None);
}

/// Math that is no number runs back through the formula to the math it
/// reads (INTERACTION-1.3); a `<number>` takes none.
#[test]
fn a_symbolic_entry_runs_back_through_the_formula() {
    for (input, typed, then) in [
        (
            r#"<mathInput name="i">$a+1</mathInput>"#,
            "y",
            "y - 1 + 1|y - 1|2",
        ),
        (
            r#"<mathInput name="i" bindValueTo="2$a"/>"#,
            "2y",
            "2 y|y|2",
        ),
        (r#"<mathInput name="i">$n+1</mathInput>"#, "y", "2 + 1|3|2"),
    ] {
        let mut doc = with(&format!(r#"{input}<p name="p">$i|$a|$n</p>"#));
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "p"), then, "{input}");
        assert_eq!(reference::check(&doc), None);
        type_into(&mut doc, "i", "10");
        assert!(
            !text(&doc, "p").contains('y'),
            "{input}: {}",
            text(&doc, "p")
        );
    }
}

/// A reference and a trailing sign lacks an operand, as it does after
/// another term; no reader is shown the core's name for the reference.
#[test]
fn a_trailing_sign_after_a_reference_is_a_blank_operand() {
    for (src, shows) in [
        ("<math>$n+</math>", "2 + ＿"),
        ("<math>$n-</math>", "2 - ＿"),
        ("<math>x+$n+</math>", "x + 2 + ＿"),
        ("<math>$v+</math>", "x + ＿"),
        (r#"<mathInput prefill="$n+" name="i"/>|$i"#, "2 + ＿|2 + ＿"),
        ("<number>$n+</number>", "＿"),
        ("<math>3+</math> <math>A+</math>", "3+ A+"),
    ] {
        let doc = with(&format!(r#"<math name="v">x</math><p name="p">{src}</p>"#));
        let shown = text(&doc, "p");
        assert!(shown.ends_with(shows), "{src}: {shown}");
        assert!(!shown.contains("cell"), "{src}: {shown}");
        assert_eq!(reference::check(&doc), None);
    }
}
