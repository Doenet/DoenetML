//! An `exclude` read from what a reader enters has an info at it, at the
//! load: what they enter that is none of the values leaves nothing out
//! (sequence.exclude, DIAGNOSTICS-2.9, #5973). And which `preSelect` a
//! shuffle ignores, a warning at each (choiceInput.preselect, #5973).

use cells_core::testing::test_utils::load;

/// The codes of `src`'s diagnostics, but for accessibility.
fn codes(src: &str) -> Vec<String> {
    (load(src).unwrap().diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

const INFO: &str = "cells-setting-default";

#[test]
fn one_read_from_an_input_has_an_info() {
    let input = r#"<mathInput name="e" prefill="2"/><textInput name="t" prefill="b"/><mathInput list prefill="2, 3" name="l"/><math name="m">$e+1</math>"#;
    for tag in [
        r#"<sequence from="1" to="10" exclude="$e 0 6"/>"#,
        r#"<sequence from="1" to="10" exclude="$m"/>"#,
        r#"<sequence type="letters" from="a" to="f" exclude="$t E"/>"#,
        r#"<sequence type="math" from="x" length="6" exclude="$e"/>"#,
        r#"<samplePrimeNumbers to="7" exclude="$e"/>"#,
        r#"<sampleRandomNumbers type="discreteUniform" from="1" to="3" exclude="$e"/>"#,
        r#"<repeatForSequence from="1" to="3" exclude="$e">a</repeatForSequence>"#,
        r#"<repeatForSequence type="math" from="x" length="3" exclude="$e">a</repeatForSequence>"#,
        r#"<repeatForSequence type="letters" from="a" length="3" exclude="$t">a</repeatForSequence>"#,
    ] {
        assert_eq!(codes(&format!("{input}<p>{tag}</p>")), [INFO], "{tag}");
    }
}

#[test]
fn one_no_reader_makes_something_else_has_none() {
    let input = r#"<number name="n">2</number><slider name="s" from="1" to="3"/><slider name="w" from="1" to="30"/>"#;
    let of = |exclude: &str| {
        codes(&format!(
            r#"{input}<p><sequence from="1" to="10" exclude="{exclude}"/></p>"#
        ))
    };
    assert!(of("$n 3").is_empty());
    assert!(of("$s").is_empty());
    assert_eq!(of("$w"), [INFO]);
}

#[test]
fn each_pre_select_a_shuffle_may_ignore_has_a_warning() {
    let count = |src: &str| {
        let all = codes(src);
        assert!(
            all.iter()
                .all(|c| c.starts_with("doenet-w") || c.starts_with("cells-")),
            "{all:?}"
        );
        all.len()
    };
    let (a, b, c) = (
        "<choice preSelect>a</choice>",
        "<choice preSelect>b</choice>",
        "<choice>c</choice>",
    );
    for (src, n) in [
        (format!("<choiceInput>{a}{b}{c}</choiceInput>"), 1),
        (
            format!("<choiceInput shuffleOrder>{a}{b}{c}</choiceInput>"),
            2,
        ),
        (format!("<choiceInput shuffleOrder>{a}{c}</choiceInput>"), 0),
        (
            format!("<choiceInput shuffleOrder selectMultiple>{a}{b}</choiceInput>"),
            0,
        ),
        (
            format!("<choiceInput shuffleOrder preserveLastChoice>{a}{c}{b}</choiceInput>"),
            1,
        ),
        (
            format!("<choiceInput><shuffle>{a}{b}</shuffle>{c}</choiceInput>"),
            2,
        ),
        (
            format!("<choiceInput>{a}<shuffle>{b}{c}</shuffle></choiceInput>"),
            1,
        ),
        (
            format!("<choiceInput>{c}<shuffle>{b}{a}</shuffle></choiceInput>"),
            2,
        ),
    ] {
        assert_eq!(count(&src), n, "{src}");
    }
}
