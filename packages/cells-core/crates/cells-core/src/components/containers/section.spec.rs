//! `<section>` and the other divisions: one counter among sibling
//! divisions of every tag, the parent's number by tag, the label that names
//! the title, and which divisions aggregate scores, as the current core's
//! `sectioning.test.ts`.

use crate::spec;

spec! {
    section;

    case "sections show their parent's number" {
        doenet r#"<section name="a"/><section name="b"><subsection name="c"/><subsection name="d" includeParentNumber="false"/></section>"#;
        expect {
            "a.number" = 1, "b.number" = 2, "c.number" = 1, "d.number" = 2,
            "c.includeParentNumber" = 1, "d.includeParentNumber" = 0,
            "a.label" = 0, "c.label" = 1,
        }
    }

    case "sections and titled blocks are numbered on two counters (PROPERTIES-2.2)" {
        doenet r#"<section name="a"/><example name="b"/><problem name="c"/><theorem name="d"/>
                  <definition name="e"/><note name="f"/><question name="g"/><activity name="h"/>
                  <section name="i"/>"#;
        expect {
            "a.number" = 1, "b.number" = 1, "c.number" = 2, "d.number" = 3,
            "e.number" = 4, "f.number" = 5, "g.number" = 6, "h.number" = 7,
            "i.number" = 2,
        }
    }

    case "each tag's label names its title" {
        doenet r#"<question name="q"/><activity name="a"/><definition name="d"/><note name="n"/>
                  <theorem name="t"/><paragraphs name="pa"/><objectives name="o"/>
                  <problem name="pr"><part name="p"/><task name="ta"/></problem>
                  <problems name="ps"/><exercises name="es"/>"#;
        expect {
            "q.label" = 6, "a.label" = 7, "d.label" = 8, "n.label" = 9,
            "t.label" = 10, "pa.label" = 11, "o.label" = 12, "p.label" = 13,
            "ta.label" = 14, "ps.label" = 15, "es.label" = 16,
        }
    }

    case "boxed is the renderer's" {
        doenet r#"<section name="s" boxed><title>Boxed</title></section><objectives name="o" boxed="false"/>"#;
        expect { "s.number" = 1, "o.number" = 1 }
    }

    // As written, else its cascade's `boxAll`, else on for an objectives
    // alone, an aside's and a proof's too; a copy's is its referent's
    // (#107). Planned only where read
    // (ADR 0127).
    case "boxed reads back" {
        doenet r#"<section name="s" boxed/><objectives name="o"/><objectives name="o2" boxed="false"/>
                  <definition name="d"/><note name="n"/><activity name="a"/>
                  <boolean name="b">true</boolean><note name="n2" boxed="$b"/><note name="n3" copy="$n2"/>
                  <cascade boxAll><section name="c1"/><objectives name="c2" boxed="false"/></cascade>
                  <cascade boxAll="false"><objectives name="c3"/></cascade>
                  <aside name="as"/><proof name="pr" boxed/><cascade boxAll><aside name="as2"/><proof name="pr2"/></cascade>
                  <p>$s.boxed $o.boxed $o2.boxed $d.boxed $n.boxed $a.boxed $n2.boxed $n3.boxed $c1.boxed $c2.boxed $c3.boxed</p>
                  <p>$as.boxed $pr.boxed $as2.boxed $pr2.boxed</p>"#;
        expect {
            "s.boxed" = 1, "o.boxed" = 1, "o2.boxed" = 0, "d.boxed" = 0, "n.boxed" = 0,
            "a.boxed" = 0, "n2.boxed" = 1, "n3.boxed" = 1, "c1.boxed" = 1, "c2.boxed" = 0,
            "c3.boxed" = 0, "as.boxed" = 0, "pr.boxed" = 1, "as2.boxed" = 1, "pr2.boxed" = 1,
        }
    }

    case "a division given by its type" {
        doenet r#"<division name="t" type="theorem"/><division name="s" type="section"/>"#;
        expect { "t.label" = 10, "s.label" = 0, "t.number" = 1, "s.number" = 1 }
    }

    case "only a section shows its parent's number by default" {
        doenet r#"<section name="s">
                    <theorem name="t"/><definition name="d"/><note name="n"/>
                    <paragraphs name="pa"/><objectives name="o"/><question name="q"/>
                    <theorem name="t2" includeParentNumber/>
                  </section>"#;
        expect {
            "t.includeParentNumber" = 0, "d.includeParentNumber" = 0,
            "n.includeParentNumber" = 0, "pa.includeParentNumber" = 0,
            "o.includeParentNumber" = 0, "q.includeParentNumber" = 0,
            "t2.includeParentNumber" = 1,
            "t.number" = 1, "d.number" = 2, "n.number" = 3, "pa.number" = 1,
            "o.number" = 4, "q.number" = 5, "t2.number" = 6,
        }
    }

    case "questions and activities aggregate scores; theorems do not" {
        doenet r#"<question name="q"><answer>x</answer></question>
                  <activity name="a"><answer>y</answer></activity>
                  <theorem name="t"/><definition name="d"/>
                  <question name="q2" aggregateScores="false"/>"#;
        expect {
            "q.aggregateScores" = 1, "a.aggregateScores" = 1,
            "t.aggregateScores" = 0, "d.aggregateScores" = 0,
            "q2.aggregateScores" = 0,
            "q.creditAchieved" = 0, "q.percentCreditAchieved" = 0,
        }
    }

    case "problems and exercises are numbered among the divisions, their problems among themselves" {
        doenet r#"<section name="intro"/>
                  <problems name="set"><problem name="first"/><problem name="second"/></problems>
                  <exercises name="more"/>
                  <section name="outro"/>"#;
        expect {
            "intro.number" = 1, "set.number" = 2, "more.number" = 3, "outro.number" = 4,
            "first.number" = 1, "second.number" = 2,
        }
    }

    case "problems and exercises take includeParentNumber" {
        doenet r#"<section name="first"/>
                  <section name="second">
                    <problems name="drill" includeParentNumber><problem/></problems>
                    <exercises name="more" includeParentNumber><exercise/></exercises>
                    <subsection name="after"/>
                  </section>"#;
        expect {
            "drill.number" = 1, "drill.includeParentNumber" = 1,
            "more.number" = 2, "more.includeParentNumber" = 1,
            "after.number" = 3,
        }
    }

    case "the parts of a problem count from 1" {
        doenet r#"<problem name="p1"><part name="a"/><part name="b"/></problem>
                  <problem name="p2"><task name="c"/><task name="d"/><task name="e"/></problem>"#;
        expect {
            "p1.number" = 1, "p2.number" = 2,
            "a.number" = 1, "b.number" = 2,
            "c.number" = 1, "d.number" = 2, "e.number" = 3,
            "a.includeParentNumber" = 0,
        }
    }

    case "a part is a list item, and a problems' problems are its list's" {
        doenet r#"<problem name="p"><part name="a"/><proof><p>Clear.</p></proof><part name="b"/></problem>
                  <problems name="ps"><problem name="q"/></problems>
                  <exercises name="es" displayWithCommas="false"/>"#;
        expect {
            "a.listItem" = 1, "p.listItem" = 0, "q.listItem" = 0,
            "ps.asList" = 1, "es.asList" = 0, "p.asList" = 0,
            "a.number" = 1, "b.number" = 3, "q.number" = 1,
        }
    }

    case "a section inside a div is numbered among the sections around it" {
        doenet r#"<section name="a"/><div><section name="b"/></div><section name="c"/>"#;
        expect { "a.number" = 1, "b.number" = 2, "c.number" = 3 }
    }

    // The scenarios of `sectioning.test.ts`, "divisions are numbered
    // through the containers that show no number", and `cascade.test.ts`
    // (the parts of a problem), without the `<cascade>`s.
    case "a subsection inside a div continues the subsections around it" {
        doenet r#"<section name="s"><title>S</title>
                    <subsection name="a"><title>A</title></subsection>
                    <div><subsection name="b"><title>B</title></subsection></div>
                    <subsection name="c"><title>C</title></subsection>
                  </section>"#;
        expect {
            "s.sectionNumber" = "1", "a.sectionNumber" = "1.1",
            "b.sectionNumber" = "1.2", "c.sectionNumber" = "1.3",
        }
    }

    case "nested divs and divs back to back are one sequence" {
        doenet r#"<section name="a"/>
                  <div>
                    <section name="b"/>
                    <div><section name="c"/><div><section name="d"/></div></div>
                    <section name="e"/>
                  </div>
                  <div><section name="f"/><section name="g"/></div>
                  <group><section name="h"/></group>
                  <section name="i"/>"#;
        expect {
            "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3",
            "d.sectionNumber" = "4", "e.sectionNumber" = "5", "f.sectionNumber" = "6",
            "g.sectionNumber" = "7", "h.sectionNumber" = "8", "i.sectionNumber" = "9",
        }
    }

    case "titled blocks share one sequence through a div" {
        doenet r#"<section name="a"/>
                  <div><example name="b"/><problem name="c"/><aside name="d"/></div>
                  <theorem name="e"/>"#;
        expect {
            "a.sectionNumber" = "1", "b.sectionNumber" = "1", "c.sectionNumber" = "2",
            "d.number" = 3, "e.sectionNumber" = "4",
        }
    }

    case "a division inside a div takes the enclosing section's number" {
        doenet r#"<section name="first"/>
                  <section name="second">
                    <subsection name="a"/>
                    <div><subsection name="b"/><div><subsection name="c" includeParentNumber="false"/></div></div>
                    <subsection name="d"/>
                  </section>"#;
        expect {
            "second.sectionNumber" = "2", "a.sectionNumber" = "2.1", "b.sectionNumber" = "2.2",
            "c.sectionNumber" = "3", "d.sectionNumber" = "2.4",
        }
    }

    case "a proof inside a div bounds the sequence" {
        doenet r#"<section name="s">
                    <subsection name="a"/>
                    <div>
                      <proof startOpen><subsection name="inProof" includeParentNumber="false"/></proof>
                      <subsection name="b"/>
                    </div>
                  </section>"#;
        expect { "a.sectionNumber" = "1.1", "inProof.sectionNumber" = "1", "b.sectionNumber" = "1.2" }
    }

    case "a statement, an introduction and a conclusion pass the divisions through" {
        doenet r#"<problem name="p">
                    <statement><subsection name="a"/></statement>
                    <subsection name="b"/>
                  </problem>
                  <section name="s">
                    <introduction><subsection name="c"/></introduction>
                    <subsection name="d"/>
                    <conclusion><subsection name="e"/></conclusion>
                  </section>"#;
        expect {
            "p.sectionNumber" = "1", "a.sectionNumber" = "1.1", "b.sectionNumber" = "1.2",
            "s.sectionNumber" = "1", "c.sectionNumber" = "1.1", "d.sectionNumber" = "1.2",
            "e.sectionNumber" = "1.3",
        }
    }

    case "a block that is no div bounds the sequence" {
        doenet r#"<section name="s">
                    <subsection name="a"/>
                    <blockQuote><subsection name="x"/><div><subsection name="y"/></div></blockQuote>
                    <subsection name="b"/>
                  </section>"#;
        expect {
            "a.sectionNumber" = "1.1", "x.sectionNumber" = "1.1",
            "y.sectionNumber" = "1.2", "b.sectionNumber" = "1.2",
        }
    }

    // A proof and an aside take a place among the list items; the parts
    // take one among the titled blocks too, not among the sections, so the
    // aside is the third block and the subsection the first section, as in
    // the current core (#4091).
    case "the parts of a problem are its list items" {
        doenet r#"<problem name="p">
                    <part name="a"/>
                    <proof><p>Clear.</p></proof>
                    <part name="b"/>
                    <aside name="c"/>
                    <part name="d"/>
                    <subsection name="e" includeParentNumber="false"/>
                  </problem>"#;
        expect {
            "a.sectionNumber" = "1", "b.sectionNumber" = "3", "c.number" = 3,
            "d.sectionNumber" = "5", "e.sectionNumber" = "1",
        }
    }

    case "a part inside a div is counted among the div's children" {
        doenet r#"<problem name="p">
                    <part name="a"/>
                    <div><part name="b"/><part name="c"/></div>
                    <part name="d"/>
                  </problem>"#;
        expect {
            "a.sectionNumber" = "1", "b.sectionNumber" = "1",
            "c.sectionNumber" = "2", "d.sectionNumber" = "2",
        }
    }

    case "a part shows no parent number" {
        doenet r#"<section name="s"><part name="a" includeParentNumber/><subsection name="b"/></section>"#;
        expect { "a.sectionNumber" = "1", "b.sectionNumber" = "1.1" }
    }

    // #4091: parts and tasks in no problem.
    case "a section after loose parts is the first, and a problem after them follows them" {
        doenet r#"<part name="a"/><problem name="b"/><task name="c"/>
                  <section name="s"><part name="d"/><example name="e"/></section><problem name="q"/>"#;
        expect {
            "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3",
            "s.sectionNumber" = "1", "d.sectionNumber" = "1", "e.sectionNumber" = "2", "q.sectionNumber" = "4",
        }
    }

    case "a list of sections and blocks keeps the counters around it" {
        doenet r#"<section name="s" asList><section name="a"/><part name="b"/><problem name="c"/></section><problem name="d"/>"#;
        expect { "s.sectionNumber" = "1", "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3", "d.sectionNumber" = "1" }
    }

    case "the problems of a problems are its list items" {
        doenet r#"<section name="s">
                    <subsection name="s1"/>
                    <problems name="ps">
                      <problem name="p1"/>
                      <proof><p>Clear.</p></proof>
                      <group><problem name="p2"/></group>
                      <subsection name="p3"/>
                    </problems>
                    <subsection name="s2"/>
                  </section>"#;
        expect {
            "s1.sectionNumber" = "1.1", "ps.sectionNumber" = "2", "p1.sectionNumber" = "1",
            "p2.sectionNumber" = "3", "p3.sectionNumber" = "4", "s2.sectionNumber" = "1.3",
        }
    }

    case "a problems not as a list numbers its problems as divisions" {
        doenet r#"<problems name="ps" displayWithCommas="false">
                    <problem name="p1"/>
                    <proof><p>Clear.</p></proof>
                    <problem name="p2"/>
                  </problems>"#;
        expect { "p1.sectionNumber" = "1", "p2.sectionNumber" = "2" }
    }

    // `sectioning.test.ts`, "numbers follow a count of divisions that
    // changes at runtime", without its cascade.
    case "numbers follow a count of divisions that changes at runtime" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <booleanInput name="show" prefill="true"><label>show</label></booleanInput>
                  <section name="a"/>
                  <div>
                    <repeatForSequence name="r" length="$n"><section name="p"/></repeatForSequence>
                  </div>
                  <section name="b"/>
                  <div><conditionalContent name="cc" condition="$show"><section name="shown"/></conditionalContent></div>
                  <section name="c"/>
                  <repeatForSequence name="s" length="$n"><section name="q"/></repeatForSequence>
                  <div><section name="d"/></div>"#;
        diagnostics["cells-parameter-may-empty", "cells-parameter-may-empty"]
        expect {
            "a.sectionNumber" = "1", "r[2].p.sectionNumber" = "3", "b.sectionNumber" = "4",
            "cc.shown.sectionNumber" = "5", "c.sectionNumber" = "6", "s[2].q.sectionNumber" = "8",
            "d.sectionNumber" = "9",
        }
        request { "n.expr" = "3" }
        expect {
            "a.sectionNumber" = "1", "r[3].p.sectionNumber" = "4", "b.sectionNumber" = "5",
            "cc.shown.sectionNumber" = "6", "c.sectionNumber" = "7", "s[3].q.sectionNumber" = "10",
            "d.sectionNumber" = "11",
        }
        request { "show.value" = 0 }
        expect {
            "r[3].p.sectionNumber" = "4", "b.sectionNumber" = "5", "c.sectionNumber" = "6",
            "s[3].q.sectionNumber" = "9", "d.sectionNumber" = "10",
        }
        request { "n.expr" = "0" }
        expect { "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3", "d.sectionNumber" = "4" }
        request { "n.expr" = "1", "show.value" = 1 }
        expect {
            "r[1].p.sectionNumber" = "2", "b.sectionNumber" = "3", "cc.shown.sectionNumber" = "4",
            "c.sectionNumber" = "5", "s[1].q.sectionNumber" = "6", "d.sectionNumber" = "7",
        }
    }

    case "parts follow a count that changes at runtime" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <booleanInput name="show" prefill="true"><label>show</label></booleanInput>
                  <problem name="p">
                    <conditionalContent condition="$show"><proof><p>Clear.</p></proof></conditionalContent>
                    <repeatForSequence name="r" length="$n"><part name="q"/></repeatForSequence>
                    <part name="last"/>
                  </problem>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "last.sectionNumber" = "4", "r[2].q.sectionNumber" = "3" }
        request { "n.expr" = "3", "show.value" = 0 }
        expect { "last.sectionNumber" = "4", "r[3].q.sectionNumber" = "3" }
        request { "n.expr" = "0", "show.value" = 1 }
        expect { "last.sectionNumber" = "2" }
        request { "n.expr" = "1", "show.value" = 0 }
        expect { "last.sectionNumber" = "2", "r[1].q.sectionNumber" = "1" }
    }

    // `sectioning.test.ts`, "copy and overwrite title".
    case "a title and a number read as values, and a copy overwrites the title" {
        doenet r#"<section includeAutoName includeAutoNumber name="sec">
                    <title>A title</title>
                    <p>Hello</p>
                  </section>
                  <section includeAutoName includeAutoNumber name="revised" extend="$sec">
                    <title>A better title</title>
                    <p>Good day!</p>
                  </section>
                  <p><text extend="$sec.title"/>; <text extend="$revised.title"/>; <text extend="$sec.sectionNumber"/>; <text extend="$revised.sectionNumber"/></p>"#;
        expect {
            "sec.title" = "A title", "revised.title" = "A better title",
            "sec.sectionNumber" = "1", "revised.sectionNumber" = "2",
        }
    }

    // `sectioning.test.ts`, "Auto naming of section titles".
    case "an automatic title is the word and the full number" {
        doenet r#"<section name="a">
                    <section name="b">
                      <section name="c"/>
                      <section name="d" includeParentNumber="false"><section name="e"/></section>
                    </section>
                    <problem name="f"/>
                    <section name="g" noAutoTitle/>
                    <section name="h" includeAutoNumberIfNoTitle="false"/>
                    <section name="i" includeAutoNameIfNoTitle="false"/>
                  </section>
                  <problems name="ps" renameTo="Tasks">
                    <problem name="j"/>
                    <problem name="k"><part name="l"/><part name="m"/></problem>
                  </problems>"#;
        expect {
            "a.sectionNumber" = "1", "a.title" = "Section 1",
            "b.sectionNumber" = "1.1", "b.title" = "Section 1.1",
            "c.sectionNumber" = "1.1.1", "c.title" = "Section 1.1.1",
            "d.sectionNumber" = "2", "d.title" = "Section 2",
            "e.sectionNumber" = "2.1", "e.title" = "Section 2.1",
            // A problem shows no parent's number.
            "f.sectionNumber" = "1", "f.title" = "Problem 1",
            "g.sectionNumber" = "1.2", "g.title" = "",
            "h.sectionNumber" = "1.3", "h.title" = "Section",
            "i.sectionNumber" = "1.4", "i.title" = "1.4",
            "ps.sectionNumber" = "2", "ps.title" = "Tasks 2",
            // Items of the list, and parts, show no parent's number.
            "j.sectionNumber" = "1", "j.title" = "Problem 1",
            "k.sectionNumber" = "2", "k.title" = "Problem 2",
            "m.sectionNumber" = "2", "m.title" = "Part 2",
        }
    }

    case "a title and a number follow counts that change at runtime" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <booleanInput name="show" prefill="true"><label>show</label></booleanInput>
                  <section name="a"/>
                  <conditionalContent name="cc" condition="$show"><section name="shown"/></conditionalContent>
                  <section name="s">
                    <repeatForSequence name="r" length="$n">
                      <section name="p"><p>$p.title</p></section>
                    </repeatForSequence>
                    <section name="last"/>
                  </section>"#;
        diagnostics["cells-parameter-may-empty"]
        expect {
            "s.sectionNumber" = "3", "s.title" = "Section 3", "last.sectionNumber" = "3.3",
            "r[1].p.sectionNumber" = "3.1", "r[2].p.title" = "Section 3.2",
        }
        request { "n.expr" = "3" }
        expect { "last.sectionNumber" = "3.4", "r[3].p.title" = "Section 3.3" }
        request { "show.value" = 0 }
        expect {
            "s.sectionNumber" = "2", "s.title" = "Section 2", "last.sectionNumber" = "2.4",
            "r[3].p.sectionNumber" = "2.3", "r[1].p.title" = "Section 2.1",
        }
        request { "n.expr" = "0" }
        expect { "s.title" = "Section 2", "last.sectionNumber" = "2.1" }
        request { "n.expr" = "1", "show.value" = 1 }
        expect {
            "s.title" = "Section 3", "last.sectionNumber" = "3.2",
            "r[1].p.sectionNumber" = "3.1", "r[1].p.title" = "Section 3.1",
        }
    }

    // `sectioning.test.ts`, `test_auto_naming` (shape).
    case "nested sections number through their parents" {
        doenet r#"<section name="s1"/>
                  <section name="s2">
                    <section name="s21"><section name="s211"/></section>
                    <section name="s22" includeParentNumber="false"/>
                    <subsection name="s23"/>
                  </section>"#;
        expect {
            "s1.sectionNumber" = "1", "s2.sectionNumber" = "2", "s21.sectionNumber" = "2.1",
            "s211.sectionNumber" = "2.1.1", "s22.sectionNumber" = "2", "s23.sectionNumber" = "2.3",
            "s21.title" = "Section 2.1",
        }
    }

    // `sectioning.test.ts`:911.
    case "problems, exercises and examples share one counter" {
        doenet r#"<section name="s1"><problem name="a"/><exercise name="b"/><example name="c"/><problem name="d"/><exercise name="e"/><example name="f"/></section>"#;
        expect {
            "a.title" = "Problem 1", "b.title" = "Exercise 2", "c.title" = "Example 3",
            "d.title" = "Problem 4", "e.title" = "Exercise 5", "f.title" = "Example 6",
        }
    }

    // `sectioning.test.ts`:2495, with the words of `sectionWords.js`.
    case "every division names its title by its tag" {
        doenet r#"<section name="s"><title>S</title>
                    <question name="a"/><activity name="b"/><definition name="c"/><note name="d"/>
                    <theorem name="e"/><proof name="pf"><p>Clear.</p></proof>
                    <paragraphs name="f"/><objectives name="g"/>
                    <introduction><subsection name="h"/></introduction>
                    <problems name="i"><problem name="i1"><part name="j"/><task name="k"/></problem></problems>
                    <exercises name="l"/>
                  </section>"#;
        expect {
            "a.title" = "Question 1", "b.title" = "Activity 2", "c.title" = "Definition 3",
            "d.title" = "Note 4", "e.title" = "Theorem 5", "f.title" = "Paragraphs 1",
            "g.title" = "Objectives 6", "h.title" = "Section 1.2", "i.title" = "Problems 3",
            "j.title" = "Part 1", "k.title" = "Task 2", "l.title" = "Exercises 4",
            "i1.title" = "Problem 1",
        }
    }

    case "sections in inactive cases take no number" {
        doenet r#"<numberInput name="n" value="1"><label>n</label></numberInput>
                  <section name="intro"/>
                  <conditionalContent name="cc">
                    <case condition="$n = 1"><section name="one"/></case>
                    <case condition="$n = 2"><section name="two"/><section name="three"/></case>
                  </conditionalContent>
                  <group><section name="last"><subsection name="sub"/></section></group>"#;
        expect {
            "intro.sectionNumber" = "1", "cc.one.sectionNumber" = "2",
            "last.sectionNumber" = "3", "sub.sectionNumber" = "3.1",
        }
        request { "n.value" = 2 }
        expect {
            "cc.two.sectionNumber" = "2", "cc.three.sectionNumber" = "3",
            "last.sectionNumber" = "4", "sub.sectionNumber" = "4.1",
        }
        // No case active: no jump.
        request { "n.value" = 0 }
        expect { "last.sectionNumber" = "2" }
    }

    case "hidden sections keep their number" {
        doenet r#"<section name="a"/><conditionalContent hide="true"><case condition="true"><section name="b"/></case></conditionalContent><section name="c"/>"#;
        expect { "c.sectionNumber" = "3" }
    }

    case "repeated sections number in order" {
        doenet r#"<section name="a"/><repeatForSequence name="r" length="3"><section name="s"/></repeatForSequence>"#;
        expect { "r[3].s.sectionNumber" = "4" }
    }

    // `sectioning.test.ts`:289 (shape): sec2 aggregates; sec22 does not,
    // so its answer and aggregating subsection count directly in sec2.
    // Its creditAchieved is theirs all the same (ANSWERS-1.5).
    case "sections aggregate only when asked and are transparent otherwise" {
        doenet r#"<document name="doc">
                    <mathInput name="m1"/><answer name="a1" response="$m1">1</answer>
                    <section name="sec1" aggregateScores>
                      <mathInput name="m2"/><answer name="a2" response="$m2">2</answer>
                      <mathInput name="m3"/><answer name="a3" response="$m3" weight="2">3</answer>
                    </section>
                    <section name="sec2" aggregateScores>
                      <mathInput name="m4"/><answer name="a4" response="$m4">4</answer>
                      <section name="sec21" aggregateScores weight="3">
                        <mathInput name="m5"/><answer name="a5" response="$m5">5</answer>
                      </section>
                      <section name="sec22">
                        <mathInput name="m6"/><answer name="a6" response="$m6">6</answer>
                        <subsection name="sec221" aggregateScores><mathInput name="m7"/><answer name="a7" response="$m7">7</answer></subsection>
                      </section>
                    </section>
                  </document>"#;
        expect { "sec22.creditAchieved" = 0 }
        request { "m3.expr" = "3" }
        act("a3", "submitAnswer")
        expect { "sec1.creditAchieved" = 2.0 / 3.0 }
        // sec2 = (a4 + 3 sec21 + a6 + sec221) / 6
        request { "m5.expr" = "5" }
        act("a5", "submitAnswer")
        expect { "sec2.creditAchieved" = 3.0 / 6.0 }
        request { "m6.expr" = "6" }
        act("a6", "submitAnswer")
        expect { "sec2.creditAchieved" = 4.0 / 6.0, "sec22.creditAchieved" = 0.5 }
        // document = (a1 + sec1 + sec2) / 3
        expect { "doc.creditAchieved" = (2.0 / 3.0 + 4.0 / 6.0) / 3.0 }
    }

    // The paginator test's problem 1: one answer in a two-case choice, and
    // two single-case choices, so two answers are active at a time.
    case "inactive answers do not count" {
        doenet r#"<document name="doc">
                    <numberInput name="n" value="1"/>
                    <problem name="pr">
                      <conditionalContent name="cc">
                        <case condition="$n = 1"><mathInput name="mx"/><answer name="ax" response="$mx">x</answer></case>
                        <case condition="$n = 2"><mathInput name="my"/><answer name="ay" response="$my">y</answer></case>
                      </conditionalContent>
                      <conditionalContent condition="$n = 1"><mathInput name="m2x"/><answer name="a2x" response="$m2x">2x</answer></conditionalContent>
                      <conditionalContent condition="$n = 2"><mathInput name="m2y"/><answer name="a2y" response="$m2y">2y</answer></conditionalContent>
                    </problem>
                  </document>"#;
        expect { "pr.creditAchieved" = 0 }
        request { "mx.expr" = "x" }
        act("pr.cc.ax", "submitAnswer")
        expect { "pr.creditAchieved" = 0.5 }
        request { "n.value" = 2 }
        expect { "pr.creditAchieved" = 0 }
        request { "my.expr" = "y" }
        act("pr.cc.ay", "submitAnswer")
        expect { "pr.creditAchieved" = 0.5 }
        // Nothing active: no weight, so full credit, as for an empty problem.
        request { "n.value" = 3 }
        expect { "pr.creditAchieved" = 1 }
        // Deviation from the current core, which recreates a case's
        // answers: a case that returns keeps what was submitted (ADR 0009).
        request { "n.value" = 1 }
        expect { "pr.creditAchieved" = 0.5, "doc.creditAchieved" = 0.5 }
    }

    // While it does not aggregate, what it holds counts on its own, and
    // the section weighs nothing (ANSWERS-1.5, #3010).
    case "aggregateScores by a reference follows it, nested and in a case" {
        doenet r#"<booleanInput name="on"/><booleanInput name="in"/><booleanInput name="there" prefill="true"/>
                  <problem name="pr">
                    <conditionalContent name="cc" condition="$there"><section name="s" weight="3" aggregateScores="$on">
                      <aside name="t" weight="5" aggregateScores="$in">
                        <answer name="a"><mathInput name="m"/>x</answer><answer>y</answer>
                      </aside>
                      <answer>w</answer>
                    </section></conditionalContent>
                    <answer>z</answer>
                  </problem>"#;
        diagnostics ["doenet-w0254", "doenet-w0254"]
        request { "pr.cc.s.t.m.expr" = "x" }
        act("pr.cc.s.t.a", "submitAnswer")
        // One answer of four.
        expect { "pr.creditAchieved" = 0.25, "pr.cc.s.weight" = 0, "pr.cc.s.t.weight" = 0 }
        // One of the section's three, which weighs 3 beside the answer's 1.
        request { "on.value" = 1 }
        expect { "pr.creditAchieved" = 0.25, "pr.cc.s.weight" = 3,
                 "pr.cc.s.creditAchieved" = 0.3333333333333333 }
        // Half of the aside's 5, of 6, times 3 of 4.
        request { "in.value" = 1 }
        expect { "pr.creditAchieved" = 0.3125, "pr.cc.s.t.weight" = 5, "pr.cc.s.aggregateScores" = 1 }
        // Half of the aside's 5, of 7.
        request { "on.value" = 0 }
        expect { "pr.creditAchieved" = 0.35714285714285715, "pr.cc.s.weight" = 0 }
        request { "there.value" = 0 }
        expect { "pr.creditAchieved" = 0 }
    }

    // A weight the DoenetML leaves unused is a warning, whatever a
    // reference to it says it with; one an input decides is not.
    case "an extend of a section takes its aggregateScores by a reference" {
        doenet r#"<booleanInput name="on"/><section name="s" weight="3" aggregateScores="$on"><answer>x</answer></section>
                  <section name="u" extend="$s"/><section name="w" extend="$s" weight="2"/>"#;
        diagnostics ["doenet-w0254"]
        expect { "u.weight" = 0, "w.weight" = 0 }
        request { "on.value" = 1 }
        expect { "u.weight" = 3, "w.weight" = 2, "u.aggregateScores" = 1 }
    }

    case "a weight unused by an aggregateScores that references a fixed false" {
        doenet r#"<setup><boolean name="b">false</boolean></setup><booleanInput name="i"/>
                  <section aggregateScores="$b" weight="2"/><p aggregateScores="$b" weight="2"/>
                  <section aggregateScores="$i" weight="2"/><section aggregateScores="$b"/>"#;
        diagnostics["doenet-w0254", "doenet-w0254", "doenet-w0254"]
    }

    // Whether its heading bar shows credit: its own, else the nearest
    // section's around it; what its check-work button says; an aside's
    // own number.
    case "a section's completedColorRequiresCredit, submitLabel and an aside's ownNumber" {
        doenet r#"<section name="s" completedColorRequiresCredit><problem name="p" isDistractor/><aside name="a"/><proof name="pr"/></section>
                  <section name="t"><cascade name="c"/></section><div name="d" submitLabel="Go"/><introduction name="i"/>
                  <text name="x">$s.completedColorRequiresCredit $p.completedColorRequiresCredit $a.completedColorRequiresCredit $pr.completedColorRequiresCredit $t.completedColorRequiresCredit $c.completedColorRequiresCredit|$d.submitLabel|$i.submitLabel|$a.submitLabel|$a.ownNumber</text>"#;
        expect { "x.value" = "true true true true false false|Go|Check Work|Check Work|2" }
        diagnostics []
    }

    // `renameTo` on a tag that isn't a list of divisions is an error at
    // the attribute, and the division is made without it, numbered and
    // titled as if not written (DIAGNOSTICS-2.8, CORE-REQUESTS row 179).
    case "renameTo on a section or a problem is an error, and the division is made without it" {
        doenet r#"<section name="s" renameTo="L"><p>a</p></section><problem name="pr" renameTo="L"><p>b</p></problem>
                  <text name="x">$s.title|$pr.title</text>"#;
        expect { "s.number" = 1, "pr.number" = 1, "x.value" = "Section 1|Problem 1" }
        diagnostics ["cells-unsupported", "cells-unsupported"]
    }

    // An `aggregateScores="false"` on an extend or a copy of a section with
    // section-wide check work does nothing: a warning at it (#5048). One
    // the source writes, beside a `sectionWideCheckWork` on the extend,
    // is no warning: the spec doesn't settle it.
    case "aggregateScores false on an extend or a copy of a section with section-wide check work is a warning" {
        doenet r#"<section name="s" sectionWideCheckWork><answer>2</answer></section>
                  <section name="t" extend="$s" aggregateScores="false"/><section name="u" copy="$s" aggregateScores="false"/>
                  <section name="s2" aggregateScores="false"><answer>2</answer></section><section name="t2" extend="$s2" sectionWideCheckWork/>"#;
        diagnostics["doenet-w0272", "doenet-w0272"]
        expect { "t.aggregateScores" = 1 }
    }
}
