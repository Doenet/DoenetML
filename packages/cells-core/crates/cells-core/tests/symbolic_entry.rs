//! An entry that is no number, typed into an input bound to a math the
//! build lowers to a number (`<math>1</math>`), is that math: a symbolic
//! number in the math's cell (ADR 0139, amended). A `<number>` takes none.

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_math_input_bound_to_a_lowered_math_takes_a_symbol() {
    for doenet in [
        r#"<math name="a">1</math><mathInput name="m">$a</mathInput><number name="n">$a</number>"#,
        r#"<math name="a">1</math><mathInput name="m" bindValueTo="$a"/><number name="n">$a</number>"#,
    ] {
        let mut doc = load(doenet).unwrap();
        type_into(&mut doc, "m", "x");
        assert_eq!(
            (text(&doc, "a"), text(&doc, "m")),
            ("x".into(), "x".into()),
            "{doenet}"
        );
        // Everything that computes sees no number, as the current core's
        // `<number>` of a math does.
        assert_eq!(text(&doc, "n"), "NaN", "{doenet}");
        // Another symbol replaces it: two symbolic numbers differ.
        type_into(&mut doc, "m", "z");
        assert_eq!(text(&doc, "a"), "z", "{doenet}");
        type_into(&mut doc, "m", "5");
        assert_eq!(
            (text(&doc, "a"), text(&doc, "n")),
            ("5".into(), "5".into()),
            "{doenet}"
        );
    }
}

#[test]
fn a_list_input_bound_to_a_list_of_lowered_maths_takes_symbols() {
    let mut doc = load(
        r#"<math name="a">1</math><math name="b">2</math><list name="l">$a $b</list><mathInput list name="m">$l</mathInput>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "x, y");
    assert_eq!((text(&doc, "a"), text(&doc, "b")), ("x".into(), "y".into()));
    type_into(&mut doc, "m", "z, 9");
    assert_eq!((text(&doc, "a"), text(&doc, "b")), ("z".into(), "9".into()));
}

#[test]
fn a_number_in_a_list_takes_no_symbol() {
    let mut doc = load(
        r#"<math name="a">1</math><number name="b">2</number><list name="l">$a $b</list><mathInput list name="m">$l</mathInput>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "x, y");
    // The number takes no symbol, and a list written whole takes all of an
    // entry or none of it (ACTIONS-1.4), so the math keeps its value too.
    assert_eq!((text(&doc, "a"), text(&doc, "b")), ("1".into(), "2".into()));
    // Each takes what it can hold.
    type_into(&mut doc, "m", "x, 5");
    assert_eq!((text(&doc, "a"), text(&doc, "b")), ("x".into(), "5".into()));
    type_into(&mut doc, "m", "3, 4");
    assert_eq!((text(&doc, "a"), text(&doc, "b")), ("3".into(), "4".into()));
}

/// A list of points read whole shows a coordinate that is no number as its
/// math, as each point does (ADR 0139).
#[test]
fn a_list_of_points_read_whole_shows_a_symbolic_coordinate() {
    for (doenet, shown) in [
        (
            r#"<curve name="c" through="(x,2) (3,4)"/><p name="p">$c.throughPoints</p>"#,
            "(x, 2), (3, 4)",
        ),
        (
            r#"<polygon name="g" vertices="(x,2) (3,4) (5,6)"/><p name="p">$g.vertices</p>"#,
            "(x, 2), (3, 4), (5, 6)",
        ),
    ] {
        let doc = load(doenet).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{doenet}");
    }
}

/// A math input bound to a math the build lowers to numbers (`2$n`, a
/// number or such a math each reference names) solves an entry for its one
/// changeable number, as the current core does; the math keeps showing its
/// formula. An entry that is no number changes nothing.
#[test]
fn a_math_input_bound_to_a_lowered_formula_solves_for_its_number() {
    for (doenet, entry, n, m) in [
        (
            r#"<number name="n">1</number><math name="m">2$n</math><mathInput name="i" bindValueTo="$m"/>"#,
            "50",
            "25",
            "2 * 25",
        ),
        (
            r#"<math name="n">1</math><math name="m">2$n</math><mathInput name="i">$m</mathInput>"#,
            "50",
            "25",
            "2 * 25",
        ),
        (
            r#"<number name="n">1</number><math name="m">2$n+3</math><mathInput name="i" bindValueTo="$m"/>"#,
            "53",
            "25",
            "2 * 25 + 3",
        ),
        (
            r#"<number name="n">1</number><math name="m">$n/2</math><mathInput name="i" bindValueTo="$m"/>"#,
            "50",
            "100",
            "100/2",
        ),
        (
            r#"<number name="n">1</number><math name="m">$n+1</math><mathInput name="i" bindValueTo="$m"/>"#,
            "x",
            "1",
            "1 + 1",
        ),
    ] {
        let mut doc = load(doenet).unwrap();
        type_into(&mut doc, "i", entry);
        assert_eq!(
            (text(&doc, "n"), text(&doc, "m")),
            (n.into(), m.into()),
            "{doenet}"
        );
    }
}
