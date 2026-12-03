//! `<repeatForSequence>`: one iteration per number of the sequence its
//! `from`, `to`, `step`, `length` and `maxNumber` give, each with that
//! number as its `valueName` and its place as its `indexName`.

use crate::spec;

spec! {
    repeat_for_sequence;

    case "from, to and step count the iterations and give each its value" {
        doenet r#"<repeatForSequence name="r" from="0" to="1" step="0.25" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 5, "r[1].m.value" = 0, "r[2].m.value" = 0.25, "r[5].m.value" = 1 }
    }

    case "from 1 by 1 by default" {
        doenet r#"<repeatForSequence name="r" to="3" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 3, "r[1].m.value" = 1, "r[3].m.value" = 3 }
    }

    case "a length counts the iterations from from by step" {
        doenet r#"<repeatForSequence name="r" from="2" step="3" length="4" valueName="v"><number name="m">$v</number></repeatForSequence>"#;
        expect { "r.count" = 4, "r[2].m.value" = 5, "r[4].m.value" = 11 }
    }

    case "no to and no length: a NaN count, no iterations" {
        doenet r#"<repeatForSequence name="r"><number name="m">1</number></repeatForSequence>"#;
        expect { "r.count" = f64::NAN }
    }

    case "the index counts from 1, whatever the values" {
        doenet r#"<repeatForSequence name="r" from="10" step="5" length="3" valueName="v" indexName="i">
                    <number name="m">$v</number><number name="k">$i</number>
                  </repeatForSequence>"#;
        expect { "r[2].m.value" = 15, "r[2].k.value" = 2, "r[3].k.value" = 3 }
    }

    case "the length is floored, at least zero, and at most maxNumber" {
        doenet r#"<numberInput name="n" value="2.9"/>
                  <repeatForSequence name="r" length="$n" maxNumber="4"><point/></repeatForSequence>"#;
        expect { "r.count" = 2 }
        request { "n.value" = -3 }
        expect { "r.count" = 0 }
        request { "n.value" = 1e9 }
        expect { "r.count" = 4 }
        request { "n.value" = 3.2 }
        expect { "r.count" = 3 }
    }

    case "the count follows its inputs, a new iteration from the template" {
        doenet r#"<numberInput name="n" value="3"/>
                  <graph><repeatForSequence name="r" length="$n" valueName="v">
                    <point name="p" x="$v" y="1"/>
                  </repeatForSequence></graph>"#;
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
}
