//! An on/off setting of a comparison written as a reference
//! (`symbolicEquality="$b"`) is the boolean it names, not on whatever that
//! is (ATTRIBUTES-1.4), and is graded by what the boolean is when the
//! answer is submitted.

mod common;
use cells_core::testing::test_utils::load;
use common::type_into;

/// Each setting: what else is written for it to matter, what is right, and
/// what is typed.
const SETTINGS: [(&str, &str, &str, &str); 9] = [
    ("symbolicEquality", "", "2x", "x+x"),
    ("expandOnCompare", "symbolicEquality", "x^2+x", "x(x+1)"),
    ("unorderedCompare", "", "(1,2)", "(2,1)"),
    ("matchPartial", "", "(1,2)", "(1,3)"),
    (
        "matchByExactPositions",
        "matchPartial",
        "(1,2,3)",
        "(2,3,1)",
    ),
    (
        "allowedErrorIsAbsolute",
        "allowedErrorInNumbers=\"0.1\"",
        "100",
        "105",
    ),
    (
        "includeErrorInNumberExponents",
        "allowedErrorInNumbers=\"0.1\"",
        "x^2",
        "x^2.1",
    ),
    ("matchBlanks", "", "x+", "x+"),
    ("caseInsensitiveMatch", "", "X", "x"),
];

/// The setting written at each place it can be, `A` its text and `W` what is
/// right.
const PLACES: [(&str, &str); 6] = [
    (
        "answer",
        r#"<answer name="a" A><mathInput name="mi"/><award><math>W</math></award></answer>"#,
    ),
    (
        "award",
        r#"<answer name="a"><mathInput name="mi"/><award A><math>W</math></award></answer>"#,
    ),
    (
        "answer of a when",
        r#"<answer name="a" A><mathInput name="mi"/><award><when>$mi = <math>W</math></when></award></answer>"#,
    ),
    (
        "award of a when",
        r#"<answer name="a"><mathInput name="mi"/><award A><when>$mi = <math>W</math></when></award></answer>"#,
    ),
    (
        "when",
        r#"<answer name="a"><mathInput name="mi"/><award><when A>$mi = <math>W</math></when></award></answer>"#,
    ),
    (
        "boolean",
        r#"<mathInput name="mi"/><boolean name="c" A>$mi = <math>W</math></boolean>"#,
    ),
];

const INPUT: &str = r#"<booleanInput name="b"><label>b</label></booleanInput>"#;

