//! A `<math>` of maths and references, asked for a new value (a math input
//! bound to it, a drag, an `<updateValue>`), is solved for its one changeable
//! value, the rest of the formula a constant (INTERACTION-1.3): `x + y`, its
//! `y` a `<math>`, set to `x + 2` writes `2` to it. A tuple's entries are
//! solved each on its own. A formula of several changeable values, or one in
//! a power, a function, a denominator or a relation, takes no change, one of
//! the same shape included, and an input bound to it is warned of
//! (INTERACTION-2.2, #3178).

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

/// The warnings of a math input bound to `$m`, a math of `formula` whose
/// `$j` and `$k` are maths, `$n` a number and `$f` fixed, and what `$j`, `$k`
/// and `$m` are once `entry` is typed.
fn typed(attrs: &str, formula: &str, entry: &str) -> (usize, [String; 3]) {
    let mut doc = load(&format!(
        r#"<math name="j">w</math><math name="k">z</math><number name="n">3</number><math name="f" fixed>5</math>
           <math name="m"{attrs}>{formula}</math><mathInput name="mi" bindValueTo="$m"/>"#
    ))
    .unwrap();
    let warned = doc
        .diagnostics()
        .iter()
        .filter(|d| d.message.contains("can never land"))
        .count();
    enter_math(&mut doc, "mi", entry);
    (warned, ["j", "k", "m"].map(|n| shown(&doc, n)))
}

