//! Section-wide check work (ADR 0097): a container's `submitAllAnswers`
//! submits each answer under it not just submitted, in one tick, and
//! counts its submissions; the answers under it delegate their check work
//! to it, and its attempts are theirs, as the current core's
//! `sectionWideCheckWork.test.ts`, `problem.test.ts` and
//! `sectioning.test.ts`.

use crate::spec;

spec! {
    check_work;

    case "a paragraph with section-wide check work submits its answers at once" {
        doenet r#"<document name="d">
                    <p name="p1"><mathInput name="m1"/><answer name="a1" response="$m1">1</answer>
                      <mathInput name="m2"/><answer name="a2" response="$m2">2</answer></p>
                    <p name="p2" sectionWideCheckWork><mathInput name="m3"/><answer name="a3" response="$m3">3</answer>
                      <mathInput name="m4"/><answer name="a4" response="$m4">4</answer></p>
                  </document>"#;
        expect {
            "p1.aggregateScores" = 0, "p2.aggregateScores" = 1,
            "p2.createSubmitAllButton" = 1, "p1.createSubmitAllButton" = 0,
            "a3.delegateCheckWorkToAncestor" = 1, "a1.delegateCheckWorkToAncestor" = 0,
            "p2.justSubmitted" = 0, "p1.justSubmitted" = 0,
        }
        request { "m1.value" = 1, "m2.value" = 2, "m3.value" = 3, "m4.value" = 4 }
        act("a1", "submitAnswer")
        expect { "d.creditAchieved" = 1.0 / 3.0, "a1.justSubmitted" = 1, "a2.justSubmitted" = 0 }
        act("p2", "submitAllAnswers")
        expect {
            "p2.numSubmissions" = 1, "d.creditAchieved" = 2.0 / 3.0,
            "a3.creditAchieved" = 1, "a4.creditAchieved" = 1, "a2.creditAchieved" = 0,
            "a3.numSubmissions" = 1, "p2.justSubmitted" = 1, "p2.creditAchieved" = 1,
        }
        request { "m3.value" = 5 }
        expect { "a3.justSubmitted" = 0, "p2.justSubmitted" = 0 }
        act("p2", "submitAllAnswers")
        // Only the changed answer submits again.
        expect {
            "p2.numSubmissions" = 2, "a3.numSubmissions" = 2, "a4.numSubmissions" = 1,
            "p2.creditAchieved" = 0.5, "p2.justSubmitted" = 1,
        }
    }

    case "an answer is not just submitted after a change of what its credit depends on" {
        doenet r#"<mathInput name="m"/><mathInput name="c" prefill="2"/>
                  <answer name="a"><award><when>$m = $c</when></award></answer>
                  <mathInput name="other"/>"#;
        request { "m.value" = 2 }
        act("a", "submitAnswer")
        expect { "a.justSubmitted" = 1, "a.creditAchieved" = 1 }
        // Something else changing leaves it just submitted.
        request { "other.value" = 7 }
        expect { "a.justSubmitted" = 1 }
        // What the credit compares with, not a response, clears it.
        request { "c.value" = 3 }
        expect { "a.justSubmitted" = 0 }
        // Changed back, it stays cleared until the next submit, as the
        // current core's does.
        request { "c.value" = 2 }
        expect { "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.justSubmitted" = 1 }
        request { "m.value" = 4 }
        request { "m.value" = 2 }
        expect { "a.justSubmitted" = 0 }
    }

    case "the attempts of a section-wide check work are its answers'" {
        doenet r#"<section name="sec" sectionWideCheckWork maxNumAttempts="2">
                    <mathInput name="m1"/><answer name="a1" response="$m1" maxNumAttempts="1">1</answer>
                  </section>"#;
        expect {
            "sec.numAttemptsLeft" = 2, "a1.numAttemptsLeft" = 2, "a1.disabled" = 0,
            "a1.maxNumAttempts" = 1,
        }
        request { "m1.value" = 3 }
        act("sec", "submitAllAnswers")
        expect { "sec.numAttemptsLeft" = 1, "a1.numAttemptsLeft" = 1, "a1.disabled" = 0 }
        request { "m1.value" = 1 }
        act("sec", "submitAllAnswers")
        expect {
            "sec.numAttemptsLeft" = 0, "a1.numAttemptsLeft" = 0, "a1.disabled" = 1,
            "a1.numSubmissions" = 2, "sec.creditAchieved" = 1,
        }
        request { "m1.value" = 4 }
        act("sec", "submitAllAnswers")
        expect { "sec.numAttemptsLeft" = 0, "sec.numSubmissions" = 2, "a1.numSubmissions" = 2 }
        // The answer's own limit is ignored, a warning at it (#3678).
        diagnostics["doenet-w0070"]
    }

    case "an outer section-wide check work controls the inner one" {
        doenet r#"<section name="outer" sectionWideCheckWork maxNumAttempts="2">
                    <section name="inner" sectionWideCheckWork maxNumAttempts="5">
                      <mathInput name="m1"/><answer name="a1" response="$m1">1</answer>
                    </section>
                  </section>"#;
        expect {
            "outer.numAttemptsLeft" = 2, "inner.numAttemptsLeft" = 2, "a1.numAttemptsLeft" = 2,
            "outer.createSubmitAllButton" = 1, "inner.createSubmitAllButton" = 0,
            "inner.suppressAnswerSubmitButtons" = 1,
        }
        request { "m1.value" = 1 }
        act("outer", "submitAllAnswers")
        expect {
            "outer.numAttemptsLeft" = 1, "inner.numAttemptsLeft" = 1, "a1.numAttemptsLeft" = 1,
            "a1.creditAchieved" = 1, "inner.justSubmitted" = 1, "outer.justSubmitted" = 1,
        }
        // The inner limit is ignored, a warning at it (#3678).
        diagnostics["doenet-w0081"]
    }

    case "an answer's own attempts outside a section-wide check work" {
        doenet r#"<mathInput name="m1"/><answer name="a1" response="$m1" maxNumAttempts="1">1</answer>"#;
        expect { "a1.numAttemptsLeft" = 1, "a1.delegateCheckWork" = 0 }
        act("a1", "submitAnswer")
        expect { "a1.numAttemptsLeft" = 0, "a1.disabled" = 1, "a1.numSubmissions" = 1 }
        act("a1", "submitAnswer")
        expect { "a1.numSubmissions" = 1 }
    }

    case "a section-wide check work given by a reference" {
        doenet r#"<booleanInput name="swcw"/>
                  <problem name="prob" sectionWideCheckWork="$swcw">
                    <answer name="a1">x</answer>
                    <mathInput name="n1"/><answer name="a2"><award><when>$n1 = 3</when></award></answer>
                  </problem>"#;
        expect {
            "prob.createSubmitAllButton" = 0, "a1.delegateCheckWorkToInput" = 1,
            "a1.delegateCheckWork" = 1, "a2.delegateCheckWork" = 0,
        }
        request { "swcw.value" = 1 }
        expect {
            "prob.createSubmitAllButton" = 1, "a1.delegateCheckWorkToAncestor" = 1,
            "a1.delegateCheckWorkToInput" = 0, "a2.delegateCheckWork" = 1,
        }
        request { "n1.value" = 3 }
        act("prob", "submitAllAnswers")
        expect { "a2.creditAchieved" = 1, "prob.creditAchieved" = 0.5, "a2.justSubmitted" = 1 }
        request { "n1.value" = 4 }
        expect { "a2.justSubmitted" = 0, "prob.justSubmitted" = 0 }
    }

    case "a list, its item, a span and a div hold check work" {
        doenet r#"<ol name="ol"><li name="li" sectionWideCheckWork><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></li></ol>
                  <span name="sp" sectionWideCheckWork><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></span>
                  <div name="dv" sectionWideCheckWork><mathInput name="m3"/><answer name="a3" response="$m3">3</answer></div>
                  <ul name="ul" aggregateScores><li><mathInput name="m4"/><answer name="a4" response="$m4">4</answer></li></ul>"#;
        request { "m1.value" = 1, "m2.value" = 2, "m3.value" = 5, "m4.value" = 4 }
        act("li", "submitAllAnswers")
        act("sp", "submitAllAnswers")
        act("dv", "submitAllAnswers")
        act("a4", "submitAnswer")
        expect {
            "li.creditAchieved" = 1, "sp.creditAchieved" = 1, "dv.creditAchieved" = 0,
            "ul.creditAchieved" = 1, "ol.aggregateScores" = 0,
            "li.numSubmissions" = 1, "sp.numSubmissions" = 1, "dv.numSubmissions" = 1,
        }
    }

    case "the check work credit of answers that weigh nothing" {
        doenet r#"<p name="p" sectionWideCheckWork>
                    <mathInput name="m1"/><answer name="a1" response="$m1" weight="0">1</answer>
                    <mathInput name="m2"/><answer name="a2" response="$m2" weight="0">2</answer>
                  </p>
                  <p name="pw" sectionWideCheckWork>
                    <mathInput name="m3"/><answer name="a3" response="$m3">1</answer>
                  </p>"#;
        request { "m1.value" = 1, "m2.value" = 4, "m3.value" = 1 }
        act("p", "submitAllAnswers")
        act("pw", "submitAllAnswers")
        expect { "p.creditAchieved" = 1, "p.creditAchievedForCheckWork" = 0.5, "pw.creditAchieved" = 1 }
    }

    case "a zero-weight problem passes its check work credit up" {
        doenet r#"<document name="d" sectionWideCheckWork>
                    <problem name="prob">
                      <mathInput name="m1"/><answer name="a1" response="$m1" weight="0">1</answer>
                      <mathInput name="m2"/><answer name="a2" response="$m2" weight="0">2</answer>
                    </problem>
                  </document>"#;
        request { "m1.value" = 1, "m2.value" = 999 }
        act("d", "submitAllAnswers")
        expect {
            "prob.creditAchieved" = 1, "d.creditAchieved" = 1,
            "prob.creditAchievedForCheckWork" = 0.5, "d.creditAchievedForCheckWork" = 0.5,
        }
    }

    // Its check work aggregates its scores (ADR 0097), so it carries its
    // weight while the reference is true (#3010).
    case "a section-wide check work by reference aggregates while it is on" {
        doenet r#"<booleanInput name="b"/><problem name="pr">
                    <section name="s" sectionWideCheckWork="$b" weight="3">
                      <answer name="x"><mathInput name="mx"/>x</answer>
                      <answer name="y" weight="2">y</answer>
                    </section>
                    <answer>z</answer></problem>"#;
        diagnostics []
        expect { "s.weight" = 0 }
        request { "mx.expr" = "x" }
        act("x", "submitAnswer")
        expect { "pr.creditAchieved" = 0.25 }
        request { "b.value" = 1 }
        expect { "s.weight" = 3, "s.aggregateScores" = 1, "pr.creditAchieved" = 0.25,
                 "s.creditAchieved" = 0.3333333333333333 }
        request { "b.value" = 0 }
        expect { "s.weight" = 0, "s.aggregateScores" = 0 }
    }

    // An aside, a proof, an introduction, a conclusion and a statement
    // score as a <div> does (the current core's `SectioningComponent` and
    // `Div`): they aggregate only when told to, with a weight then.
    case "an aside, a proof and a division's blocks hold scores and check work" {
        doenet r#"<document name="d">
                    <aside name="as" aggregateScores weight="2"><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></aside>
                    <proof name="pr" sectionWideCheckWork><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></proof>
                    <section><introduction name="in"><mathInput name="m3"/><answer name="a3" response="$m3">3</answer></introduction>
                      <conclusion name="co" maxNumAttempts="2"/></section>
                    <problem><statement name="st"/></problem>
                  </document>"#;
        expect {
            "as.aggregateScores" = 1, "as.weight" = 2, "pr.aggregateScores" = 1, "in.aggregateScores" = 0,
            "in.weight" = 0, "st.creditAchieved" = 1, "st.percentCreditAchieved" = 100,
            "co.maxNumAttempts" = 2, "co.numAttemptsLeft" = 2, "co.numSubmissions" = 0,
        }
        request { "m1.value" = 1, "m2.value" = 2, "m3.value" = 3 }
        act("a1", "submitAnswer")
        act("pr", "submitAllAnswers")
        expect {
            "as.creditAchieved" = 1, "as.percentCreditAchieved" = 100, "pr.creditAchieved" = 1,
            "pr.numSubmissions" = 1, "in.creditAchieved" = 0, "d.creditAchieved" = 0.75,
        }
    }
}
