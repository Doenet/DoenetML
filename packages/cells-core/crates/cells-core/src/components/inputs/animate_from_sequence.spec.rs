//! `<animateFromSequence>`: each step an action the host calls on its
//! clock (ADR 0116).

use crate::spec;

spec! {
    animate_from_sequence;

    case "steps its target through the sequence while on, and loops" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="4"/>
                  <number name="v" extend="$a.value"/>"#;
        expect { "a.animationOn" = 0, "a.selectedIndex" = 1, "a.numValues" = 4, "v.value" = 1 }
        // Off, a step does nothing.
        act("a", "advanceAnimation")
        expect { "n.value" = 1, "a.selectedIndex" = 1 }
        act("a", "startAnimation")
        expect { "a.animationOn" = 1, "n.value" = 1 }
        act("a", "advanceAnimation")
        expect { "n.value" = 2, "a.selectedIndex" = 2, "v.value" = 2 }
        act("a", "advanceAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 4, "a.selectedIndex" = 4 }
        act("a", "advanceAnimation")
        expect { "n.value" = 1, "a.selectedIndex" = 1, "a.animationOn" = 1 }
        act("a", "stopAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 1, "a.animationOn" = 0 }
        act("a", "toggleAnimation")
        expect { "a.animationOn" = 1 }
        act("a", "toggleAnimation")
        expect { "a.animationOn" = 0 }
    }

    case "the host's clock steps it: once per interval passed, from when it learned the time" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="4" animationInterval="250"/>"#;
        // Off, the time changes nothing.
        act("a", "animateTo", [1000])
        expect { "a.lastStepAt" = f64::NAN, "n.value" = 1 }
        act("a", "startAnimation")
        // The first time it hears is when it started.
        act("a", "animateTo", [1000])
        expect { "a.lastStepAt" = 1000, "n.value" = 1 }
        // Not yet due.
        act("a", "animateTo", [1249])
        expect { "a.lastStepAt" = 1000, "n.value" = 1 }
        // Due at 1250; called late, it counts from when the step was due.
        act("a", "animateTo", [1300])
        expect { "a.lastStepAt" = 1250, "n.value" = 2 }
        act("a", "animateTo", [1800])
        expect { "a.lastStepAt" = 1500, "n.value" = 3 }
        act("a", "animateTo", [1800])
        expect { "a.lastStepAt" = 1750, "n.value" = 4 }
        act("a", "animateTo", [1800])
        expect { "a.lastStepAt" = 1750, "n.value" = 4 }
        // Started again, it forgets when it last stepped.
        act("a", "stopAnimation")
        act("a", "animateTo", [9000])
        expect { "a.lastStepAt" = 1750, "n.value" = 4 }
        act("a", "startAnimation")
        expect { "a.lastStepAt" = f64::NAN }
        act("a", "animateTo", [9000])
        expect { "a.lastStepAt" = 9000, "n.value" = 4 }
    }

    case "far behind the clock, it takes one step and goes on from now" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="4" animationInterval="10" animationOn/>"#;
        act("a", "animateTo", [0])
        act("a", "animateTo", [20000])
        expect { "a.lastStepAt" = 20000, "n.value" = 2 }
        act("a", "animateTo", [20009])
        expect { "n.value" = 2 }
    }

    case "goes on past a thousand values" {
        doenet r#"<number name="n">1100</number>
                  <animateFromSequence name="a" target="$n" from="1" to="1200"/>"#;
        act("a", "startAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 1101, "a.selectedIndex" = 1101, "a.numValues" = 1200 }
    }

    case "starts from the value nearest its target's" {
        doenet r#"<number name="n">5.4</number>
                  <animateFromSequence name="a" target="$n" from="2" to="10" step="2"/>"#;
        act("a", "startAnimation")
        expect { "a.selectedIndex" = 3, "n.value" = 6 }
        act("a", "advanceAnimation")
        expect { "a.selectedIndex" = 4, "n.value" = 8 }
    }

    case "a mode that runs once stops at the end, and starts over from it" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="3" animationMode="increase once" animationOn/>"#;
        expect { "a.animationOn" = 1 }
        act("a", "advanceAnimation")
        expect { "n.value" = 2, "a.animationOn" = 1 }
        act("a", "advanceAnimation")
        expect { "n.value" = 3, "a.animationOn" = 0 }
        act("a", "startAnimation")
        expect { "n.value" = 1, "a.selectedIndex" = 1, "a.animationOn" = 1 }
    }

    case "decreasing, and oscillating turns at each end" {
        doenet r#"<number name="n">3</number><number name="m">1</number>
                  <animateFromSequence name="d" target="$n" from="1" to="3" animationMode="decrease"/>
                  <animateFromSequence name="o" target="$m" from="1" to="3" animationMode="oscillate"/>"#;
        act("d", "startAnimation")
        act("d", "advanceAnimation")
        expect { "n.value" = 2 }
        act("d", "advanceAnimation")
        act("d", "advanceAnimation")
        expect { "n.value" = 3 }
        act("o", "startAnimation")
        act("o", "advanceAnimation")
        act("o", "advanceAnimation")
        expect { "m.value" = 3, "o.direction" = 0 }
        act("o", "advanceAnimation")
        expect { "m.value" = 2 }
        act("o", "advanceAnimation")
        expect { "m.value" = 1, "o.direction" = 1 }
        act("o", "advanceAnimation")
        expect { "m.value" = 2 }
    }

    case "steps a point's coordinate" {
        doenet r#"<graph><point name="P">(1, 2)</point></graph>
                  <animateFromSequence name="a" target="$P.x" from="1" to="5" animationOn/>"#;
        act("a", "advanceAnimation")
        expect { "P.x" = 2, "P.y" = 2 }
    }

    case "with allowAdjustmentsWhileRunning, steps from its target's value" {
        doenet r#"<numberInput name="n" value="1"><label>n</label></numberInput>
                  <animateFromSequence name="a" target="$n" from="1" to="10" animationOn allowAdjustmentsWhileRunning/>
                  <animateFromSequence name="b" target="$n" from="1" to="10" animationOn/>"#;
        request { "n.value" = 6 }
        act("a", "advanceAnimation")
        expect { "n.value" = 7 }
        // Without it, from its own place.
        act("b", "advanceAnimation")
        expect { "n.value" = 2 }
    }

    case "letters step a text" {
        doenet r#"<text name="t">b</text>
                  <animateFromSequence name="a" type="letters" target="$t" from="a" to="d"/>
                  <text name="v" extend="$a.value"/>"#;
        expect { "v.value" = "a" }
        act("a", "startAnimation")
        expect { "a.selectedIndex" = 2, "t.value" = "b", "v.value" = "b" }
        act("a", "advanceAnimation")
        expect { "t.value" = "c", "v.value" = "c" }
    }

    // Its index wraps by an operator chain reading its count
    // (`tests/inverse_context.rs`), which a step's request goes through;
    // an input bound to it is refused, as a request reaching its source
    // twice.
    case "excludes values" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="5" exclude="2 4"/>"#;
        expect { "a.numValues" = 3 }
        act("a", "startAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 3 }
        act("a", "advanceAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 1, "a.selectedIndex" = 1, "a.value" = 1 }
    }

    case "with no target it steps its own value" {
        doenet r#"<animateFromSequence name="a" from="10" to="30" step="10" animationOn/>"#;
        act("a", "advanceAnimation")
        expect { "a.value" = 20 }
    }

    case "steps a math" {
        doenet r#"<math name="m">1</math>
                  <animateFromSequence name="a" target="$m" from="1" to="5" animationOn/>"#;
        act("a", "advanceAnimation")
        expect { "m.value" = 2 }
    }

    case "refused: math" {
        doenet r#"<animateFromSequence type="math" from="x" to="x+2"/>"#;
        diagnostics["cells-unsupported"]
    }
    case "hidden, it still animates" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" hide target="$n" from="1" to="4"/>"#;
        expect { "a.hide" = 1 }
        act("a", "startAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 2, "a.selectedIndex" = 2, "a.animationOn" = 1 }
        act("a", "advanceAnimation")
        expect { "n.value" = 3 }
    }

    // CORE-REQUESTS row 86: `animationOn` turning on, however it turns
    // on, starts it as `startAnimation` does.
    case "an input turning animationOn on starts it from its target's value" {
        doenet r#"<text name="a">z</text>
                  <animateFromSequence type="letters" name="x" animationMode="decrease" animationOn="$b"
                    target="$a" animationInterval="100" from="e" to="z" step="3"/>
                  <booleanInput name="b"/>"#;
        expect { "x.value" = "e", "a.value" = "z" }
        request { "b.value" = 1 }
        expect { "x.animationOn" = 1, "x.value" = "z", "a.value" = "z" }
        act("x", "advanceAnimation")
        expect { "x.value" = "w", "a.value" = "w" }
        request { "b.value" = 0 }
        expect { "x.animationOn" = 0, "x.value" = "w" }
    }

    case "an input turning a mode that runs once on starts it from its target's value" {
        doenet r#"<text name="a">z</text>
                  <animateFromSequence type="letters" name="x" animationMode="decrease once" animationOn="$b"
                    target="$a" from="e" to="z" step="3"/>
                  <booleanInput name="b"/>"#;
        request { "b.value" = 1 }
        expect { "x.value" = "z" }
        act("x", "advanceAnimation")
        expect { "x.value" = "w", "a.value" = "w", "x.animationOn" = 1 }
    }

    case "an input turning it on starts it from the value nearest its target's" {
        doenet r#"<number name="n">89.8</number>
                  <animateFromSequence name="x" animationOn="$b" target="$n" from="1" to="100"/>
                  <booleanInput name="b"/>"#;
        request { "b.value" = 1 }
        expect { "x.value" = 90, "n.value" = 90 }
    }

    case "started by its action, it moves once" {
        doenet r#"<number name="n">5</number>
                  <animateFromSequence name="o" target="$n" from="1" to="5" animationMode="oscillate"/>"#;
        act("o", "startAnimation")
        expect { "n.value" = 5, "o.direction" = 0 }
        act("o", "advanceAnimation")
        expect { "n.value" = 4 }
    }

    // CORE-REQUESTS row 87.
    case "excludes more than ten values" {
        doenet r#"<number name="n">-1000</number>
                  <animateFromSequence name="a" target="$n" from="-1000" to="1000" step="100"
                    exclude="0 200 -200 300 -300 400 -400 700 -700 800 -800"/>"#;
        expect { "a.numValues" = 10 }
        act("a", "startAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = -900 }
        act("a", "advanceAnimation")
        act("a", "advanceAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = -100 }
        act("a", "advanceAnimation")
        expect { "n.value" = 100 }
    }

    // CORE-REQUESTS row 88.
    case "animationMode and allowAdjustmentsWhileRunning by reference" {
        doenet r#"<textInput name="mode" prefill="decrease"/>
                  <booleanInput name="aw"/>
                  <numberInput name="n" value="3"/>
                  <animateFromSequence name="a" target="$n" from="1" to="5"
                    animationMode="$mode" allowAdjustmentsWhileRunning="$aw"/>
                  <text name="d" extend="$a.currentAnimationDirection"/>
                  <text name="m" extend="$a.animationMode"/>"#;
        expect { "d.value" = "decrease", "m.value" = "decrease", "a.allowAdjustmentsWhileRunning" = 0 }
        act("a", "startAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 2 }
        request { "aw.value" = 1 }
        request { "n.value" = 5 }
        act("a", "advanceAnimation")
        expect { "n.value" = 4 }
    }

    case "currentAnimationDirection follows its mode until it turns" {
        doenet r#"<number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="3" animationMode="oscillate"/>
                  <text name="d" extend="$a.currentAnimationDirection"/>"#;
        expect { "d.value" = "increase" }
        act("a", "startAnimation")
        act("a", "advanceAnimation")
        act("a", "advanceAnimation")
        expect { "n.value" = 3, "d.value" = "decrease" }
    }

    case "what waits on it acts once when its action starts or stops it" {
        doenet r#"<number name="k">0</number><number name="n">1</number>
                  <animateFromSequence name="a" target="$n" from="1" to="5"/>
                  <updateValue name="u" target="$k" newValue="$k+1" triggerWith="$a"/>"#;
        act("a", "startAnimation")
        expect { "k.value" = 1, "a.animationOn" = 1 }
        act("a", "stopAnimation")
        expect { "k.value" = 2 }
        act("a", "toggleAnimation")
        expect { "k.value" = 3 }
        act("a", "toggleAnimation")
        expect { "k.value" = 4, "a.animationOn" = 0 }
    }
}
