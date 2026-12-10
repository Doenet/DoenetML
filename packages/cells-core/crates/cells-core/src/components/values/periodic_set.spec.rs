//! `<periodicSet>`: the scenarios of the current core's
//! `periodicset.test.ts` ("match given periodic set") and its props.

use crate::spec;

spec! {
    periodic_set;

    case "its offsets, period and whether an offset is redundant" {
        doenet r#"<periodicSet name="s" offsets="pi/4 3pi/4" period="pi"/>
                  <periodicSet name="r" offsets="1 8 3" period="7" minIndex="-2" maxIndex="5"/>
                  <periodicSet name="e"/>"#;
        expect { "s.numOffsets" = 2, "s.redundantOffsets" = 0, "s.period" = "π",
                 "r.numOffsets" = 3, "r.redundantOffsets" = 1, "r.minIndex" = -2, "r.maxIndex" = 5,
                 "e.numOffsets" = 0, "e.redundantOffsets" = 0, "e.value" = "" }
    }

    case "matching a given periodic set" {
        doenet r#"<mathInput list name="o"/>
                  <mathInput name="p"/>
                  <answer name="ans">
                    <award><when>
                      <periodicSet name="s1" offsets="$o" period="$p"/>
                      =
                      <periodicSet name="s2" offsets="pi/4 3pi/4" period="pi"/>
                    </when></award>
                  </answer>"#;
        expect { "s1.value" = "＿", "ans.credit" = 0 }
        request { "o.expr" = "-pi/4" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0, "s1.value" = "＿" }
        request { "p.expr" = "pi/2" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1, "s1.numOffsets" = 1 }
        // A period an irrational factor of the other's.
        request { "p.expr" = "1" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0 }
        request { "p.expr" = "pi" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0 }
    }

    case "offsets from a list math input, one redundant" {
        doenet r#"<mathInput list name="o" prefill="-pi/4, pi/4, 3pi/4"/>
                  <mathInput list name="q" prefill="-pi/4, pi/4"/>
                  <periodicSet name="s0" offsets="pi/4 3pi/4" period="pi"/>
                  <periodicSet name="s1" offsets="$o" period="pi"/>
                  <periodicSet name="s2" offsets="$q" period="pi"/>
                  <boolean name="b1">$s1 = $s0</boolean>
                  <boolean name="b2">$s2 = $s0</boolean>"#;
        expect { "s1.numOffsets" = 3, "s1.redundantOffsets" = 1,
                 "s2.numOffsets" = 2, "s2.redundantOffsets" = 0,
                 "b1.value" = 1, "b2.value" = 1 }
    }
}
