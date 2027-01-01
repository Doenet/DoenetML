//! `<repeatForSequence>`: one iteration per number of the sequence its
//! `from`, `to`, `step`, `length` give, each with that
//! number as its `valueName` and its place as its `indexName`.

use crate::spec;

spec! {
    repeat_for_sequence;

    case "from, to and step count the iterations and give each its value" {
        doenet r#"<repeatForSequence name="r" from="0" to="1" step="0.25" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 5, "r[1].m.value" = 0, "r[2].m.value" = 0.25, "r[5].m.value" = 1 }
    }

    // LISTS-2.3: a property after a collection is its own; one of its
    // items' names nothing, with an error suggesting an item or the count.
    case "a property of its items after it names nothing" {
        doenet r#"<repeatForSequence name="Ps" to="2" valueName="v"><point name="P">($v, 1)</point></repeatForSequence><p>$Ps.x</p>"#;
        diagnostics["doenet-w0200"]
    }

    case "from 1 by 1 by default" {
        doenet r#"<repeatForSequence name="r" to="3" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 3, "r[1].m.value" = 1, "r[3].m.value" = 3 }
    }

    case "a length counts the iterations from from by step" {
        doenet r#"<repeatForSequence name="r" from="2" step="3" length="4" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 4, "r[2].m.value" = 5, "r[4].m.value" = 11 }
    }

    // `to` and `length` with no `step` give the step, as a sequence's do
    // (#3793); a length of 1 is `from` alone.
    case "from, to and length give the step" {
        doenet r#"<numberInput name="n" value="3"/>
                  <repeatForSequence name="r" from="3" to="5" length="$n" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 3, "r[1].m.value" = 3, "r[2].m.value" = 4, "r[3].m.value" = 5 }
        request { "n.value" = 1 }
        expect { "r.count" = 1, "r[1].m.value" = 3 }
    }

    // Without a `from` they count back from `to`, by `step` or by 1.
    case "to and length with no from count back from to" {
        doenet r#"<numberInput name="n" value="3"/>
                  <repeatForSequence name="r" to="10" length="$n" valueName="v"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence name="s" to="10" step="2" length="$n" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        diagnostics["cells-parameter-may-empty", "cells-parameter-may-empty"]
        expect { "r.count" = 3, "r[1].m.value" = 8, "r[3].m.value" = 10, "s[1].m.value" = 6, "s[3].m.value" = 10 }
        request { "n.value" = 2 }
        expect { "r.count" = 2, "r[1].m.value" = 9, "r[2].m.value" = 10, "s[1].m.value" = 8 }
    }

    case "an extend takes the length it is given" {
        doenet r#"<numberInput name="n" value="3"/>
                  <repeatForSequence name="r" from="2" length="$n" valueName="v"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence extend="$r" name="e"/>"#;
        diagnostics["cells-parameter-may-empty"]
        // Its length is the referent's, not its own `to`'s count, NaN
        // (REFERENCES-1.9, ADR 0032).
        expect { "e.length" = 3, "e.count" = 3, "e[3].m.value" = 4 }
        request { "n.value" = 1 }
        expect { "e.count" = 1, "e[1].m.value" = 2 }
    }

    case "no to and no length: ten iterations, as a sequence has ten values" {
        doenet r#"<numberInput name="n" value="2"/>
                  <repeatForSequence name="r"><number name="m">1</number></repeatForSequence>
                  <repeatForSequence name="s" from="$n" step="3" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 10, "s.count" = 10, "s[10].m.value" = 29 }
        request { "n.value" = 5 }
        expect { "s.count" = 10, "s[1].m.value" = 5 }
    }

    // As a `<sequence>` counts it, and as the current core does: what
    // counted NaN had a text of its items show a blank for each it could.
    case "a length that is no number counts none, and is a number again" {
        doenet r#"<mathInput name="n" prefill="0/0"/><repeatForSequence name="r" length="$n" valueName="v"><math>$v x</math></repeatForSequence>
                  <text name="t">$r</text><number name="k">$r.numItems</number>"#;
        diagnostics["doenet-i0012"]
        expect { "r.count" = 0, "k.value" = 0, "t.numCharacters" = 0 }
        request { "n.value" = 2 }
        expect { "r.count" = 2, "k.value" = 2 }
    }

    case "the index counts from 1, whatever the values" {
        doenet r#"<repeatForSequence name="r" from="10" step="5" length="3" valueName="v" indexName="i">
                    <number name="m">$v</number><number name="k">$i</number>
                  </repeatForSequence>"#;
        expect { "r[2].m.value" = 15, "r[2].k.value" = 2, "r[3].k.value" = 3 }
    }

    case "the length is a whole number, rounded, and none below zero" {
        doenet r#"<numberInput name="n" value="2.9"/>
                  <repeatForSequence name="r" length="$n"><point/></repeatForSequence>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 3 }
        request { "n.value" = -3 }
        expect { "r.count" = 0 }
        request { "n.value" = 3.2 }
        expect { "r.count" = 3 }
    }

    // #3793: the values a `<sequence>` with the same attributes has.
    case "it goes over the values of a sequence with its attributes" {
        doenet r#"<repeatForSequence name="a" valueName="v"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence name="b" from="8" valueName="v"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence name="c" to="6" step="2" valueName="v"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence name="d" to="5" length="2" valueName="v"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence name="e" from="2" to="5" length="2" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "a.count" = 10, "a[10].m.value" = 10, "b.count" = 10, "b[10].m.value" = 17,
                 "c.count" = 3, "c[1].m.value" = 2, "d.count" = 2, "d[1].m.value" = 4,
                 "e.count" = 2, "e[2].m.value" = 5 }
    }

    case "the count follows its inputs, a new iteration from the template" {
        doenet r#"<numberInput name="n" value="3"/>
                  <graph><repeatForSequence name="r" length="$n" valueName="v">
                    <point name="p" x="$v" y="1"/>
                  </repeatForSequence></graph>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 3, "r[3].p.x" = 3, "r[2].p.y" = 1 }
        request { "n.value" = 5 }
        expect { "r.count" = 5, "r[5].p.x" = 5, "r[5].p.y" = 1 }
        request { "n.value" = 1 }
        expect { "r.count" = 1 }
    }

    case "a coordinate that is the value reads only constants: a drag of it is dropped" {
        doenet r#"<graph><repeatForSequence name="r" length="3" valueName="v">
                    <point name="p" x="$v" y="1"/>
                  </repeatForSequence></graph>"#;
        request { "r[2].p.x" = 5 }
        dropped(1)
        expect { "r[2].p.x" = 2 }
        request { "r[2].p.y" = 4 }
        expect { "r[2].p.y" = 4, "r[1].p.y" = 1 }
    }

    // `type="letters"` and `type="math"` read from, to and step as letters
    // or math, the values counted when compiled (ADR 0074).
    case "a sequence of letters, less what it excludes" {
        doenet r#"<repeatForSequence type="letters" from="f" to="l" step="3" exclude="i" valueName="l" name="r"><text name="t">We have $l.</text></repeatForSequence>"#;
        expect { "r.count" = 2, "r[1].t.value" = "We have f.", "r[2].t.value" = "We have l." }
    }

    case "a sequence of math steps symbolically" {
        doenet r#"<repeatForSequence type="math" from="x" step="h" length="3" valueName="v" name="r"><text name="t">$v</text></repeatForSequence>"#;
        expect { "r.count" = 3, "r[1].t.value" = "x", "r[2].t.value" = "h + x", "r[3].t.value" = "2 h + x" }
    }

    // #3793.
    case "a sequence of letters whose parameter follows a value is followed" {
        doenet r#"<textInput name="f" prefill="c"/><repeatForSequence type="letters" from="$f" to="e" exclude="d" valueName="l" name="r"><text name="t">$l!</text></repeatForSequence>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 2, "r[1].t.value" = "c!", "r[2].t.value" = "e!" }
        request { "f.value" = "e" }
        expect { "r.count" = 1, "r[1].t.value" = "e!" }
        request { "f.value" = "1" }
        expect { "r.count" = 0 }
    }

    case "a sequence of math whose parameter follows a value is followed" {
        doenet r#"<mathInput name="f" prefill="x"/><repeatForSequence type="math" from="$f" step="h" length="2" valueName="v" name="r"><text name="t">$v</text></repeatForSequence>"#;
        expect { "r.count" = 2, "r[1].t.value" = "x", "r[2].t.value" = "h + x" }
    }

    case "a copy that writes another parameter goes over the values it makes" {
        doenet r#"<textInput name="f" prefill="b"/><repeatForSequence type="letters" from="a" length="2" valueName="v" name="r"><text name="t">$v</text></repeatForSequence>
                  <repeatForSequence copy="$r" name="q" from="$f"/>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 2, "q.count" = 2, "q[2].t.value" = "c" }
    }

    // #3003: an exclude that follows a value counts the iterations where
    // it runs, each value the place's number left.
    case "an exclude that follows a value is followed" {
        doenet r#"<mathInput name="ex" prefill="2"><label>e</label></mathInput>
                  <repeatForSequence name="r" from="1" to="3" exclude="$ex" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        diagnostics ["cells-setting-default"]
        expect { "r.numItems" = 2, "r[1].m.value" = 1, "r[2].m.value" = 3 }
        request { "ex.value" = 3 }
        expect { "r.numItems" = 2, "r[2].m.value" = 2 }
    }

    case "type number, or one it does not allow, is numbers" {
        doenet r#"<repeatForSequence type="number" to="2" valueName="v" name="r"><number name="m">$v</number></repeatForSequence>
                  <repeatForSequence type="bogus" to="2" valueName="v" name="q"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 2, "r[2].m.value" = 2, "q.count" = 2, "q[2].m.value" = 2 }
        diagnostics["cells-bad-keyword"]
    }
}
