//! A repeat over values written in its `for`, a reference among them: a
//! change to an iteration's value lands on what the reference names, though
//! nothing else in the document changes it.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::{text, type_into};

#[test]
fn a_change_to_a_value_named_beside_others_lands_on_it() {
    for (given, of) in [
        ("<number name=\"n\">3</number>", "1 $n"),
        ("<number name=\"n\">3</number>", "x $n"),
        ("<math name=\"n\">3</math>", "1 $n"),
        ("<math name=\"n\">3</math>", "x $n"),
    ] {
        for bound in [
            r#"<mathInput name="i" bindValueTo="$v"/>"#,
            r#"<updateValue name="i" target="$v" newValue="7"/>"#,
        ] {
            for load in [load, load_unpruned] {
                let mut doc = load(&format!(
                    r#"<setup>{given}</setup><repeat name="r" for="{of}" valueName="v">{bound}</repeat><p name="p">$n</p>"#
                ))
                .unwrap();
                // No word that the target takes no write.
                let refused = |d: &cells_core::Diagnostic| {
                    d.kind == cells_core::DiagnosticKind::Error || d.code == "doenet-w0223"
                };
                assert!(!doc.diagnostics().iter().any(refused), "{given} {of}");
                if bound.starts_with("<mathInput") {
                    type_into(&mut doc, "r[2].i", "7");
                } else {
                    let act = doc.resolve_path("r[2].i").unwrap();
                    doc.act(act, "updateValue", &[]);
                }
                assert_eq!(text(&doc, "p"), "7", "{given} {of} {bound}");
            }
        }
    }
}

/// A collection only the run counts is its items in a `for` beside other
/// items, as many as it has now (REPEATS-2.1, #3825): a repeat, by its one
/// component or its bare value, a collect, a group of one repeat, a list
/// input and a text's words.
#[test]
fn a_collection_beside_others_is_its_items() {
    const MATHS: &str = r#"<repeat name="r" for="1 2" valueName="u"><math>$u</math></repeat>"#;
    for (given, of, shows) in [
        (MATHS, "$r 4", "[1], [2], [4]"),
        (MATHS, "0 $r $r", "[0], [1], [2], [1], [2]"),
        (
            r#"<repeat name="r" for="1 2" valueName="u">$u</repeat>"#,
            "$r 4",
            "[1], [2], [4]",
        ),
        (
            r#"<repeat name="r" for="1 2" valueName="u">$u</repeat>"#,
            "$r",
            "[1], [2]",
        ),
        (
            r#"<repeat name="r" for="a b" type="text" valueName="u"><text>$u</text></repeat>"#,
            "$r $r",
            "[a], [b], [a], [b]",
        ),
        (
            r#"<group name="g"><math>3</math><math>4</math></group><collect name="c" from="$g" componentType="math"/>"#,
            "$c 7",
            "[3], [4], [7]",
        ),
        (
            r#"<group name="g"><repeat for="4 5" valueName="x"><math>$x</math></repeat></group>"#,
            "$g 3",
            "[4], [5], [3]",
        ),
        (
            r#"<mathInput name="i" list prefill="5,3"/>"#,
            "$i 4",
            "[5], [3], [4]",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup>{given}</setup><p name="p"><repeat for="{of}" valueName="v">[$v]</repeat></p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{given} {of}");
    }
}

/// They follow its count and its values, and a change to one lands on it.
#[test]
fn a_collection_beside_others_is_followed_and_written() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><mathInput name="k" prefill="x"/>
        <repeatForSequence name="s" length="$n" valueName="u"><math>$u+$k</math></repeatForSequence>
        <p name="p"><repeat for="$s 9" valueName="v" indexName="i">$i:$v</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1:1 + x, 2:2 + x, 3:9");
    type_into(&mut doc, "n", "3");
    type_into(&mut doc, "k", "y");
    assert_eq!(text(&doc, "p"), "1:1 + y, 2:2 + y, 3:3 + y, 4:9");
    type_into(&mut doc, "n", "0");
    assert_eq!(text(&doc, "p"), "1:9");

    for load in [load, load_unpruned] {
        let mut doc = load(
            r#"<repeat name="s" for="1 2" valueName="u"><math name="m">$u</math></repeat>
            <repeat name="r" for="0 $s" valueName="v"><updateValue name="a" target="$v" newValue="7"/></repeat>
            <p name="p">$s[1].m $s[2].m</p>"#,
        )
        .unwrap();
        let act = doc.resolve_path("r[3].a").unwrap();
        doc.act(act, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), "1 7");
    }
}

/// One whose items are no one value is refused, not read as one item.
#[test]
fn a_collection_beside_others_of_no_values_is_refused() {
    for body in [
        "<list>$u 7</list>",
        "<math>$u</math><math>8</math>",
        "text $u",
    ] {
        let doc = load(&format!(
            r#"<setup><repeat name="r" for="1 2" valueName="u">{body}</repeat></setup><p name="p"><repeat for="$r 4" valueName="v">[$v]</repeat></p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.kind == cells_core::DiagnosticKind::Error),
            "{body}: {}",
            text(&doc, "p")
        );
    }
}

/// A repeat over a conditional is over the items of the case shown, as
/// beside other items (`for="$cc 5"`), and follows a switch of case
/// (CHOICES-1.8, #5047): its value and its index read.
#[test]
fn a_repeat_over_a_conditional_is_over_the_case_shown() {
    const CC: &str = r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list type="number">3 4</list></case><else><list type="number">1 2</list></else></conditionalContent>"#;
    for (body, before, after) in [
        (r#"$v"#, "1, 2", "3, 4"),
        (r#"$i:$v"#, "1:1, 2:2", "1:3, 2:4"),
        (r#"x"#, "xx", "xx"),
    ] {
        for load in [load, load_unpruned] {
            let mut doc = load(&format!(
                r#"{CC}<p name="p"><repeat for="$cc" valueName="v" indexName="i">{body}</repeat></p>"#
            ))
            .unwrap();
            assert!(
                !(doc.diagnostics().iter()).any(|d| d.kind == cells_core::DiagnosticKind::Error),
                "{body}: {:?}",
                doc.diagnostics()
            );
            assert_eq!(text(&doc, "p"), before, "{body}");
            common::set(&mut doc, "b", "value", 1.0);
            assert_eq!(text(&doc, "p"), after, "{body}");
        }
    }
}
