//! `<updateValue>`: a button setting another component's value, pressed
//! by a student, by its condition's rise, or after what it waits on.

use crate::spec;

spec! {
    update_value;

    case "a press sets its target to its new value" {
        doenet r#"<number name="n">1</number><number name="np">$n + 1</number>
                  <updateValue name="uv" target="$n" newValue="$np"><label>add</label></updateValue>"#;
        expect { "uv.hide" = 0 }
        act("uv", "trigger")
        expect { "n.value" = 2 }
        act("uv", "updateValue")
        expect { "n.value" = 3 }
    }

    // `()` is a blank, as in a list's content (#3988): an entry blanked,
    // a list of one blank entry.
    case "a newValue of () blanks a math list's entry, and makes the list one blank" {
        doenet r#"<list name="l">1 2 3</list>
                  <updateValue name="v" target="$l[2]" newValue="()"><label>Clear 2</label></updateValue>
                  <updateValue name="u" target="$l" newValue="()"><label>Reset</label></updateValue>
                  <text name="t">$l</text>"#;
        diagnostics[]
        act("v", "updateValue")
        expect { "t.value" = "1, ＿, 3" }
        act("u", "updateValue")
        expect { "t.value" = "＿" }
    }

    // A target's `hidden` is set through its `hide` (#4771): what an
    // ancestor hides stays hidden.
    case "a press sets a graph object's hidden through its hide" {
        doenet r#"<graph decorative><polygon name="pg" vertices="(0,0) (1,0) (0,1)"/></graph>
                  <group hide><point name="P" hide>(1,1)</point></group>
                  <updateValue name="u" target="$pg.hidden" newValue="true"><label>hide</label></updateValue>
                  <updateValue name="v" target="$P.hidden" newValue="false"><label>show</label></updateValue>
                  <boolean name="a">$pg.hidden</boolean><boolean name="b">$P.hidden</boolean><boolean name="c">$P.hide</boolean>"#;
        diagnostics[]
        expect { "a.value" = 0 }
        act("u", "updateValue")
        expect { "a.value" = 1 }
        act("v", "updateValue")
        expect { "c.value" = 0, "b.value" = 1 }
    }

    // Where nothing names its `hide`, only its `hidden` (#4771): an
    // input's, hidden and shown again.
    case "a press sets an input's hidden where only hidden is named" {
        doenet r#"<textInput name="ti" prefill="a"><label>t</label></textInput>
                  <updateValue name="h" type="boolean" target="$ti.hidden" newValue="true"><label>hide</label></updateValue>
                  <updateValue name="s" type="boolean" target="$ti.hidden" newValue="false"><label>show</label></updateValue>
                  <boolean name="b">$ti.hidden</boolean>"#;
        diagnostics[]
        expect { "b.value" = 0 }
        act("h", "updateValue")
        expect { "b.value" = 1 }
        act("s", "updateValue")
        expect { "b.value" = 0 }
    }

    // #4106: a bare extend of a list passes the write to the list it
    // extends, a new count included; the two stay one list.
    case "an extend of a list passes the write to the list" {
        doenet r#"<list name="ml" type="math">1 2</list><list name="ext" extend="$ml"/><updateValue name="uv" target="$ext" newValue="3 4 5"/>"#;
        expect { "ml.numItems" = 2, "ext.numItems" = 2 }
        act("uv", "updateValue")
        expect { "ml.numItems" = 3, "ext.numItems" = 3 }
    }

    // #4112: ACTIONS-1.4's counts, a value's and an input's left to the click.
    case "another count, both fixed by the DoenetML, can never act" {
        doenet r#"<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list>
                  <updateValue name="more" target="$l" newValue="$l, 3"/><updateValue name="none" target="$l" newValue=""/>
                  <updateValue name="same" target="$l" newValue="$b 7"/>"#;
        diagnostics["cells-action-never-acts", "cells-action-never-acts"]
        act("same", "updateValue")
        expect { "a.value" = 2, "b.value" = 7 }
    }

    // #4389: a list of points whose items read others takes as many too.
    case "a list of points with a sum of a reference takes as many as it has" {
        doenet r#"<math name="a">3</math><list name="l" type="point">(1,2) $a+1</list><text name="t">$l</text>
                  <updateValue name="few" target="$l" newValue="(1,2)"/><updateValue name="same" target="$l" newValue="(5,6) 7"/>"#;
        diagnostics["cells-action-never-acts"]
        act("same", "updateValue")
        expect { "t.value" = "(5, 6), 7", "a.value" = 6 }
    }

    case "a count a value decides is left to the click" {
        doenet r#"<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list>
                  <list name="own" type="number">5 6 7</list><mathInput list name="mi"/>
                  <updateValue name="u" target="$l" newValue="$own"/><updateValue name="v" target="$l" newValue="$mi 3"/>"#;
        expect { "a.value" = 1 }
    }

    // A live count is an info at load: a click past the maxNumber changes
    // nothing (#5179).
    case "past a maxNumber written, a fixed count can never act, and a live one is an info at load" {
        doenet r#"<list name="m" type="number" maxNumber="2">5 6</list>
                  <updateValue name="three" target="$m" newValue="7 8 9"/>
                  <updateValue name="more" target="$m" newValue="$m 9"/><updateValue name="one" target="$m" newValue="7"/>"#;
        diagnostics["cells-action-never-acts", "doenet-w0223"]
        act("one", "updateValue")
        expect { "m.numItems" = 1 }
        act("more", "updateValue")
        expect { "m.numItems" = 2 }
    }

    case "with no type, a text target takes its new value as text (ACTIONS-1.3)" {
        doenet r#"<text name="t">a</text><updateValue name="uv" target="$t" newValue="hi there"><label>u</label></updateValue>
                  <textInput name="ti" prefill="a"><label>i</label></textInput><updateValue name="uw" target="$ti" newValue="x+1"><label>w</label></updateValue>"#;
        act("uv", "trigger")
        act("uw", "trigger")
        expect { "t.value" = "hi there", "ti.value" = "x+1" }
    }

    case "its new value may be math, or a condition" {
        doenet r#"<number name="n">1</number><boolean name="b"/>
                  <updateValue name="a" target="$n" newValue="2$n + 1"><label>a</label></updateValue>
                  <updateValue name="f" target="$b" newValue="not $b"><label>f</label></updateValue>
                  <updateValue name="t" target="$b" newValue="true"><label>t</label></updateValue>
                  <updateValue name="tb" target="$b" newValue="not$b" type="boolean"><label>tb</label></updateValue>
                  <updateValue name="tn" target="$n" newValue="$n + 1" type="number"><label>tn</label></updateValue>"#;
        act("a", "trigger")
        expect { "n.value" = 3 }
        act("f", "trigger")
        expect { "b.value" = 1 }
        act("f", "trigger")
        expect { "b.value" = 0 }
        act("t", "trigger")
        expect { "b.value" = 1 }
        act("tb", "trigger")
        expect { "b.value" = 0 }
        act("tn", "trigger")
        expect { "n.value" = 4 }
    }

    case "an expression is set on a math's expression, simplified as asked" {
        doenet r#"<math name="x">x</math><math name="y">y</math>
                  <updateValue name="t" target="$x" newValue="3$x" simplify><label>t</label></updateValue>
                  <updateValue name="u" target="$y" newValue="$y + $y"><label>u</label></updateValue>"#;
        act("t", "trigger")
        expect { "x.expr" = "3 x" }
        act("t", "trigger")
        expect { "x.expr" = "9 x" }
        act("u", "trigger")
        expect { "y.expr" = "y + y" }
    }

    case "a point is set by a tuple, coordinate by coordinate" {
        doenet r#"<point name="P">(1,2)</point><point name="Q">(3,4)</point>
                  <updateValue name="a" target="$P" newValue="(3,7)"><label>a</label></updateValue>
                  <updateValue name="b" target="$Q.coords" newValue="($P.x + 1, 0)"><label>b</label></updateValue>
                  <updateValue name="c" target="$Q.x" newValue="2$Q.x"><label>c</label></updateValue>"#;
        act("a", "trigger")
        expect { "P.x" = 3, "P.y" = 7 }
        act("b", "trigger")
        expect { "Q.x" = 4, "Q.y" = 0 }
        act("c", "trigger")
        expect { "Q.x" = 8, "Q.y" = 0 }
    }

    case "math text that reads as an expression sets a number to its value" {
        doenet r#"<number name="n">1</number><number name="m">1</number>
                  <updateValue name="a" target="$n" newValue="1+1" type="number"><label>a</label></updateValue>
                  <updateValue name="b" target="$m" newValue="6/2"><label>b</label></updateValue>"#;
        act("a", "trigger")
        act("b", "trigger")
        expect { "n.value" = 2, "m.value" = 3 }
    }

    case "a condition that becomes true presses it, once per rise" {
        doenet r#"<graph><point name="P">(-1, 2)</point></graph>
                  <number name="n">0</number><number name="np">$n + 1</number>
                  <updateValue name="uv" target="$n" newValue="$np"
                    triggerWhen="$(P.x) > 0 and $(P.y) > 0"/>"#;
        expect { "uv.hide" = 1, "n.value" = 0 }
        request { "P.x" = -1, "P.y" = -7 }
        expect { "n.value" = 0 }
        request { "P.x" = 3, "P.y" = -4 }
        expect { "n.value" = 0 }
        request { "P.x" = 1, "P.y" = 7 }
        expect { "n.value" = 1 }
        // Still true: no rise.
        request { "P.x" = 5, "P.y" = 9 }
        expect { "n.value" = 1 }
        request { "P.x" = -3, "P.y" = 9 }
        expect { "n.value" = 1 }
        request { "P.x" = 4, "P.y" = 2 }
        expect { "n.value" = 2 }
    }

    case "one waiting on another is pressed after it, in a tick of its own" {
        doenet r#"<number name="n">1</number><number name="np">2 * $n</number>
                  <number name="m">1</number><number name="mp">$m + $n</number>
                  <updateValue name="a" target="$n" newValue="$np"><label>a</label></updateValue>
                  <updateValue name="b" target="$m" newValue="$mp" triggerWith="$a"/>"#;
        expect { "a.hide" = 0, "b.hide" = 1 }
        act("a", "trigger")
        // `b` reads the `n` that `a` set.
        expect { "n.value" = 2, "m.value" = 3 }
        // Pressing `b` presses nothing else.
        act("b", "trigger")
        expect { "n.value" = 2, "m.value" = 5 }
    }

    case "a student's change of an input it waits on presses it (ADR 0094)" {
        doenet r#"<booleanInput name="bi"><label>b</label></booleanInput>
                  <number name="n">1</number><number name="np">$n + 1</number>
                  <updateValue name="uv" target="$n" newValue="$np" triggerWith="$bi"/>"#;
        request { "bi.value" = 1 }
        expect { "n.value" = 2 }
        // The same value again changes nothing: no press.
        request { "bi.value" = 1 }
        expect { "n.value" = 2 }
        request { "bi.value" = 0 }
        expect { "n.value" = 3 }
    }

    case "a condition given, it waits on nothing else" {
        doenet r#"<number name="n">1</number><number name="np">$n + 1</number>
                  <number name="m">1</number><number name="mp">$m + 1</number>
                  <updateValue name="a" target="$n" newValue="$np"><label>a</label></updateValue>
                  <updateValue name="b" target="$m" newValue="$mp" triggerWith="$a" triggerWhen="false"/>"#;
        diagnostics["cells-attribute-ignored"]
        act("a", "trigger")
        expect { "n.value" = 2, "m.value" = 1 }
    }

    case "a click on what it names presses it; a focus does not" {
        doenet r#"<graph><point name="P">(1, 2)</point><point name="Q">(3, 4)</point></graph>
                  <number name="n">0</number><number name="np">$n + 1</number>
                  <updateValue name="uv" target="$n" newValue="$np" triggerWhenObjectsClicked="$P"/>
                  <number name="f">0</number><number name="fp">$f + 1</number>
                  <updateValue name="fv" target="$f" newValue="$fp" triggerWhenObjectsFocused="$Q $P"/>"#;
        act("P", "pointClicked")
        expect { "n.value" = 1, "f.value" = 0 }
        act("Q", "pointClicked")
        expect { "n.value" = 1, "f.value" = 0 }
        act("Q", "pointFocused")
        expect { "n.value" = 1, "f.value" = 1 }
        act("P", "pointFocused")
        expect { "n.value" = 1, "f.value" = 2 }
    }

    // Every graph object's click is the core's (#3346): a triangle's, a
    // rectangle's and a regular polygon's are a polygon's.
    case "a click on a line or a shape presses what waits on it" {
        doenet r#"<graph><line name="l" through="(0,0) (1,1)"/><circle name="c"/>
                    <triangle name="t"/><vector name="v"/></graph>
                  <number name="n">0</number><number name="np">$n + 1</number>
                  <updateValue name="uv" target="$n" newValue="$np" triggerWhenObjectsClicked="$l $t"/>
                  <number name="f">0</number><number name="fp">$f + 1</number>
                  <updateValue name="fv" target="$f" newValue="$fp" triggerWhenObjectsFocused="$v"/>"#;
        act("l", "lineClicked")
        expect { "n.value" = 1, "f.value" = 0 }
        act("c", "circleClicked")
        expect { "n.value" = 1 }
        act("t", "polygonClicked")
        expect { "n.value" = 2 }
        act("v", "vectorClicked")
        expect { "n.value" = 2, "f.value" = 0 }
        act("v", "vectorFocused")
        expect { "f.value" = 1 }
    }

    case "two waiting on each other stop after the cap on follow-ups" {
        doenet r#"<number name="n">0</number><number name="np">$n + 1</number>
                  <updateValue name="a" target="$n" newValue="$np" triggerWith="$b"/>
                  <updateValue name="b" target="$n" newValue="$np" triggerWith="$a"/>"#;
        act("a", "trigger")
        // The press, then 64 follow-ups.
        expect { "n.value" = 65 }
    }

    case "inside a trigger set, only the set presses it" {
        doenet r#"<booleanInput name="bi"><label>go</label></booleanInput>
                  <number name="n">1</number><number name="np">$n + 1</number>
                  <triggerSet name="ts"><label>set</label>
                    <updateValue name="uv" target="$n" newValue="$np" triggerWhen="$bi"/>
                  </triggerSet>"#;
        request { "bi.value" = 1 }
        expect { "n.value" = 1 }
        act("ts", "trigger")
        expect { "n.value" = 2 }
    }

    // A new value of text and references is them joined in the tick (ADR
    // 0053), as a label's text is; a literal is that text, and blank is
    // the empty text.
    case "a new value of text joins its text and references" {
        doenet r#"<text name="hello"></text><text name="t">x</text>
                  <updateValue name="uv" target="$hello" newValue="$hello hello" type="text"/>
                  <updateValue name="bye" target="$t" newValue="bye" type="text"/>
                  <updateValue name="blank" target="$t" newValue="" type="text"/>"#;
        act("uv", "trigger")
        act("uv", "trigger")
        expect { "hello.value" = " hello hello" }
        act("bye", "trigger")
        expect { "t.value" = "bye" }
        act("blank", "trigger")
        expect { "t.value" = "" }
    }

    case "a click on a text presses what waits on it" {
        doenet r#"<p><text name="t">here</text> <text name="u">there</text> <text name="v">other</text></p>
                  <number name="n">0</number>
                  <updateValue name="uv" target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" />
                  <updateValue name="uw" target="$n" newValue="$n+10" triggerWhen="false" triggerWhenObjectsClicked="$u" />"#;
        diagnostics["cells-attribute-ignored"]
        act("t", "textClicked")
        expect { "n.value" = 1 }
        act("u", "textClicked")
        expect { "n.value" = 1 }
        act("v", "textClicked")
        expect { "n.value" = 1 }
        act("t", "textClicked")
        expect { "n.value" = 2 }
    }

    // True or false for a number target is no number it can take: the
    // action can never act, an error at load that boxes it (#4120).
    case "true for a number target is an error at load" {
        doenet r#"<number name="n">1</number><updateValue name="uv" target="$n" newValue="true"/><updateValue name="uv2" target="$n" newValue="3"/>"#;
        diagnostics["cells-action-never-acts"]
        act("uv2", "updateValue")
        expect { "n.value" = 3 }
    }

    // An updateValue with no target can never act (#4120).
    case "an updateValue with no target is an error at load" {
        doenet r#"<number name="n">1</number><updateValue name="uv" newValue="5"/>"#;
        diagnostics["cells-action-never-acts"]
    }

    // A number for a math list's entry is that number as its expression
    // (#3163).
    case "a number for a math list's entry is written as its expression" {
        doenet r#"<list name="l">1 2 3</list><updateValue name="uv" target="$l[2]" newValue="7"/>"#;
        act("uv", "updateValue")
        expect { "l.math2" = "7" }
    }

    // A written type that disagrees with the target's is an error at it,
    // and ignored (doenet-e0096); a number and a math agree, and the
    // target's type is used.
    case "a written type that disagrees with the target is an error, and ignored" {
        doenet r#"<number name="n">1</number><updateValue name="uv" target="$n" newValue="2" type="text"/>
                  <number name="k">1</number><updateValue name="uk" target="$k" newValue="1+1" type="math"/>"#;
        diagnostics["doenet-e0096"]
        act("uv", "updateValue")
        expect { "n.value" = 2 }
        act("uk", "updateValue")
        expect { "k.value" = 2 }
    }

    // A list that is one list again passes a write of any count to it
    // (#3163).
    case "a list that is one list again passes the write to it" {
        doenet r#"<list name="l">1 2</list><list name="l3">$l</list><updateValue name="uv" target="$l3" newValue="7 8 9"/>"#;
        act("uv", "updateValue")
        expect { "l.expr" = "7, 8, 9", "l3.expr" = "7, 8, 9" }
    }

    // A sort's values take no change as a whole: an updateValue of the
    // sort can never act, an error at load (ACTIONS-1.4, #4120).
    case "a sort takes no write as a whole, an error at load" {
        doenet r#"<sort name="so">3 1 2</sort><updateValue name="uv" target="$so" newValue="5 6 7"/>"#;
        diagnostics["cells-action-never-acts"]
    }

    // A sum of two changeable values doesn't run backward (ADR 0026,
    // amended): an action on it can never act, an error at load.
    case "a sum of two changeable values can't be an action's target" {
        doenet r#"<number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><updateValue name="uv" target="$m" newValue="10"/>"#;
        diagnostics["cells-action-never-acts"]
        expect { "m.value" = 3 }
    }

    // A newValue that would change a point's or a vector's dimension,
    // both written, can never act: an error at load (INTERACTION-1.6,
    // #4120); one of the same dimension acts.
    case "a newValue of another dimension than the target's written one is an error at load" {
        doenet r#"<point name="P">(1,2)</point><updateValue name="uv" target="$P" newValue="(4,5,6)"/><updateValue name="ok" target="$P" newValue="(4,5)"/>
                  <vector name="w" tail="(1,1)">(1,2)</vector><updateValue name="head" target="$w.head" newValue="(4,5,6)"/>"#;
        diagnostics["cells-action-never-acts", "cells-action-never-acts"]
        act("ok", "updateValue")
        expect { "P.x" = 4, "P.y" = 5 }
    }

    // A choice input target chooses the choice whose text is newValue's,
    // letter case ignored (#3770); a literal naming none of its written
    // choices can never act: an error at load (#4120).
    case "a choice input target chooses by text, and a literal naming no choice is an error at load" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
                  <updateValue name="no" target="$ci" newValue="c"/><updateValue name="uv" target="$ci" newValue="B"/>"#;
        diagnostics["cells-action-never-acts"]
        act("uv", "updateValue")
        expect { "ci.selectedIndex" = 2 }
    }

    // A repeat's index and a repeatForSequence's value are constants of
    // the iteration: an action on one can never act, an error at load
    // (#4120, INHERITANCE-2.3); an iteration's value a list entry gives
    // takes the write, and a number written as `2+3` outside one is left
    // to the click.
    case "a repeat's index and a repeatForSequence's value can't be an action's target" {
        doenet r#"<repeat for="a b" indexName="i" name="r"><p>$i</p></repeat><updateValue name="ui" target="$r[2].i" newValue="7"/>
                  <p><repeatForSequence name="s" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence></p><updateValue name="us" target="$s[2]" newValue="9"/>
                  <list name="l" type="number">1 2 3</list><p><repeat name="q" for="$l" valueName="w"><number>$w + 10</number></repeat></p><updateValue name="ul" target="$q[2]" newValue="20"/>
                  <number name="n">2+3</number><updateValue name="un" target="$n" newValue="7"/><number name="t">$l[2]</number>"#;
        diagnostics["cells-action-never-acts", "cells-action-never-acts"]
        act("ul", "updateValue")
        expect { "t.value" = 10 }
    }

    // A target the DoenetML never shows, a conditionalContent whose
    // conditions are all written false, can never act: an error at load
    // (#4120, ACTIONS-1.6); one a value decides is no error.
    // A conditional that always shows a case, by its else, has no info
    // (#5179).
    case "a target a value decides the case of, with an else, has no info" {
        doenet r#"<booleanInput name="bi" prefill="true"/>
                  <conditionalContent name="cc"><case condition="$bi"><boolean>false</boolean></case><else><boolean>false</boolean></else></conditionalContent>
                  <updateValue name="u1" target="$cc" newValue="true"/>"#;
        diagnostics[]
    }

    case "a target never shown as written is an error at load" {
        doenet r#"<conditionalContent name="cc"><case condition="false"><number>1</number></case></conditionalContent><updateValue name="uc" target="$cc" newValue="5"/>
                  <booleanInput name="b"/><conditionalContent name="dd"><case condition="$b"><number>1</number></case></conditionalContent><updateValue name="ud" target="$dd" newValue="5"/>"#;
        // One a value decides is an info at load (#5179).
        diagnostics["cells-action-never-acts", "doenet-i0060"]
    }

    // A wrapper of several, a group, a repeat or a repeatForSequence, names
    // no one component to change: an error at load that quotes it
    // (ACTIONS-1.6, #4120); one of the group's or an iteration acts.
    case "a wrapper of several can't be an action's target" {
        doenet r#"<group name="g"><number name="a">1</number><number name="b">2</number></group>
                  <p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat> <repeatForSequence name="s" from="1" to="2"><number>3</number></repeatForSequence></p>
                  <updateValue name="ug" target="$g" newValue="7"/><updateValue name="ur" target="$r" newValue="7"/><updateValue name="us" target="$s" newValue="7"/>
                  <updateValue name="ua" target="$g.a" newValue="7"/><updateValue name="u2" target="$r[2]" newValue="8"/>"#;
        diagnostics["cells-action-never-acts", "cells-action-never-acts", "cells-action-never-acts"]
        act("ua", "updateValue")
        expect { "a.value" = 7 }
    }

    // An input bound to a repeatForSequence's value can never land, a
    // warning at the binding, and an action on that value, whose cell the
    // input asks already, can never act: an error at load (#4120, #3178).
    case "a repeatForSequence's value an input is bound to can't be an action's target" {
        doenet r#"<repeatForSequence from="5" to="6" valueName="v" name="r"><mathInput name="mv" bindValueTo="$v"><label>v</label></mathInput></repeatForSequence><updateValue name="uv" target="$r[2].v" newValue="100"/>"#;
        diagnostics["cells-request-lands-nowhere", "cells-action-never-acts"]
    }

    // A new value computed from points (#4098): the point they make, for a
    // point; as written, for a math.
    case "a new value reads points and a vector's props" {
        doenet r#"<vector name="v" tail="(1,1)" head="(4,3)"/><point name="P">(1,2)</point><math name="m">x</math>
                  <updateValue name="shift" target="$v.tail" newValue="$v.tail+(1,1)"/><updateValue name="twice" target="$v" newValue="2$v"/>
                  <updateValue name="move" target="$P" newValue="2$P+(1,1)"/><updateValue name="back" target="$P" newValue="-$P"/>
                  <updateValue name="sum" target="$m" newValue="$P+(1,1)"/>"#;
        act("shift", "updateValue")
        expect { "v.tail" = (2, 2), "v.head" = (4, 3) }
        act("twice", "updateValue")
        expect { "v.tail" = (2, 2), "v.head" = (6, 4) }
        act("move", "updateValue")
        expect { "P.coords" = (3, 5) }
        act("sum", "updateValue")
        expect { "m.expr" = "(3, 5) + (1, 1)" }
        act("back", "updateValue")
        expect { "P.coords" = (-3, -5) }
    }

    // One whose dimension the target can't have, or a point for a number, is
    // an error at load (#4120, INTERACTION-1.6).
    case "a new value of points that its target can't hold is an error at load" {
        doenet r#"<point name="P">(1,2)</point><number name="n">3</number>
                  <updateValue target="$P" newValue="$P+(1,1,1)"/><updateValue target="$P" newValue="(1,1,1)-2$P"/><updateValue target="$P" newValue="7"/>
                  <updateValue target="$n" newValue="$P+(1,1)"/><updateValue target="$P" newValue="$P-(1,1)"/><updateValue target="$n" newValue="$P.x+1"/>"#;
        diagnostics["cells-action-never-acts", "cells-action-never-acts", "cells-action-never-acts", "cells-action-never-acts"]
    }

    // ACTIONS-1.3 (#3592): a value into a text is as text shows it.
    case "a value of another type written into a text is its text" {
        doenet r#"<math name="m">x+1</math><number name="n">3</number><boolean name="b">true</boolean><text name="t">a</text>
                  <updateValue name="um" target="$t" newValue="$m"/><updateValue name="un" target="$t" newValue="$n"/>
                  <updateValue name="ub" target="$t" newValue="$b"/><updateValue name="uj" target="$t" newValue="$m and $n"/>"#;
        act("um", "updateValue")
        expect { "t.value" = "x + 1" }
        act("un", "updateValue")
        expect { "t.value" = "3" }
        act("ub", "updateValue")
        expect { "t.value" = "true" }
        act("uj", "updateValue")
        expect { "t.value" = "x + 1 and 3" }
    }

    // What is typed, not entered (ACTIONS-1.3, #3592); the next entry is
    // the value again.
    case "an input's immediateValue is set, and its value stays" {
        doenet r#"<textInput name="ti" prefill="hi"><label>a</label></textInput><updateValue name="u" target="$ti.immediateValue" newValue="bye now"/>
                  <mathInput name="mi" prefill="x"><label>b</label></mathInput><updateValue name="v" target="$mi.immediateValue" newValue="y+1"/>
                  <updateValue name="w" target="$mi.immediateValue" newValue="3"/><codeEditor name="ce" prefill="hi"><label>c</label></codeEditor>
                  <updateValue name="c" target="$ce.immediateValue" newValue="bye"/>"#;
        act("u", "updateValue")
        expect { "ti.value" = "hi", "ti.immediateValue" = "bye now" }
        act("v", "updateValue")
        expect { "mi.expr" = "x", "mi.immediateValue" = "y + 1" }
        act("w", "updateValue")
        expect { "mi.expr" = "x", "mi.immediateValue" = "3" }
        act("c", "updateValue")
        expect { "ce.value" = "hi", "ce.immediateValue" = "bye" }
        act("mi", "updateValue")
        expect { "mi.expr" = "3" }
    }

    // A text is the math it writes, never the id the core keeps it by
    // (REFERENCES-2.2, #4147).
    case "a text sets a number, a math and a coordinate to what it writes" {
        doenet r#"<textInput name="t" prefill="hello"><label>a</label></textInput><number name="n">1</number><math name="m">3</math>
                  <graph decorative="true"><point name="P">(1,2)</point></graph>
                  <updateValue name="u" target="$n" newValue="$t"/><updateValue name="v" target="$m" newValue="$t"/>
                  <updateValue name="w" target="$P.x" newValue="$t"/><p>$m</p>"#;
        // A text may be no number: an info at the number's (#5179).
        diagnostics["doenet-w0223"]
        act("u", "updateValue")
        expect { "n.value" = 1.0 }
        act_text("t", "updateImmediateValue", "4")
        act("t", "updateValue")
        act("u", "updateValue")
        expect { "n.value" = 4.0 }
        act("v", "updateValue")
        expect { "m.value" = 4.0 }
        act("w", "updateValue")
        expect { "P.x" = 4.0 }
    }

    // A math that is no number is refused by a number, and taken by a
    // `<math>3</math>` and by a coordinate, as an entry is (INTERACTION-1.1).
    case "a math that is no number is refused by a number and taken by a math" {
        doenet r#"<math name="z">z</math><number name="n">1</number><math name="m">3</math>
                  <graph decorative="true"><circle name="c" center="(1,2)" radius="3"/></graph>
                  <updateValue name="u" target="$n" newValue="$z"/><updateValue name="v" target="$m" newValue="$z"/>
                  <updateValue name="w" target="$c.area" newValue="z"/><text name="s">$m</text><p>$c.radius</p>"#;
        act("u", "updateValue")
        expect { "n.value" = 1.0 }
        act("v", "updateValue")
        expect { "s.value" = "z" }
        act("w", "updateValue")
        expect { "c.radius" = 3.0 }
    }

    // What a reader enters may be no number, which a list of numbers can't
    // hold: an info at load (DIAGNOSTICS-2.9, #5179), none for a list of
    // maths or texts.
    case "an entry a reader enters is an info at load in a list of numbers alone" {
        doenet r#"<mathInput name="g"><label>a</label></mathInput><textInput name="t"><label>b</label></textInput><number name="n">1</number>
                  <list name="l" type="number">1 2 3</list><list name="k"><number>1</number><number>2</number></list>
                  <list name="m" type="math">1 2 3</list><list name="x" type="text">a b</list>
                  <updateValue name="u" target="$l" newValue="4 $g 6"/><updateValue name="v" target="$l" newValue="$t"/>
                  <updateValue name="w" target="$k" newValue="$g 6"/>
                  <updateValue name="a" target="$m" newValue="4 $g 6"/><updateValue name="b" target="$x" newValue="4 $t 6"/>
                  <updateValue name="c" target="$l" newValue="4 $n 6"/><text name="s">$l</text><text name="sk">$k</text>"#;
        diagnostics["doenet-w0223", "doenet-w0223", "doenet-w0223"]
        act("u", "updateValue")
        expect { "s.value" = "1, 2, 3" }
        act_text("t", "updateImmediateValue", "x")
        act("t", "updateValue")
        act("v", "updateValue")
        act("w", "updateValue")
        expect { "s.value" = "1, 2, 3", "sk.value" = "1, 2" }
        request { "g.value" = 5 }
        act("u", "updateValue")
        expect { "s.value" = "4, 5, 6" }
    }

    // A list of numbers takes numbers alone, all of them or none
    // (INTERACTION-1.1, ACTIONS-1.4).
    case "a list of numbers refuses a value with an entry that is no number" {
        doenet r#"<list name="l" type="number">1 2 3</list><number name="a">1</number><list name="k" type="number">$a 2 3</list>
                  <updateValue name="u" target="$l" newValue="z"/><updateValue name="v" target="$l" newValue="4 z"/><updateValue name="w" target="$l" newValue="4 5"/>
                  <updateValue name="x" target="$k" newValue="4 z 5"/><updateValue name="y" target="$k" newValue="4 5 6"/><text name="s">$l | $k</text>"#;
        // Each such button can never act: an error at it, at load (#5688).
        diagnostics["cells-action-never-acts", "cells-action-never-acts", "cells-action-never-acts"]
        expect { "s.value" = "1, 2, 3 | 1, 2, 3", "a.value" = 1.0 }
        act("w", "updateValue")
        act("y", "updateValue")
        expect { "s.value" = "4, 5 | 4, 5, 6", "a.value" = 4.0 }
    }

    // A triggerWith naming a value that is no action or input waits on
    // nothing: an error at it (DIAGNOSTICS-2.8, #5234).
    case "a triggerWith naming a text is an error at it" {
        doenet r#"<text name="v">c</text><number name="n">0</number>
                  <updateValue target="$n" newValue="$n+1" triggerWith="$v"/>
                  <updateValue name="u" target="$n" newValue="$n+1"/><updateValue target="$n" newValue="$n+2" triggerWith="$u"/>"#;
        diagnostics["cells-bad-attribute-value"]
        expect { "n.value" = 0 }
    }

    // The coordinates as a list take a list, its numbers apart by spaces
    // or commas; one tuple, or one coordinate, is an error at load
    // (ACTIONS-1.4, INTERACTION-1.6, #5419, #4120).
    case "the xs of a point or a vector is set as a list, and a tuple is an error at load" {
        doenet r#"<setup><point name="P">(1,2)</point><vector name="v">(1,2)</vector></setup>
                  <updateValue name="a" target="$P.xs" newValue="3 4"/><updateValue name="b" target="$P.xs" newValue="(5,6)"/>
                  <updateValue name="c" target="$v.xs" newValue="3 4"/><updateValue name="e" target="$P.xs" newValue="7, 8"/>
                  <updateValue name="f" target="$v.xs" newValue="3"/>"#;
        diagnostics["cells-action-never-acts", "cells-action-never-acts"]
        expect { "P.x" = 1, "v.x" = 1 }
        act("a", "updateValue")
        expect { "P.x" = 3, "P.y" = 4 }
        act("c", "updateValue")
        expect { "v.x" = 3, "v.y" = 4 }
        act("e", "updateValue")
        expect { "P.x" = 7, "P.y" = 8 }
    }

    // A number written as arithmetic on constants depends on nothing: a
    // change sets it, as one written as a number (#4157).
    case "a number written as arithmetic on constants is set by an action" {
        doenet r#"<number name="t">-4pi</number> <number name="u">2+3</number>
                  <updateValue name="a" target="$t" newValue="1"/><updateValue name="b" target="$u" newValue="1"/>"#;
        expect { "t.value" = -12.566370614359172, "u.value" = 5 }
        act("a", "updateValue")
        act("b", "updateValue")
        expect { "t.value" = 1, "u.value" = 1 }
    }
}
