//! What an index from a value names whole (`$r[$i]`, `$c[$i]`,
//! REFERENCES-1.3), shown: whichever item it is now, as that item shows,
//! a list as long as it is; one blank while it names none.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{text, type_into};

/// What `$x[$i]` shows for each of `values` typed in `$i`, `items` being
/// what names `x`.
fn shows(items: &str, body: &str, values: &[&str]) -> Vec<String> {
    let src =
        format!(r#"<setup><mathInput name="i" prefill="1"/>{items}</setup><p name="p">{body}</p>"#);
    let mut doc = load(&src).unwrap();
    assert_no_errors(&doc, &src);
    values
        .iter()
        .map(|v| {
            common::type_into(&mut doc, "i", v);
            doc.rendered_text(doc.resolve_path("p").expect("p"))
        })
        .collect()
}

fn assert_no_errors(doc: &Document, src: &str) {
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
}

fn repeat(of: &str) -> String {
    format!(r#"<repeat name="x" for="1 2 3" valueName="v">{of}</repeat>"#)
}

#[test]
fn an_iteration_of_one_value_shows_as_it() {
    for (of, second, third) in [
        ("<number>$v</number>", "2", "3"),
        (
            r#"<number displayDigits="$v">3.14159</number>"#,
            "3.1",
            "3.14",
        ),
        ("<math>x+$v</math>", "x + 2", "x + 3"),
        ("<text>q$v</text>", "q2", "q3"),
        ("<boolean>$v=2</boolean>", "true", "false"),
        ("<point>($v,3)</point>", "(2, 3)", "(3, 3)"),
        ("<vector>($v,3)</vector>", "(2, 3)", "(3, 3)"),
    ] {
        assert_eq!(
            shows(&repeat(of), "$x[$i]", &["2", "3", "4", "", "2"]),
            [second, third, "＿", "＿", second],
            "{of}"
        );
    }
}

#[test]
fn an_iteration_of_a_list_shows_all_of_it() {
    assert_eq!(
        shows(
            &repeat(r#"<list type="number">$v 7</list>"#),
            "$x[$i]",
            &["2", "3", "5"]
        ),
        ["2, 7", "3, 7", "＿"],
    );
    let longer = r#"<list type="number"><repeatForSequence length="$v" valueName="w"><number>$w</number></repeatForSequence></list>"#;
    assert_eq!(
        shows(&repeat(longer), "$x[$i]", &["3", "1", "2"]),
        ["1, 2, 3", "1", "1, 2"]
    );
}

#[test]
fn a_list_of_a_repeat_shows_as_long_as_it_is() {
    for (ty, one, two, first, second) in [
        ("number", "1 2", "3 4 5", "1, 2", "3, 4, 5"),
        ("math", "x 2 y", "z", "x, 2, y", "z"),
        ("text", "a b", "c", "a, b", "c"),
        ("boolean", "true", "false true", "true", "false, true"),
        ("point", "(1,2) (3,4)", "(5,6)", "(1, 2), (3, 4)", "(5, 6)"),
    ] {
        let [n, m] = [one, two].map(|l| l.split(' ').count());
        let items = format!(
            r#"<setup><list type="{ty}" name="e">{one} {two}</list></setup><repeat name="x" for="0 1" valueName="k"><list type="{ty}"><repeatForSequence from="{n}*$k+1" length="{n}+({m}-{n})*$k" valueName="v"><{ty} extend="$e[$v]"/></repeatForSequence></list></repeat>"#
        );
        assert_eq!(
            shows(&items, "$x[$i]", &["1", "2", "3", "1"]),
            [first, second, "＿", first],
            "{ty}"
        );
    }
}

#[test]
fn one_of_more_than_one_choose_reads_is_shown() {
    let items = r#"<repeatForSequence name="x" length="70" valueName="v"><math>x+$v</math></repeatForSequence>"#;
    assert_eq!(
        shows(items, "$x[$i]", &["2", "69", "71"]),
        ["x + 2", "x + 69", "＿"]
    );
}

/// An iteration that shows by more than its values (a paragraph) is copied
/// whole where `$x[$i]` is written, the one the index names, and nothing
/// while it names none (#3794).
#[test]
fn an_iteration_that_shows_more_than_values_is_copied_whole() {
    for (of, first, third) in [
        ("<p>P$v</p>", "P1", "P3"),
        ("<p><math>$v</math></p>", "1", "3"),
    ] {
        let src = format!(
            r#"<setup><mathInput name="i" prefill="1"/>{}</setup><p name="p">$x[$i]</p>"#,
            repeat(of)
        );
        let mut doc = load(&src).unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.kind == cells_core::DiagnosticKind::Error),
            "{src}"
        );
        assert_eq!(text(&doc, "p"), first, "{src}");
        type_into(&mut doc, "i", "3");
        assert_eq!(text(&doc, "p"), third, "{src}");
        type_into(&mut doc, "i", "4");
        assert_eq!(text(&doc, "p"), "", "{src}");
    }
}
