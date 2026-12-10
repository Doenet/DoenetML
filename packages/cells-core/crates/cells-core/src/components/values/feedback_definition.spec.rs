//! `<feedbackDefinition>`, and the feedback an award's `feedbackCodes`
//! and `feedbackText` give it and its answer: the current core's
//! `feedback.test.ts`, "feedback defined in awards".

use crate::spec;

spec! {
    feedback_definition;

    case "an award's codes read the definitions around it, and its answer the first awarded" {
        doenet r#"<setup>
                      <feedbackDefinition code="wrongTrig" text="Close, but wrong trigonometric function" />
                  </setup>
                  <feedbackDefinition code="lostPI" text="You lost pi" />
                  <p><answer name="ans">
                    <mathInput name="mi" />
                    <award name="award1" feedbackCodes="goodJob"><math>sin(pi x)</math></award>
                    <award name="award2" credit="0.7" feedbackCodes="wrongTRIG"><math>cos(pi x)</math></award>
                    <award name="award3" credit="0.3" feedbackCodes="lostpi"><math>sin(x)</math></award>
                  </answer></p>
                  <text name="f1" extend="$award1.feedback"/>
                  <text name="f2" extend="$award2.feedback"/>
                  <text name="f4" extend="$ans.feedback"/>"#;
        expect { "f1.value" = "", "f4.value" = "", "ans.numFeedbacks" = 0 }
        request { "mi.expr" = "sin(pi x)" }
        act("ans", "submitAnswer")
        expect {
            "ans.credit" = 1, "f1.value" = "Good job!", "f2.value" = "",
            "f4.value" = "Good job!", "ans.numFeedbacks" = 1, "award1.numFeedbacks" = 1,
        }
        request { "mi.expr" = "cos(pi x)" }
        act("ans", "submitAnswer")
        expect {
            "ans.credit" = 0.7, "f1.value" = "",
            "f2.value" = "Close, but wrong trigonometric function",
            "f4.value" = "Close, but wrong trigonometric function",
        }
        request { "mi.expr" = "sin(x)" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.3, "f4.value" = "You lost pi", "award3.feedback" = "You lost pi" }
        request { "mi.expr" = "y" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0, "f4.value" = "", "ans.numFeedbacks" = 0 }
    }

    case "a section's definition is over its document's, and a code none defines shows nothing" {
        doenet r#"<setup>
                      <feedbackDefinition code="wrongTrig" text="typo here" />
                      <feedbackDefinition code="lostPI" text="You lost pi" />
                  </setup>
                  <section>
                    <setup>
                      <feedbackDefinition code="wrongTrig" text="Close, but wrong trigonometric function" />
                    </setup>
                    <answer name="ans">
                      <mathInput name="mi" />
                      <award name="award2" credit="0.7" feedbackCodes="wrongTRIG"><math>cos(pi x)</math></award>
                      <award name="award3" credit="0.3" feedbackCodes="lostpi"><math>sin(x)</math></award>
                      <award name="award4" credit="0.1" feedbackCodes="noSuchCode"><math>y</math></award>
                    </answer>
                  </section>"#;
        request { "mi.expr" = "cos(pi x)" }
        act("ans", "submitAnswer")
        expect { "ans.feedback" = "Close, but wrong trigonometric function" }
        request { "mi.expr" = "sin(x)" }
        act("ans", "submitAnswer")
        expect { "ans.feedback" = "You lost pi" }
        request { "mi.expr" = "y" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.1, "ans.feedback" = "", "award4.numFeedbacks" = 0 }
    }

    case "feedbackText is shown after the codes' feedback" {
        doenet r#"<answer name="ans">
                    <mathInput name="mi" />
                    <award name="a1" feedbackText="Exactly"><math>x</math></award>
                    <award name="a2" credit="0.5" feedbackCodes="goodjob" feedbackText="Almost"><math>y</math></award>
                  </answer>"#;
        expect { "a1.feedbackText" = "Exactly", "a1.feedback" = "" }
        request { "mi.expr" = "x" }
        act("ans", "submitAnswer")
        expect { "a1.feedback" = "Exactly", "ans.feedback" = "Exactly" }
        request { "mi.expr" = "y" }
        act("ans", "submitAnswer")
        expect { "a2.feedback" = "Good job!", "a2.numFeedbacks" = 2, "ans.numFeedbacks" = 2 }
    }

    case "refused: a definition given by a reference" {
        doenet r#"<text name="t">hi</text><feedbackDefinition code="c" text="$t"/>"#;
        diagnostics["cells-unsupported"]
    }

    case "refused: feedback text given by a reference" {
        doenet r#"<text name="t">hi</text>
                  <answer><award feedbackText="$t"><math>x</math></award></answer>"#;
        diagnostics["cells-unsupported"]
    }
}