/// What is shown once `typed` is typed and submitted, and after each of
/// `turns` of the boolean input `b` and another submission.
fn shown(
    place: (&str, &str),
    setting: (&str, &str, &str, &str),
    value: &str,
    turns: &[f64],
) -> Vec<String> {
    let (name, beside, right, typed) = setting;
    let written = place
        .1
        .replace('A', &format!("{beside} {name}=\"{value}\""))
        .replace('W', right);
    let read = if place.0 == "boolean" {
        "$c"
    } else {
        "$a.creditAchieved"
    };
    let source = format!(
        r#"{INPUT}<boolean name="no">false</boolean><boolean name="yes">true</boolean><boolean name="blank"/>{written}<p name="p">{read}</p>"#
    );
    let mut doc = load(&source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
    let p = doc.resolve_path("p").unwrap();
    type_into(&mut doc, "mi", typed);
    let submit = |doc: &mut cells_core::Document| {
        if place.0 != "boolean" {
            let a = doc.resolve_path("a").unwrap();
            doc.submit(a);
        }
        doc.rendered_text(p)
    };
    let mut all = vec![submit(&mut doc)];
    for &turn in turns {
        let cell = doc.cell("b", "value").unwrap();
        doc.request(&[cells_core::Request { cell, value: turn }]);
        all.push(submit(&mut doc));
    }
    all
}

#[test]
fn a_setting_read_from_a_boolean_is_its_value() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for setting in SETTINGS {
            if place.0 == "boolean" && setting.0.starts_with("matchPartial")
                || place.0 == "boolean" && setting.1 == "matchPartial"
            {
                continue;
            }
            let [off, on] = ["false", "true"].map(|v| shown(place, setting, v, &[]).remove(0));
            let at = format!("{} of a {}", setting.0, place.0);
            if off == on {
                wrong.push(format!("{at}: nothing to tell, {off}"));
            }
            for (value, expected) in [
                ("$no", &off),
                ("$yes", &on),
                ("$blank", &off),
                ("not $no", &on),
                ("not $yes", &off),
            ] {
                let got = shown(place, setting, value, &[]).remove(0);
                if got != *expected {
                    wrong.push(format!("{at} {value}: {got}, not {expected}"));
                }
            }
            let got = shown(place, setting, "$b", &[1.0, 0.0, 1.0]);
            let expected = [&off, &on, &off, &on].map(String::clone);
            if got != expected {
                wrong.push(format!("{at} as it changes: {got:?}, not {expected:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What answer `a` of `source` earns when each of `typed` is entered, with
/// each setting `V` written `value`.
fn earned(source: &str, value: &str, typed: &[(&str, &str)]) -> String {
    let source = format!(
        r#"<boolean name="no">false</boolean><boolean name="yes">true</boolean>{}<p name="p">$a.creditAchieved</p>"#,
        source.replace('V', value)
    );
    let mut doc = load(&source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
    for (input, text) in typed {
        if source.contains(&format!("<textInput name=\"{input}\"")) {
            let text = doc.typed_text(text);
            common::set(&mut doc, input, "value", text);
        } else if *input == "ci" {
            let ci = doc.resolve_path("ci").unwrap();
            doc.act(ci, "updateSelectedIndices", &[1.0]);
        } else {
            type_into(&mut doc, input, text);
        }
    }
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn every_form_of_an_answer_reads_it() {
    // Each with what it earns with the setting off and on.
    type Typed = &'static [(&'static str, &'static str)];
    let forms: &[(&str, Typed, &str, &str)] = &[
        // Nothing entered, which a blank matches with `matchBlanks`.
        (
            r#"<answer name="a"><mathInput name="mi"/><award matchBlanks="V"><math/></award></answer>"#,
            &[],
            "0",
            "1",
        ),
        (
            r#"<answer name="a" matchBlanks="V"><mathInput name="mi"/><award><math/></award></answer>"#,
            &[],
            "0",
            "1",
        ),
        (
            r#"<answer name="a" matchBlanks="V"><mathInput name="mi"/><award matchBlanks="false"><math/></award><award credit="0.5"><math/></award></answer>"#,
            &[],
            "0",
            "0.5",
        ),
        (
            r#"<answer name="a" matchBlanks="V" numAwardsCredited="2"><mathInput name="mi"/><award credit="0.3"><math/></award><award credit="0.5"><math/></award></answer>"#,
            &[],
            "0",
            "0.8",
        ),
        // Texts, and lists of them.
        (
            r#"<answer name="a" type="text" caseInsensitiveMatch="V"><textInput name="ti"/>Cat</answer>"#,
            &[("ti", "cat")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><textInput name="ti"/><award caseInsensitiveMatch="V"><text>Cat</text></award></answer>"#,
            &[("ti", "cat")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><textInput name="ti"/><award><when caseInsensitiveMatch="V">$ti = <text>Cat</text></when></award></answer>"#,
            &[("ti", "cat")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><textInput name="ti"/><award caseInsensitiveMatch="V"><list type="text">Cat Dog</list></award></answer>"#,
            &[("ti", "cat, dog")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><textInput name="ti"/><award unorderedCompare="V"><list type="text">Cat Dog</list></award></answer>"#,
            &[("ti", "Dog, Cat")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><textInput name="ti"/><award matchPartial="V"><list type="text">Cat Dog</list></award></answer>"#,
            &[("ti", "Cat, Pig")],
            "0",
            "0.5",
        ),
        // A list's own `unordered`.
        (
            r#"<answer name="a"><textInput name="ti"/><award><list type="text" unordered="V">Cat Dog</list></award></answer>"#,
            &[("ti", "Dog, Cat")],
            "0",
            "1",
        ),
        (
            r#"<list type="text" name="l" unordered="V">Cat Dog</list><answer name="a"><textInput name="ti"/><award>$l</award></answer>"#,
            &[("ti", "Dog, Cat")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><mathInput list name="mi"/><award><list unordered="V">1 2</list></award></answer>"#,
            &[("mi", "2,1")],
            "0",
            "1",
        ),
        (
            r#"<list name="l" unordered="V">1 2</list><answer name="a"><mathInput list name="mi"/><award>$l</award></answer>"#,
            &[("mi", "2,1")],
            "0",
            "1",
        ),
        (
            r#"<list name="l" unordered="V">1 2</list><answer name="a"><mathInput list name="mi"/>$l</answer>"#,
            &[("mi", "2,1")],
            "0",
            "1",
        ),
        (
            r#"<answer name="a"><textInput name="t1"/><textInput name="t2"/><award><when><list type="text" unordered="V">$t1 $t2</list> = <list type="text">x y</list></when></award></answer>"#,
            &[("t1", "y"), ("t2", "x")],
            "0",
            "1",
        ),
        // A choice input that takes several, and a boolean.
        (
            r#"<answer name="a" matchPartial="V"><choiceInput name="ci" selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>cow</choice></choiceInput></answer>"#,
            &[("ci", "")],
            "0",
            "0.5",
        ),
        (
            r#"<mathInput name="mi"/><answer name="a" type="boolean" symbolicEquality="V"><booleanInput name="bi"/>$mi = 2x</answer>"#,
            &[("mi", "x+x")],
            "0",
            "1",
        ),
        // Copies, extends, and content in a case.
        (
            r#"<answer name="o"><mathInput name="mi"/><award name="w" symbolicEquality="V"><when>$mi = 2x</when></award></answer><answer name="a"><award copy="$w"/></answer>"#,
            &[("mi", "x+x")],
            "1",
            "0",
        ),
        (
            r#"<answer name="o" symbolicEquality="V"><mathInput name="mi"/><award>2x</award></answer><answer name="a" extend="$o"/>"#,
            &[("mi", "x+x")],
            "1",
            "0",
        ),
        (
            r#"<answer name="a" symbolicEquality="V"><mathInput name="mi"/><award><conditionalContent><case condition="$yes">2x</case><else>y</else></conditionalContent></award></answer>"#,
            &[("mi", "x+x")],
            "1",
            "0",
        ),
        // The nearest written is the one that holds.
        (
            r#"<answer name="a" symbolicEquality><mathInput name="mi"/><award symbolicEquality="V">2x</award></answer>"#,
            &[("mi", "x+x")],
            "1",
            "0",
        ),
        (
            r#"<answer name="a" symbolicEquality="$yes"><mathInput name="mi"/><award symbolicEquality="V">2x</award></answer>"#,
            &[("mi", "x+x")],
            "1",
            "0",
        ),
        // Several at once.
        (
            r#"<answer name="a" unorderedCompare="$yes" matchPartial="V"><mathInput name="mi"/><award>(1,2,3)</award></answer>"#,
            &[("mi", "(3,1,5)")],
            "0",
            "0.667",
        ),
    ];
    let mut wrong = Vec::new();
    for (source, typed, off, on) in forms {
        for (value, expected) in [("false", off), ("$no", off), ("true", on), ("$yes", on)] {
            let got = earned(source, value, typed);
            if got != *expected {
                wrong.push(format!("{value}: {got}, not {expected}: {source}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A value that is no boolean, a text `false` among them, is an error at it
/// (VALUES-1.4), and the setting is as if not written there: the answer's
/// holds, or the default.
#[test]
fn a_value_that_is_no_boolean_is_an_error_and_not_written() {
    for value in ["$t", "$n", "$m", "$typed", "$nothing"] {
        for (answers, expected) in [("", "1"), ("symbolicEquality", "0")] {
            let source = format!(
                r#"<text name="t">false</text><number name="n">0</number><math name="m">0</math><textInput name="typed"><label>t</label></textInput><answer name="a" {answers}><mathInput name="mi"/><award symbolicEquality="{value}">2x</award></answer>"#
            );
            let doc = load(&source).unwrap();
            let errors = (doc.diagnostics().iter())
                .filter(|d| format!("{:?}", d.kind) == "Error")
                .count();
            assert_eq!(errors, 1, "{value}");
            assert_eq!(
                earned(&source, "", &[("mi", "x+x")]),
                expected,
                "{value} {answers}"
            );
        }
    }
}
