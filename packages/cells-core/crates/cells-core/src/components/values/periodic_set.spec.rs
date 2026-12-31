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
                 "e.numOffsets" = 0, "e.redundantOffsets" = 0, "e.value" = "＿" }
    }

    case "a period written with a space is one period, and its listing" {
        doenet r#"<periodicSet name="s" offsets="pi/4 3pi/4" period="pi"
                    minIndexAsList="0" maxIndexAsList="2"/>
                  <periodicSet name="t" offsets="0 pi" period="2 pi"/>
                  <periodicSet name="u" offsets="0" period="1" minIndexAsList="-2" maxIndexAsList="2"/>
                  <text name="read">$t.asList</text>"#;
        expect { "t.period" = "2 π", "t.numOffsets" = 2,
                 "s.asList" = "..., π/4, 3 π/4, 5 π/4, 7 π/4, 9 π/4, 11 π/4, ...",
                 "t.asList" = "..., -2 π, -π, 0, π, 2 π, 3 π, ...",
                 "read.value" = "..., -2 π, -π, 0, π, 2 π, 3 π, ...",
                 "u.asList" = "..., -2, -1, 0, 1, 2, ...",
                 "t.minIndexAsList" = -1, "t.maxIndexAsList" = 1 }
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

    case "the most offsets, and one more" {
        doenet r#"<periodicSet name="s" offsets="1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64" period="1000"/>
                  <periodicSet name="t" offsets="1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65" period="1000"/>"#;
        expect { "s.numOffsets" = 64 }
        diagnostics["cells-unsupported"]
    }

    // Its offsets and its period read as its reading settings say, beside
    // a reference too.
    case "its reading settings read its offsets and its period" {
        doenet r#"<math name="r">z</math>
                  <periodicSet name="s" offsets="xy h(x) h($r)" period="2E3" splitSymbols="false" functionSymbols="h" parseScientificNotation/>
                  <periodicSet name="d" offsets="xy" period="2"/>
                  <math name="o" extend="$s.offsets"/><math name="p" extend="$s.period"/><math name="q" extend="$d.offsets"/>"#;
        expect { "o.expr" = "xy, h(x), h(z)", "p.expr" = "2000", "q.expr" = "x y" }
    }

    // The current core's `periodicSetEquality`: a list shows a set of one
    // offset by dots at both ends and enough of its items in order.
    case "a list that shows a set matches it (numPeriodicSetMatchesRequired)" {
        doenet r#"<periodicSet name="s" offsets="pi/4" period="pi"/><periodicSet name="s2" offsets="pi/4 3pi/4" period="pi"/>
                  <mathInput list name="three" prefill="..., 5pi/4, 9pi/4, 13pi/4, ..."/><mathInput list name="two" prefill="..., pi/4, 5pi/4, ..."/>
                  <mathInput list name="open" prefill="pi/4, 5pi/4, 9pi/4, ..."/><mathInput list name="skips" prefill="..., pi/4, 5pi/4, 13pi/4, ..."/>
                  <mathInput list name="off" prefill="..., pi/3, 4pi/3, 7pi/3, ..."/>
                  <boolean name="a">$three = $s</boolean><boolean name="b">$s = $three</boolean><boolean name="c">$two = $s</boolean>
                  <boolean name="d" numPeriodicSetMatchesRequired="2">$two = $s</boolean><boolean name="e" numPeriodicSetMatchesRequired="4">$three = $s</boolean>
                  <boolean name="f">$open = $s</boolean><boolean name="g">$skips = $s</boolean><boolean name="h">$off = $s</boolean><boolean name="i">$three = $s2</boolean>"#;
        expect { "a.value" = 1, "b.value" = 1, "c.value" = 0, "d.value" = 1, "e.value" = 0,
                 "f.value" = 0, "g.value" = 0, "h.value" = 0, "i.value" = 0 }
    }

    case "matchPartial of a periodic set" {
        doenet r#"<periodicSet name="s" offsets="pi/4" period="pi"/><periodicSet name="s2" offsets="pi/4 3pi/4" period="pi"/>
                  <mathInput list name="two" prefill="..., pi/4, 5pi/4, ..."/><mathInput list name="open" prefill="pi/4, 5pi/4, 9pi/4"/>
                  <answer name="a" matchPartial><award><when>$s = $s2</when></award></answer>
                  <answer name="b" matchPartial><award><when>$two = $s</when></award></answer>
                  <answer name="c" matchPartial numPeriodicSetMatchesRequired="2"><award><when>$two = $s</when></award></answer>
                  <answer name="d" matchPartial><award><when>$open = $s</when></award></answer>"#;
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 0.5, "b.credit" = 2.0 / 3.0, "c.credit" = 1, "d.credit" = 0.9 }
    }

    // A full simplify of its value assumes what `assumptions` says, as a
    // `<math>`'s (ADR 0102), as the current core's: its offsets simplified
    // under them. Its `expr` reads under the engine's name for it, which
    // it shows as `periodic_set`.
    case "it simplifies under its assumptions" {
        doenet r#"<periodicSet name="a" offsets="sqrt(x^2)" period="2pi" simplify="full" assumptions="x>0"/>
                  <periodicSet name="b" offsets="sqrt(x^2)" period="2pi" simplify="full"/>
                  <math name="r">$a.assumptions</math>"#;
        diagnostics []
        expect { "a.expr" = "discrete_infinite_set((x, 2 π, -∞, ∞))", "b.expr" = "discrete_infinite_set((sqrt(x^2), 2 π, -∞, ∞))", "r.expr" = "x > 0" }
    }
}
