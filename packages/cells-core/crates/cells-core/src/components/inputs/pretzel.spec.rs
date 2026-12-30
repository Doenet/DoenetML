//! `<pretzel>`: the order its problems are shown in, whose answer each
//! shows, the credit of a student's numbering and what a submit takes, as
//! the current core's `pretzel.test.ts`.

use crate::spec;

spec! {
    pretzel;

    case "a numbering consistent up to an offset earns full credit, once submitted" {
        doenet r#"<pretzel name="p">
  <problem name="q1"><statement>What is 1+1?</statement><answer>2</answer></problem>
  <problem name="q2"><statement>What is 1+2?</statement><answer>3</answer></problem>
  <problem name="q3"><statement>What is 1+3?</statement><answer>4</answer></problem>
</pretzel>"#;
        expect {
            "p.numProblems" = 3, "p.mode" = "pretzel", "p.maxNumColumns" = 2,
            "p.creditAchievedIfSubmit" = 0, "p.credit" = 0, "p.creditAchieved" = 0,
            "p.numSubmissions" = 0, "p.numAttemptsLeft" = f64::INFINITY,
            "p.disabled" = 0, "p.handGraded" = 0, "p.responded" = 0,
        }
        request { "q1[1].value" = "1" }
        request { "q2[1].value" = "2" }
        expect { "p.creditAchievedIfSubmit" = 0 }
        request { "q3[1].value" = "3" }
        expect { "p.creditAchievedIfSubmit" = 1, "p.credit" = 0, "q3.response" = "3" }
        act("p", "submitAnswer")
        expect {
            "p.credit" = 1, "p.numSubmissions" = 1, "p.justSubmitted" = 1,
            "p.responseHasBeenSubmitted" = 1, "p.responded" = 1,
            "p.numIncorrectSubmissions" = 0,
        }
        // A change of a response clears `justSubmitted`.
        request { "q1[1].value" = " 12 " }
        expect { "p.justSubmitted" = 0, "p.credit" = 1, "p.creditAchievedIfSubmit" = 0 }
        request { "q2[1].value" = "13" }
        request { "q3[1].value" = "11" }
        expect { "p.creditAchievedIfSubmit" = 1 }
        request { "q3[1].value" = "3" }
        act("p", "submitAnswer")
        expect { "p.credit" = 0, "p.numSubmissions" = 2, "p.numIncorrectSubmissions" = 1 }
        // Not a whole number.
        request { "q3[1].value" = "1.5" }
        expect { "p.creditAchievedIfSubmit" = 0 }
    }

    case "a distractor is marked x, in any case" {
        doenet r#"<pretzel name="p">
  <problem name="q1"><statement>a</statement><answer>2</answer></problem>
  <problem name="d" isDistractor><statement>b</statement><answer>6</answer></problem>
  <problem name="q2"><statement>c</statement><answer>3</answer></problem>
</pretzel>"#;
        expect { "q1.isDistractor" = 0, "d.isDistractor" = 1 }
        request { "q1[1].value" = "1" }
        request { "q2[1].value" = "2" }
        expect { "p.creditAchievedIfSubmit" = 0 }
        request { "d[1].value" = "X" }
        expect { "p.creditAchievedIfSubmit" = 1 }
        request { "d[1].value" = "2" }
        expect { "p.creditAchievedIfSubmit" = 0 }
        request { "d[1].value" = " x" }
        // The problems after the distractor are numbered as if it were not
        // there.
        request { "q2[1].value" = "3" }
        expect { "p.creditAchievedIfSubmit" = 0 }
    }

    case "a pretzel of distractors alone needs every one marked x" {
        doenet r#"<pretzel name="p">
  <problem name="a" isDistractor><statement>1</statement><answer>one</answer></problem>
  <problem name="b" isDistractor><statement>2</statement><answer>two</answer></problem>
</pretzel>"#;
        request { "a[1].value" = "x" }
        expect { "p.creditAchievedIfSubmit" = 0 }
        request { "b[1].value" = "X" }
        expect { "p.creditAchievedIfSubmit" = 1 }
        request { "b[1].value" = "9" }
        expect { "p.creditAchievedIfSubmit" = 0 }
    }

    case "a circuit keeps the first problem first, its box holding 1, and steps by one" {
        doenet r#"<pretzel name="p" mode="circuit">
  <problem name="q1"><statement>a</statement><answer>2</answer></problem>
  <problem name="q2"><statement>b</statement><answer>3</answer></problem>
</pretzel>
<text name="cur1">$p.currentResponses[1]</text>
<text name="cur2">$p.currentResponses[2]</text>
<text name="sub2">$p.submittedResponses[2]</text>"#;
        expect {
            "p.mode" = "circuit", "p.problemOrder" = [1, 2], "p.answerProblems" = [2, 1],
            "q1.response" = "1", "q1[1].disabled" = 1, "q2[1].disabled" = 0,
            "cur1.value" = "1", "cur2.value" = "", "sub2.value" = "＿",
        }
        request { "q2[1].value" = "2" }
        expect { "p.creditAchievedIfSubmit" = 1, "cur2.value" = "2" }
        act("p", "submitAnswer")
        expect { "sub2.value" = "2", "p.credit" = 1 }
        // Its first response is 1: its box is disabled, and takes nothing
        // (ADR 0122).
        request { "q1[1].value" = "2" }
        dropped(1)
        expect { "q1.response" = "1", "p.creditAchievedIfSubmit" = 1 }
    }

    case "a circuit's numbering must step by one, not any offset" {
        doenet r#"<pretzel name="p" mode="circuit">
  <problem name="q1"><statement>a</statement><answer>2</answer></problem>
  <problem name="q2"><statement>b</statement><answer>3</answer></problem>
  <problem name="q3"><statement>c</statement><answer>4</answer></problem>
</pretzel>"#;
                request { "q2[1].value" = "3" }
        request { "q3[1].value" = "4" }
        expect { "p.creditAchievedIfSubmit" = 0 }
        request { "q2[1].value" = "2" }
        request { "q3[1].value" = "3" }
        expect { "p.creditAchievedIfSubmit" = 1 }
    }

    case "a circuit of one problem" {
        doenet r#"<pretzel name="p" mode="circuit">
  <problem name="q1"><statement>a</statement><answer>2</answer></problem>
</pretzel>"#;
        expect { "p.creditAchievedIfSubmit" = 1 }
    }

    case "the order drawn is a permutation, the same at each load" {
        doenet r#"<pretzel name="p">
  <problem><statement>a</statement><answer>1</answer></problem>
  <problem><statement>b</statement><answer>2</answer></problem>
  <problem><statement>c</statement><answer>3</answer></problem>
  <problem><statement>d</statement><answer>4</answer></problem>
</pretzel>"#;
        expect { "p.problemOrder" = [2, 1, 4, 3], "p.answerProblems" = [1, 4, 3, 2] }
    }

    case "attempts, a disabled pretzel and a hand-graded one" {
        doenet r#"<pretzel name="p" maxNumAttempts="1" maxNumColumns="7">
  <problem name="q1"><statement>a</statement><answer>2</answer></problem>
</pretzel>
<pretzel name="d" disabled maxNumColumns="0">
  <problem name="r1"><statement>a</statement><answer>2</answer></problem>
</pretzel>
<pretzel name="h" handGraded>
  <problem name="s1"><statement>a</statement><answer>2</answer></problem>
</pretzel>"#;
        expect { "p.numAttemptsLeft" = 1, "p.maxNumColumns" = 4, "d.maxNumColumns" = 1 }
        request { "q1[1].value" = "1" }
        act("p", "submitAnswer")
        expect { "p.credit" = 1, "p.numAttemptsLeft" = 0, "p.disabled" = 1 }
        act("p", "submitAnswer")
        expect { "p.numSubmissions" = 1 }
        act("d", "submitAnswer")
        expect { "d.numSubmissions" = 0, "d.disabled" = 1 }
        request { "s1[1].value" = "1" }
        act("h", "submitAnswer")
        expect { "h.creditAchievedIfSubmit" = 1, "h.credit" = 0, "h.responded" = 1 }
    }

    case "a section-wide check work submits its pretzels, and scores them" {
        doenet r#"<section name="s" sectionWideCheckWork aggregateScores>
  <pretzel name="p">
    <problem name="q1"><statement>a</statement><answer>2</answer></problem>
  </pretzel>
  <answer name="a">1</answer>
</section>"#;
        request { "q1[1].value" = "1" }
        act("s", "submitAllAnswers")
        expect { "p.credit" = 1, "p.numSubmissions" = 1, "s.creditAchieved" = 0.5 }
    }

    case "a problem without a statement or an answer" {
        doenet r#"<pretzel name="p">
  <problem><answer>3</answer></problem>
  <problem><statement>a</statement><answer>2</answer></problem>
</pretzel>"#;
        expect { "p.numProblems" = 2 }
        diagnostics ["doenet-w0076"]
    }

    case "a circuit whose first problem is a distractor" {
        doenet r#"<pretzel name="p" mode="circuit">
  <problem isDistractor><statement>a</statement><answer>2</answer></problem>
  <problem><statement>b</statement><answer>3</answer></problem>
</pretzel>"#;
        expect { "p.numProblems" = 2 }
        diagnostics ["doenet-e0001"]
    }

    case "the most problems, shuffled" {
        doenet r#"<boolean name="off">false</boolean><pretzel name="p" maxNumColumns="3" maxNumAttempts="2" weight="2" disabled="$off"><problem><statement>s1</statement><answer>1</answer></problem><problem><statement>s2</statement><answer>2</answer></problem><problem><statement>s3</statement><answer>3</answer></problem><problem><statement>s4</statement><answer>4</answer></problem><problem><statement>s5</statement><answer>5</answer></problem><problem><statement>s6</statement><answer>6</answer></problem><problem><statement>s7</statement><answer>7</answer></problem><problem><statement>s8</statement><answer>8</answer></problem><problem><statement>s9</statement><answer>9</answer></problem><problem><statement>s10</statement><answer>10</answer></problem><problem><statement>s11</statement><answer>11</answer></problem><problem><statement>s12</statement><answer>12</answer></problem><problem><statement>s13</statement><answer>13</answer></problem><problem><statement>s14</statement><answer>14</answer></problem><problem><statement>s15</statement><answer>15</answer></problem><problem><statement>s16</statement><answer>16</answer></problem><problem><statement>s17</statement><answer>17</answer></problem><problem><statement>s18</statement><answer>18</answer></problem><problem><statement>s19</statement><answer>19</answer></problem><problem><statement>s20</statement><answer>20</answer></problem></pretzel>"#;
        expect { "p.numProblems" = 20 }
    }

    case "one problem more than it holds" {
        doenet r#"<pretzel name="p"><problem><statement>s1</statement><answer>1</answer></problem><problem><statement>s2</statement><answer>2</answer></problem><problem><statement>s3</statement><answer>3</answer></problem><problem><statement>s4</statement><answer>4</answer></problem><problem><statement>s5</statement><answer>5</answer></problem><problem><statement>s6</statement><answer>6</answer></problem><problem><statement>s7</statement><answer>7</answer></problem><problem><statement>s8</statement><answer>8</answer></problem><problem><statement>s9</statement><answer>9</answer></problem><problem><statement>s10</statement><answer>10</answer></problem><problem><statement>s11</statement><answer>11</answer></problem><problem><statement>s12</statement><answer>12</answer></problem><problem><statement>s13</statement><answer>13</answer></problem><problem><statement>s14</statement><answer>14</answer></problem><problem><statement>s15</statement><answer>15</answer></problem><problem><statement>s16</statement><answer>16</answer></problem><problem><statement>s17</statement><answer>17</answer></problem><problem><statement>s18</statement><answer>18</answer></problem><problem><statement>s19</statement><answer>19</answer></problem><problem><statement>s20</statement><answer>20</answer></problem><problem><statement>s21</statement><answer>21</answer></problem></pretzel>"#;
        diagnostics["cells-unsupported"]
    }

    // What its submit button says, read back: as written, else the
    // default; a matching's the same.
    case "a pretzel's and a matching's submitLabel" {
        doenet r#"<pretzel name="z" submitLabel="Done"><problem><statement>a</statement><answer>a</answer></problem><problem><statement>b</statement><answer>b</answer></problem></pretzel>
                  <matching name="m"><shortDescription>m</shortDescription><premise>a</premise><response>b</response></matching>
                  <text name="x">$z.submitLabel|$m.submitLabel</text>"#;
        expect { "x.value" = "Done|Check Work" }
        diagnostics []
    }

    // As a matching's: `disableAfterCorrect` closes it once a submission
    // earns full credit, its `showCorrectness` and `colorCorrectness` its
    // own else its container's, and `matchPartial` and
    // `displayDigitsForResponses` read back as written.
    case "disableAfterCorrect, showCorrectness and colorCorrectness" {
        doenet r#"<pretzel name="p" disableAfterCorrect matchPartial displayDigitsForResponses="5" colorCorrectness="false">
  <problem name="q1"><statement>a</statement><answer>2</answer></problem>
  <problem name="q2"><statement>b</statement><answer>3</answer></problem>
</pretzel>
<section showCorrectness="false">
<pretzel name="r">
  <problem name="s1"><statement>a</statement><answer>2</answer></problem>
</pretzel>
</section>
<boolean name="d">$p.disableAfterCorrect</boolean>
<boolean name="m">$p.matchPartial</boolean>
<integer name="g">$p.displayDigitsForResponses</integer>"#;
        expect {
            "d.value" = 1, "m.value" = 1, "g.value" = 5,
            "p.showCorrectness" = 1, "p.colorCorrectness" = 0,
            "r.showCorrectness" = 0, "r.colorCorrectness" = 0,
        }
        request { "q1[1].value" = "1" }
        request { "q2[1].value" = "1" }
        act("p", "submitAnswer")
        expect { "p.credit" = 0, "p.disabled" = 0 }
        request { "q2[1].value" = "2" }
        act("p", "submitAnswer")
        expect { "p.credit" = 1, "p.disabled" = 1 }
        // Closed, its boxes take nothing more (INHERITANCE-1.10).
        request { "q2[1].value" = "3" }
        dropped(1)
        act("p", "submitAnswer")
        expect { "p.numSubmissions" = 2 }
    }
}
