//! `<document>`: the root, whose `creditAchieved` and
//! `percentCreditAchieved` weigh every scored item in it, as the current
//! core's `document.test.ts`.

use crate::spec;

spec! {
    document;

    case "a document with nothing scored has full credit" {
        doenet r#"<document name="d"><p>Hello</p></document>"#;
        expect { "d.creditAchieved" = 1, "d.percentCreditAchieved" = 100 }
    }

    // `_document1`, the current core's automatic name for the document,
    // names it where nothing writes that name (CORE-REQUESTS row 51).
    case "the automatic name _document1 names the document" {
        doenet r#"<mathInput name="mi"/><answer name="x" response="$mi">x</answer>
                  <number extend="$_document1.creditAchieved" name="ca"/>"#;
        expect { "ca.value" = 0 }
        request { "mi.expr" = "x" }
        act("x", "submitAnswer")
        expect { "ca.value" = 1 }
    }

    // A paginator's sections, not aggregating, count their answers flat
    // in the document's credit, as the current core's (CORE-REQUESTS row
    // 52): four answers, one right.
    case "a paginator's sections count their answers flat" {
        doenet r#"<document name="doc"><paginator><section><answer name="a1">2</answer></section><section><p>no answers</p></section><section><answer>x</answer><answer>y</answer></section></paginator><answer name="a4">4</answer></document>"#;
        request { "a4[1].expr" = "4" }
        act("a4", "submitAnswer")
        expect { "doc.creditAchieved" = 0.25 }
    }

    // Document-wide check work turned on after its answers were submitted
    // leaves them just submitted, so the document's button shows their
    // credit (CORE-REQUESTS row 53).
    case "documentWideCheckWork turned on late keeps the answers just submitted" {
        doenet r#"<document documentWideCheckWork="$dwcw" name="theDocument"><booleanInput name="dwcw"/><answer name="twox">2x</answer></document>"#;
        diagnostics["doenet-w0108"]
        request { "twox[1].expr" = "2x" }
        act("twox", "submitAnswer")
        expect { "twox.justSubmitted" = 1, "theDocument.justSubmitted" = 1, "twox.credit" = 1 }
        request { "dwcw.value" = 1 }
        expect { "twox.justSubmitted" = 1, "theDocument.justSubmitted" = 1, "theDocument.creditAchieved" = 1 }
    }

    // A part with nothing to weigh carries no weight (ANSWERS-1.5,
    // #3703), though its own credit is full.
    case "an empty problem carries no weight" {
        doenet r#"<document name="d">
                    <mathInput name="mi"/><p><answer name="a" response="$mi">x</answer></p>
                    <problem name="pr"/>
                  </document>"#;
        expect {
            "d.creditAchieved" = 0, "d.percentCreditAchieved" = 0, "pr.creditAchieved" = 1,
            "pr.weight" = 0,
        }
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "d.creditAchieved" = 1, "d.percentCreditAchieved" = 100 }
    }

    case "answers and problems of weight 0 count for nothing" {
        doenet r#"<document name="d">
                    <mathInput name="m1"/><answer name="x" response="$m1">x</answer>
                    <mathInput name="m2"/><answer name="a" response="$m2" weight="0">a</answer>
                    <problem name="p1"><mathInput name="m3"/><answer name="y" response="$m3">y</answer></problem>
                    <problem name="p2" weight="0"><mathInput name="m4"/><answer name="b" response="$m4">b</answer></problem>
                    <problem name="p3"><mathInput name="m5"/><answer name="z" response="$m5">z</answer></problem>
                  </document>"#;
        expect { "d.creditAchieved" = 0 }
        request { "m1.expr" = "x" }
        act("x", "submitAnswer")
        expect { "d.creditAchieved" = 0.3333333333333333 }
        request { "m2.expr" = "a" }
        act("a", "submitAnswer")
        expect { "d.creditAchieved" = 0.3333333333333333 }
        request { "m4.expr" = "b" }
        act("b", "submitAnswer")
        expect { "p2.creditAchieved" = 1, "d.creditAchieved" = 0.3333333333333333 }
        request { "m3.expr" = "y" }
        act("y", "submitAnswer")
        expect {
            "d.creditAchieved" = 0.6666666666666666,
            "d.percentCreditAchieved" = 66.66666666666667,
            "p1.percentCreditAchieved" = 100,
        }
    }

    case "the document's credit as a value" {
        doenet r#"<document name="d">
                    <mathInput name="m"/><answer name="a" response="$m">2</answer>
                    <number name="c">$d.percentCreditAchieved</number>
                  </document>"#;
        expect { "c.value" = 0 }
        request { "m.expr" = "2" }
        act("a", "submitAnswer")
        expect { "c.value" = 100 }
    }

    case "an attribute nothing reads warns, and the document loads" {
        doenet r#"<document name="d" bogus="es"><number name="n">3</number><answer>x</answer></document>"#;
        expect { "n.value" = 3, "d.creditAchieved" = 0 }
        diagnostics["cells-unsupported-attribute"]
    }

    case "an answer counts only while every case around it is active" {
        doenet r#"<document name="d">
                    <booleanInput name="b1" prefill="true"/><booleanInput name="b2" prefill="true"/>
                    <mathInput name="m0"/><answer name="a0" response="$m0">0</answer>
                    <conditionalContent condition="$b1">
                      <conditionalContent condition="$b2"><mathInput name="m1"/><answer name="a1" response="$m1">1</answer></conditionalContent>
                    </conditionalContent>
                  </document>"#;
        request { "m0.expr" = "0" }
        act("a0", "submitAnswer")
        expect { "d.creditAchieved" = 0.5 }
        request { "b2.value" = 0 }
        expect { "d.creditAchieved" = 1 }
        request { "b2.value" = 1 }
        request { "b1.value" = 0 }
        expect { "d.creditAchieved" = 1 }
    }

    // The current core's `scoredDescendants` ignores `hidden`.
    case "hidden answers still count" {
        doenet r#"<document name="d">
                    <booleanInput name="h" prefill="true"/><mathInput name="m1"/><answer name="a1" response="$m1">1</answer>
                    <conditionalContent name="cc" hide="$h"><case condition="true"><mathInput name="m2"/><answer name="a2" response="$m2">2</answer></case></conditionalContent>
                  </document>"#;
        expect { "d.creditAchieved" = 0 }
        request { "m1.expr" = "1" }
        act("a1", "submitAnswer")
        expect { "d.creditAchieved" = 0.5 }
    }

    // Its language: its `lang` (with no host locale), else English
    // (CORE-REQUESTS 55).
    case "its locale is its lang, else en" {
        doenet r#"<document name="doc" lang=" fr "><p name="loc">$doc.locale</p><text name="t">$doc.locale</text></document>"#;
        expect { "doc.locale" = "fr", "t.value" = "fr" }
    }

    case "with no lang its locale is en" {
        doenet r#"<document name="doc"><p name="loc">$doc.locale</p></document>"#;
        expect { "doc.locale" = "en" }
    }

    // A document inside another is a container looked through, in the
    // language around it (CORE-REQUESTS 54).
    case "a nested document in its parent's language is a container" {
        doenet r#"<document lang="es"><p>a</p><document name="inner"><text name="t">x</text></document><document lang="ES"><text name="u">y</text></document></document>"#;
        expect { "t.value" = "x", "u.value" = "y" }
    }

    // Another language would be content the core's words are not in: an
    // error, not English prose under `lang="es"`.
    case "a nested document in another language is refused" {
        doenet r#"<document lang="en"><document name="inner" lang="es"><text name="t">x</text></document><section><document lang="fr"><text name="u">y</text></document></section></document>"#;
        diagnostics["cells-unsupported", "cells-unsupported"]
    }

    case "a document's title is its title child's text, else blank" {
        doenet r#"<title>My page</title><text name="t">$_document1.title</text>"#;
        expect { "t.value" = "My page" }
    }

    // Its `type`, a document type identifier, is accepted and changes
    // nothing.
    case "a document's type is accepted" {
        doenet r#"<document type="article"><text name="t">x</text></document>"#;
        expect { "t.value" = "x" }
        diagnostics []
    }
}
