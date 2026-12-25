//! What a container sets for the answers in it (`showCorrectness`,
//! `maxNumAttempts`, `disableAfterCorrect`), for a copied answer: the
//! container it sits in, not its original's (INHERITANCE-1.5,
//! INHERITANCE-1.7).

use cells_core::testing::test_utils::{load, load_unpruned};

const ANSWER: &str = r#"<answer name="a"><mathInput/><award>1</award></answer>"#;

fn shows(src: &str, paragraph: &str) {
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        let p = doc.resolve_path("shown").unwrap();
        assert_eq!(doc.rendered_text(p), paragraph, "{src}");
    }
}

#[test]
fn a_copied_answer_takes_the_settings_of_where_it_sits() {
    let settings = r#"showCorrectness="false" colorCorrectness="false" maxNumAttempts="1" disableAfterCorrect"#;
    let props = |n: &str| {
        [
            "showCorrectness",
            "colorCorrectness",
            "maxNumAttempts",
            "disableAfterCorrect",
        ]
        .map(|p| format!("${n}.{p}"))
        .join(" ")
    };
    let (a, b) = (props("a"), props("b"));
    shows(
        &format!(
            r#"{ANSWER}<section {settings}><answer copy="$a" name="b"/></section><p name="shown">{a} | {b}</p>"#
        ),
        "true true ∞ false | false false 1 true",
    );
    shows(
        &format!(
            r#"<section {settings}>{ANSWER}</section><answer copy="$a" name="b"/><p name="shown">{a} | {b}</p>"#
        ),
        "false false 1 true | true true ∞ false",
    );
    // Its own, and its original's own, come first.
    shows(
        r#"<answer name="a" showCorrectness maxNumAttempts="7"><mathInput/><award>1</award></answer>
           <section showCorrectness="false" maxNumAttempts="1"><answer copy="$a" name="b"/></section>
           <p name="shown">$b.showCorrectness $b.maxNumAttempts</p>"#,
        "true 7",
    );
}

// The attempts of a section checked as a whole are the copy's too, and a
// limit given live is read from each iteration.
#[test]
fn a_copied_answer_shares_the_attempts_of_the_section_it_is_in() {
    shows(
        &format!(
            r#"{ANSWER}<section sectionWideCheckWork maxNumAttempts="2"><answer copy="$a" name="b"/></section>
               <p name="shown">$a.numAttemptsLeft $b.numAttemptsLeft</p>"#
        ),
        "∞ 2",
    );
    shows(
        &format!(
            r#"{ANSWER}<mathInput name="n" prefill="4"/><section maxNumAttempts="$n">
                 <repeat name="r" for="1 2"><answer copy="$a" name="b"/></repeat></section>
               <p name="shown">$a.maxNumAttempts $r[1].b.maxNumAttempts $r[2].b.maxNumAttempts</p>"#
        ),
        "∞ 4 4",
    );
}

#[test]
fn an_answer_in_a_copied_section_takes_what_the_section_writes() {
    let copies = r#"<section copy="$s" name="t"/><section copy="$t" name="v"/><section extend="$s" name="u"/>"#;
    for (section, value) in [
        (
            format!(r#"<section name="s" maxNumAttempts="3">{ANSWER}</section>"#),
            "3 3 3 3",
        ),
        (
            format!(
                r#"<section name="s"><section maxNumAttempts="3">{ANSWER}</section></section>"#
            ),
            "3 3 3 3",
        ),
    ] {
        shows(
            &format!(
                r#"{section}{copies}<p name="shown">$s.a.maxNumAttempts $t.a.maxNumAttempts $v.a.maxNumAttempts $u.a.maxNumAttempts</p>"#
            ),
            value,
        );
    }
    shows(
        &format!(
            r#"<section name="s" disableAfterCorrect>{ANSWER}</section>{copies}
               <p name="shown">$s.a.disableAfterCorrect $t.a.disableAfterCorrect $v.a.disableAfterCorrect $u.a.disableAfterCorrect</p>"#
        ),
        "true true true true",
    );
    // What a container around the section gives is where the copy sits.
    shows(
        &format!(
            r#"<section maxNumAttempts="3"><section name="s">{ANSWER}</section></section>
               <section maxNumAttempts="4"><section copy="$s" name="t"/></section>
               <p name="shown">$s.a.maxNumAttempts $t.a.maxNumAttempts</p>"#
        ),
        "3 4",
    );
}
