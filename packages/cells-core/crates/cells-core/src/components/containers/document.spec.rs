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

    case "an empty problem counts as one item of full credit" {
        doenet r#"<document name="d">
                    <mathInput name="mi"/><p><answer name="a" response="$mi">x</answer></p>
                    <problem name="pr"/>
                  </document>"#;
        expect { "d.creditAchieved" = 0.5, "d.percentCreditAchieved" = 50, "pr.creditAchieved" = 1 }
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
        doenet r#"<document name="d" lang="es"><number name="n">3</number><answer>x</answer></document>"#;
        expect { "n.value" = 3, "d.creditAchieved" = 0 }
        diagnostics["cells-unsupported-attribute"]
    }
}
