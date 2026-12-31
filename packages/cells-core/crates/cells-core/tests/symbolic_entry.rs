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

/// An extend that writes how its source's content is read (`simplify`,
/// `expand`) reads what its source holds its own way, so what is written to
/// either is both's (REFERENCES-2.3).
#[test]
fn an_extend_that_simplifies_shares_what_is_written() {
    for (source, starts) in [
        (r#"<math name="a">x</math>"#, "x|x"),
        (r#"<math name="a">2+3</math>"#, "2 + 3|5"),
        (
            r#"<math name="a0">x</math><math name="a" extend="$a0"/>"#,
            "x|x",
        ),
        (
            r#"<repeat name="r" for="1 2"><math name="q">x</math></repeat><math name="a" extend="$r[2].q"/>"#,
            "x|x",
        ),
    ] {
        for to in ["$a", "$e"] {
            let mut doc = load(&format!(
                r#"{source}<math name="e" extend="$a" simplify/><mathInput name="m">{to}</mathInput>"#
            ))
            .unwrap();
            let shown =
                |doc: &cells_core::Document| format!("{}|{}", text(doc, "a"), text(doc, "e"));
            assert_eq!(shown(&doc), starts, "{source}");
            type_into(&mut doc, "m", "y+y");
            assert_eq!(shown(&doc), "y + y|2 y", "{source} {to}");
            type_into(&mut doc, "m", "7");
            assert_eq!(shown(&doc), "7|7", "{source} {to}");
        }
    }
    // A source that simplifies itself holds what it was given.
    let mut doc = load(
        r#"<math name="a" simplify>x+x</math><math name="b" extend="$a"/><math name="e" extend="$b" simplify="none"/><mathInput name="m">$e</mathInput>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "e"), "x + x");
    type_into(&mut doc, "m", "y+y");
    assert_eq!(
        (text(&doc, "a"), text(&doc, "b"), text(&doc, "e")),
        ("2 y".into(), "2 y".into(), "y + y".into())
    );
    // A tuple's entries, each its own.
    let mut doc = load(
        r#"<math name="a">(x,2)</math><math name="e" extend="$a" simplify/><mathInput name="m">$e</mathInput>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "(y+y,3)");
    assert_eq!(
        (text(&doc, "a"), text(&doc, "e")),
        ("(y + y, 3)".into(), "(2 y, 3)".into())
    );
}

/// `simplify` on an extend of a math picked is the extend's own.
#[test]
fn an_extend_of_a_picked_math_simplifies() {
    let mut doc = load(
        r#"<select name="s"><option><math name="q">x+x</math></option></select><math name="a">$s.q</math><math name="e" extend="$s.q" simplify/><mathInput name="m">$s.q</mathInput>"#,
    )
    .unwrap();
    assert_eq!(
        (text(&doc, "a"), text(&doc, "e")),
        ("x + x".into(), "2 x".into())
    );
    type_into(&mut doc, "m", "y+y");
    assert_eq!(
        (text(&doc, "a"), text(&doc, "e")),
        ("y + y".into(), "2 y".into())
    );
}

/// A math written as a number, reached by no path of names (one picked, one
/// of a repeat, an entry of a list) or a coordinate of one, takes math that is no
/// number as one named does; a number takes none.
#[test]
fn a_number_math_reached_by_a_choice_takes_a_symbol() {
    for (source, to, takes) in [
        (
            r#"<select name="s"><option><math name="q">3</math></option></select>"#,
            "$s.q",
            true,
        ),
        (
            r#"<conditionalContent name="s"><math name="q">3</math></conditionalContent>"#,
            "$s.q",
            true,
        ),
        (
            r#"<repeat name="r" for="1 2"><math name="q">3</math></repeat>"#,
            "$r[1].q",
            true,
        ),
        (r#"<list name="l">3 2</list>"#, "$l[1]", true),
        (r#"<math name="t">(3,2)</math>"#, "$t.x", true),
        (
            r#"<select name="s"><option><number name="q">3</number></option></select>"#,
            "$s.q",
            false,
        ),
        (r#"<list name="l" type="number">3 2</list>"#, "$l[1]", false),
        // Nor does an entry of a list of numbers that a math shows.
        (
            r#"<list name="l" type="number">3 2</list><repeat name="r" for="$l" valueName="v"><math name="q">$v</math></repeat>"#,
            "$r[1].q",
            false,
        ),
        (
            r#"<list name="l" type="number">3 2</list><math name="q">$l[1]</math>"#,
            "$q",
            false,
        ),
        (
            r#"<repeat name="r" for="3 2" valueName="v"><math name="q">$v</math></repeat>"#,
            "$r[1].q",
            true,
        ),
        (
            r#"<select name="s"><option><math name="z">3</math></option></select><math name="q" simplify>$s.z</math>"#,
            "$q",
            true,
        ),
        // A radius is math, as the current core's is (PROPERTIES-1.3).
        (
            r#"<graph><circle name="c" radius="3"/></graph><math name="q">$c.radius</math>"#,
            "$q",
            true,
        ),
        // `$n+1` runs back no math that is no number.
        (
            r#"<number name="n">2</number><select name="s"><option><math name="q" simplify>$n+1</math></option></select>"#,
            "$s.q",
            false,
        ),
    ] {
        let mut doc = load(&format!(
            r#"{source}<math name="a">{to}</math><mathInput name="m">{to}</mathInput>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "a"), "3", "{source}");
        type_into(&mut doc, "m", "y");
        assert_eq!(text(&doc, "a"), if takes { "y" } else { "3" }, "{source}");
    }
}

/// A tuple's own numbers take math that is no number, all of an entry or
/// none of it; a number it shows takes none (INTERACTION-1.1).
#[test]
fn a_tuple_of_numbers_takes_a_symbol() {
    let mut doc = load(r#"<math name="a">(1,2)</math><mathInput name="m">$a</mathInput>"#).unwrap();
    for (typed, shown) in [
        ("(y,3)", "(y, 3)"),
        ("(4,z)", "(4, z)"),
        ("(4,5)", "(4, 5)"),
        // A math takes any value typed for it (#3480).
        ("(4,5,6)", "(4, 5, 6)"),
        ("z", "z"),
        ("(4,5)", "(4, 5)"),
        ("7", "7"),
        ("", "＿"),
    ] {
        type_into(&mut doc, "m", typed);
        assert_eq!(text(&doc, "a"), shown, "{typed}");
    }
    let mut doc = load(
        r#"<number name="n">1</number><math name="a">($n,2)</math><mathInput name="m">$a</mathInput>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "(y,3)");
    assert_eq!(
        (text(&doc, "n"), text(&doc, "a")),
        ("1".into(), "(1, 2)".into())
    );
}

#[test]
fn a_math_of_one_other_gives_it_what_was_entered() {
    // Its `simplify` or `expand` is how it is shown, not what was entered.
    for form in ["simplify", "expand", r#"simplify="numbers""#, ""] {
        let mut doc = load(&format!(
            r#"<math name="m">x</math><math name="s" {form}>$m</math><mathInput name="i">$s</mathInput><p name="p">$m</p>"#
        ))
        .unwrap();
        for (typed, shown) in [
            ("y+y", "y + y"),
            ("(z+1)(z+2)", "(z + 1) (z + 2)"),
            ("2/4", "2/4"),
        ] {
            type_into(&mut doc, "i", typed);
            assert_eq!(text(&doc, "p"), shown, "{form}");
        }
    }
}

#[test]
fn what_a_reader_empties_is_the_blank() {
    let shapes = r#"<graph><circle name="c" radius="2" center="(1,1)"/><polygon name="g" vertices="(1,2) (3,4) (5,0)"/><angle name="a" radians="1"/><point name="q">(1,2)</point></graph>"#;
    for of in ["$c.radius", "$g.vertices[1].x", "$a.radians", "$q.x"] {
        let mut doc = load(&format!(
            r#"{shapes}<mathInput name="i">{of}</mathInput><p name="p">{of}</p>"#
        ))
        .unwrap();
        // As the host asks it: a number's cell where the input is bound to
        // one, else the expression.
        let prop = if of == "$q.x" { "expr" } else { "value" };
        let empty = req(&doc, "i", prop, f64::NAN);
        let out = doc.request(&[empty]);
        assert!(out.dropped.is_empty(), "{of}: dropped");
        assert_eq!(text(&doc, "p"), "＿", "{of}");
        if prop == "expr" {
            type_into(&mut doc, "i", "3");
        } else {
            let three = req(&doc, "i", prop, 3.0);
            doc.request(&[three]);
        }
        assert_eq!(text(&doc, "p"), "3", "{of}");
    }
}

#[test]
fn a_number_refuses_what_a_reader_empties() {
    for (tag, input) in [
        ("number", "mathInput"),
        ("integer", "mathInput"),
        ("number", "slider"),
    ] {
        let mut doc = load(&format!(
            r#"<{tag} name="n">3</{tag}><{input} name="i" bindValueTo="$n"/><p name="p">$n</p>"#
        ))
        .unwrap();
        let empty = req(&doc, "i", "value", f64::NAN);
        assert_eq!(doc.request(&[empty]).dropped.len(), 1, "{tag} {input}");
        assert_eq!(text(&doc, "p"), "3", "{tag} {input}");
        assert_eq!(doc.value("i", "value"), Some(3.0), "{tag} {input}");
    }
}

#[test]
fn a_numeric_function_at_a_blank_is_the_blank() {
    let mut doc = load(
        r#"<mathInput name="i"/><function name="f" variables="u" symbolic="false">1+u</function><p name="p"><math>$$f($i)</math>|<number>$$f($i)</number></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿|＿");
    type_into(&mut doc, "i", "2");
    assert_eq!(text(&doc, "p"), "3|3");
}

#[test]
fn a_math_of_a_number_with_no_value_shows_nan() {
    let doc = load(
        r#"<number name="n">abc</number><mathInput name="i"/><p name="p"><math>$n</math>|<math>($n,2)</math>|<math>($i,2)</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "NaN|(NaN, 2)|(＿, 2)");
}

/// An ODE system's solution, called by its path or by a name for it
/// (CORE-REQUESTS row 247).
#[test]
fn an_ode_solution_at_a_blank_is_the_blank() {
    let mut doc = load(
        r#"<odeSystem name="ode" variables="x" initialConditions="1"><rightHandSide>0</rightHandSide></odeSystem><function name="f" extend="$ode.numericalSolutions[1]"/><mathInput name="i"/><p name="p"><m>x($i) = $$ode.numericalSolutions[1]($i)</m>|<math>$$ode.numericalSolutions[1]($i)</math>|<number>$$ode.numericalSolutions[1]($i)</number>|<m>$$f($i)</m></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x(＿) = ＿|＿|＿|＿");
    type_into(&mut doc, "i", "2");
    assert_eq!(text(&doc, "p"), "x(2) = 1|1|1|1");
}

/// A setting that says how a math's content is read holds for what is
/// written to it, in a number or a tuple's entry too, and an extend that
/// writes one shares its source's content (REFERENCES-2.3).
#[test]
fn a_setting_holds_for_what_is_written_and_an_extend_shares_the_content() {
    for (content, typed, plain, simple) in [
        ("3", "y+y", "y + y", "2 y"),
        ("1+1", "y+y", "y + y", "2 y"),
        ("(1,2)", "(z+z,5)", "(z + z, 5)", "(2 z, 5)"),
        ("(1+1,3)", "(z+z,5)", "(z + z, 5)", "(2 z, 5)"),
        ("(x+x,3)", "(z+z,5)", "(z + z, 5)", "(2 z, 5)"),
    ] {
        let mut doc = load(&format!(
            r#"<math name="s" simplify>{content}</math><mathInput name="i">$s</mathInput><p name="p">$s</p>"#
        ))
        .unwrap();
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "p"), simple, "{content}, its own setting");
        for (attr, read) in [("simplify", simple), ("createVectors", plain)] {
            for through in ["s", "m"] {
                let mut doc = load(&format!(
                    r#"<math name="m">{content}</math><math name="s" extend="$m" {attr}/><mathInput name="i">${through}</mathInput><p name="p">$m|$s</p>"#
                ))
                .unwrap();
                type_into(&mut doc, "i", typed);
                assert_eq!(
                    text(&doc, "p"),
                    format!("{plain}|{read}"),
                    "{content}, {attr}, through {through}"
                );
            }
        }
    }
}

/// A math written as a number shows what is entered as it was entered
/// (math.content), and is its number to what computes with it, to a point,
/// and to a math that simplifies it.
#[test]
fn a_number_written_in_a_math_keeps_what_is_entered_as_entered() {
    for (typed, shown, number) in [
        ("1+1", "1 + 1", "2"),
        ("2/4", "2/4", "0.5"),
        ("3^2", "3²", "9"),
        ("4+(-1)", "4 - 1", "3"),
    ] {
        for (math, read) in [("3", "$m"), ("1+2", "$m"), ("(3,7)", "$m.x")] {
            let mut doc = load(&format!(
                r#"<math name="m">{math}</math><mathInput name="i">{read}</mathInput><p name="p">{read}</p><p name="n"><number>{read}+1</number></p>"#
            ))
            .unwrap();
            type_into(&mut doc, "i", typed);
            assert_eq!(text(&doc, "p"), shown, "{typed} into {math}");
            let input = doc.resolve_path("i").unwrap();
            let held = doc.prop_cells(input, "expr").unwrap()[0];
            let entered = shown.replace('²', "^2");
            assert_eq!(
                doc.math_text(held),
                entered,
                "{typed} into {math}, the input"
            );
            let n = number.parse::<f64>().unwrap() + 1.0;
            assert_eq!(text(&doc, "n"), n.to_string(), "{typed} into {math}");
        }
        let mut doc = load(
            r#"<math name="m">(3,7)</math><math name="s" simplify>3</math><mathInput name="i">$m</mathInput><mathInput name="j">$s</mathInput><p name="p">$m</p><p name="q">$s</p>"#,
        )
        .unwrap();
        type_into(&mut doc, "i", &format!("({typed},7)"));
        assert_eq!(text(&doc, "p"), format!("({shown}, 7)"));
        type_into(&mut doc, "j", typed);
        let simple = if typed == "2/4" { "1/2" } else { number };
        assert_eq!(text(&doc, "q"), simple, "{typed}, simplified");
    }
}

/// What was entered comes back from a save as it was entered.
#[test]
fn what_is_entered_in_a_number_is_restored_as_entered() {
    for math in ["3", "1+2", "(3,7)"] {
        let read = if math.starts_with('(') { "$m.x" } else { "$m" };
        let source = format!(
            r#"<math name="m">{math}</math><mathInput name="i">{read}</mathInput><p name="p">{read} <number>{read}</number></p>"#
        );
        let mut doc = load(&source).unwrap();
        type_into(&mut doc, "i", "1+1");
        assert_eq!(text(&doc, "p"), "1 + 1 2", "{math}");
        let saved = doc.save_state();
        let mut fresh = load(&source).unwrap();
        fresh.restore_state(&saved).unwrap();
        assert_eq!(text(&fresh, "p"), "1 + 1 2", "{math}, restored");
    }
}

/// `$m.number` is a number, whatever was entered in the math.
#[test]
fn the_number_of_a_math_is_no_entry_as_entered() {
    let mut doc = load(
        r#"<math name="m">3</math><mathInput name="i">$m</mathInput><p name="p">$m $m.number</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "i", "1+1");
    assert_eq!(text(&doc, "p"), "1 + 1 2");
}

/// An answer that compares the form of what was entered sees it, in a math
/// written as a number too, before and after a reload.
#[test]
fn an_answer_compares_the_form_entered_in_a_math() {
    for math in ["3", "1+2", "(3,7)"] {
        let read = if math.starts_with('(') { "$m.x" } else { "$m" };
        let source = format!(
            r#"<math name="m">{math}</math><mathInput name="i">{read}</mathInput>
            <answer name="form" symbolicEquality><award><when>{read} = <math>2</math></when></award></answer>
            <answer name="full" symbolicEquality simplifyOnCompare><award><when>{read} = <math>2</math></when></award></answer>
            <answer name="value"><award><when>{read} = <math>2</math></when></award></answer>"#
        );
        let credits = |doc: &mut cells_core::Document| {
            ["form", "full", "value"].map(|name| {
                let answer = doc.resolve_path(name).unwrap();
                doc.submit(answer);
                doc.value(name, "creditAchieved").unwrap()
            })
        };
        let mut doc = load(&source).unwrap();
        for (typed, form) in [("1+1", 0.0), ("2", 1.0)] {
            type_into(&mut doc, "i", typed);
            let saved = doc.save_state();
            assert_eq!(credits(&mut doc), [form, 1.0, 1.0], "{typed} into {math}");
            let mut fresh = load(&source).unwrap();
            fresh.restore_state(&saved).unwrap();
            assert_eq!(
                credits(&mut fresh),
                [form, 1.0, 1.0],
                "{typed} into {math}, restored"
            );
        }
    }
}

/// A save made when only the simplified number was kept (ADR 0141 before its
/// amendment) loads to what it held.
#[test]
fn a_save_of_the_simplified_number_alone_still_loads() {
    let source = r#"<math name="m">3</math><mathInput name="i">$m</mathInput><p name="p">$m <number>$m</number></p>"#;
    // `2/4`, entered then.
    let saved = serde_json::json!({
        "v": 3,
        "core": cells_core::RELEASE,
        "doc": "31393522b5141396",
        "state": [[[], "m", "value", "x", { "m": { "tree": ["/", 1, 2] }, "n": 0.5 }]],
    })
    .to_string();
    let mut doc = load(source).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(text(&doc, "p"), "1/2 0.5");
    type_into(&mut doc, "i", "2/4");
    assert_eq!(text(&doc, "p"), "2/4 0.5");
}

/// A math written as a tuple that names nothing takes any value typed for
/// it (#3480), which its entries and a point made of it follow, and a
/// reload keeps.
#[test]
fn a_tuple_takes_a_value_of_another_shape() {
    let source = r#"<math name="m">(x,2,z)</math><mathInput name="i">$m</mathInput>
        <graph><point name="P">$m</point></graph><p name="p">$m|$m.x|$m.y|$m.z|<math>$m.y+1</math></p>"#;
    let mut doc = load(source).unwrap();
    for (typed, shown) in [
        ("(1+1,q)", "(1 + 1, q)|1 + 1|q|\u{ff3f}|q + 1"),
        ("(5,6,7,8)", "(5, 6, 7, 8)|5|6|7|6 + 1"),
        ("(a,b+b,3)", "(a, b + b, 3)|a|b + b|3|b + b + 1"),
        ("", "\u{ff3f}|\u{ff3f}|\u{ff3f}|\u{ff3f}|\u{ff3f} + 1"),
        ("(3,4,5)", "(3, 4, 5)|3|4|5|4 + 1"),
    ] {
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "p"), shown, "{typed}");
        let mut again = load(source).unwrap();
        again.restore_state(&doc.save_state()).unwrap();
        assert_eq!(text(&again, "p"), shown, "{typed}, restored");
    }
    // One value: the math is it.
    type_into(&mut doc, "i", "y+y");
    assert!(text(&doc, "p").starts_with("y + y|"));
}

/// What is entered in an entry of a simplified tuple is simplified in the
/// tuple, and in the input that reads the entry.
#[test]
fn an_entry_of_a_simplified_tuple_is_simplified() {
    let mut doc = load(
        r#"<math name="m" simplify>(1,2)</math><mathInput name="i">$m.x</mathInput><p name="p">$m|$m.x</p>"#,
    )
    .unwrap();
    for (typed, shown) in [
        ("y+y", "(2 y, 2)|2 y"),
        ("1+1", "(2, 2)|2"),
        ("7", "(7, 2)|7"),
    ] {
        type_into(&mut doc, "i", typed);
        assert_eq!(text(&doc, "p"), shown, "{typed}");
    }
}

/// The same number entered another way is shown the new way: `0.5` over
/// `1/2`, in a point's coordinate, a math and a tuple's entry; and a double
/// negative stays one in a tuple's entry, as in a math.
#[test]
fn a_number_entered_another_way_is_shown_that_way() {
    let entered = |source: &str, entries: &[(&str, &str)]| {
        let mut doc = load(source).unwrap();
        let i = doc.resolve_path("i").unwrap();
        for &(latex, shown) in entries {
            // As a viewer types it: the edit, then Enter.
            let h = doc.parse_math_latex_for(i, latex).unwrap();
            doc.act(i, "updateImmediateValue", &[h]);
            doc.act(i, "updateValue", &[]);
            assert_eq!(text(&doc, "p"), shown, "{latex} in {source}");
        }
        let mut again = load(source).unwrap();
        again.restore_state(&doc.save_state()).unwrap();
        assert_eq!(text(&again, "p"), text(&doc, "p"), "{source}, restored");
    };
    entered(
        r#"<graph><point name="P">(3,2)</point></graph><mathInput name="i">$P.x</mathInput><p name="p">$P|$P.x|<number>$P.x</number></p>"#,
        &[
            (r"\frac{2}{4}", "(1/2, 2)|1/2|0.5"),
            ("0.5", "(0.5, 2)|0.5|0.5"),
            (r"\frac{1}{2}", "(1/2, 2)|1/2|0.5"),
            ("0.5", "(0.5, 2)|0.5|0.5"),
        ],
    );
    entered(
        r#"<math name="m">3</math><mathInput name="i">$m</mathInput><p name="p">$m</p>"#,
        &[(r"\frac{2}{4}", "2/4"), ("0.5", "0.5"), ("-(-2)", "-(-2)")],
    );
    entered(
        r#"<math name="m">(3,2)</math><mathInput name="i">$m.x</mathInput><p name="p">$m|$m.x</p>"#,
        &[
            (r"\frac{2}{4}", "(2/4, 2)|2/4"),
            ("0.5", "(0.5, 2)|0.5"),
            ("-(-2)", "(-(-2), 2)|-(-2)"),
        ],
    );
}

/// An interval has endpoints, not coordinates: `.x` of one names nothing,
/// an error (LISTS-1.3), whether it is written so or made from a pair; a
/// tuple, a vector and a triple keep theirs.
#[test]
fn an_interval_has_no_coordinates() {
    for (maths, error) in [
        ("<math name='s' createIntervals>(1,2)</math>", true),
        ("<math name='s'>(1,2]</math>", true),
        (
            "<math name='m'>(1,2)</math><math name='s' extend='$m' createIntervals/>",
            true,
        ),
        (
            "<math name='m' createIntervals>(1,2)</math><math name='s' extend='$m'/>",
            true,
        ),
        (
            "<math name='m' createIntervals>(1,2)</math><math name='s' extend='$m' createIntervals='false'/>",
            false,
        ),
        ("<math name='s' createIntervals>(1,2,3)</math>", false),
        (
            "<math name='s' createIntervals createVectors>(1,2)</math>",
            false,
        ),
    ] {
        let doc = load(&format!("{maths}<p name='p'>$s.x</p>")).unwrap();
        let errors = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0106")
            .count();
        assert_eq!(errors, usize::from(error), "{maths}");
        assert_eq!(text(&doc, "p"), if error { "＿" } else { "1" }, "{maths}");
    }
}
