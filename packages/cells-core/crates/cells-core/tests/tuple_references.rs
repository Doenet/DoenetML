//! A reference in a `<math>` written as a tuple is what it names, symbolic
//! or not, as it is anywhere else in math: `($k, 1)`, `$k` being `x`, is
//! `(x, 1)` (REFERENCES-2.2, ADR 0064 §1). And a math input bound to a
//! simplified formula of a symbolic math holds the formula's value
//! (INTERACTION-1.3).

use cells_core::Document;
use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn enter_math(doc: &mut Document, name: &str, s: &str) {
    let h = doc.parse_math(s).unwrap();
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

/// What `<p name="p">$m</p>` shows of `body`, which reports no error.
fn of(body: &str) -> String {
    let doc = load(&format!(r#"{body}<p name="p">$m</p>"#)).unwrap();
    // A position read from an input is an info at load (DIAGNOSTICS-2.9).
    for d in doc.diagnostics() {
        assert!(
            !d.code.starts_with("cells") || d.code == "cells-position-from-input",
            "{body}: {}",
            d.message
        );
    }
    shown(&doc, "p")
}

#[test]
fn an_entry_that_names_a_value_is_it() {
    for (named, x) in [
        (r#"<math name="k">x</math>"#, "x"),
        (r#"<math name="k">3x^2</math>"#, "3 x²"),
        (r#"<math name="k">3</math>"#, "3"),
        (r#"<math name="k">1/3</math>"#, "1/3"),
        (r#"<math name="k"/>"#, "＿"),
        (r#"<mathInput name="k" prefill="x"/>"#, "x"),
        (r#"<mathInput name="k" prefill="3"/>"#, "3"),
        (r#"<mathInput name="k"/>"#, "＿"),
        (r#"<number name="k">3</number>"#, "3"),
        // A text, whose cell holds its place among the texts.
        (r#"<text name="k">x</text>"#, "x"),
        (r#"<textInput name="k" prefill="x"/>"#, "x"),
        (
            r#"<selectFromSequence name="k" type="letters" from="b" to="b"/>"#,
            "b",
        ),
    ] {
        for (math, shows) in [
            ("($k,1)", "(#, 1)"),
            ("(1,$k)", "(1, #)"),
            ("($k,$k,2)", "(#, #, 2)"),
            ("(($k,1),2)", "((#, 1), 2)"),
            ("(1,(2,$k))", "(1, (2, #))"),
            ("[$k,1]", "[#, 1]"),
        ] {
            assert_eq!(
                of(&format!(r#"{named}<math name="m">{math}</math>"#)),
                shows.replace('#', x),
                "{named} {math}"
            );
        }
    }
    for shape in [
        "<vector name='m'>",
        "<interval name='m'>",
        "<coords name='m'>",
        "<math name='m' createVectors>",
        "<math name='m' createIntervals>",
    ] {
        let tag = shape[1..].split(' ').next().unwrap();
        for named in [
            r#"<math name="k">x</math>"#,
            r#"<mathInput name="k" prefill="x"/>"#,
        ] {
            assert_eq!(
                of(&format!("{named}{shape}($k,1)</{tag}>")),
                "(x, 1)",
                "{named} {shape}"
            );
        }
    }
    // A list of texts, spread where it stands (LISTS-2.9).
    assert_eq!(
        of(r#"<list type="text" name="l">x y</list><math name="m">($l,1)</math>"#),
        "(x, y, 1)"
    );
    // A list with no brackets is no math: an error, as it is of `y,1`.
    let doc = load(r#"<math name="k">x</math><math>$k,1</math>"#).unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0098"));
}

#[test]
fn an_entry_takes_the_maths_simplify_and_expand() {
    for (math, shows) in [
        ("<math name='m' simplify>($k,1)</math>", "(2 x, 1)"),
        ("<math name='m' simplify>($k+$k,1)</math>", "(4 x, 1)"),
        ("<math name='m'>($k,1)</math>", "(x + x, 1)"),
        (
            "<math name='m' expand>(($j+1)^2,1)</math>",
            "(x² + 2 x + 1, 1)",
        ),
        ("<math name='m' simplify>($n+$n,1)</math>", "(6, 1)"),
    ] {
        assert_eq!(
            of(&format!(
                r#"<math name="k">x+x</math><math name="j">x</math><math name="n">3</math>{math}"#
            )),
            shows,
            "{math}"
        );
    }
}

#[test]
fn it_is_read_by_name_and_by_place_and_follows_what_it_names() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="x"/><math name="m">($k,1)</math>
           <p name="p">$m|$m.x|$m.y|$m[1]</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "(x, 1)|x|1|x");
    enter_math(&mut doc, "k", "2y");
    assert_eq!(shown(&doc, "p"), "(2 y, 1)|2 y|1|2 y");
    enter_math(&mut doc, "k", "5");
    assert_eq!(shown(&doc, "p"), "(5, 1)|5|1|5");
}

#[test]
fn an_entry_in_a_bound_input_writes_it() {
    for simplify in ["", " simplify"] {
        let mut doc = load(&format!(
            r#"<math name="k">x</math><math name="m"{simplify}>($k,1)</math>
               <mathInput name="mi" bindValueTo="$m"/><p name="p">$m|$k|$mi</p>"#
        ))
        .unwrap();
        enter_math(&mut doc, "mi", "(2y, 1)");
        assert_eq!(shown(&doc, "p"), "(2 y, 1)|2 y|(2 y, 1)", "{simplify}");
    }
}

/// A wrong entry was a wrong grade: `(x, 1)` typed, compared with `($k,1)`.
#[test]
fn an_answer_is_graded_against_it() {
    for named in [
        r#"<math name="k">x</math>"#,
        r#"<mathInput name="k" prefill="x"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"{named}<math name="t">($k,1)</math>
               <answer name="a"><label>l</label><mathInput name="mi"/>
                 <award><when>$mi = ($k,1)</when></award></answer>
               <answer name="b"><label>l</label><mathInput name="mj"/>
                 <award><when>$mj = $t</when></award></answer>
               <answer name="c"><label>l</label><mathInput name="mk"/>
                 <award>$t</award></answer>
               <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>"#
        ))
        .unwrap();
        for (typed, credit) in [
            ("(x,1)", "1 1 1"),
            ("(y,1)", "0 0 0"),
            ("(1,x)", "0 0 0"),
            ("(5,1)", "0 0 0"),
        ] {
            for (input, answer) in [("mi", "a"), ("mj", "b"), ("mk", "c")] {
                enter_math(&mut doc, input, typed);
                let c = doc.resolve_path(answer).unwrap();
                doc.act(c, "submitAnswer", &[]);
            }
            assert_eq!(shown(&doc, "p"), credit, "{named} {typed}");
        }
    }
}

#[test]
fn an_input_bound_to_a_simplified_formula_of_a_symbolic_math_holds_its_value() {
    // The formula, what the input shows, and what `$k` is after `q r` is
    // entered (#3821).
    for (body, shows, after) in [
        (
            r#"<math name="k">3x</math><math name="m" simplify>1+$k</math>"#,
            "3 x + 1",
            "q r - 1",
        ),
        (
            r#"<math name="m" simplify>1+<math name="k">3x</math></math>"#,
            "3 x + 1",
            "q r - 1",
        ),
        (
            r#"<math name="k">z</math><math name="m" simplify>$k</math>"#,
            "z",
            "q r",
        ),
        (
            r#"<text name="k">z</text><math name="m" simplify>$k+1</math>"#,
            "z + 1",
            "q r - 1",
        ),
    ] {
        let mut doc = load(&format!(
            r#"{body}<mathInput name="mi" bindValueTo="$m"/><p name="p">$mi</p><p name="q">$k</p>"#
        ))
        .unwrap();
        assert_eq!(shown(&doc, "p"), shows, "{body}");
        enter_math(&mut doc, "mi", "q r");
        assert_eq!(shown(&doc, "p"), "q r", "{body}");
        assert_eq!(shown(&doc, "q"), after, "{body}");
    }
    // Of a number, its number still, which an entry is solved for.
    let mut doc = load(
        r#"<math name="k">3</math><math name="m" simplify>2$k+1</math>
           <mathInput name="mi" bindValueTo="$m"/><p name="p">$mi|$k</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "7|3");
    enter_math(&mut doc, "mi", "11");
    assert_eq!(shown(&doc, "p"), "11|5");
}

/// A formula written in an input takes an entry as a bound one does: 13's
/// written form (`tests/written_form.rs`), typed into.
#[test]
fn a_formula_written_in_an_input_takes_an_entry() {
    let mut doc = load(
        r#"<math name="a">3</math><mathInput name="mi">$a+1</mathInput><p name="p">$mi|$a</p>"#,
    )
    .unwrap();
    enter_math(&mut doc, "mi", "10");
    // As written, at the `9` written to `$a`.
    assert_eq!(shown(&doc, "p"), "9 + 1|9");
}

/// Arithmetic on tuples typed into an input bound to a point or a vector,
/// or to an entry of a list of them, is written as the tuple it gives;
/// tuples of different counts have no sum, and change nothing
/// (INTERACTION-1.6, #4857).
#[test]
fn arithmetic_on_tuples_typed_is_written_as_the_tuple_it_gives() {
    let point =
        r#"<p name="p"><point name="P">(1,2)</point></p><mathInput name="i">$P</mathInput>"#;
    let vector =
        r#"<p name="p"><vector name="V">(1,2)</vector></p><mathInput name="i">$V</mathInput>"#;
    let tags = r#"<p name="p"><list name="l"><vector>(1,2)</vector><vector>(3,4)</vector></list></p><mathInput list name="i">$l</mathInput>"#;
    let points = r#"<p name="p"><list name="l"><point>(1,2)</point><point>(3,4)</point></list></p><mathInput list name="i">$l</mathInput>"#;
    for (doc, typed, shows) in [
        (point, "2(3,4)", "(6, 8)"),
        (point, "x(1,2)", "(x, 2 x)"),
        (point, "-(1,2)", "(-1, -2)"),
        (point, "(1,2)+(1,2,3)", "(1, 2)"),
        (vector, "(1,1)+(2,2)", "(3, 3)"),
        (vector, "(3,4)-(1,0)", "(2, 4)"),
        (tags, "(1,1)+(2,2),(3,4)", "(3, 3), (3, 4)"),
        (tags, "2(1,1),(3,4)", "(2, 2), (3, 4)"),
        (points, "(1,1)+(2,2),(3,4)", "(3, 3), (3, 4)"),
    ] {
        let mut d = load(doc).unwrap();
        type_into(&mut d, "i", typed);
        assert_eq!(text(&d, "p"), shows, "{typed} in {doc}");
    }
}

/// So is a new value written to an entry of a list of vectors of its own,
/// and one typed into an input bound to an entry of a list of points a
/// new value may give a third coordinate (#4857).
#[test]
fn arithmetic_on_tuples_written_to_an_entry_is_the_tuple_it_gives() {
    let mut d = load(
        r#"<p name="p"><list name="vl" type="vector">(1,2) (3,4,5)</list></p>
        <updateValue name="u" target="$vl[1]" newValue="(1,1)+(2,2)"/>"#,
    )
    .unwrap();
    let u = d.resolve_path("u").unwrap();
    let out = d.act(u, "updateValue", &[]);
    assert_eq!(text(&d, "p"), "(3, 3), (3, 4, 5)");
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    let mut d = load(
        r#"<graph><list name="pl" type="point">(1,2) (3,4)</list></graph><p name="q">$pl</p>
        <updateValue name="u" target="$pl" newValue="(1,1) (1,2,3)"/><mathInput name="i">$pl[2]</mathInput>"#,
    )
    .unwrap();
    type_into(&mut d, "i", "2(1,1)");
    assert_eq!(text(&d, "q"), "(1, 2), (2, 2)");
}
