//! `<cardSort>`: cards sorted into piles of the student's making, graded
//! against the `<pile>`s written.

use crate::spec;

spec! {
    card_sort;

    case "a pile in a pile, and what a pile holds that is no card, are each a warning at it" {
        doenet r#"<cardSort name="s" shuffleOrder="false"><label>a</label>
                    <pile><card>p</card><card>q</card><p>x</p><response>y</response>
                      <pile><card>r</card><card>s</card></pile></pile>
                  </cardSort>"#;
        diagnostics["doenet-w0246", "doenet-w0250", "doenet-w0247"]
        expect { "s.numPremises" = 4, "s.numKeyPiles" = 2 }
    }

    case "cards sorted into the piles written earn credit; pile numbers do not matter" {
        doenet r#"<cardSort name="s" shuffleOrder="false">
                    <pile><card>a1</card><card>a2</card></pile>
                    <pile><card>b1</card><card>b2</card></pile>
                    <card>c</card>
                  </cardSort>"#;
        expect {
            "s.numPremises" = 5, "s.numKeyPiles" = 3, "s.numPilesMade" = 0,
            "s.creditAchievedIfSubmit" = 0, "s.premiseOrder" = [1, 2, 3, 4, 5],
        }
        // a1 onto a2: a new pile of the two, numbered 1.
        act("s", "setMatchWith", [1, 2])
        expect { "s.matchState" = [1, 1, 0, 0, 0], "s.numPilesMade" = 1 }
        // b1 to a new pile (2), b2 onto b1, c alone in a new pile (3).
        act("s", "setMatch", [3, 0])
        act("s", "setMatchWith", [4, 3])
        act("s", "setMatch", [5, 0])
        expect {
            "s.matchState" = [1, 1, 2, 2, 3],
            "s.currentResponses" = [1, 1, 2, 2, 3],
            "s.creditAchievedIfSubmit" = 1,
        }
        act("s", "submitAnswer")
        expect { "s.creditAchieved" = 1, "s.numSubmissions" = 1 }
        // b2 into pile 1: all or nothing without matchPartial.
        act("s", "setMatch", [4, 1])
        expect { "s.matchState" = [1, 1, 2, 1, 3], "s.creditAchievedIfSubmit" = 0 }
        act("s", "clearMatches")
        expect { "s.matchState" = [0, 0, 0, 0, 0] }
    }

    case "one text on cards of two piles is a warning; in one pile it is not" {
        doenet r#"<cardSort name="s" shuffleOrder="false">
                    <pile><card>a</card><card>b  c</card></pile>
                    <pile><card>b c</card><card>d</card></pile>
                  </cardSort>
                  <cardSort name="t" shuffleOrder="false">
                    <pile><card>a</card><card>a</card></pile>
                    <pile><card>b</card><card>d</card></pile>
                  </cardSort>"#;
        expect { "s.numPremises" = 4, "t.numPremises" = 4 }
        diagnostics["doenet-w0248"]
    }

    case "a card's text, and what a card sort reads back as the current core's" {
        doenet r#"<cardSort name="s" shuffleOrder="false">
                    <pile><card name="c1">a <em>big</em> cat</card><card>b</card></pile>
                    <card>c</card>
                  </cardSort>
                  <boolean name="d">$s.disableAfterCorrect</boolean>
                  <integer name="g">$s.displayDigitsForResponses</integer>
                  <boolean name="l">$s.labelIsName</boolean>
                  <text name="t">$c1.text</text>"#;
        expect { "t.value" = "a big cat", "d.value" = 0, "g.value" = 10, "l.value" = 0 }
    }

    case "partial credit is the share of cards that would not have to move" {
        doenet r#"<cardSort name="s" shuffleOrder="false" matchPartial showItemFeedback>
                    <pile><card>a1</card><card>a2</card><card>a3</card></pile>
                    <pile><card>b1</card><card>b2</card></pile>
                  </cardSort>"#;
        act("s", "setMatchWith", [1, 2])
        act("s", "setMatchWith", [4, 3])
        act("s", "setMatchWith", [5, 3])
        expect { "s.matchState" = [1, 1, 2, 2, 2], "s.creditAchievedIfSubmit" = 0.8 }
        expect { "s.numItemFeedback" = 0 }
        act("s", "submitAnswer")
        expect { "s.itemFeedback" = "3", "s.numItemFeedback" = 1 }
    }

    case "a pile number not in use, or a card already alone, changes nothing" {
        doenet r#"<cardSort name="s" shuffleOrder="false">
                    <pile><card>a</card><card>b</card></pile><card>c</card>
                  </cardSort>"#;
        act("s", "setMatch", [1, 4])
        expect { "s.matchState" = [0, 0, 0] }
        act("s", "setMatch", [1, 0])
        act("s", "setMatch", [1, 0])
        expect { "s.matchState" = [1, 0, 0] }
        act("s", "setMatch", [2, 1])
        act("s", "setMatch", [2, 0, 0])
        expect { "s.matchState" = [1, 0, 0] }
    }

    case "a card sort takes its own showCorrectness, colorCorrectness and submitLabel" {
        doenet r#"<cardSort name="s" shuffleOrder="false" showCorrectness="false" colorCorrectness="false" submitLabel="Go">
                    <pile><card>a</card><card>b</card></pile><pile><card>c</card></pile>
                  </cardSort>"#;
        expect { "s.showCorrectness" = 0, "s.colorCorrectness" = 0 }
    }

    // `disableAfterCorrect` and `displayDigitsForResponses` written: read
    // back as written; it stays open until a submission earns full
    // credit (`matching::closed_after`).
    case "disableAfterCorrect and displayDigitsForResponses as written" {
        doenet r#"<cardSort name="s" shuffleOrder="false" disableAfterCorrect displayDigitsForResponses="3">
                    <pile><card>a</card><card>b</card></pile>
                    <card>c</card>
                  </cardSort>
                  <boolean name="d">$s.disableAfterCorrect</boolean>
                  <integer name="g">$s.displayDigitsForResponses</integer>"#;
        expect { "d.value" = 1, "g.value" = 3, "s.disabled" = 0 }
        act("s", "submitAnswer")
        expect { "s.numSubmissions" = 1, "s.disabled" = 0 }
    }
}