#[test]
fn a_formula_that_does_not_run_backward_snaps_back_and_warns() {
    for (attrs, formula, entry) in [
        ("", "$j+$k", "x+y"),
        ("", "$j+$k", "q"),
        (" simplify", "$j+$k", "x+y"),
        (" expand", "$j+$k", "x+y"),
        (r#" simplify="numbers""#, "$j+$k", "x+y"),
        ("", "1+$j$k", "1+x y"),
        ("", "$j/$k", "x/y"),
        ("", "$j^$k", "x^y"),
        ("", "$j^2", "x^2"),
        ("", "2/$j", "2/x"),
        ("", "sin($j)", "sin(x)"),
        ("", "sqrt($j)", "sqrt(x)"),
        ("", "|$j|", "|x|"),
        ("", "y=$j", "y=x"),
        ("", "$j=$k", "x=y"),
        ("", "{$j,1}", "{x,1}"),
        ("", "[$j,1]", "[x,1]"),
        ("", "$j+$j", "x+x"),
        ("", "0$j", "0x"),
        ("", "2($j,$k)", "2(x,y)"),
        ("", "$j x+$n y", "2x+4y"),
        ("", "2$f", "2x"),
        ("", "1+<math>2x</math><math>z</math>", "1+q r"),
    ] {
        let before = typed(attrs, formula, "");
        let (warned, after) = typed(attrs, formula, entry);
        assert_eq!(warned, 1, "{attrs} {formula}");
        assert_eq!(after[..2], ["w", "z"], "{attrs} {formula} set to {entry}");
        assert_eq!(after, before.1, "{attrs} {formula} set to {entry}");
    }
}

#[test]
fn a_formula_of_one_changeable_value_takes_an_entry_with_no_warning() {
    for (attrs, formula, entry, j, k) in [
        ("", "x+$j", "x+2", "2", "z"),
        ("", "x+$j", "x+y/3", "y/3", "z"),
        ("", "-$j", "-x", "x", "z"),
        ("", "+$j", "y", "y", "z"),
        ("", "$j/2", "x/2", "x", "z"),
        ("", "$f+$j", "x", "x - 5", "z"),
        (" simplify", "2$j", "5", "5/2", "z"),
        (r#" simplify="numbers""#, "2$j", "5", "5/2", "z"),
        ("", "($j,$k)", "(x,y)", "x", "y"),
        ("", "(($j,1),$k)", "((x,1),y)", "x", "y"),
        ("", "(($j+1,1),$k)", "((x+1,1),y)", "x", "y"),
        ("", "($j^2,$k)", "(x^2,y)", "w", "y"),
        ("", "($j+$k,$k)", "(x+y,y)", "w", "y"),
        // The first write wins (INTERACTION-2.4).
        ("", "($j,2$j)", "(x,y)", "x", "z"),
        // `$j`'s one changeable partner is a power of it, which takes none.
        ("", "$j+<math>$f^2</math>", "x", "x - 25", "z"),
        (" createVectors", "($j,$k)", "(x,y)", "x", "y"),
        (" createIntervals", "($j,$k)", "(x,y)", "x", "y"),
        // Another count of entries snaps back whole, inside too.
        ("", "($j,$k)", "(x,y,z)", "w", "z"),
        ("", "(($j,1),$k)", "((x,1,2),y)", "w", "z"),
        ("", "(($j,1),$k)", "(x,y)", "w", "z"),
    ] {
        let (warned, after) = typed(attrs, formula, entry);
        assert_eq!(warned, 0, "{attrs} {formula}");
        assert_eq!(after[..2], [j, k], "{attrs} {formula} set to {entry}");
    }
}

#[test]
fn a_matrix_still_takes_each_entry() {
    let mut doc = load(
        r#"<math name="j">w</math><math name="k">z</math>
           <matrix name="m"><row>$j $k</row></matrix><matrixInput name="mi" bindValueTo="$m"/><p name="p">$j $k</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("can never land")),
        "{:?}",
        doc.diagnostics()
    );
    let _ = &mut doc;
}

/// `j` (`w`), `n` (3) and `k` (`z`) once `entry` is typed over `formula`.
fn entries(attrs: &str, formula: &str, entry: &str) -> [String; 3] {
    let mut doc = load(&format!(
        r#"<math name="j">w</math><math name="k">z</math><number name="n">3</number><math name="h">2$j</math>
           <math name="m"{attrs}>{formula}</math><mathInput name="mi" bindValueTo="$m"/>"#
    ))
    .unwrap();
    enter_math(&mut doc, "mi", entry);
    ["j", "n", "k"].map(|n| shown(&doc, n))
}

#[test]
fn the_first_entry_to_write_a_value_wins_whatever_computes_it() {
    for attrs in ["", " createVectors"] {
        for (formula, entry, [j, n, k]) in [
            ("(2$j,$j)", "(4,5)", ["2", "3", "z"]),
            ("($j,2$j)", "(4,5)", ["4", "3", "z"]),
            ("($h,$j)", "(4,5)", ["2", "3", "z"]),
            ("(2$j,3$k,$j)", "(4,6,7)", ["2", "3", "2"]),
            ("(2$n,$n)", "(1,5)", ["w", "0.5", "z"]),
            ("($n+1,$j,2$n)", "(5,q,3)", ["q", "4", "z"]),
            // An entry left as it is comes first too, and holds its value.
            ("(2$j,$j)", "(2w,5)", ["w", "3", "z"]),
            ("($h,$j)", "(2w,5)", ["w", "3", "z"]),
            ("($n+1,$n)", "(4,5)", ["w", "3", "z"]),
            // Entries that share nothing each take theirs.
            ("($h,$k)", "(2w,5)", ["w", "3", "5"]),
            ("(2$j,$k)", "(4,5)", ["2", "3", "5"]),
        ] {
            assert_eq!(
                entries(attrs, formula, entry),
                [j, n, k],
                "{formula}{attrs} set to {entry}"
            );
        }
    }
}

#[test]
fn a_constant_inside_a_tuple_takes_no_other_and_the_edit_is_whole() {
    assert_eq!(entries("", "(($j,1),2)", "((x,5),6)"), ["w", "3", "z"]);
    assert_eq!(entries("", "(($j,1.5),$k)", "((x,3/2),y)"), ["x", "3", "y"]);
    assert_eq!(
        entries(" createVectors", "($j,1)", "(x,5)"),
        ["w", "3", "z"]
    );
}
