//! `<callAction>`: a button calling another component's action.

use crate::spec;

spec! {
    call_action;

    case "submits the answer it names" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <answer name="a" response="$mi">2</answer>
                  <callAction name="ca" target="$a" actionName="submitAnswer"><label>Check</label></callAction>"#;
        request { "mi.value" = 2 }
        expect { "a.credit" = 0, "a.numSubmissions" = 0 }
        act("ca", "trigger")
        expect { "a.credit" = 1, "a.numSubmissions" = 1 }
        act("ca", "callAction")
        expect { "a.numSubmissions" = 2 }
    }

    case "presses the update value it names" {
        doenet r#"<number name="n">1</number><number name="np">$n + 1</number>
                  <updateValue name="uv" target="$n" newValue="$np"><label>add</label></updateValue>
                  <callAction name="ca" target="$uv" actionName="UPDATEVALUE"><label>go</label></callAction>"#;
        act("ca", "trigger")
        expect { "n.value" = 2 }
        act("uv", "trigger")
        expect { "n.value" = 3 }
    }

    case "presses the trigger set it names, and a trigger set presses it" {
        doenet r#"<number name="n">1</number><number name="np">$n + 1</number>
                  <boolean name="b"/><not name="nb">$b</not>
                  <triggerSet name="ts"><label>both</label>
                    <updateValue target="$n" newValue="$np"/>
                    <updateValue target="$b" newValue="$nb"/>
                  </triggerSet>
                  <callAction name="ca" target="$ts" actionName="triggerActions"><label>go</label></callAction>
                  <triggerSet name="outer"><label>outer</label>
                    <callAction target="$ts" actionName="triggerActions"/>
                  </triggerSet>"#;
        act("ca", "trigger")
        expect { "n.value" = 2, "b.value" = 1 }
        act("outer", "trigger")
        expect { "n.value" = 3, "b.value" = 0 }
    }

    // An action that can never act is an error at its `actionName`, and
    // an error box in place of the button (ACTIONS-1.5).
    case "an action its target does not have is an error, and does nothing" {
        doenet r#"<number name="n">1</number>
                  <point name="p">(1, 2)</point>
                  <callAction name="ca" target="$p" actionName="notAnAction"><label>go</label></callAction>"#;
        diagnostics["doenet-w0102"]
        expect { "p.x" = 1, "n.value" = 1 }
    }

    // Each press adds its children after the target's own, and a
    // deleteChildren takes the last added (ADR 0138).
    case "addChildren adds its children to the target, and deleteChildren takes them back" {
        doenet r#"<section name="s"><p>a</p></section><collect name="c" componentType="p" from="$s"/>
                  <callAction name="add" target="$s" actionName="addChildren"><label>add</label><p>b</p></callAction>
                  <callAction name="del" target="$s" actionName="deleteChildren"><label>del</label></callAction>"#;
        expect { "c.count" = 1 }
        act("add", "trigger")
        act("add", "trigger")
        expect { "c.count" = 3 }
        act("del", "trigger")
        expect { "c.count" = 2 }
    }

    // A sampler's `resample` draws again (CHOICES-1.1, #3011).
    case "resample on a sampler draws again" {
        doenet r#"<sampleRandomNumbers name="s" numSamples="2" from="1" to="6" type="discreteUniform"/>
                  <callAction name="ca" target="$s" actionName="resample"><label>roll</label></callAction>"#;
        act("ca", "trigger")
        expect { "s.resampleCount" = 1 }
    }

    case "with no target it does nothing" {
        doenet r#"<number name="n">1</number>
                  <callAction name="ca" actionName="submitAnswer"><label>go</label></callAction>"#;
        act("ca", "trigger")
        expect { "n.value" = 1 }
    }

    // Its label as text (INHERITANCE-1.9, #2984).
    case "its label is its name with labelIsName" {
        doenet r#"<number name="n">0</number><updateValue name="uv" target="$n" newValue="$n+1"/><callAction name="roll_dice" target="$uv" actionName="updateValue" labelIsName/><triggerSet name="go_now" labelIsName><updateValue target="$n" newValue="$n+1"/></triggerSet><text name="t">$roll_dice.label|$go_now.label</text>"#;
        expect { "t.value" = "roll dice|go now" }
    }

    // A deleteChildren on an extend removes what was added to the extend,
    // never what was added to its source, which it shows (#5335).
    case "deleteChildren on an extend removes only the extend's additions" {
        doenet r#"<tabular name="t"><row><cell>a</cell></row></tabular><tabular name="t2" extend="$t"/>
                  <callAction name="add" target="$t" actionName="addChildren"><label>1</label><row><cell>b</cell></row></callAction>
                  <callAction name="add2" target="$t2" actionName="addChildren"><label>2</label><row><cell>c</cell></row></callAction>
                  <callAction name="del2" target="$t2" actionName="deleteChildren" number="1"><label>3</label></callAction>
                  <text name="n"><count><collect from="$t" componentType="row"/></count> <count><collect from="$t2" componentType="row"/></count></text>"#;
        act("add", "callAction")
        expect { "n.value" = "2 2" }
        act("del2", "callAction")
        expect { "n.value" = "2 2" }
        act("add2", "callAction")
        expect { "n.value" = "2 3" }
        act("del2", "callAction")
        expect { "n.value" = "2 2" }
    }

    // Cells added to an extend of a spreadsheet are the extend's own, and
    // an extend of that shows them; the source doesn't have them (#5319).
    case "cells added to an extend of a spreadsheet are its own" {
        doenet r#"<spreadsheet name="s" minNumRows="1" minNumColumns="3"><cell>a</cell></spreadsheet><spreadsheet extend="$s" name="s2"/><spreadsheet extend="$s2" name="s3"/>
                  <callAction name="add" target="$s2" actionName="addChildren"><label>A</label><cell rowNum="1" colNum="B">x</cell></callAction>
                  <callAction name="add0" target="$s" actionName="addChildren"><label>B</label><cell rowNum="1" colNum="C">y</cell></callAction>
                  <callAction name="del" target="$s2" actionName="deleteChildren" number="1"><label>D</label></callAction>
                  <text name="t">$s.cellB1 $s.cellC1 | $s2.cellB1 $s2.cellC1 | $s3.cellB1 $s3.cellC1</text>"#;
        act("add", "callAction")
        expect { "t.value" = " | x | x " }
        act("add0", "callAction")
        expect { "t.value" = " y | x y | x y" }
        act("del", "callAction")
        expect { "t.value" = " y | y | y" }
    }
}
