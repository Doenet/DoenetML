//! What an answer holds is compared, never shown (ANSWERS-1.3, ANSWERS-1.8):
//! a group or a repeat of an `<evaluate>`, a list or a sequence was shown in
//! the page, with no input to type in, and a case's or an option's collection
//! earned nothing, with no diagnostic. So too in a copy of the answer.

use cells_core::{Document, testing::test_utils::load};

const DEFS: &str = r#"<section hide><math name="k">42</math><list name="l">41 42</list><text name="w">wombat</text><function name="f">x+2</function><boolean name="yes">true</boolean></section>"#;

fn earned(doc: &mut Document, answer: &str, typed: &str) -> f64 {
    let a = doc.resolve_path(answer).unwrap();
    let input = doc.answer_inputs(a)[0];
    if let Some(expr) = doc.prop_cells(input, "expr").map(|c| c[0]) {
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell: expr, value }]);
    } else {
        let id = doc.typed_text(typed);
        doc.act(input, "updateImmediateValue", &[id]);
        doc.act(input, "updateValue", &[]);
    }
    doc.submit(a);
    doc.value(answer, "creditAchieved").unwrap()
}

/// Each way an answer `b` is made `a`, or is in what is.
fn made(attr: &str, content: &str) -> [(String, &'static str); 4] {
    let b = format!(r#"<answer name="b"{attr}>{content}</answer>"#);
    [
        (format!("{DEFS}{b}"), "b"),
        (format!(r#"{DEFS}{b}<answer name="a" copy="$b"/>"#), "a"),
        (
            format!(r#"{DEFS}<section name="s">{b}</section><section name="t" copy="$s"/>"#),
            "t.b",
        ),
        (
            format!(r#"{DEFS}<answer name="a"{attr}><award>{content}</award></answer>"#),
            "a",
        ),
    ]
}

fn is_compared(attr: &str, content: &str, typed: &str) {
    for (source, answer) in made(attr, content) {
        let mut doc = load(&source).unwrap();
        let shown = doc.rendered_text(doc.resolve_path(answer).unwrap());
        assert!(!shown.contains(typed), "{source}: {shown}");
        assert_eq!(earned(&mut doc, answer, typed), 1.0, "{source}");
    }
}

#[test]
fn a_group_of_a_value_or_a_list() {
    let evaluate = r#"<evaluate function="$f" input="40"/>"#;
    for (value, typed) in [
        (evaluate, "42"),
        ("<list>41 42</list>", "41, 42"),
        (r#"<sequence from="41" to="42"/>"#, "41, 42"),
    ] {
        for group in ["<group>", "<group hide>", r#"<group name="g">"#] {
            is_compared("", &format!("{group}{value}</group>"), typed);
        }
    }
    is_compared("", &format!(r#"<repeat for="1">{evaluate}</repeat>"#), "42");
}

#[test]
fn a_cases_or_an_options_collection() {
    for collection in [
        "<sort>42 41</sort>",
        r#"<sequence from="41" to="42"/>"#,
        "$l",
    ] {
        for held in [
            format!(r#"<conditionalContent condition="$yes">{collection}</conditionalContent>"#),
            format!(
                r#"<conditionalContent><case condition="$yes">{collection}</case><else>{collection}</else></conditionalContent>"#
            ),
            format!("<select><option>{collection}</option></select>"),
        ] {
            is_compared("", &held, "41, 42");
        }
    }
}

#[test]
fn an_options_maths_and_a_cases_text() {
    is_compared("", "<select><option>42</option></select>", "42");
    is_compared(
        r#" type="text""#,
        r#"<conditionalContent><case condition="$yes">$w</case><else>cat</else></conditionalContent>"#,
        "wombat",
    );
}

/// A component made from another in a case or an iteration of the source was
/// a blank in the copy, which compared with it.
#[test]
fn an_extend_in_a_case_of_a_copied_answer() {
    for value in [r#"<math extend="$k"/>"#, r#"<math copy="$k"/>"#] {
        for held in [
            format!(r#"<conditionalContent condition="$yes">{value}</conditionalContent>"#),
            format!("<select><option>{value}</option></select>"),
            format!(r#"<repeat for="1">{value}</repeat>"#),
        ] {
            is_compared("", &held, "42");
        }
    }
}

/// Lists an iteration holds are a list of lists, an error there; never shown.
#[test]
fn a_repeat_of_lists_is_an_error_and_not_shown() {
    for list in ["<list>41 42</list>", "$l", "<sort>42 41</sort>"] {
        let doc = load(&format!(
            r#"{DEFS}<answer name="a"><repeat for="1">{list}</repeat></answer>"#
        ))
        .unwrap();
        let shown = doc.rendered_text(doc.resolve_path("a").unwrap());
        assert!(!shown.contains("41"), "{list}: {shown}");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(codes.contains(&"cells-list-of-lists"), "{list}: {codes:?}");
    }
}

/// A group or a repeat beside an input the author wrote was shown, and the
/// answer compared with nothing.
#[test]
fn content_beside_a_written_input() {
    for held in [
        "<group>42</group>",
        "<group hide><math>42</math></group>",
        r#"<repeat for="1"><math>42</math></repeat>"#,
        "<select><option>42</option></select>",
    ] {
        for input in ["<mathInput/>", "<p>Enter: <mathInput/></p>"] {
            let source = format!(r#"{DEFS}<answer name="a">{input}{held}</answer>"#);
            let mut doc = load(&source).unwrap();
            let shown = doc.rendered_text(doc.resolve_path("a").unwrap());
            assert!(!shown.contains("42"), "{source}: {shown}");
            assert_eq!(earned(&mut doc, "a", "42"), 1.0, "{source}");
        }
    }
}

/// Conditionals side by side, one shown: the answer is what that one holds.
#[test]
fn several_conditionals_are_one_value() {
    let two = |a: &str, b: &str| {
        format!(
            r#"<conditionalContent condition="!$yes">{a}</conditionalContent><conditionalContent condition="$yes">{b}</conditionalContent>"#
        )
    };
    is_compared("", &two("<math>7</math>", "<math>42</math>"), "42");
    is_compared("", &two("7", "42"), "42");
    let texts = two("<text>dog</text>", "<text>wombat</text>");
    is_compared(r#" type="text""#, &texts, "wombat");
    let hidden = r#"<group hide><conditionalContent condition="$yes"><math>42</math></conditionalContent></group>"#;
    is_compared("", hidden, "42");
}
