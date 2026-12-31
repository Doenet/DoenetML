//! `<cascade>`: steps revealed as the ones before them are complete (ADR
//! 0062), in the scenarios of the current core's `cascade.test.ts`.

use crate::spec;

spec! {
    cascade;

    case "a step holding nothing scored is complete once reached" {
        doenet r#"<cascade name="c">
                    <section name="a"><p>a</p></section>
                    <section name="b"><p>b</p></section>
                  </cascade>"#;
        expect { "c.numCompleted" = 2 }
    }

    case "a step is complete when its answers are right" {
        doenet r#"<cascade name="c">
                    <section name="a"><mathInput name="m1"/><answer name="x" response="$m1">1</answer></section>
                    <section name="b"><mathInput name="m2"/><answer name="y" response="$m2">2</answer></section>
                  </cascade>"#;
        expect { "c.numCompleted" = 0, "a.creditAchievedForProgress" = 0 }
        request { "m1.value" = 1 }
        act("x", "submitAnswer")
        expect { "c.numCompleted" = 1, "a.creditAchievedForProgress" = 1 }
        request { "m2.value" = 2 }
        act("y", "submitAnswer")
        expect { "c.numCompleted" = 2 }
        request { "m1.value" = 3 }
        act("x", "submitAnswer")
        expect { "c.numCompleted" = 0 }
    }

    case "a step whose answers weigh nothing does not hold the next back" {
        doenet r#"<cascade name="c">
                    <problem name="p1"><mathInput name="m1"/><answer name="a1" response="$m1" weight="0">1</answer></problem>
                    <problem name="p2"><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></problem>
                  </cascade>"#;
        expect { "c.numCompleted" = 1, "p1.creditAchievedForProgress" = 1 }
    }

    // What is held back is scored too (ANSWERS-1.5), as in the current core.
    case "a held-back step is scored" {
        doenet r#"<section name="s" aggregateScores>
                    <cascade name="c">
                      <section name="a"><mathInput name="m1"/><answer name="x" response="$m1">1</answer></section>
                      <section name="b"><mathInput name="m2"/><answer name="y" response="$m2">2</answer></section>
                    </cascade>
                  </section>"#;
        expect { "s.creditAchieved" = 0, "c.numCompleted" = 0 }
        request { "m2.value" = 2 }
        act("y", "submitAnswer")
        expect { "s.creditAchieved" = 0.5, "y.creditAchieved" = 1, "b.creditAchievedForProgress" = 1 }
        request { "m1.value" = 1 }
        act("x", "submitAnswer")
        expect { "s.creditAchieved" = 1, "c.numCompleted" = 2 }
    }

    case "revealAll shows every step" {
        doenet r#"<section name="s" aggregateScores>
                    <cascade name="c" revealAll>
                      <section name="a"><mathInput name="m1"/><answer name="x" response="$m1">1</answer></section>
                      <section name="b"><mathInput name="m2"/><answer name="y" response="$m2">2</answer></section>
                    </cascade>
                  </section>"#;
        expect { "c.revealAll" = 1 }
        request { "m2.value" = 2 }
        act("y", "submitAnswer")
        expect { "s.creditAchieved" = 0.5, "c.numCompleted" = 0 }
    }

    case "sections are numbered through a cascade" {
        doenet r#"<section name="a"/>
                  <cascade><section name="b"/><cascadeMessage>Next</cascadeMessage><section name="c"/></cascade>
                  <section name="d"/>"#;
        expect { "a.number" = 1, "b.number" = 2, "c.number" = 3, "d.number" = 4 }
    }

    case "a held-back step is scored as an answer after the cascade is" {
        doenet r#"<section name="outer" aggregateScores>
                    <cascade name="c">
                      <section name="s1">
                        <p><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></p>
                        <p><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></p>
                      </section>
                      <section name="s2"><p><mathInput name="m3"/><answer name="a3" response="$m3">3</answer></p></section>
                    </cascade>
                    <p><mathInput name="m4"/><answer name="a4" response="$m4">4</answer></p>
                  </section>"#;
        expect { "outer.creditAchieved" = 0 }
        // s2 is held back, and its answer is one of the four scored, each as
        // itself: a step does not aggregate (ANSWERS-1.5, amended), though
        // its progress gates the cascade, and its creditAchieved is its
        // answers' all the same.
        request { "m1.expr" = "1" }
        act("a1", "submitAnswer")
        expect {
            "outer.creditAchieved" = 0.25,
            "s1.creditAchieved" = 0.5,
            "s1.creditAchievedForProgress" = 0.5,
        }
        request { "m2.expr" = "2" }
        act("a2", "submitAnswer")
        expect { "outer.creditAchieved" = 0.5 }
        request { "m3.expr" = "3" }
        act("a3", "submitAnswer")
        expect { "outer.creditAchieved" = 0.75, "c.numCompleted" = 2 }
        request { "m4.expr" = "4" }
        act("a4", "submitAnswer")
        expect { "outer.creditAchieved" = 1 }
    }

    case "a cascade in a cascade is held back as a step" {
        doenet r#"<section name="s" aggregateScores>
                    <cascade name="c">
                      <p name="first"><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></p>
                      <cascade name="inner">
                        <section name="x"><p name="xp"><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></p></section>
                        <section name="y"><p name="yp"><mathInput name="m3"/><answer name="a3" response="$m3">3</answer></p></section>
                      </cascade>
                    </cascade>
                  </section>"#;
        expect { "c.numCompleted" = 0 }
        request { "m1.expr" = "1" }
        act("a1", "submitAnswer")
        // Each of the three answers is scored, whatever is held back.
        expect { "c.numCompleted" = 1, "s.creditAchieved" = 1.0 / 3.0 }
        request { "m2.expr" = "2" }
        act("a2", "submitAnswer")
        expect { "inner.numCompleted" = 1, "s.creditAchieved" = 2.0 / 3.0 }
        request { "m3.expr" = "3" }
        act("a3", "submitAnswer")
        expect { "c.numCompleted" = 2, "s.creditAchieved" = 1 }
    }

    // A press submits the held-back answers too, so what it reports counts
    // them; a step's weight counts from the start where it aggregates.
    case "a check work over a cascade counts what is held back" {
        doenet r#"<section name="s" sectionWideCheckWork>
                    <cascade name="c">
                      <p><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></p>
                      <problem weight="3"><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></problem>
                    </cascade>
                  </section>"#;
        request { "m1.expr" = "1" }
        act("a1", "submitAnswer")
        expect {
            "s.creditAchieved" = 0.25, "s.creditAchievedForCheckWork" = 0.25,
            "s.justSubmitted" = 0, "c.numCompleted" = 1,
        }
    }

    case "sections keep their numbers as steps reveal" {
        doenet r#"<section name="s"><title>S</title>
                    <subsection name="a"><p><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></p></subsection>
                    <cascade name="c">
                      <subsection name="b"><p><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></p></subsection>
                      <cascadeMessage>Finish the subsection above.</cascadeMessage>
                      <subsection name="d"><p><mathInput name="m3"/><answer name="a3" response="$m3">3</answer></p></subsection>
                      <example name="x"><p>An example</p></example>
                    </cascade>
                    <subsection name="e"><p>5</p></subsection>
                  </section>
                  <p>$d.sectionNumber</p>"#;
        expect {
            "a.sectionNumber" = "1.1", "b.sectionNumber" = "1.2", "d.sectionNumber" = "1.3",
            "x.sectionNumber" = "1", "e.sectionNumber" = "1.4", "c.numCompleted" = 0,
        }
        request { "m2.expr" = "2" }
        act("a2", "submitAnswer")
        expect { "d.sectionNumber" = "1.3", "x.sectionNumber" = "1", "c.numCompleted" = 1 }
        request { "m3.expr" = "3" }
        act("a3", "submitAnswer")
        expect {
            "a.sectionNumber" = "1.1", "b.sectionNumber" = "1.2", "d.sectionNumber" = "1.3",
            "x.sectionNumber" = "1", "e.sectionNumber" = "1.4", "c.numCompleted" = 3,
        }
    }

    // The step after the repeat is reached once every step in it is.
    case "steps in a repeat follow its count" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <section name="a"/>
                  <cascade name="c">
                    <section name="b"/>
                    <repeatForSequence name="r" length="$n"><section name="p"><mathInput name="m"/><answer name="ans" response="$m">1</answer></section></repeatForSequence>
                    <cascade><section name="last"/></cascade>
                  </cascade>
                  <section name="d"/>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "c.numCompleted" = 1 }
        request { "n.expr" = "4" }
        expect { "b.sectionNumber" = "2", "last.sectionNumber" = "7", "d.sectionNumber" = "8", "c.numCompleted" = 1 }
        request { "n.expr" = "0" }
        expect { "b.sectionNumber" = "2", "last.sectionNumber" = "3", "d.sectionNumber" = "4", "c.numCompleted" = 2 }
        request { "n.expr" = "1" }
        expect { "b.sectionNumber" = "2", "last.sectionNumber" = "4", "d.sectionNumber" = "5", "c.numCompleted" = 1 }
        request { "r[1].p.m.expr" = "1" }
        act("r[1].p.ans", "submitAnswer")
        expect { "c.numCompleted" = 3 }
    }

    case "a step in an inactive case is no step" {
        doenet r#"<booleanInput name="on"><label>on</label></booleanInput>
                  <cascade name="c">
                    <section name="a"><p><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></p></section>
                    <conditionalContent condition="$on"><section name="b"><p><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></p></section></conditionalContent>
                    <section name="z"/>
                  </cascade>"#;
        request { "m1.expr" = "1" }
        act("a1", "submitAnswer")
        // Without b, z is the step after a.
        expect { "c.numCompleted" = 2 }
        request { "on.value" = 1 }
        expect { "c.numCompleted" = 1 }
    }

    case "a title in a cascade is warned of and is no step" {
        doenet r#"<cascade name="c">
                    <title>Steps</title>
                    <section name="s1"><p>a</p></section>
                    <section name="s2"><p>b</p></section>
                  </cascade>"#;
        expect { "c.numCompleted" = 2 }
        diagnostics["doenet-w0167"]
    }

    case "a copy of a cascade shares its count" {
        doenet r#"<cascade name="c"><section name="a"><p><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></p></section><section name="b"/></cascade>
                  <p>$c</p><cascade name="d" extend="$c"/>"#;
        expect { "c.numCompleted" = 0, "d.numCompleted" = 0 }
    }

    // A hand-graded answer (ADR 0098) earns nothing, and completes its
    // step once what it last submitted is not blank.
    case "a hand-graded step is complete once answered" {
        doenet r#"<cascade name="w">
                    <section name="s1"><p name="p"><answer name="ans">2</answer></p></section>
                    <section name="s2"><p name="p"><answer handGraded name="ans" type="text"/></p></section>
                    <section name="s3"><p name="p"><answer name="ans">-1</answer></p></section>
                  </cascade>"#;
        expect { "w.numCompleted" = 0 }
        request { "s1.p.ans[1].expr" = "2" }
        act("s1.p.ans", "submitAnswer")
        expect { "w.numCompleted" = 1 }
        request { "s2.p.ans[1].value" = "   " }
        act("s2.p.ans", "submitAnswer")
        expect { "w.numCompleted" = 1 }
        request { "s2.p.ans[1].value" = "because it is" }
        act("s2.p.ans", "submitAnswer")
        // Its score is untouched.
        expect { "w.numCompleted" = 2, "s2.creditAchieved" = 0 }
        request { "s3.p.ans[1].expr" = "-1" }
        act("s3.p.ans", "submitAnswer")
        expect { "w.numCompleted" = 3 }
        request { "s2.p.ans[1].value" = "" }
        act("s2.p.ans", "submitAnswer")
        expect { "w.numCompleted" = 1 }
    }

    // A box left alone is an answer as it stands.
    case "a hand-graded choice is answered once one is chosen, and a box at once" {
        doenet r#"<cascade name="w">
                    <section name="s1"><p name="p"><answer handGraded name="ans">
                      <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
                    </answer></p></section>
                    <section name="s2"><p name="p"><answer handGraded name="ans">
                      <booleanInput name="bi"/><award><boolean>true</boolean></award>
                    </answer></p></section>
                    <section name="s3"><p name="p"><answer name="ans">2</answer></p></section>
                  </cascade>"#;
        act("s1.p.ans", "submitAnswer")
        expect { "s1.p.ans.responseHasBeenSubmitted" = 1, "w.numCompleted" = 0 }
        request { "s1.p.ans.ci.selectedIndex" = 2 }
        act("s1.p.ans", "submitAnswer")
        expect { "w.numCompleted" = 1 }
        act("s2.p.ans", "submitAnswer")
        expect { "w.numCompleted" = 2, "s2.p.ans.creditAchieved" = 0 }
    }

    // ANSWERS-1.5 (amended by #2808): a cascade tracks its steps' progress and
    // does not change how the document is scored, so a step of two answers
    // counts as two answers; a step aggregates when its author says so.
    case "a cascade does not change scoring (ANSWERS-1.5)" {
        doenet r#"<section name="s" aggregateScores>
                    <cascade name="c" revealAll>
                      <section name="a"><answer name="x">1</answer><answer name="x2">3</answer></section>
                      <section name="b"><mathInput name="m2"/><answer name="y" response="$m2">2</answer></section>
                    </cascade>
                  </section>
                  <section name="t" aggregateScores>
                    <cascade revealAll>
                      <section name="a2" aggregateScores><answer name="z">1</answer><answer name="z2">3</answer></section>
                      <section name="b2"><mathInput name="m3"/><answer name="w" response="$m3">2</answer></section>
                    </cascade>
                  </section>"#;
        request { "m2.expr" = "2", "m3.expr" = "2" }
        act("y", "submitAnswer")
        act("w", "submitAnswer")
        expect { "s.creditAchieved" = 1.0 / 3.0, "t.creditAchieved" = 0.5 }
    }

    // A cascade passes its parent's asList through, as a page does; a
    // cascadeMessage is a <p>: its text, and the scoring of what is in it.
    case "a cascade's asList is its parent's; a cascadeMessage is a p" {
        doenet r#"<problems><cascade name="a"><problem/></cascade></problems><cascade name="b"><section/>
                  <cascadeMessage name="m">Keep <em>going</em></cascadeMessage></cascade>
                  <text name="t">$a.asList $b.asList|$m.text|$m.aggregateScores $m.creditAchieved $m.weight</text>"#;
        expect { "t.value" = "true false|Keep going|false 1 0" }
    }
}
