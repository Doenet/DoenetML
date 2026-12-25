//! A `<list>` whose `maxNumber` follows a value (list.max-number, #4284):
//! as many of its first entries as the value says, all of them while it is
//! no number, and so for all that reads the list.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).expect(name))
}

/// What `body` shows for each of `values` typed in `$n`, with no error.
fn follows(body: &str, values: &[&str]) -> Vec<String> {
    let src = format!(r#"<setup><mathInput name="n" prefill="2"/></setup><p name="p">{body}</p>"#);
    let mut doc = load(&src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    values
        .iter()
        .map(|v| {
            common::type_into(&mut doc, "n", v);
            shown(&doc, "p")
        })
        .collect()
}

#[test]
fn a_list_keeps_as_many_as_the_value_says() {
    let values = ["2", "3.7", "0", "-1", "9", "", "x"];
    let all = "4, 3, 2, 1";
    for (ty, items) in [
        ("number", "4 3 2 1"),
        ("math", "4 3 2 1"),
        ("text", "4 3 2 1"),
    ] {
        assert_eq!(
            follows(
                &format!(r#"<list type="{ty}" maxNumber="$n">{items}</list>"#),
                &values
            ),
            ["4, 3", "4, 3, 2", "", "", all, all, all],
            "{ty}"
        );
    }
    assert_eq!(
        follows(
            r#"<list type="boolean" maxNumber="$n">true false true</list>|<list type="point" maxNumber="$n">(1,2) (3,4) (5,6)</list>"#,
            &["1", "2", ""]
        ),
        [
            "true|(1, 2)",
            "true, false|(1, 2), (3, 4)",
            "true, false, true|(1, 2), (3, 4), (5, 6)"
        ]
    );
}

/// What reads the list reads the entries it keeps.
#[test]
fn what_reads_it_reads_those_kept() {
    assert_eq!(
        follows(
            r#"<list name="l" type="number" maxNumber="$n">4 3 2 1</list>|$l.numItems|$l[3]|<list extend="$l"/>|<sum>$l</sum>|<count>$l</count>|<sort>$l 0</sort>|<list type="number">$l 9</list>|<repeat for="$l" valueName="v">[$v]</repeat>"#,
            &["2", "3", ""]
        ),
        [
            "4, 3|2|\u{ff3f}|4, 3|7|2|0, 3, 4|4, 3, 9|[4], [3]",
            "4, 3, 2|3|2|4, 3, 2|9|3|0, 2, 3, 4|4, 3, 2, 9|[4], [3], [2]",
            "4, 3, 2, 1|4|2|4, 3, 2, 1|10|4|0, 1, 2, 3, 4|4, 3, 2, 1, 9|[4], [3], [2], [1]",
        ]
    );
}

/// An extend that writes its own replaces its source's; one of a
/// collection whose count a value gives cuts what there is of it.
#[test]
fn an_extend_s_own_and_a_collection_s() {
    assert_eq!(
        follows(
            r#"<list name="l" maxNumber="$n">4 3 2 1</list>|<list extend="$l" maxNumber="3"/>"#,
            &["1", "4"]
        ),
        ["4|4, 3, 2", "4, 3, 2, 1|4, 3, 2"]
    );
    assert_eq!(
        follows(
            r#"<repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence>|<list type="number" maxNumber="2">$r</list>|<list type="number" maxNumber="$n-1">$r 9</list>"#,
            &["1", "3"]
        ),
        ["1|1|", "1, 2, 3|1, 2|1, 2"]
    );
}

/// An entry kept is written where it is from.
#[test]
fn a_kept_entry_is_written() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><list name="l" maxNumber="$n">4 3 2</list><mathInput name="a" bindValueTo="$l[2]"/><mathInput name="b" bindValueTo="$l[3]"/><p name="p">$l</p>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "a", "7");
    common::type_into(&mut doc, "b", "8");
    assert_eq!(shown(&doc, "p"), "4, 7");
    common::type_into(&mut doc, "n", "3");
    assert_eq!(shown(&doc, "p"), "4, 7, 2");
}
