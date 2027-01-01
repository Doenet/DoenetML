//! `<matching>`: premises matched to responses, graded by the overlap of
//! each premise's matches with its correct responses.

use crate::spec;

spec! {
    matching;

    case "a match groups a premise with its response; a premise in none is a distractor" {
        doenet r#"<matching name="m" shuffleOrder="false">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                    <match><response>3</response></match>
                    <premise>C</premise>
                  </matching>"#;
        expect {
            "m.numPremises" = 3, "m.numResponses" = 3,
            "m.creditAchievedIfSubmit" = 0, "m.creditAchieved" = 0,
            "m.premiseOrder" = [1, 2, 3], "m.responseOrder" = "1, 2, 3",
        }
        act("m", "setMatch", [1, 1])
        act("m", "setMatch", [2, 3])
        expect {
            "m.matchState" = [1, 4, 0],
            "m.creditAchievedIfSubmit" = 0.6666666666666666,
        }
        act("m", "submitAnswer")
        expect {
            "m.creditAchieved" = 0.6666666666666666,
            "m.numSubmissions" = 1, "m.justSubmitted" = 1,
        }
        act("m", "setMatch", [2, 2])
        expect { "m.matchState" = [1, 2, 0], "m.justSubmitted" = 0 }
        act("m", "submitAnswer")
        expect { "m.creditAchieved" = 1, "m.numSubmissions" = 2 }
    }

    // With `showItemFeedback`, the places shown of the premises matched
    // wrong, just after a submission; none matched to nothing, and none
    // once a match changes (#3349).
    case "item feedback marks the premises matched wrong, just after a submission" {
        doenet r#"<matching name="m" shuffleOrder="false" showItemFeedback>
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                    <match><premise>C</premise><response>3</response></match>
                  </matching>
                  <matching name="off" shuffleOrder="false">
                    <match><premise>A</premise><response>1</response></match>
                  </matching>"#;
        expect { "m.itemFeedback" = "", "m.numItemFeedback" = 0 }
        act("m", "setMatch", [1, 2])
        act("m", "setMatch", [2, 2])
        expect { "m.numItemFeedback" = 0 }
        act("m", "submitAnswer")
        expect { "m.itemFeedback" = "1", "m.numItemFeedback" = 1 }
        act("m", "setMatch", [3, 1])
        expect { "m.numItemFeedback" = 0 }
        act("m", "submitAnswer")
        expect { "m.itemFeedback" = "1, 3", "m.numItemFeedback" = 2 }
        act("off", "setMatch", [1, 2])
        act("off", "submitAnswer")
        expect { "off.numItemFeedback" = 0 }
    }

    case "nothing matched earns nothing; matchPartial false is all or nothing" {
        doenet r#"<matching name="m" shuffleOrder="false" matchPartial="false">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                  </matching>"#;
        expect { "m.creditAchievedIfSubmit" = 0 }
        act("m", "setMatch", [1, 1])
        expect { "m.creditAchievedIfSubmit" = 0 }
        act("m", "setMatch", [2, 2])
        expect { "m.creditAchievedIfSubmit" = 1 }
        act("m", "clearMatches")
        expect { "m.matchState" = [0, 0], "m.creditAchievedIfSubmit" = 0 }
    }

    case "one match per premise replaces the last; matched is 0 to unmatch" {
        doenet r#"<matching name="m" shuffleOrder="false">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                  </matching>"#;
        act("m", "setMatch", [1, 2])
        act("m", "setMatch", [1, 1])
        expect { "m.matchState" = [1, 0] }
        act("m", "setMatch", [1, 1, 0])
        expect { "m.matchState" = [0, 0] }
        // Out of range changes nothing.
        act("m", "setMatch", [3, 1])
        act("m", "setMatch", [1, 9])
        expect { "m.matchState" = [0, 0] }
    }

    case "matches names correct responses, several with allowMultipleMatches" {
        doenet r#"<matching name="m" shuffleOrder="false" allowMultipleMatches>
                    <premise matches="$jack $heart">Jack of Hearts</premise>
                    <premise matches="$queen">Queen of Spades</premise>
                    <response name="jack">Jack</response>
                    <response name="queen">Queen</response>
                    <response name="heart">Heart</response>
                  </matching>"#;
        act("m", "setMatch", [1, 1])
        // The queen premise, unmatched, scores 0: (1/2 + 0) / 2.
        expect { "m.creditAchievedIfSubmit" = 0.25 }
        act("m", "setMatch", [1, 3])
        act("m", "setMatch", [2, 2])
        expect { "m.matchState" = [5, 2], "m.creditAchievedIfSubmit" = 1 }
    }

    case "a hidden premise takes no part" {
        doenet r#"<matching name="m" shuffleOrder="false">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise hide>B</premise><response>2</response></match>
                  </matching>"#;
        act("m", "setMatch", [1, 1])
        expect { "m.creditAchievedIfSubmit" = 1 }
    }

    case "shuffled, the orders are permutations drawn at load" {
        doenet r#"<matching name="m">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                    <match><premise>C</premise><response>3</response></match>
                  </matching>"#;
        expect { "m.numPremises" = 3, "m.shuffleOrder" = 1 }
    }

    // Each premise's responses, by the places written, as the submit took
    // them: a later match leaves them.
    case "submittedResponses are the matches last submitted" {
        doenet r#"<matching name="m" shuffleOrder="false" allowMultipleMatches>
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                    <match><premise>C</premise><response>3</response></match>
                  </matching>
                  <text name="s1"><math>$m.submittedResponses[1]</math></text>
                  <text name="s2"><math>$m.submittedResponses[2]</math></text>
                  <text name="s3"><math>$m.submittedResponses[3]</math></text>"#;
        act("m", "setMatch", [1, 3])
        act("m", "setMatch", [2, 2])
        act("m", "setMatch", [3, 1])
        act("m", "setMatch", [3, 2])
        act("m", "submitAnswer")
        act("m", "clearMatches")
        expect { "s1.value" = "3", "s2.value" = "2", "s3.value" = "1, 2" }
    }

    // As the current core's `matchedResponses`: a hidden response is none
    // of the matches, and takes none; shown again, its match is back.
    case "a match to a response hidden after it does not count while it is hidden" {
        doenet r#"<booleanInput name="b"/>
                  <matching name="m" shuffleOrder="false" allowMultipleMatches>
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                    <response hide="$b">3</response>
                  </matching>
                  <text name="c"><math>$m.currentResponses[1]</math></text>
                  <text name="s"><math>$m.submittedResponses[1]</math></text>"#;
        act("m", "setMatch", [1, 1])
        act("m", "setMatch", [1, 3])
        act("m", "setMatch", [2, 2])
        expect { "m.creditAchievedIfSubmit" = 0.75, "c.value" = "1, 3" }
        request { "b.value" = 1 }
        expect { "m.creditAchievedIfSubmit" = 1, "c.value" = "1" }
        act("m", "setMatch", [2, 3])
        act("m", "submitAnswer")
        expect { "m.credit" = 1, "s.value" = "1" }
        request { "b.value" = 0 }
        expect { "m.creditAchievedIfSubmit" = 0.75, "c.value" = "1, 3", "s.value" = "1" }
    }

    case "a disabled matching takes no match" {
        doenet r#"<matching name="m" shuffleOrder="false" disabled>
                    <match><premise>A</premise><response>1</response></match>
                  </matching>"#;
        act("m", "setMatch", [1, 1])
        expect { "m.matchState" = 0 }
    }

    // Its own `showCorrectness` and `colorCorrectness`, else its
    // container's (answer.show-correctness, INHERITANCE-1.5); its
    // `submitLabel` is the renderer's.
    case "a matching's own showCorrectness hides its item feedback" {
        doenet r#"<matching name="m" shuffleOrder="false" showItemFeedback showCorrectness="false" submitLabel="Go">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                  </matching>
                  <section showCorrectness="false" name="s">
                    <matching name="n"><match><premise>A</premise><response>1</response></match></matching>
                  </section>
                  <matching name="o" colorCorrectness="false"><match><premise>A</premise><response>1</response></match></matching>"#;
        act("m", "setMatch", [1, 2])
        act("m", "submitAnswer")
        expect {
            "m.numItemFeedback" = 0, "m.showCorrectness" = 0,
            "n.showCorrectness" = 0, "o.showCorrectness" = 1, "o.colorCorrectness" = 0
        }
    }

    // As the current core's `disabled`: with `disableAfterCorrect`, a
    // submission that earns full credit closes it (`closed_after`);
    // `displayDigitsForResponses` is read back as written.
    case "disableAfterCorrect closes it once a submission earns full credit" {
        doenet r#"<matching name="m" shuffleOrder="false" disableAfterCorrect displayDigitsForResponses="4">
                    <match><premise>A</premise><response>1</response></match>
                    <match><premise>B</premise><response>2</response></match>
                  </matching>
                  <boolean name="d">$m.disableAfterCorrect</boolean>
                  <integer name="g">$m.displayDigitsForResponses</integer>"#;
        expect { "d.value" = 1, "g.value" = 4, "m.disabled" = 0 }
        act("m", "setMatch", [1, 1])
        act("m", "submitAnswer")
        expect { "m.credit" = 0.5, "m.disabled" = 0 }
        act("m", "setMatch", [2, 2])
        act("m", "submitAnswer")
        expect { "m.credit" = 1, "m.disabled" = 1 }
        act("m", "setMatch", [2, 1])
        act("m", "submitAnswer")
        expect { "m.matchState" = [1, 2], "m.numSubmissions" = 2 }
    }

    case "disableAfterCorrect written with a reference to what can change is refused" {
        doenet r#"<booleanInput name="b"><label>b</label></booleanInput>
                  <matching name="m" disableAfterCorrect="$b">
                    <match><premise>A</premise><response>1</response></match>
                  </matching>"#;
        diagnostics ["cells-unsupported"]
    }

    // A response's text is its content's joined, as a premise's, in a
    // match or not.
    case "a premise's and a response's text" {
        doenet r#"<matching name="m"><label>L</label>
                    <match><premise name="pa">a <text>cat</text></premise><response name="r">red <text>dog</text></response></match>
                    <response name="r2"/><premise name="p2">b <text>cow</text></premise>
                  </matching>
                  <text name="t">$pa.text|$p2.text|$r.text|$r2.text</text>"#;
        expect { "t.value" = "a cat|b cow|red dog|" }
    }
}
