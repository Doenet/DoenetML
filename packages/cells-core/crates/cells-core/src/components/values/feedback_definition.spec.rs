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
        expect { "f1.value" = "\u{ff3f}", "f4.value" = "", "ans.numFeedbacks" = 0 }
        request { "mi.expr" = "sin(pi x)" }
        act("ans", "submitAnswer")
        expect {
            "ans.credit" = 1, "f1.value" = "Good job!", "f2.value" = "\u{ff3f}",
            "f4.value" = "Good job!", "ans.numFeedbacks" = 1, "award1.numFeedbacks" = 1,
        }
        request { "mi.expr" = "cos(pi x)" }
        act("ans", "submitAnswer")
        expect {
            "ans.credit" = 0.7, "f1.value" = "\u{ff3f}",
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
        // A code no definition names is a warning (feedback.codes).
        diagnostics["cells-unknown-feedback-code"]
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
        expect { "a1.feedbackText" = "Exactly", "a1.feedback" = "\u{ff3f}" }
        request { "mi.expr" = "x" }
        act("ans", "submitAnswer")
        expect { "a1.feedback" = "Exactly", "ans.feedback" = "Exactly" }
        request { "mi.expr" = "y" }
        act("ans", "submitAnswer")
        expect { "a2.feedback" = "Good job!", "a2.numFeedbacks" = 2, "ans.numFeedbacks" = 2 }
    }

    case "refused: a definition given by a reference to what can change" {
        doenet r#"<textInput name="t"><label>t</label></textInput><feedbackDefinition code="c" text="$t"/>"#;
        diagnostics["cells-unsupported"]
    }

    // A text by a reference is shown (ATTRIBUTES-1.2). Codes an input gives
    // are read when compiled: a warning, no feedback, and the answer is
    // graded.
    case "feedback text given by a reference is shown, and codes an input gives warn and show none" {
        doenet r#"<text name="t">hi</text><textInput name="ti" prefill="goodJob"/>
                  <answer name="ans"><mathInput name="mi"/>
                    <award name="a1" feedbackText="$t"><math>x</math></award>
                    <award name="a2" credit="0.5" feedbackCodes="$ti"><math>y</math></award>
                  </answer>"#;
        diagnostics["cells-unsupported-attribute"]
        request { "mi.expr" = "x" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1, "a1.numFeedbacks" = 1, "ans.numFeedbacks" = 1, "ans.feedback" = "hi" }
        request { "mi.expr" = "y" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.5, "ans.feedback" = "" }
    }

    case "an answer of many awards, few of them with feedback" {
        doenet r#"<answer name="ans"><mathInput name="mi"/><award credit="0.1"><math>x+1</math></award><award credit="0.1"><math>x+2</math></award><award credit="0.1"><math>x+3</math></award><award credit="0.1"><math>x+4</math></award><award credit="0.1"><math>x+5</math></award><award credit="0.1"><math>x+6</math></award><award credit="0.1"><math>x+7</math></award><award credit="0.1"><math>x+8</math></award><award credit="0.1"><math>x+9</math></award><award credit="0.1"><math>x+10</math></award><award credit="0.1"><math>x+11</math></award><award credit="0.1"><math>x+12</math></award><award credit="0.1"><math>x+13</math></award><award credit="0.1"><math>x+14</math></award><award credit="0.1"><math>x+15</math></award><award credit="0.1"><math>x+16</math></award><award credit="0.1"><math>x+17</math></award><award credit="0.1"><math>x+18</math></award><award credit="0.1"><math>x+19</math></award><award credit="0.1"><math>x+20</math></award><award credit="0.1"><math>x+21</math></award><award credit="0.1"><math>x+22</math></award><award credit="0.1"><math>x+23</math></award><award credit="0.1"><math>x+24</math></award><award credit="0.1"><math>x+25</math></award><award credit="0.1"><math>x+26</math></award><award credit="0.1"><math>x+27</math></award><award credit="0.1"><math>x+28</math></award><award credit="0.1"><math>x+29</math></award><award credit="0.1"><math>x+30</math></award><award credit="0.1"><math>x+31</math></award><award credit="0.1"><math>x+32</math></award><award credit="0.1"><math>x+33</math></award><award credit="0.1"><math>x+34</math></award><award credit="0.1"><math>x+35</math></award><award credit="0.1"><math>x+36</math></award><award credit="0.1"><math>x+37</math></award><award credit="0.1"><math>x+38</math></award><award credit="0.1"><math>x+39</math></award><award credit="0.1"><math>x+40</math></award><award feedbackText="right"><math>x</math></award></answer>"#;
        request { "mi.expr" = "x" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1, "ans.numFeedbacks" = 1, "ans.feedback" = "right" }
    }

    case "the most awards with feedback an answer joins" {
        doenet r#"<answer name="ans"><mathInput name="mi"/><award credit="0.1" feedbackText="f1"><math>x+1</math></award><award credit="0.1" feedbackText="f2"><math>x+2</math></award><award credit="0.1" feedbackText="f3"><math>x+3</math></award><award credit="0.1" feedbackText="f4"><math>x+4</math></award><award credit="0.1" feedbackText="f5"><math>x+5</math></award><award credit="0.1" feedbackText="f6"><math>x+6</math></award><award credit="0.1" feedbackText="f7"><math>x+7</math></award><award credit="0.1" feedbackText="f8"><math>x+8</math></award><award credit="0.1" feedbackText="f9"><math>x+9</math></award><award credit="0.1" feedbackText="f10"><math>x+10</math></award><award credit="0.1" feedbackText="f11"><math>x+11</math></award><award credit="0.1" feedbackText="f12"><math>x+12</math></award><award credit="0.1" feedbackText="f13"><math>x+13</math></award><award credit="0.1" feedbackText="f14"><math>x+14</math></award><award credit="0.1" feedbackText="f15"><math>x+15</math></award><award credit="0.1" feedbackText="f16"><math>x+16</math></award><award credit="0.1" feedbackText="f17"><math>x+17</math></award><award credit="0.1" feedbackText="f18"><math>x+18</math></award><award credit="0.1" feedbackText="f19"><math>x+19</math></award><award credit="0.1" feedbackText="f20"><math>x+20</math></award><award credit="0.1" feedbackText="f21"><math>x+21</math></award><award credit="0.1" feedbackText="f22"><math>x+22</math></award><award credit="0.1" feedbackText="f23"><math>x+23</math></award><award credit="0.1" feedbackText="f24"><math>x+24</math></award><award credit="0.1" feedbackText="f25"><math>x+25</math></award><award credit="0.1" feedbackText="f26"><math>x+26</math></award><award credit="0.1" feedbackText="f27"><math>x+27</math></award><award credit="0.1" feedbackText="f28"><math>x+28</math></award><award credit="0.1" feedbackText="f29"><math>x+29</math></award><award credit="0.1" feedbackText="f30"><math>x+30</math></award><award credit="0.1" feedbackText="f31"><math>x+31</math></award><award credit="0.1" feedbackText="f32"><math>x+32</math></award><award credit="0.1" feedbackText="f33"><math>x+33</math></award><award credit="0.1" feedbackText="f34"><math>x+34</math></award><award credit="0.1" feedbackText="f35"><math>x+35</math></award><award credit="0.1" feedbackText="f36"><math>x+36</math></award><award credit="0.1" feedbackText="f37"><math>x+37</math></award><award credit="0.1" feedbackText="f38"><math>x+38</math></award><award credit="0.1" feedbackText="f39"><math>x+39</math></award><award credit="0.1" feedbackText="f40"><math>x+40</math></award></answer>"#;
        request { "mi.expr" = "x+40" }
        act("ans", "submitAnswer")
        expect { "ans.numFeedbacks" = 1, "ans.feedback" = "f40" }
    }

    case "an answer of more awards with feedback shows none" {
        doenet r#"<answer name="ans"><mathInput name="mi"/><award credit="0.1" feedbackText="f1"><math>x+1</math></award><award credit="0.1" feedbackText="f2"><math>x+2</math></award><award credit="0.1" feedbackText="f3"><math>x+3</math></award><award credit="0.1" feedbackText="f4"><math>x+4</math></award><award credit="0.1" feedbackText="f5"><math>x+5</math></award><award credit="0.1" feedbackText="f6"><math>x+6</math></award><award credit="0.1" feedbackText="f7"><math>x+7</math></award><award credit="0.1" feedbackText="f8"><math>x+8</math></award><award credit="0.1" feedbackText="f9"><math>x+9</math></award><award credit="0.1" feedbackText="f10"><math>x+10</math></award><award credit="0.1" feedbackText="f11"><math>x+11</math></award><award credit="0.1" feedbackText="f12"><math>x+12</math></award><award credit="0.1" feedbackText="f13"><math>x+13</math></award><award credit="0.1" feedbackText="f14"><math>x+14</math></award><award credit="0.1" feedbackText="f15"><math>x+15</math></award><award credit="0.1" feedbackText="f16"><math>x+16</math></award><award credit="0.1" feedbackText="f17"><math>x+17</math></award><award credit="0.1" feedbackText="f18"><math>x+18</math></award><award credit="0.1" feedbackText="f19"><math>x+19</math></award><award credit="0.1" feedbackText="f20"><math>x+20</math></award><award credit="0.1" feedbackText="f21"><math>x+21</math></award><award credit="0.1" feedbackText="f22"><math>x+22</math></award><award credit="0.1" feedbackText="f23"><math>x+23</math></award><award credit="0.1" feedbackText="f24"><math>x+24</math></award><award credit="0.1" feedbackText="f25"><math>x+25</math></award><award credit="0.1" feedbackText="f26"><math>x+26</math></award><award credit="0.1" feedbackText="f27"><math>x+27</math></award><award credit="0.1" feedbackText="f28"><math>x+28</math></award><award credit="0.1" feedbackText="f29"><math>x+29</math></award><award credit="0.1" feedbackText="f30"><math>x+30</math></award><award credit="0.1" feedbackText="f31"><math>x+31</math></award><award credit="0.1" feedbackText="f32"><math>x+32</math></award><award credit="0.1" feedbackText="f33"><math>x+33</math></award><award credit="0.1" feedbackText="f34"><math>x+34</math></award><award credit="0.1" feedbackText="f35"><math>x+35</math></award><award credit="0.1" feedbackText="f36"><math>x+36</math></award><award credit="0.1" feedbackText="f37"><math>x+37</math></award><award credit="0.1" feedbackText="f38"><math>x+38</math></award><award credit="0.1" feedbackText="f39"><math>x+39</math></award><award credit="0.1" feedbackText="f40"><math>x+40</math></award><award credit="0.1" feedbackText="f41"><math>x+41</math></award></answer>"#;
        request { "mi.expr" = "x+41" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.1, "ans.numFeedbacks" = 0, "ans.feedback" = "" }
    }

    case "a submitted choice's feedbacks are its input's and its answer's, and awards' join" {
        doenet r#"<answer name="ans">
                    <choiceInput name="ci">
                      <choice name="c1" credit="1" feedbackCodes="goodJob" feedbackText="Nice.">yes</choice>
                      <choice name="c2" feedbackText="eek">no</choice>
                      <choice name="c3">maybe</choice>
                    </choiceInput>
                  </answer>
                  <answer name="b" numAwardsCredited="2">
                    <mathInput name="mi" />
                    <award credit="0.4" feedbackText="A"><when>$mi > 1</when></award>
                    <award credit="0.6"><when>$mi > 2</when></award>
                    <award credit="0" feedbackText="C"><when>$mi > 3</when></award>
                  </answer>"#;
        expect {
            "c1.feedbackText" = "Nice.", "c1.feedbacks" = "", "ci.feedbacks" = "",
            "ans.feedbacks" = "", "ans.numFeedbacks" = 0, "b.feedbacks" = "",
        }
        request { "ci.selectedIndex" = 1 }
        act("ans", "submitAnswer")
        expect {
            "c1.feedbacks" = "Good job! Nice.", "c1.numFeedbacks" = 2,
            "ci.feedbacks" = "Good job! Nice.", "ci.numFeedbacks" = 2,
            "ans.feedbacks" = "Good job! Nice.", "ans.numFeedbacks" = 2,
        }
        request { "ci.selectedIndex" = 3 }
        act("ans", "submitAnswer")
        expect { "c1.feedbacks" = "", "ans.feedbacks" = "", "ans.numFeedbacks" = 0 }
        request { "mi.expr" = "5" }
        act("b", "submitAnswer")
        // The second award credited gives none: only the first's shows.
        expect { "b.feedbacks" = "A", "b.numFeedbacks" = 1 }
    }

    case "an index takes one feedback, missing while there is none" {
        doenet r#"<answer name="ans">
                    <choiceInput name="ci">
                      <choice name="c1" credit="1" feedbackCodes="goodJob" feedbackText="Nice.">yes</choice>
                      <choice name="c2" feedbackText="eek">no</choice>
                    </choiceInput>
                  </answer>
                  <answer name="b" numAwardsCredited="2">
                    <mathInput name="mi" />
                    <award name="aw" credit="0.4" feedbackText="A 1"><when>$mi > 1</when></award>
                    <award credit="0.6"><when>$mi > 2</when></award>
                    <award credit="0" feedbackText="C"><when>$mi > 0</when></award>
                  </answer>
                  <mathInput name="k" prefill="2"/>
                  <text name="own">$c1.feedbacks[1]|$c1.feedbacks[2]|$c1.feedbacks[3]|$c2.feedbacks[1]</text>
                  <text name="up">$ci.feedbacks[2]|$ans.feedbacks[1]|$ans.feedbacks[$k]</text>
                  <text name="aws">$aw.feedbacks[1]|$b.feedbacks[1]|$b.feedbacks[2]</text>"#;
        // An entry of the feedbacks shown names nothing while none is
        // there, as a reader decides: an info at load at each that can name
        // one (DIAGNOSTICS-2.9, #5180); `$c1.feedbacks[3]` can't.
        diagnostics[
            "doenet-i0054", "doenet-i0054", "doenet-i0054", "doenet-i0054", "doenet-i0054",
            "doenet-i0054", "doenet-i0054", "doenet-i0054", "doenet-i0054"
        ]
        expect { "own.value" = "＿|＿|＿|＿", "up.value" = "＿|＿|＿", "aws.value" = "＿|＿|＿" }
        request { "ci.selectedIndex" = 1 }
        act("ans", "submitAnswer")
        expect { "own.value" = "Good job!|Nice.|＿|＿", "up.value" = "Nice.|Good job!|Nice." }
        request { "k.expr" = "1" }
        expect { "up.value" = "Nice.|Good job!|Good job!" }
        request { "ci.selectedIndex" = 2 }
        act("ans", "submitAnswer")
        expect { "own.value" = "＿|＿|＿|eek", "up.value" = "＿|eek|eek" }
        request { "mi.expr" = "5" }
        act("b", "submitAnswer")
        expect { "aws.value" = "A 1|A 1|＿" }
        request { "mi.expr" = "0.5" }
        act("b", "submitAnswer")
        expect { "aws.value" = "＿|C|＿" }
    }
}
