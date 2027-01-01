//! A copy and an extend of an answer whose content holds a repeat: the
//! copy an answer of its own, with its own inputs in the repeat
//! (COPIES-1.1); the extend the same answer (INHERITANCE-1.1).

mod common;

use cells_core::testing::test_utils::load;
use common::type_into;

/// Loads `source`, without a diagnostic but for accessibility, types each
/// of `typed`, submits each of `submitted`, and checks what `p` shows.
fn credit(source: &str, typed: &[(&str, &str)], submitted: &[&str], shown: &str) {
    let mut doc = load(source).unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code.contains("-a0")),
        "{source}: {:?}",
        doc.diagnostics()
    );
    for (name, text) in typed {
        type_into(&mut doc, name, text);
    }
    for name in submitted {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "submitAnswer", &[]);
    }
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), shown, "{source}");
}

#[test]
fn a_repeat_in_what_it_compares_with() {
    let p = r#"<answer name="c" copy="$a"/><answer name="e" extend="$a"/><p name="p">$a.creditAchieved $e.creditAchieved $c.creditAchieved</p>"#;
    let answer = format!(
        r#"<answer name="a"><mathInput name="m"/><award><when><math><sum><repeat for="1 2 3" valueName="v"><math>$v $m</math></repeat></sum></math> = 6x</when></award></answer>{p}"#
    );
    credit(&answer, &[("c.m", "x")], &["c"], "0 0 1");
    credit(&answer, &[("a.m", "x")], &["e"], "1 1 0");
    for content in [
        r#"<list type="math"><repeat for="1 2 3" valueName="v">$v</repeat></list>"#,
        r#"<repeat for="1 2 3" valueName="v"><math>$v x</math></repeat>"#,
        r#"<repeatForSequence length="3" valueName="v" indexName="i"><math>$v x+$i</math></repeatForSequence>"#,
        r#"<award><list type="math"><repeat for="1 2 3" valueName="v">$v</repeat></list></award>"#,
    ] {
        credit(
            &format!(r#"<answer name="a">{content}</answer>{p}"#),
            &[],
            &[],
            "0 0 0",
        );
    }
}

#[test]
fn a_copy_has_inputs_of_its_own_in_a_repeat() {
    let answer = r#"<answer name="a"><repeat name="r" for="1 2" valueName="v"><mathInput name="m"/></repeat><award><when>$r[1].m+$r[2].m=3x</when></award></answer>"#;
    let typed = [("c.r[1].m", "x"), ("c.r[2].m", "2x")];
    credit(
        &format!(
            r#"{answer}<answer name="c" copy="$a"/><p name="p">$a.creditAchieved $c.creditAchieved $a.numSubmissions $c.numSubmissions</p>"#
        ),
        &typed,
        &["c"],
        "0 1 0 1",
    );
    // In a copy of a container, and a copy of that copy.
    credit(
        &format!(
            r#"<problem name="q">{answer}</problem><problem name="c" copy="$q"/><problem name="d" copy="$c"/><p name="p">$a.creditAchieved $c.a.creditAchieved $d.a.creditAchieved</p>"#
        ),
        &typed,
        &["a", "c.a", "d.a"],
        "0 1 0",
    );
}
