//! What a container sets for the answers in it (`showCorrectness`,
//! `maxNumAttempts`, `disableAfterCorrect`), for a copied answer: the
//! container it sits in, not its original's (INHERITANCE-1.5,
//! INHERITANCE-1.7).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{CompIdx, Document};
use common::text;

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

// An extend is the same answer, shown where it sits: what its source
// doesn't write is that place's (INHERITANCE-1.5).
#[test]
fn an_extended_answer_shows_correctness_as_where_it_sits() {
    let props = |n: &str| {
        ["showCorrectness", "colorCorrectness", "submitLabel"]
            .map(|p| format!("${n}.{p}"))
            .join(" ")
    };
    let (a, b, c) = (props("a"), props("b"), props("c"));
    shows(
        &format!(
            r#"{ANSWER}<section showCorrectness="false"><answer extend="$a" name="b"/></section>
               <section colorCorrectness="false"><answer extend="$a" name="c"/></section>
               <p name="shown">{a} | {b} | {c}</p>"#
        ),
        "true true Check Work | false false Submit Response | true false Check Work",
    );
    shows(
        &format!(
            r#"<section showCorrectness="false">{ANSWER}</section><answer extend="$a" name="b"/><p name="shown">{a} | {b}</p>"#
        ),
        "false false Submit Response | true true Check Work",
    );
    // What its source writes comes first, and a hand-graded answer shows
    // none anywhere.
    shows(
        r#"<answer name="a" showCorrectness><mathInput/><award>1</award></answer><answer name="h" handGraded><mathInput/></answer>
           <section showCorrectness="false"><answer extend="$a" name="b"/></section><answer extend="$h" name="k"/>
           <p name="shown">$b.showCorrectness $k.showCorrectness</p>"#,
        "true false",
    );
    // So for a section shown again.
    shows(
        &format!(
            r#"<section showCorrectness="false"><section name="s">{ANSWER}</section></section><section extend="$s" name="u"/>
               <section showCorrectness="false"><section extend="$s" name="v"/><section extend="$s" name="w" showCorrectness/></section>
               <p name="shown">$s.a.showCorrectness $u.a.showCorrectness $v.a.showCorrectness $w.a.showCorrectness</p>"#
        ),
        "false true false true",
    );
}

// What an extend or a copy of an answer writes itself comes before its
// source's (INHERITANCE-1.5, REFERENCES-1.9).
#[test]
fn an_extend_or_a_copy_writes_its_own() {
    let props = |n: &str| {
        ["showCorrectness", "colorCorrectness", "submitLabel"]
            .map(|p| format!("${n}.{p}"))
            .join(" ")
    };
    let (b, c, d, e) = (props("b"), props("c"), props("d"), props("e"));
    for made in ["extend", "copy"] {
        shows(
            &format!(
                r#"{ANSWER}<answer {made}="$a" name="b" showCorrectness="false"/><answer {made}="$a" name="c" colorCorrectness="false"/>
                   <answer {made}="$a" name="d" submitLabel="Go"/><answer {made}="$b" name="e" showCorrectness/>
                   <p name="shown">{b} | {c} | {d} | {e}</p>"#
            ),
            "false false Submit Response | true false Check Work | true true Go | true true Check Work",
        );
    }
    // One written with a reference follows it, and a hand-graded answer
    // shows none still.
    shows(
        &format!(
            r#"{ANSWER}<boolean name="t">false</boolean><answer extend="$a" name="b" showCorrectness="$t"/><answer copy="$a" name="c" showCorrectness="$t"/>
               <answer name="h" handGraded><mathInput/></answer><answer extend="$h" name="k" showCorrectness/>
               <p name="shown">$b.showCorrectness $c.showCorrectness $k.showCorrectness</p>"#
        ),
        "false false false",
    );
}

fn told(doc: &mut Document) -> Vec<CompIdx> {
    doc.take_submitters().iter().map(|s| s.comp).collect()
}

/// Of an answer and its extends, which count their submissions together,
/// the one pressed is told, once, and none before a press or when the
/// document takes none.
#[test]
fn a_submission_tells_which_of_an_answer_and_its_extends_was_pressed() {
    let src = format!(
        r#"{ANSWER}<section name="s"><answer extend="$a" name="c"/></section><answer extend="$a" name="e"/>"#
    );
    for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
        assert!(doc.take_submitters().is_empty());
        for name in ["c", "a", "e", "c"] {
            let pressed = doc.resolve_path(name).unwrap();
            doc.submit(pressed);
            assert_eq!(told(&mut doc), [pressed], "{name}");
            assert!(doc.take_submitters().is_empty());
        }
        let pressed = doc.resolve_path("c").unwrap();
        doc.set_read_only(true);
        doc.submit(pressed);
        assert!(doc.take_submitters().is_empty());
    }
}

/// A check work is told with the answers it submits, itself first, while it
/// has an attempt left.
#[test]
fn a_check_work_is_told_before_the_answers_it_submits() {
    let src = r#"<section name="s" sectionWideCheckWork maxNumAttempts="1">
        <answer name="a"><mathInput/><award>1</award></answer>
        <section name="t"><answer name="b"><mathInput/><award>1</award></answer></section></section>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        let [s, a, b] = ["s", "a", "t.b"].map(|n| doc.resolve_path(n).unwrap());
        doc.act(s, "submitAllAnswers", &[]);
        assert_eq!(told(&mut doc), [s, a, b]);
        doc.act(s, "submitAllAnswers", &[]);
        assert!(doc.take_submitters().is_empty());
        // What a host records of it.
        for (prop, value) in [
            ("creditAchieved", 0.0),
            ("numSubmissions", 1.0),
            ("maxNumAttempts", 1.0),
            ("numAttemptsLeft", 0.0),
        ] {
            assert_eq!(doc.value("s", prop), Some(value), "{prop}");
        }
    }
}

