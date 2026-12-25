//! `<conditionalContent>` and `<feedback>`: the first `<case>` whose
//! condition holds, else the `<else>`, else nothing; `choice` its place.
//! A name every branch has, of one type, is named through the choice
//! (`$cc.x`), the active branch's; requests through it land there. The
//! `<case>` it holds is specified here: it has no spec of its own.

use crate::spec;

spec! {
    conditional_content;

    case "names through it follow the active case" {
        doenet r#"<numberInput name="n" value="5"/>
                  <conditionalContent name="cc">
                    <case condition="$n > 0"><number name="x">1</number> <numberInput name="w" value="10"/></case>
                    <case condition="$n < 0"><number name="x">-1</number> <numberInput name="w" value="20"/></case>
                    <else><number name="x">0</number> <numberInput name="w" value="30"/></else>
                  </conditionalContent>
                  <number name="sx">$cc.x</number>
                  <number name="sw">$cc.w</number>"#;
        expect { "cc.choice" = 1, "sx.value" = 1, "sw.value" = 10, "cc.x.value" = 1 }
        request { "n.value" = -3 }
        expect { "cc.choice" = 2, "sx.value" = -1, "sw.value" = 20 }
        request { "n.value" = 0 }
        expect { "cc.choice" = 3, "sx.value" = 0, "sw.value" = 30 }
    }

    case "no comparison holds of NaN: the else" {
        doenet r#"<numberInput name="n" value="5"/>
                  <conditionalContent name="cc">
                    <case condition="$n > 0"><number name="x">1</number></case>
                    <else><number name="x">0</number></else>
                  </conditionalContent>"#;
        request { "n.value" = crate::program::MISSING }
        expect { "cc.choice" = 2, "cc.x.value" = 0 }
    }

    case "a request through it lands on the active case, which keeps it" {
        doenet r#"<numberInput name="n" value="5"/>
                  <conditionalContent name="cc">
                    <case condition="$n > 0"><numberInput name="w" value="10"/></case>
                    <case condition="$n < 0"><numberInput name="w" value="20"/></case>
                    <else><numberInput name="w" value="30"/></else>
                  </conditionalContent>
                  <mathInput name="sw" bindValueTo="$cc.w"/>"#;
        request { "sw.value" = 11 }
        expect { "sw.value" = 11, "cc.w.value" = 11 }
        request { "n.value" = -1 }
        expect { "sw.value" = 20 }
        request { "sw.value" = 21 }
        request { "n.value" = 2 }
        expect { "sw.value" = 11 }
        request { "n.value" = -2 }
        expect { "sw.value" = 21 }
    }

    case "a request cannot choose a case" {
        doenet r#"<numberInput name="n" value="5"/>
                  <conditionalContent name="cc">
                    <case condition="$n > 0"><number name="x">1</number></case>
                    <else><number name="x">0</number></else>
                  </conditionalContent>
                  <mathInput name="c" bindValueTo="$cc.choice"/>"#;
        request { "c.value" = 2 }
        dropped(1)
        expect { "cc.choice" = 1 }
    }

    case "a condition on it is one case; none holding, nothing is chosen" {
        doenet r#"<numberInput name="n" value="0"/>
                  <conditionalContent name="pos" condition="$n > 0"><number name="k">1</number></conditionalContent>"#;
        expect { "pos.choice" = 0 }
        request { "n.value" = 2 }
        expect { "pos.choice" = 1 }
    }

    case "a feedback shows while its condition holds" {
        doenet r#"<mathInput name="n" prefill="1"/>
                  <feedback name="f" condition="$n > 2"><p>big</p></feedback>"#;
        expect { "f.choice" = 0 }
        request { "n.value" = 5 }
        expect { "f.choice" = 1 }
    }

    case "conditions read connectives, parentheses and entities" {
        doenet r#"<numberInput name="n" value="0"/>
                  <booleanInput name="b"/>
                  <conditionalContent name="cc">
                    <case condition="not ($n>0 or $n<0 or $n=0)"><number name="r">1</number></case>
                    <case condition="$n &gt;= 2 and !$b"><number name="r">2</number></case>
                    <case condition="($n + 1) * 2 = 4 || $b"><number name="r">3</number></case>
                    <case condition="$n != 0 && true"><number name="r">4</number></case>
                    <else><number name="r">5</number></else>
                  </conditionalContent>
                  <number name="out">$cc.r</number>"#;
        expect { "out.value" = 5 }
        request { "n.value" = crate::program::MISSING }
        expect { "out.value" = 1 }
        request { "n.value" = 3 }
        expect { "out.value" = 2 }
        request { "n.value" = 1 }
        expect { "out.value" = 3 }
        request { "n.value" = 3, "b.value" = 1 }
        expect { "out.value" = 3 }
        request { "n.value" = -1, "b.value" = 0 }
        expect { "out.value" = 4 }
    }

    case "a condition may read another choice's names" {
        doenet r#"<numberInput name="n" value="1"/>
                  <conditionalContent name="cc1">
                    <case condition="$n > 0"><number name="sign">1</number></case>
                    <else><number name="sign">-1</number></else>
                  </conditionalContent>
                  <conditionalContent name="cc2">
                    <case condition="$cc1.sign > 0"><number name="v">100</number></case>
                    <else><number name="v">200</number></else>
                  </conditionalContent>
                  <number name="out">$cc2.v</number>"#;
        expect { "out.value" = 100 }
        request { "n.value" = -1 }
        expect { "out.value" = 200 }
    }

    case "a condition reading its own names is a cycle" {
        doenet r#"<conditionalContent name="cc">
                    <case condition="$cc.x > 0"><number name="x">1</number></case>
                    <else><number name="x">2</number></else>
                  </conditionalContent>"#;
        diagnostics["doenet-e0005"]
    }

    case "texts are chosen as numbers are" {
        doenet r#"<booleanInput name="b"/>
                  <conditionalContent name="cc">
                    <case condition="$b"><text name="t">dog</text></case>
                    <else><text name="t">cat</text></else>
                  </conditionalContent>
                  <text name="copy">$cc.t</text>"#;
        expect { "copy.value" = "cat" }
        request { "b.value" = 1 }
        expect { "copy.value" = "dog" }
    }

    case "a math chosen may be symbolic" {
        doenet r#"<booleanInput name="b"/>
                  <conditionalContent name="cc">
                    <case condition="$b"><math name="m">x^2</math></case>
                    <else><math name="m">x+1</math></else>
                  </conditionalContent>
                  <math name="copy" expand>2 $cc.m</math>"#;
        expect { "copy.expr" = "2 x + 2" }
        request { "b.value" = 1 }
        expect { "copy.expr" = "2 x^2" }
    }

    case "a name is typed over every branch: a text of a number in each is its text" {
        doenet r#"<booleanInput name="g"/><numberInput name="n"/>
                  <conditionalContent name="c2">
                    <case condition="$g"><number name="v">$n</number></case>
                    <else><number name="v">2</number></else>
                  </conditionalContent>
                  <conditionalContent name="cc">
                    <case condition="$g"><text name="t">hi</text></case>
                    <else><text name="t">$c2.v</text></else>
                  </conditionalContent>"#;
        expect { "cc.t.value" = "2" }
        request { "g.value" = 1 }
        expect { "cc.t.value" = "hi" }
    }

    case "a name of another type in another branch is an error at the reference (CHOICES-1.5)" {
        doenet r#"<numberInput name="ni"/>
                  <conditionalContent name="cc">
                    <case condition="$ni = 1"><math name="x">a + 2 b</math></case>
                    <else><text name="x">Hi there</text></else>
                  </conditionalContent>
                  <math>$cc.x</math>"#;
        diagnostics["doenet-e0094"]
    }

    case "a name missing from a branch is an error at the reference (CHOICES-1.5)" {
        doenet r#"<numberInput name="n"/>
                  <conditionalContent name="cc">
                    <case condition="$n > 0"><number name="x">1</number></case>
                    <else><number name="y">2</number></else>
                  </conditionalContent>
                  <number>$cc.x</number>"#;
        diagnostics["doenet-e0093"]
    }

    // #4594, DIAGNOSTICS-2.7: a tag made from such a reference is built,
    // with the blank, its error at the reference.
    case "a tag made from a name a branch lacks is built with the blank" {
        doenet r#"<boolean name="b">true</boolean>
                  <conditionalContent name="cc">
                    <case condition="$b"><number name="x">1</number></case>
                    <else><text>no</text></else>
                  </conditionalContent>
                  <number name="m" extend="$cc.x"/>"#;
        expect { "m.value" = crate::program::MISSING }
        diagnostics["doenet-e0093"]
    }

    // ADR 0143, decision 1 (#3840): a list of numbers beside a list of
    // maths is one type, a list of maths, by index and as a value.
    case "a list of numbers in one case and of maths in another is a list of maths" {
        doenet r#"<booleanInput name="bi" prefill="true"/>
                  <conditionalContent name="cc">
                    <case condition="$bi"><list name="x" type="number">1 2</list></case>
                    <else><list name="x" type="math">3 y</list></else>
                  </conditionalContent>
                  <number name="n">$cc.x.numItems</number><math name="m">$x[2]^2</math><math name="f">$cc.x[1]</math>"#;
        expect { "n.value" = 2, "m.expr" = "2^2", "f.expr" = "1" }
        request { "bi.value" = 0 }
        expect { "n.value" = 2, "m.expr" = "y^2", "f.expr" = "3" }
    }

    case "a one-pick select stands for the component it picks in a branch" {
        doenet r#"<boolean name="b">true</boolean>
                  <conditionalContent name="cc">
                    <case condition="$b"><select name="x"><option><number>1</number></option><option><number>1</number></option></select></case>
                    <else><number name="x">2</number></else>
                  </conditionalContent>
                  <number name="m">$cc.x</number>"#;
        expect { "m.value" = 1 }
    }

    case "a conditional whose every case shows a number stands for the one it shows in a branch" {
        doenet r#"<boolean name="b">true</boolean>
                  <conditionalContent name="cc">
                    <case condition="$b"><conditionalContent name="x"><case condition="false"><number>1</number></case><else><number>7</number></else></conditionalContent></case>
                    <else><number name="x">2</number></else>
                  </conditionalContent>
                  <conditionalContent name="dd">
                    <case condition="$b"><conditionalContent name="y"><case condition="false"><number>1</number></case></conditionalContent></case>
                    <else><number name="y">2</number></else>
                  </conditionalContent>
                  <number name="m">$cc.x</number><number name="n">$dd.y</number>"#;
        expect { "m.value" = 7, "n.value" = crate::program::MISSING }
    }

    case "a one-pick select of a text and one of a number differ" {
        doenet r#"<boolean name="b">true</boolean>
                  <conditionalContent name="cc">
                    <case condition="$b"><select name="x"><option><text>a</text></option></select></case>
                    <else><select name="x"><option><number>1</number></option></select></else>
                  </conditionalContent>
                  <p>$cc.x</p>"#;
        diagnostics["doenet-e0094"]
    }

    case "a group of one component stands for it in a branch" {
        doenet r#"<boolean name="b">true</boolean>
                  <conditionalContent name="cc">
                    <case condition="$b"><group name="x"><group><number>1</number></group></group></case>
                    <else><number name="x">2</number></else>
                  </conditionalContent>
                  <number name="m">$cc.x</number>"#;
        expect { "m.value" = 1 }
    }

    case "without an else, a name every case declares is missing while none is shown" {
        doenet r#"<numberInput name="n"/>
                  <conditionalContent name="cc" condition="$n > 0"><number name="x">1</number></conditionalContent>
                  <number name="m">$cc.x</number>"#;
        expect { "m.value" = crate::program::MISSING }
        request { "n.value" = 3 }
        expect { "m.value" = 1 }
    }

    case "a number in one case and a math in another are one type, a math" {
        doenet r#"<booleanInput name="b"/>
                  <conditionalContent><case condition="$b"><number name="x">1</number></case><else><math name="x">y</math></else></conditionalContent>
                  <math name="m">$x</math>"#;
        expect { "m.expr" = "y" }
        request { "b.value" = 1 }
        expect { "m.value" = 1 }
    }

    case "a bare name every branch declares names the active branch's (CHOICES-1.5)" {
        doenet r#"<numberInput name="n"/>
                  <conditionalContent name="cc"><case condition="$n > 0"><number name="x">1</number></case><else><number name="x">2</number></else></conditionalContent>
                  <number name="m">$x</number>"#;
        expect { "m.value" = 2 }
        request { "n.value" = 3 }
        expect { "m.value" = 1 }
    }

    case "a bare name beside the choice and in it is ambiguous (NAMES-1.2)" {
        doenet r#"<number name="x">3</number><numberInput name="n"/>
                  <conditionalContent><case condition="$n > 0"><number name="x">1</number></case><else><number name="x">2</number></else></conditionalContent>
                  <number name="m">$x</number>"#;
        diagnostics["doenet-e0105"]
        expect { "m.value" = crate::program::MISSING }
    }

    // Rebuilt from its source's DoenetML, a choice of its own (#3767).
    case "an extend of it loads" {
        doenet r#"<numberInput name="n"/>
                  <conditionalContent name="cc" condition="$n>0"><number>1</number></conditionalContent>
                  <conditionalContent extend="$cc"/>"#;
        diagnostics[]
    }

    case "hide hides what it shows" {
        doenet r#"<booleanInput name="h" prefill="true"/>
                  <conditionalContent name="cc" hide="$h"><case condition="true"><number name="x">1</number></case></conditionalContent>"#;
        expect { "cc.hide" = 1, "cc.choice" = 1 }
        request { "h.value" = 0 }
        expect { "cc.hide" = 0 }
    }

    // A case's name names its `conditionSatisfied` (#3835), whether its
    // condition is true, shown or not: a boolean written beside it.
    case "a case's conditionSatisfied is its condition, shown or not" {
        doenet r#"<numberInput name="n" value="1"/>
                  <conditionalContent name="cc">
                    <case name="c1" condition="$n > 0">a</case>
                    <case name="c2" condition="$n > 1">b</case>
                  </conditionalContent>
                  <section name="s"><p><conditionalContent><case name="c3" condition="$c2.conditionSatisfied">c</case></conditionalContent></p></section>
                  <text name="x">$c1.conditionSatisfied $cc.c2.conditionSatisfied $s.c3.conditionSatisfied</text>
                  <boolean name="b">$c1.conditionSatisfied and not $c2.conditionSatisfied</boolean>"#;
        diagnostics []
        expect { "x.value" = "true false false", "b.value" = 1 }
        request { "n.value" = 2 }
        expect { "x.value" = "true true true", "b.value" = 0, "cc.choice" = 1 }
    }

    // Any other property of it, or it alone, names nothing; its name only
    // keys its saved state.
    // The reference to it is the diagnostic, where it is written; the
    // names themselves raise nothing (REFERENCES-1.9).
    case "a case's name names no component" {
        doenet r#"<numberInput name="n" value="5"/>
                  <conditionalContent name="cc">
                    <case name="pos" condition="$n > 0"><number name="x">1</number></case>
                    <else name="other"><number name="x">0</number></else>
                  </conditionalContent>
                  <boolean name="b">$pos.active</boolean>"#;
        diagnostics["doenet-e0104"]
        expect { "cc.choice" = 1, "cc.x.value" = 1, "b.value" = crate::program::MISSING }
    }

    // A name inside an interface name, `$cc.h.P`, names it inside `h` in
    // whichever branch is chosen, a prop may follow it, and a write
    // through the path lands on the chosen branch's point.
    case "a path inside an interface name follows the branch" {
        doenet r#"<numberInput name="n" value="5"><label>n</label></numberInput>
                  <conditionalContent name="cc">
                    <case condition="$n > 0"><group name="h"><graph><point name="P" x="1" y="2"/></graph><number name="k">10</number></group></case>
                    <else><group name="h"><graph><point name="P" x="3" y="4"/></graph><number name="k">30</number></group></else>
                  </conditionalContent>
                  <number name="px">$cc.h.P.x</number>
                  <number name="k">$cc.h.k</number>
                  <mathInput name="w" bindValueTo="$px"><label>w</label></mathInput>"#;
        expect { "px.value" = 1, "k.value" = 10 }
        request { "n.value" = -1 }
        expect { "px.value" = 3, "k.value" = 30 }
        request { "w.value" = 7 }
        expect { "px.value" = 7, "cc.h.P.x" = 7 }
        request { "n.value" = 1 }
        expect { "px.value" = 1 }
    }

    case "a boolean drives its choice" {
        doenet r#"<numberInput name="n" value="1"><label>n</label></numberInput>
                  <boolean name="big">$n > 2</boolean>
                  <conditionalContent name="cc" condition="$big"><number name="x">7</number></conditionalContent>"#;
        expect { "cc.choice" = 0 }
        request { "n.value" = 3 }
        expect { "cc.choice" = 1 }
    }

    // A case's condition reading another choice's interface, which a
    // reference outside reads too, built without a panic (factoring).
    case "a condition reads another choice's interface read outside too" {
        doenet r#"<mathInput name="resp"/><textInput name="t"/><text name="div">/</text>
                  <conditionalContent name="cc1">
                    <case condition="$t = q"><math name="respNoMinus">x</math><text name="op">a</text></case>
                    <else><math name="respNoMinus" extend="$resp" /><text name="op">b</text></else>
                  </conditionalContent>
                  <conditionalContent name="cc2">
                    <case condition="$cc1.op=$div"><math name="numerator">3</math></case>
                    <else><math name="numerator">1</math></else></conditionalContent>
                  <math name="m">$cc2.numerator</math>"#;
        expect { "cc1.choice" = 2, "cc2.choice" = 2, "m.value" = 1 }
        request { "t.value" = "q" }
        expect { "cc1.choice" = 1, "cc2.choice" = 2, "m.value" = 1 }
    }

    // A reference through the interface of a choice that is a box reads
    // as undefined (ADR 0027), as one to any box: no panic at the build.
    case "a name through a boxed choice is the missing value" {
        doenet r#"<textInput name="t"/><number name="one">1</number>
                  <conditionalContent name="cc">
                    <case condition="$t=$one+1"><math name="x">3</math></case>
                    <else><math name="x">1</math></else>
                  </conditionalContent>
                  <math name="m">$cc.x</math>"#;
        diagnostics["cells-unsupported"]
    }

    // A prop of an answer or a paragraph named in a case is read through
    // the interface, the answer as itself, not as its response (#3840).
    case "a prop of an answer or a paragraph in a case is read through the interface" {
        doenet r#"<booleanInput name="b" prefill="true"/>
                  <conditionalContent name="cc"><case condition="$b">
                    <answer name="ans"><mathInput name="mj" prefill="3"/><award><when>$mj = 3</when></award></answer>
                    <p name="p">x</p>
                  </case></conditionalContent>
                  <number name="n">$cc.ans.numSubmissions</number><boolean name="h">$cc.p.hidden</boolean>"#;
        expect { "n.value" = 0, "h.value" = 0 }
    }

    // A name that every case of an unnamed conditional in a case names
    // is that case's interface name too: the one component the inner
    // conditional shows (#3840, CHOICES-1.5).
    case "a name in every case of an unnamed conditional in a case is read through both" {
        doenet r#"<booleanInput name="b" prefill="true"/>
                  <conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent></case><else><math name="x">5</math></else></conditionalContent>
                  <math name="m">$cc.x</math>"#;
        expect { "m.value" = 1 }
        request { "b.value" = 0 }
        expect { "m.value" = 5 }
    }

    // An extend of a container every case names follows the case shown;
    // a copy holds the case shown at load (#3840, COPIES-1.1).
    case "an extend of a paragraph every case names follows the case; a copy holds it" {
        doenet r#"<booleanInput name="b" prefill="true"/>
                  <conditionalContent name="cc">
                    <case condition="$b"><p name="p"><math name="v">1</math></p></case>
                    <else><p name="p"><math name="v">2</math></p></else>
                  </conditionalContent>
                  <p extend="$cc.p" name="e"/><p copy="$cc.p" name="c"/>"#;
        expect { "e.v.value" = 1, "c.v.value" = 1 }
        request { "b.value" = 0 }
        expect { "e.v.value" = 2, "c.v.value" = 1 }
    }
}
