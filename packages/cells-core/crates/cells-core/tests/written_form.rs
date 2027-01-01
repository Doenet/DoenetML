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
        ("<math>3+</math> <math>A+</math>", "3 + ＿ A + ＿"),
    ] {
        let doc = with(&format!(r#"<math name="v">x</math><p name="p">{src}</p>"#));
        let shown = text(&doc, "p");
        assert!(shown.ends_with(shows), "{src}: {shown}");
        assert!(!shown.contains("cell"), "{src}: {shown}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// A lowered math read by other math is its text as written there
/// (math.content, VALUES-1.1), not its number, however it is reached; what
/// computes with it, and `simplify`, take its number.
#[test]
fn math_holds_a_lowered_math_as_written() {
    for (src, shows) in [
        ("<math>$q</math>", "2²"),
        ("$q.value|<text>$q.value</text>", "2²|2²"),
        ("<math>$q+1</math>|<math>$q+x</math>", "2² + 1|2² + x"),
        (r#"<math name="w">$q</math>|<math>$w+1</math>"#, "2²|2² + 1"),
        (
            r#"<math name="w" extend="$q"/>|<math>$w+1</math>"#,
            "2²|2² + 1",
        ),
        (
            "<math simplify>$q+1</math>|<math simplify>$q+x</math>",
            "5|x + 4",
        ),
        ("<number>$q</number>|<number>$q+1</number>", "4|5"),
        ("<sum>$m $s</sum>", "2/4 + 2 + 3"),
        (
            r#"<repeat for="$q $a" valueName="u"><math>$u+1</math></repeat>"#,
            "2² + 1, 3 + 1",
        ),
        // Whether it is a number, as written (VALUES-2.9).
        (
            "$q.isNumber|$q.isNumeric|$q.number|$m.isNumber|$a.isNumber",
            "false|true|4|false|true",
        ),
    ] {
        let doc = with(&format!(r#"<p name="p">{src}</p>"#));
        assert_eq!(text(&doc, "p"), shows, "{src}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// What is typed in an input over maths of maths lands on the number at
/// their end, and each shows its formula over it.
#[test]
fn an_entry_runs_back_through_maths_of_maths() {
    let mut doc = with(
        r#"<math name="b">$a+1</math><math name="w">$b+1</math><math name="z">$b+x</math><mathInput name="i" bindValueTo="$w"/>
        <mathInput name="j" bindValueTo="$z"/><p name="p">$i|$j|$a</p>"#,
    );
    assert_eq!(text(&doc, "p"), "3 + 1 + 1|3 + 1 + x|3");
    type_into(&mut doc, "i", "10");
    assert_eq!(text(&doc, "p"), "8 + 1 + 1|8 + 1 + x|8");
    type_into(&mut doc, "j", "x+5");
    assert_eq!(text(&doc, "p"), "4 + 1 + 1|4 + 1 + x|4");
    assert_eq!(reference::check(&doc), None);
}

/// Each math that reads another adds to what it shows; past a bound the
/// text holds the number, and a long chain neither overflows nor doubles.
#[test]
fn a_long_chain_of_maths_loads() {
    for (step, len) in [("$c+1", 2000), ("$c+$c", 60)] {
        let mut src = String::from(r#"<number name="n">1</number><math name="c0">$n+1</math>"#);
        for i in 1..len {
            let step = step.replace("$c", &format!("$c{}", i - 1));
            src += &format!(r#"<math name="c{i}">{step}</math>"#);
        }
        let doc = load(&format!(r#"{src}<number name="v">$c{}</number>"#, len - 1)).unwrap();
        let end = if step == "$c+1" {
            2001.0
        } else {
            2f64.powi(60)
        };
        assert_eq!(text(&doc, "v").parse::<f64>().unwrap(), end, "{step}");
        assert!(
            text(&doc, &format!("c{}", len - 1)).len() < 20_000,
            "{step}"
        );
    }
}

/// A tuple holds each entry as written (math.content), and a request
/// writes those that run backward (INTERACTION-1.3).
#[test]
fn a_tuple_holds_its_entries_as_written() {
    for (src, shows) in [
        ("<math>($q, 1)</math>", "(2², 1)"),
        ("<math>($n^2, $a+1)</math>", "(2², 3 + 1)"),
        ("<math simplify>($n^2, $q)</math>", "(4, 4)"),
        ("<math>($a, x)</math>", "(3, x)"),
        ("<math>(6/2, $n)</math>", "(6/2, 2)"),
        // What is math, no number: a constant, a group's content, an input.
        ("<math>(e, 1)</math>", "(e, 1)"),
        ("<math>(e^$n, 1)</math>", "(e², 1)"),
        (
            r#"<group name="g"><math>x</math> y</group> <math>(2$g, 1)</math>"#,
            "x y (2 x y, 1)",
        ),
        (
            r#"<math>($M, 2$M)</math><mathInput name="M" prefill="x+1"/>"#,
            "(x + 1, 2 (x + 1))x + 1",
        ),
    ] {
        let doc = with(&format!(r#"<p name="p">{src}</p>"#));
        assert_eq!(text(&doc, "p"), shows, "{src}");
        assert_eq!(reference::check(&doc), None);
    }
    let mut doc = with(
        r#"<math name="t">($n^2, $a+1)</math><mathInput name="i" bindValueTo="$t"/><p name="p">$i|$n|$a</p>"#,
    );
    type_into(&mut doc, "i", "(5, 6)");
    assert_eq!(text(&doc, "p"), "(2², 5 + 1)|2|5");
    assert_eq!(reference::check(&doc), None);
}

/// A math of one reference simplifies and expands what it names, as it
/// does a formula (math.simplify), and what reads it holds that.
#[test]
fn a_reference_is_simplified_as_a_formula_is() {
    for (src, shows) in [
        ("<math>$y</math>", "1 + 3 + 3²"),
        ("<math simplify>$y</math>", "13"),
        (r#"<math simplify="numbers">$y</math>"#, "13"),
        (r#"<math simplify="normalizeOrder">$y</math>"#, "1 + 3 + 3²"),
        ("<math expand>$y</math>", "13"),
        (r#"<math extend="$y" simplify/>"#, "13"),
        (
            r#"<math name="s" simplify>$y</math> <math>$s+1</math> <math>$s</math>"#,
            "13 13 + 1 13",
        ),
        // Exact (ADR 0141).
        ("<math simplify>$h</math>", "3/2"),
        (
            r#"<math name="s" simplify>$h</math> <mathInput bindValueTo="$s" name="i"/>"#,
            "3/2 3/2",
        ),
    ] {
        for unpruned in [false, true] {
            let src = format!(
                r#"<setup><math name="a">3</math><math name="y">1+$a+$a^2</math><math name="h">$a/2</math></setup><p name="p">{src}</p>"#
            );
            let doc = match unpruned {
                true => cells_core::testing::test_utils::load_unpruned(&src).unwrap(),
                false => load(&src).unwrap(),
            };
            assert_eq!(text(&doc, "p"), shows, "{src}");
            assert_eq!(reference::check(&doc), None);
        }
    }
}

/// An input bound to a simplified math shows it as it is shown, and an
/// entry runs back through its formula (INTERACTION-1.3).
#[test]
fn an_input_bound_to_a_simplified_math_shows_it() {
    let mut doc = load(
        r#"<number name="n">3</number><math name="m" simplify>$n/2+1</math><mathInput name="i" bindValueTo="$m"/><p name="p">$i|$m|$n</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "5/2|5/2|3");
    type_into(&mut doc, "i", "4");
    assert_eq!(text(&doc, "p"), "4|4|6");
    type_into(&mut doc, "i", "7/2");
    assert_eq!(text(&doc, "p"), "7/2|7/2|5");
    assert_eq!(reference::check(&doc), None);
}

/// A tuple of constants, a negative one or a fraction, is its numbers
/// where a shape reads it, and a drag writes each back through it.
#[test]
fn a_shape_reads_and_writes_a_tuple_of_constants() {
    let drag = |doc: &mut Document, name: &str, at: [&str; 2]| {
        let c = doc.resolve_path(name).unwrap();
        let cells = at.map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
        let values = [5.0, 6.0];
        let t = doc.request_points(&[cells_core::PointRequest { cells, values }]);
        assert!(t.dropped.is_empty(), "{name}: {:?}", t.dropped);
        assert_eq!(reference::check(doc), None);
    };
    for (written, x, y) in [
        ("(-4,2)", -4.0, 2.0),
        ("(6/2,-1/2)", 3.0, -0.5),
        ("(1/2,-3/4)", 0.5, -0.75),
        ("(-1/2,$n/2)", -0.5, 1.5),
    ] {
        for (shape, at) in [
            (
                r#"<point name="e"><math name="m">T</math></point>"#,
                ["x", "y"],
            ),
            (
                r#"<point name="e" coords="$m"/><math name="m">T</math>"#,
                ["x", "y"],
            ),
            (
                r#"<point name="e"><coords name="m">T</coords></point>"#,
                ["x", "y"],
            ),
            (
                r#"<vector name="e"><math name="m">T</math></vector>"#,
                ["headX", "headY"],
            ),
            (
                r#"<vector name="e" displacement="$m"/><math name="m">T</math>"#,
                ["headX", "headY"],
            ),
            (
                r#"<vector name="e"><coords name="m">T</coords></vector>"#,
                ["headX", "headY"],
            ),
            (
                r#"<polygon name="e" vertices="$m (1,1) (0,3)"/><math name="m">T</math>"#,
                ["x1", "y1"],
            ),
        ] {
            let shape = shape.replace('T', written);
            let mut doc = load(&format!(
                r#"<number name="n">3</number><graph>{shape}</graph><p name="p">$m</p>"#
            ))
            .unwrap();
            let read = |doc: &Document| at.map(|prop| common::v(doc, "e", prop));
            assert_eq!(read(&doc), [x, y], "{shape}");
            drag(&mut doc, "e", at);
            assert_eq!(read(&doc), [5.0, 6.0], "{shape}");
            let m = text(&doc, "p").replace(' ', "");
            assert!(m == "(5,6)" || m == "(5,12/2)", "{shape}: {m}");
        }
    }
}

/// A tuple's entry that is math, `2e` or a symbolic math's reference, is
/// its number where a shape reads it as a coordinate, a symbol no
/// position; a drag writes it back, but for a symbol's, which stays. Its handle was read as a number,
/// a wrong position with nothing said.
#[test]
fn a_shape_reads_the_number_of_a_symbolic_entry() {
    use std::f64::consts::E;
    for (written, x) in [
        ("(e,2)", E),
        ("(2e,2)", 2.0 * E),
        ("(-e/2,2)", -E / 2.0),
        ("($k+1,2)", E + 1.0),
        ("(x,2)", f64::NAN),
    ] {
        for (shape, at) in [
            (r#"<point name="e">$m</point>"#, ["x", "y"]),
            (r#"<point name="e" coords="$m"/>"#, ["x", "y"]),
            (r#"<vector name="e">$m</vector>"#, ["headX", "headY"]),
            (
                r#"<vector name="e" displacement="$m"/>"#,
                ["headX", "headY"],
            ),
            (r#"<line name="e" through="$m (7,8)"/>"#, ["x1", "y1"]),
            (
                r#"<polygon name="e" vertices="$m (1,1) (0,3)"/>"#,
                ["x1", "y1"],
            ),
            (
                r#"<point name="w">$m</point><polygon name="e" vertices="$w (1,1) (0,3)"/>"#,
                ["x1", "y1"],
            ),
        ] {
            let mut doc = load(&format!(
                r#"<setup><math name="k">e</math><math name="m">{written}</math></setup><graph>{shape}</graph><p name="p">$m</p>"#
            ))
            .unwrap();
            let read = common::v(&doc, "e", at[0]);
            assert!(
                (read - x).abs() < 1e-12 || read.is_nan() && x.is_nan(),
                "{written} {shape}: {read}"
            );
            assert_eq!(common::v(&doc, "e", at[1]), 2.0, "{written} {shape}");
            let c = doc.resolve_path("e").unwrap();
            let cells = at.map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
            let values = [5.0, 6.0];
            let t = doc.request_points(&[cells_core::PointRequest { cells, values }]);
            // A symbol is no number: a drag leaves it where it is
            // (INTERACTION-1.4, #4775).
            if x.is_nan() {
                assert_eq!(t.dropped.len(), 1, "{written} {shape}");
                assert_eq!(text(&doc, "p"), "(x, 2)", "{written} {shape}");
                continue;
            }
            assert_eq!(common::v(&doc, "e", at[1]), 6.0, "{written} {shape}");
            assert_eq!(common::v(&doc, "e", at[0]), 5.0, "{written} {shape}");
            let m = text(&doc, "p");
            assert!(m == "(5, 6)" || m == "(4 + 1, 6)", "{written} {shape}: {m}");
            assert_eq!(reference::check(&doc), None);
        }
    }
}

/// An entry of a tuple is the math it writes (math.content), `6/4` and not
/// 3/2 or 1.5, wherever it is read; a point simplifies it. A shape with the
/// math in it reads an entry's number, no number for one with a symbol.
#[test]
fn an_entry_of_a_tuple_is_as_written() {
    let doc = load(
        r#"<math name="m">(6/4, 2+3, sqrt(4), -6/4)</math><math name="p">(6/4,-6/4)</math><graph><point name="P">$p</point>
        <vector name="v"><math>(6/4,2)</math></vector><vector name="w"><math>(x,2)</math></vector></graph>
        <p name="t">$m[1]|<math>$m[1]+1</math>|<number>$m[1]</number>|$m[2]|<math simplify>$m[2]</math>|$m[3]|<mathList>$m[4] 2</mathList>|$P|$v</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "t"),
        "6/4|6/4 + 1|1.5|2 + 3|5|sqrt(4)|-6/4, 2|(3/2, -3/2)|(3/2, 2)"
    );
    assert_eq!(common::v(&doc, "v", "headX"), 1.5);
    assert!(common::v(&doc, "w", "headX").is_nan());
}