/// An answer and its extends are one answer, sharing its state, so one
/// check work submits it once: one submission, one attempt
/// (REFERENCES-1.9, #5154).
#[test]
fn a_check_work_submits_an_answer_and_its_extends_once() {
    let of = |max: &str, wide: &str| {
        format!(
            r#"<document name="d"{wide}><answer name="a"{max}><mathInput/><award>1</award></answer>
               <answer extend="$a" name="b"/><answer extend="$a" name="c"/></document>"#
        )
    };
    let nan = f64::NAN;
    for (max, wide, left) in [
        (r#" maxNumAttempts="5""#, "", 4.0),
        (r#" maxNumAttempts="2""#, "", 1.0),
        // The container's press takes its attempt.
        ("", r#" sectionWideCheckWork maxNumAttempts="2""#, nan),
    ] {
        let count = 1.0;
        let src = of(max, wide);
        for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            let root = doc.resolve_path("d").unwrap();
            let a = doc.resolve_path("a").unwrap();
            doc.act(root, "submitAllAnswers", &[]);
            let told: Vec<_> = (doc.take_submitters().iter().skip(1))
                .map(|s| (s.comp, s.number, s.left.to_string()))
                .collect();
            let expected = vec![(a, 1.0, left.to_string())];
            assert_eq!(told, expected, "{src}");
            for n in ["a", "b", "c"] {
                assert_eq!(doc.value(n, "numSubmissions"), Some(count), "{src}");
            }
            // Each is just submitted, so a second press submits none.
            doc.act(root, "submitAllAnswers", &[]);
            assert_eq!(doc.take_submitters().len(), 1, "{src}");
            assert_eq!(doc.value("a", "numSubmissions"), Some(count), "{src}");
        }
    }
}

/// An answer made from another in a container that is copied keeps what it
/// writes: the copy had its source's settings, silently.
#[test]
fn one_made_from_another_in_a_copied_section_keeps_what_it_writes() {
    for made in ["extend", "copy"] {
        for section in ["copy", "extend"] {
            let doc = load(&format!(
                r#"<section name="s"><answer name="A">1</answer><answer name="G" {made}="$A" showCorrectness="false" submitLabel="Go"/></section><section name="w" {section}="$s"/><p name="p">$w.A.showCorrectness $w.A.submitLabel|$w.G.showCorrectness $w.G.colorCorrectness $w.G.submitLabel</p>"#
            ))
            .unwrap();
            assert_eq!(
                text(&doc, "p"),
                "true Check Work|false false Go",
                "{made} {section}"
            );
        }
    }
}

/// A copy of an answer that extends another is an answer of its own, with
/// the extend's settings: it was refused.
#[test]
fn a_copy_of_an_extended_answer_is_its_own() {
    let mut doc = load(
        r#"<answer name="A"><mathInput name="i"/><award><when>$i=1</when></award></answer><answer name="G" extend="$A" submitLabel="Go"/><answer name="K" copy="$G"/><p name="p">$K.creditAchieved $G.creditAchieved $A.creditAchieved $K.submitLabel</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "0 0 0 Go");
    let v = {
        let c = doc.resolve_path("K.i").unwrap();
        doc.parse_math_for(c, "1").unwrap()
    };
    common::set_unchecked(&mut doc, "K.i", "expr", v);
    let k = doc.resolve_path("K").unwrap();
    doc.submit(k);
    assert_eq!(text(&doc, "p"), "1 0 0 Go");
}

/// An extend of a conditional or a select that holds an answer in each case
/// or option is that answer again, with the settings it writes: it was
/// refused (REFERENCES-1.9, #5849). In a section extended it is the same
/// answer still; in one copied, the copy's own.
#[test]
fn one_made_from_an_answer_in_each_case_is_it() {
    let a = r#"<answer name="a"><award><when>$mi=2</when></award></answer>"#;
    let cases = format!(
        r#"<conditionalContent name="h"><case condition="$b">{a}</case><else>{a}</else></conditionalContent>"#
    );
    let one = format!(r#"<select name="h"><option>{a}</option></select>"#);
    let two = format!(r#"<select name="h"><option>{a}</option><option>{a}</option></select>"#);
    let settings = "$S.e.showCorrectness $T.e.showCorrectness $U.e.showCorrectness";
    let credits = "$S.h.a.creditAchieved $S.e.creditAchieved $T.e.creditAchieved $U.h.a.creditAchieved $U.e.creditAchieved";
    for holder in [cases, one, two] {
        let src = format!(
            r#"<booleanInput name="b"/><mathInput name="mi" prefill="2"/>
               <section name="S">{holder}<answer name="e" extend="$h" showCorrectness="false"/></section>
               <section name="T" extend="$S"/><section name="U" copy="$S"/>
               <p name="p">{settings}</p><p name="q">{credits}</p>"#
        );
        for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), "false false false", "{src}");
            assert_eq!(text(&doc, "q"), "0 0 0 0 0", "{src}");
            let own = doc.resolve_path("S.h.a").unwrap();
            doc.submit(own);
            assert_eq!(text(&doc, "q"), "1 1 1 0 0", "{src}");
            let copied = doc.resolve_path("U.h.a").unwrap();
            doc.submit(copied);
            assert_eq!(text(&doc, "q"), "1 1 1 1 1", "{src}");
        }
    }
}
