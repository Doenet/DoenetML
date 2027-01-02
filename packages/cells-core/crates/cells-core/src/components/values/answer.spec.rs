//! `<answer>`, with its `<award>`s and their `<when>`s: which input is the
//! response (named by `response`, a child, the awards' conditions, or one
//! the answer makes), what a submit takes and counts, how its content, its
//! awards and their comparison flags credit the submitted response, the
//! math, text, boolean and choice forms, and what is refused. Typing does
//! not check: the credit changes only on a submit.

use crate::spec;

/// The missing value, as a list response holds past its length.
const M: f64 = crate::program::MISSING;

spec! {
    answer;

    // ANSWERS-1.2, #2982: a value marked isResponse is the answer's one
    // response, and the singular names it; a function's is its formula.
    case "a designated value is the singular response, a function by its formula" {
        doenet r#"<mathInput name="mi" prefill="1"/><number name="n">3</number>
                  <answer name="a"><award><when>$mi &lt; <math isResponse>$n</math></when></award></answer>
                  <setup><function name="uf">x^2</function></setup>
                  <answer name="b"><award><when><function extend="$uf" isResponse/> = <function>x^2</function></when></award></answer>
                  <number name="cn">$a.currentResponse</number><number name="sn">$a.submittedResponse</number>
                  <math name="fb">$b.submittedResponse</math>"#;
        expect { "cn.value" = 3 }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1, "sn.value" = 3, "fb.expr" = "x^2" }
    }

    case "response names the input; a submit checks it" {
        doenet r#"<mathInput name="mi"/><answer name="a" response="$mi">x+1</answer>"#;
        expect { "a.credit" = 0, "a.numSubmissions" = 0 }
        request { "mi.expr" = "1+x" }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.numSubmissions" = 1 }
    }

    // ANSWERS-1.9: an answer with nothing entered earns no credit, though
    // its condition holds of a blank; a response partly entered is the
    // author's logic's.
    case "nothing entered earns no credit (ANSWERS-1.9)" {
        doenet r#"<mathInput name="mi"/><mathInput name="mj"/>
                  <answer name="a"><award><when>$mi != 1</when></award></answer>
                  <answer name="b"><award><when>not ($mi = $mj)</when></award></answer>
                  <answer name="t" type="text"><textInput name="ti"/><award><when>$ti != hello</when></award></answer>"#;
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("t", "submitAnswer")
        expect { "a.credit" = 0, "b.credit" = 0, "t.credit" = 0 }
        request { "mi.expr" = "2" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1 }
        request { "ti.value" = "bye" }
        act("t", "submitAnswer")
        expect { "t.credit" = 1 }
    }

    // ANSWERS-1.9, VALUES-2.5: with `matchBlanks`, nothing entered may earn
    // credit, and a blank part matches a blank part.
    case "matchBlanks (ANSWERS-1.9)" {
        doenet r#"<mathInput name="mi"/><mathInput name="mj"/>
                  <answer name="r" matchBlanks><award><when>$mi = $mj</when></award></answer>
                  <answer name="a" matchBlanks><award><when>$mi != 1</when></award></answer>
                  <answer name="q"><award><when>$mi = $mj</when></award></answer>
                  <boolean name="eq">$mi = $mj</boolean>"#;
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "x + ＿", "mj.expr" = "x + ＿" }
        expect { "eq.value" = 0 }
        act("r", "submitAnswer")
        expect { "r.credit" = 1 }
        act("q", "submitAnswer")
        expect { "q.credit" = 0 }
    }

    // ANSWERS-1.2: with an input of its own, an input elsewhere that its
    // whens read is no response, in an answer of any type; the credit is
    // recorded at the submission all the same.
    case "an outside input is no response of an answer with an input" {
        doenet r#"<mathInput name="o"/><textInput name="u"/><booleanInput name="v"/>
                  <answer name="a"><mathInput name="mi"/><award><when>$mi = $o</when></award></answer>
                  <answer name="t" type="text"><textInput name="ti"/><award><when>$ti = $u</when></award></answer>
                  <answer name="b" type="boolean"><booleanInput name="bi"/><award><when>$bi and $v</when></award></answer>
                  <answer name="c"><choiceInput name="ci"><choice>x</choice><choice>y</choice></choiceInput><award><when>$ci = x and $o = 2</when></award></answer>
                  <answer name="d"><considerAsResponses>$o</considerAsResponses><award><when>$o = 2 and $v</when></award></answer>
                  <math name="s">$a.submittedResponse</math>"#;
        expect { "a.numResponses" = 1, "t.numResponses" = 1, "b.numResponses" = 1, "c.numResponses" = 1, "d.numResponses" = 1 }
        request { "o.expr" = "2", "mi.expr" = "2", "u.value" = "hi", "ti.value" = "hi", "v.value" = 1, "bi.value" = 1 }
        act("ci", "updateSelectedIndices", [1])
        act("a", "submitAnswer")
        act("t", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 1, "t.credit" = 1, "b.credit" = 1, "c.credit" = 1, "d.credit" = 1, "s.expr" = "2", "a.justSubmitted" = 1 }
        request { "o.expr" = "3", "u.value" = "ho", "v.value" = 0 }
        expect { "a.credit" = 1, "t.credit" = 1, "b.credit" = 1, "c.credit" = 1, "d.credit" = 1, "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        act("t", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 0, "t.credit" = 0, "b.credit" = 0 }
    }

    // answer.just-submitted, #3737: a response no award reads leaves it
    // true, but where whether anything is entered changes; one emptied in
    // its editor (`＿`) is no entry (#3781).
    case "a response no award reads leaves justSubmitted true" {
        doenet r#"<mathInput name="mi"/><mathInput name="mj"/><textInput name="ti"/>
                  <answer name="a"><award><when>$mi != 5</when></award><considerAsResponses>$mi $mj $ti</considerAsResponses></answer>
                  <answer name="h" handGraded><mathInput name="mh"/></answer>"#;
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.justSubmitted" = 1 }
        request { "mj.expr" = "3" }
        expect { "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.justSubmitted" = 1 }
        request { "mj.expr" = "4" }
        request { "ti.value" = "hi" }
        expect { "a.justSubmitted" = 1 }
        request { "mj.expr" = "＿" }
        expect { "a.justSubmitted" = 1 }
        request { "ti.value" = " " }
        expect { "a.credit" = 1, "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.justSubmitted" = 1 }
        request { "mi.expr" = "6" }
        expect { "a.justSubmitted" = 0 }
        act("h", "submitAnswer")
        request { "mh.expr" = "1" }
        expect { "h.justSubmitted" = 0 }
    }

    // ANSWERS-1.4, #3221: a container's passes to every answer in it, at any
    // level, but to one that writes its own.
    case "a container's disableAfterCorrect passes to the answers in it" {
        doenet r#"<section disableAfterCorrect>
                    <ul><li><answer name="a"><mathInput name="ma"/>x</answer></li></ul>
                    <div disableAfterCorrect="false"><answer name="b"><mathInput name="mb"/>x</answer></div>
                    <answer name="c" disableAfterCorrect="false"><mathInput name="mc"/>x</answer>
                    <conditionalContent name="cc"><case condition="true"><answer name="d"><mathInput name="md"/>x</answer></case></conditionalContent>
                  </section>
                  <group disableAfterCorrect><answer name="e"><mathInput name="me"/>x</answer></group>
                  <text name="t">$a.disableAfterCorrect $b.disableAfterCorrect $c.disableAfterCorrect</text>"#;
        expect { "t.value" = "true false false", "a.disabled" = 0 }
        request { "ma.expr" = "y", "mb.expr" = "x", "mc.expr" = "x", "cc.md.expr" = "x", "me.expr" = "x" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("cc.d", "submitAnswer")
        act("e", "submitAnswer")
        expect { "a.disabled" = 0, "b.disabled" = 0, "c.disabled" = 0, "cc.d.disabled" = 1, "e.disabled" = 1 }
        request { "ma.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.disabled" = 1, "ma.disabled" = 1 }
        request { "ma.expr" = "y" }
        dropped(1)
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.numSubmissions" = 2 }
    }

    // Only a literal is read, as on an answer: an error at it.
    case "a container's disableAfterCorrect written with a reference is an error at it" {
        doenet r#"<booleanInput name="g"/><section disableAfterCorrect="$g"><answer>x</answer></section>"#;
        diagnostics ["doenet-e0090"]
    }

    // answer.just-submitted: a response behind a branch not picked changes no
    // credit, so it leaves justSubmitted true; once the branch switches to
    // the one that reads it, it clears it, and the other no longer does.
    case "a response a branch not picked reads leaves justSubmitted true" {
        doenet r#"<booleanInput name="g"/><mathInput name="mi"/><mathInput name="mj"/>
                  <math name="m"><conditionalContent><case condition="$g">$mi</case><else>$mj</else></conditionalContent></math>
                  <answer name="a"><award><when>$m = 1</when></award></answer>"#;
        act("a", "submitAnswer")
        request { "mi.expr" = "1" }
        expect { "a.credit" = 0, "a.justSubmitted" = 1 }
        request { "mj.expr" = "1" }
        expect { "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.justSubmitted" = 1 }
        request { "mi.expr" = "2" }
        expect { "a.justSubmitted" = 1 }
        request { "g.value" = 1 }
        expect { "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.justSubmitted" = 1 }
        request { "mj.expr" = "3" }
        expect { "a.justSubmitted" = 1 }
        request { "mi.expr" = "1" }
        expect { "a.credit" = 0, "a.justSubmitted" = 0 }
    }

    // One condition of an `and` or an `or` that decides nothing now still
    // reads its response, which clears it.
    case "a response in an undecided part of a condition clears justSubmitted" {
        doenet r#"<booleanInput name="g"/>
                  <answer name="a"><mathInput name="mi"/><mathInput name="mj"/><award><when>$g and $mi = 1 or not $g and $mj = 1</when></award></answer>"#;
        request { "mj.expr" = "1" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.justSubmitted" = 1 }
        request { "mi.expr" = "1" }
        expect { "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        request { "g.value" = 1 }
        expect { "a.credit" = 1, "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.justSubmitted" = 1 }
        request { "mj.expr" = "5" }
        expect { "a.justSubmitted" = 0 }
    }

    // An input outside an answer that has its own is read by its whens, a
    // text input's as a math input's, and credits only a submission.
    case "an outside text input is credited at the submission" {
        doenet r#"<textInput name="ti"/>
                  <answer name="a"><mathInput name="mi"/><award><when>$ti = hello</when></award></answer>"#;
        expect { "a.credit" = 0 }
        request { "ti.value" = "hello" }
        expect { "a.credit" = 0 }
        request { "mi.expr" = "2" }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    case "a bare answer makes the math input it reads" {
        doenet r#"<answer name="a">2x</answer>"#;
        request { "a[1].expr" = "x*2" }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.submitted" = "x * 2", "a.numSubmissions" = 1 }
        act("a", "submitAnswer")
        expect { "a.numSubmissions" = 2 }
    }

    case "an input child is the response, and credit waits for the next submit" {
        doenet r#"<answer name="a"><mathInput name="mi"/>x^2</answer>"#;
        request { "mi.expr" = "x^2" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "x^3" }
        expect { "a.credit" = 1 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "awards with content: the most credited one that matches" {
        doenet r#"<answer name="a"><award>x+y</award><award credit="0.5">x</award><award credit="0.25" symbolicEquality>y+x</award></answer>"#;
        request { "a[1].expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "a[1].expr" = "y+x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "a[1].expr" = "z" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "a when award reads the submitted response" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="a"><award><when>$mi = x^2+1</when></award><award credit="0.5"><when>$mi = x^2</when></award></answer>"#;
        expect { "a.credit" = 0 }
        request { "mi.expr" = "1+x^2" }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "x^2" }
        expect { "a.credit" = 1 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.numSubmissions" = 3 }
    }

    case "symbolicEquality compares a when as written, unless simplified" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="a"><award symbolicEquality><when>$mi = x^2+1</when></award></answer>
                  <answer name="b" symbolicEquality simplifyOnCompare><award><when>$mi = x^2+1</when></award></answer>"#;
        request { "mi.expr" = "1+x^2" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 0, "b.credit" = 1 }
    }

    // The credit is recorded at the submission (#3009): a live value it
    // was compared with changing after it changes nothing until the next.
    case "a numeric when compares the submitted value with a live one" {
        doenet r#"<mathInput name="mi"/><numberInput name="n" value="3"/>
                  <answer name="a"><award><when>$mi > $n</when></award></answer>"#;
        request { "mi.expr" = "5" }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "n.value" = 7 }
        expect { "a.credit" = 1 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "a when over two inputs submits both" {
        doenet r#"<mathInput name="x"/><mathInput name="y"/>
                  <answer name="a"><award><when>$x + $y = 3</when></award></answer>"#;
        request { "x.expr" = "1", "y.expr" = "2" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "y.expr" = "5" }
        expect { "a.credit" = 1 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "a when may name the input child" {
        doenet r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = 4</when></award></answer>"#;
        request { "mi.expr" = "4" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    case "an award may hold its expression in a math" {
        doenet r#"<number name="k">3</number>
                  <answer name="a"><mathInput name="mi"/><award><math>2 + $k</math></award></answer>"#;
        request { "mi.expr" = "5" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "4" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "answers with awards count in the credit around them" {
        doenet r#"<section name="s" aggregateScores>
                    <mathInput name="mi"/>
                    <answer name="a"><award credit="0.5"><when>$mi = 1</when></award></answer>
                    <answer name="b">2</answer>
                  </section>"#;
        expect { "s.creditAchieved" = 0 }
        request { "mi.expr" = "1" }
        act("a", "submitAnswer")
        expect { "s.creditAchieved" = 0.25 }
    }

    case "creditAchieved is the current core's name for credit" {
        doenet r#"<answer name="a"><mathInput name="mi"/><award>2x</award></answer>
                  <number name="c">$a.creditAchieved</number>
                  <boolean name="wrong">$a.creditAchieved = 0 and $a.numSubmissions > 0</boolean>"#;
        expect { "wrong.value" = 0 }
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "c.value" = 0, "wrong.value" = 1 }
        request { "mi.expr" = "2x" }
        act("a", "submitAnswer")
        expect { "c.value" = 1, "wrong.value" = 0 }
    }

    case "a bare reference to an answer is its submitted response" {
        doenet r#"<answer name="ans"><mathInput name="mi"/>x+y</answer>
                  <boolean name="right">$ans = x+y</boolean>"#;
        request { "mi.expr" = "x+y" }
        expect { "right.value" = 0 }
        act("ans", "submitAnswer")
        expect { "right.value" = 1 }
    }

    case "credits are held from 0 to 1" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="a" response="$mi"><award credit="2">x</award><award credit="-1">y</award></answer>
                  <answer name="c"><choiceInput name="ci"><choice credit="3">cat</choice><choice credit="-2">dog</choice></choiceInput></answer>"#;
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "y" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        request { "ci.selectedIndex" = 1 }
        act("c", "submitAnswer")
        expect { "c.credit" = 1 }
        request { "ci.selectedIndex" = 2 }
        act("c", "submitAnswer")
        expect { "c.credit" = 0 }
        diagnostics["doenet-e0111", "doenet-e0111", "doenet-e0111", "doenet-e0111"]
    }

    // `allowedErrorInNumbers` is relative unless `allowedErrorIsAbsolute`.
    case "numbers match within the allowed error" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="rel" response="$mi" allowedErrorInNumbers="0.001">log(32x+c)</answer>
                  <answer name="abs" response="$mi" allowedErrorInNumbers="0.001" allowedErrorIsAbsolute>log(32x+c)</answer>
                  <answer name="when"><award allowedErrorInNumbers="0.001"><when>$mi = log(32x+c)</when></award></answer>"#;
        request { "mi.expr" = "log(32x+c)" }
        act("rel", "submitAnswer") act("abs", "submitAnswer") act("when", "submitAnswer")
        expect { "rel.credit" = 1, "abs.credit" = 1, "when.credit" = 1 }
        // Relative 0.0003: within 0.001 relative, not absolute.
        request { "mi.expr" = "log(32.01x+c)" }
        act("rel", "submitAnswer") act("abs", "submitAnswer") act("when", "submitAnswer")
        expect { "rel.credit" = 1, "abs.credit" = 0, "when.credit" = 1 }
        request { "mi.expr" = "log(32.0005x+c)" }
        act("rel", "submitAnswer") act("abs", "submitAnswer") act("when", "submitAnswer")
        expect { "rel.credit" = 1, "abs.credit" = 1, "when.credit" = 1 }
        request { "mi.expr" = "log(32.1x+c)" }
        act("rel", "submitAnswer") act("abs", "submitAnswer") act("when", "submitAnswer")
        expect { "rel.credit" = 0, "abs.credit" = 0, "when.credit" = 0 }
    }

    case "as written, a constant is its float" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="a" response="$mi" symbolicEquality allowedErrorInNumbers="0.001">
                    2.15234262pi+e*25.602348230
                  </answer>"#;
        request { "mi.expr" = "2.15234262pi+e*25.602348230" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "2.152*3.142+2.718*25.6" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        // Reordering is no match as written.
        request { "mi.expr" = "pi*2.15234262+e*25.602348230" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "an award copied in the same answer compares under attributes of its own" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="ans" response="$mi">
                    <award allowedErrorInNumbers="0.00001" name="aw">log(32x+c)</award>
                    <award copy="$aw" credit="0.8" allowedErrorInNumbers="0.0001" />
                    <award copy="$aw" credit="0.6" allowedErrorInNumbers="0.001" />
                  </answer>"#;
        request { "mi.expr" = "log(32x+c)" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1 }
        request { "mi.expr" = "log(32.04x+c)" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0 }
        request { "mi.expr" = "log(32.01x+c)" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.6 }
        request { "mi.expr" = "log(32.001x+c)" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.8 }
        request { "mi.expr" = "log(32.0001x+c)" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1 }
    }

    case "several awards credited add up" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="ans" numAwardsCredited="2">
                    <award credit="0.5"><when>$mi > 1</when></award>
                    <award credit="0.3"><when>$mi > 2</when></award>
                    <award credit="0.4"><when>$mi > 3</when></award>
                  </answer>"#;
        request { "mi.expr" = "0" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0 }
        request { "mi.expr" = "1.5" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.5 }
        request { "mi.expr" = "2.5" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.8 }
        request { "mi.expr" = "3.5" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.9 }
    }

    case "six awards of a sixth come to full credit" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="sixths" numAwardsCredited="6">
                    <award credit="1/6"><when>$mi > 0</when></award>
                    <award credit="1/6"><when>$mi > 0</when></award>
                    <award credit="1/6"><when>$mi > 0</when></award>
                    <award credit="1/6"><when>$mi > 0</when></award>
                    <award credit="1/6"><when>$mi > 0</when></award>
                    <award credit="1/6"><when>$mi > 0</when></award>
                  </answer>"#;
        request { "mi.expr" = "1" }
        act("sixths", "submitAnswer")
        expect { "sixths.credit" = 1 }
    }

    case "referencesAreResponses names the inputs a when reads" {
        doenet r#"<mathInput name="mi1"/><mathInput name="mi2"/>
                  <answer name="a"><award referencesAreResponses="$mi1 $mi2"><when>$mi1+$mi2 = 3x</when></award></answer>"#;
        request { "mi1.expr" = "x", "mi2.expr" = "2x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    // `matchPartial` gives the fraction of entries that match, the best
    // common subsequence unless `matchByExactPositions`; `unorderedCompare`
    // or a side written `unordered` matches them in any order
    // (`matchPartial.test.ts`).
    case "entries match partly, in order or in any order" {
        doenet r#"<setup>
                    <math name="ordered">(1,2,3)</math>
                    <math name="unordered" unordered>(1,2,3)</math>
                  </setup>
                  <mathInput name="resp" />
                  <answer name="ansP"><award matchPartial><when>$resp=$ordered</when></award></answer>
                  <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp=$ordered</when></award></answer>
                  <answer name="ansPU"><award matchPartial><when>$resp=$unordered</when></award></answer>
                  <answer name="ansS"><award><when>$resp=$ordered</when></award></answer>
                  <answer name="ansU"><award><when>$resp=$unordered</when></award></answer>
                  <answer name="ansUA" unorderedCompare><award matchPartial><when>$resp=(1,2,3)</when></award></answer>"#;
        request { "resp.expr" = "(1,2,3)" }
        act("ansP", "submitAnswer") act("ansPEP", "submitAnswer") act("ansPU", "submitAnswer")
        act("ansS", "submitAnswer") act("ansU", "submitAnswer") act("ansUA", "submitAnswer")
        expect { "ansP.credit" = 1, "ansPEP.credit" = 1, "ansPU.credit" = 1,
                 "ansS.credit" = 1, "ansU.credit" = 1, "ansUA.credit" = 1 }
        request { "resp.expr" = "(3,2,1)" }
        act("ansP", "submitAnswer") act("ansPEP", "submitAnswer") act("ansPU", "submitAnswer")
        act("ansS", "submitAnswer") act("ansU", "submitAnswer") act("ansUA", "submitAnswer")
        expect { "ansP.credit" = 1.0 / 3.0, "ansPEP.credit" = 1.0 / 3.0, "ansPU.credit" = 1,
                 "ansS.credit" = 0, "ansU.credit" = 1, "ansUA.credit" = 1 }
        request { "resp.expr" = "(1,2)" }
        act("ansP", "submitAnswer") act("ansPEP", "submitAnswer") act("ansPU", "submitAnswer")
        act("ansS", "submitAnswer") act("ansU", "submitAnswer") act("ansUA", "submitAnswer")
        expect { "ansP.credit" = 2.0 / 3.0, "ansPEP.credit" = 2.0 / 3.0, "ansPU.credit" = 2.0 / 3.0,
                 "ansS.credit" = 0, "ansU.credit" = 0, "ansUA.credit" = 2.0 / 3.0 }
        request { "resp.expr" = "(2,3)" }
        act("ansP", "submitAnswer") act("ansPEP", "submitAnswer") act("ansPU", "submitAnswer")
        act("ansS", "submitAnswer") act("ansU", "submitAnswer") act("ansUA", "submitAnswer")
        expect { "ansP.credit" = 2.0 / 3.0, "ansPEP.credit" = 0, "ansPU.credit" = 2.0 / 3.0,
                 "ansS.credit" = 0, "ansU.credit" = 0, "ansUA.credit" = 2.0 / 3.0 }
        request { "resp.expr" = "(4,5,6)" }
        act("ansP", "submitAnswer") act("ansPEP", "submitAnswer") act("ansPU", "submitAnswer")
        act("ansS", "submitAnswer") act("ansU", "submitAnswer") act("ansUA", "submitAnswer")
        expect { "ansP.credit" = 0, "ansPEP.credit" = 0, "ansPU.credit" = 0,
                 "ansS.credit" = 0, "ansU.credit" = 0, "ansUA.credit" = 0 }
    }

    case "a set matches partly" {
        doenet r#"<mathInput name="resp" />
                  <answer name="ansP"><award matchPartial><when>$resp={1,2,3}</when></award></answer>"#;
        request { "resp.expr" = "{3,a,2,1}" }
        act("ansP", "submitAnswer")
        expect { "ansP.credit" = 0.75 }
        request { "resp.expr" = "{3,2,3,1,1}" }
        act("ansP", "submitAnswer")
        expect { "ansP.credit" = 1 }
        // A lone value never matches a set, partly either (ANSWERS-1.6).
        request { "resp.expr" = "3" }
        act("ansP", "submitAnswer")
        expect { "ansP.credit" = 0 }
    }

    // ANSWERS-1.6: a set of one is no lone value, and under symbolicEquality each
    // element counts as often as it is written.
    case "a set answer compares as a set (ANSWERS-1.6)" {
        doenet r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = {HT}</when></award></answer>
                  <answer name="b"><mathInput name="mj"/><award><when>$mj = HT</when></award></answer>
                  <answer name="c"><mathInput name="mk"/><award><when>$mk = {HT, TH}</when></award></answer>
                  <answer name="d" symbolicEquality><mathInput name="ml"/><award><when>$ml = {HT, TH}</when></award></answer>"#;
        request { "mi.expr" = "HT", "mj.expr" = "{HT}", "mk.expr" = "{TH, HT, TH}", "ml.expr" = "{TH, HT, TH}" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 0, "b.credit" = 0, "c.credit" = 1, "d.credit" = 0 }
        request { "ml.expr" = "{TH, HT}" }
        act("d", "submitAnswer")
        expect { "d.credit" = 1 }
    }

    case "a label is the answer's, shown on the input it makes" {
        doenet r#"<answer name="a"><label>Enter x:</label><award>x</award></answer>
                  <answer name="b"><label>Enter y:</label><mathInput name="mi"/>y</answer>"#;
        request { "a[1].expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "y" }
        act("b", "submitAnswer")
        expect { "b.credit" = 1 }
    }

    // ADR 0088: `<choice>`s alone in an answer are sugar for the
    // `<choiceInput>` it makes.
    case "choices are an input the answer makes and credits" {
        // The label is the answer's first child, the input it makes its second.
        doenet r#"<answer name="a"><label>Pick</label><choice>cat</choice><choice credit="1">dog</choice><choice credit="0.5">monkey</choice></answer>"#;
        expect { "a.credit" = 0, "a[2].selectedIndex" = crate::program::MISSING }
        request { "a[2].selectedIndex" = 2 }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "a[2].selectedIndex" = 3 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5, "a[2].choiceOrder" = [1, 2, 3] }
    }

    case "a choice named in the answer says whether it is chosen" {
        doenet r#"<answer name="a"><choice name="c1">cat</choice><choice name="c2" credit="1">dog</choice></answer>
                  <boolean name="b">$c2.selected</boolean><boolean name="b1">$c1.selected</boolean>"#;
        expect { "b.value" = 0 }
        request { "a[1].selectedIndex" = 2 }
        expect { "b.value" = 1, "b1.value" = 0 }
    }

    case "a choice input answer earns the submitted choice's credit" {
        doenet r#"<answer name="a"><choiceInput name="ci"><choice>increasing</choice><choice credit="1">decreasing</choice><choice credit="0.5">neither</choice></choiceInput></answer>"#;
        expect { "ci.selectedIndex" = crate::program::MISSING, "a.credit" = 0 }
        request { "ci.selectedIndex" = 2 }
        expect { "a.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.numSubmissions" = 1 }
        request { "ci.selectedIndex" = 3 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "ci.selectedIndex" = 1 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    // ADR 0077, amended: with `selectMultiple`, full credit only when
    // the choices chosen are those of credit 1, none wrong and none
    // missed; with `matchPartial`, those right over those right, wrong
    // and missed, as the current core grades.
    case "a choice answer that selects several earns credit when all are right" {
        doenet r#"<answer name="a" selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></answer>"#;
        expect { "a[1].selectMultiple" = 1, "a.credit" = 0,
                 "a.submittedIndices" = [M, M, M] }
        act("a[1]", "updateSelectedIndices", [1])
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.submittedIndices" = [1.0, M, M] }
        act("a[1]", "updateSelectedIndices", [2, 1])
        // Changed since submitted: not just submitted.
        expect { "a.responseIndices" = [2.0, 1.0, M], "a.submittedIndices" = [1.0, M, M],
                 "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        // The list itself, in the order chosen (ADR 0077, amended).
        expect { "a.credit" = 1, "a[1].selectedValue" = "dog",
                 "a.submittedIndices" = [2.0, 1.0, M], "a.submitted" = 2, "a.justSubmitted" = 1 }
        // The same places in another order is another response.
        act("a[1]", "updateSelectedIndices", [1, 2])
        expect { "a.justSubmitted" = 0, "a.credit" = 1 }
        act("a[1]", "updateSelectedIndices", [1, 2, 3])
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.submittedIndices" = [1.0, 2.0, 3.0] }
        act("a[1]", "updateSelectedIndices", [])
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.submittedIndices" = [M, M, M], "a.responded" = 0 }
    }

    // A list response holds as many places as there are choices, with no
    // bound of its own.
    case "a choice answer that selects several of many choices" {
        doenet r#"<answer name="a" selectMultiple><choice>c1</choice><choice>c2</choice><choice>c3</choice><choice>c4</choice><choice>c5</choice><choice>c6</choice><choice>c7</choice><choice>c8</choice><choice>c9</choice><choice>c10</choice><choice>c11</choice><choice>c12</choice><choice>c13</choice><choice>c14</choice><choice>c15</choice><choice credit="1">c16</choice><choice credit="1">c17</choice></answer>"#;
        act("a[1]", "updateSelectedIndices", [17, 2, 16])
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.numSubmissions" = 1 }
        act("a[1]", "updateSelectedIndices", [17, 16])
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.submitted" = 17 }
    }

    case "a choice answer that selects several, matched in part" {
        doenet r#"<answer name="a" selectMultiple matchPartial><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></answer>"#;
        act("a[1]", "updateSelectedIndices", [1])
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        act("a[1]", "updateSelectedIndices", [1, 2, 3])
        act("a", "submitAnswer")
        expect { "a.credit" = 2.0 / 3.0 }
        act("a[1]", "updateSelectedIndices", [3])
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        act("a[1]", "updateSelectedIndices", [1, 2])
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    case "a choice input that selects several, matched in part, in an answer" {
        doenet r#"<answer name="a"><choiceInput name="ci" selectMultiple matchPartial shuffleOrder><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice><choice>mouse</choice></choiceInput></answer>"#;
        act("ci", "updateSelectedIndices", [1, 2, 3, 4])
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5, "ci.numSelectedIndices" = 4 }
        act("ci", "updateSelectedIndices", [])
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    // A choice answer's `submitted` is an index, not an expression.
    case "a math of a choice answer's submitted is a number" {
        doenet r#"<answer name="a"><choiceInput name="ci">
                    <choice credit="1">cat</choice><choice>dog</choice>
                  </choiceInput></answer>
                  <math name="mm">$a.submitted</math>"#;
        request { "ci.selectedIndex" = 2 }
        act("a", "submitAnswer")
        expect { "mm.value" = 2 }
    }

    // A text answer compares texts as the current core does: trimmed, the
    // first run of white space one space, case kept (ADR 0067).
    case "a bare text answer makes the text input it reads" {
        doenet r#"<answer name="a" type="text">hello there</answer>"#;
        request { "a[1].value" = " hello there " }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "a[1].value" = "hellothere" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        request { "a[1].value" = "hello  there" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "a[1].value" = "Hello there" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.numSubmissions" = 4 }
    }

    case "a text answer compares the submitted text with each award" {
        doenet r#"<answer name="a" type="text"><textInput name="ti"/><award>concave</award><award credit="0.5">curved</award></answer>"#;
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        request { "ti.value" = "concave" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "ti.value" = "curved" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "ti.value" = "convex" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "a text answer reads a reference, and its awards need no input" {
        doenet r#"<text name="h">hello there</text><answer name="a" type="text">$h</answer>
                  <answer name="b" type="text"><award>  yes </award><award credit="0.5">maybe</award></answer>"#;
        request { "a[1].value" = "hello  there " }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "b[1].value" = "MAYBE" }
        act("b", "submitAnswer")
        expect { "b.credit" = 0 }
        request { "b[1].value" = "maybe" }
        act("b", "submitAnswer")
        expect { "b.credit" = 0.5 }
        request { "b[1].value" = " yes" }
        act("b", "submitAnswer")
        expect { "b.credit" = 1 }
    }

    // White space between text and references is kept.
    case "a text answer's content joins text and references" {
        doenet r#"<text name="h">hello</text><text name="t">there</text>
                  <answer name="a" type="text">$h $t</answer>
                  <answer name="b" type="text"><award>$h there</award></answer>
                  <answer name="c" type="text">$h$t</answer>"#;
        request { "a[1].value" = "hello there", "b[1].value" = "hello there", "c[1].value" = "hellothere" }
        act("a", "submitAnswer") act("b", "submitAnswer") act("c", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1, "c.credit" = 1 }
        request { "a[1].value" = "hellothere" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "a text child makes a text answer, and is an award's content" {
        doenet r#"<answer name="a"><text>hello there</text></answer>
                  <answer name="b" type="text"><award><text>  yes </text></award></answer>
                  <answer name="c" type="text"><text>no</text></answer>"#;
        request { "a[1].value" = "hello there", "b[1].value" = "yes", "c[1].value" = "no" }
        act("a", "submitAnswer") act("b", "submitAnswer") act("c", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1, "c.credit" = 1 }
    }

    case "caseInsensitiveMatch compares a text lower-cased" {
        doenet r#"<answer name="a" type="text" caseInsensitiveMatch>Hello there!</answer>"#;
        request { "a[1].value" = "hello THERE!" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    // An award's own caseInsensitiveMatch, over its answer's
    // (reference/award.mdx).
    case "caseInsensitiveMatch on an award of a text answer" {
        doenet r#"<answer name="a" type="text"><award>tTkLp</award></answer>
                  <answer name="b" type="text"><award caseInsensitiveMatch>ttklp</award></answer>
                  <answer name="c" type="text" caseInsensitiveMatch><award caseInsensitiveMatch="false">ttklp</award></answer>"#;
        request { "a[1].value" = "ttklp", "b[1].value" = "TTKLP", "c[1].value" = "TTKLP" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        expect { "a.credit" = 0, "b.credit" = 1, "c.credit" = 0 }
        request { "a[1].value" = "tTkLp" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        diagnostics []
    }

    // A when's own caseInsensitiveMatch compares the texts it names
    // without regard to case (answer.compare-settings).
    case "caseInsensitiveMatch on a when of a text input" {
        doenet r#"<answer name="d"><textInput name="ti"/>
                    <award><when>$ti = <text>Hello there!</text></when></award>
                    <award credit="0.5"><when caseInsensitiveMatch>$ti = <text>Hello there!</text></when></award>
                  </answer>"#;
        request { "ti.value" = "hello There!" }
        act("d", "submitAnswer")
        expect { "d.creditAchieved" = 0.5 }
    }

    // A when inside a when is weighed by how far it holds, under the
    // outer award's matchPartial (answer.match-partial).
    case "a when inside a when, partly satisfied" {
        doenet r#"<mathInput name="m1"/><mathInput name="m2"/>
                  <answer name="w"><award matchPartial><when>$m1 = (1,2) and <when unorderedCompare>$m2 = (3,4)</when></when></award></answer>
                  <answer name="f"><award matchPartial><when>$m1 = (1,2) and <when unorderedCompare matchPartial="false">$m2 = (3,4)</when></when></award></answer>
                  <answer name="p"><award matchPartial><when unorderedCompare="false">$m1 = (1,2) and <when unorderedCompare>$m2 = (3,4)</when></when></award></answer>"#;
        request { "m1.expr" = "2", "m2.expr" = "3" }
        act("w", "submitAnswer")
        act("f", "submitAnswer")
        expect { "w.creditAchieved" = 0.5, "f.creditAchieved" = 0.25 }
        request { "m1.expr" = "(2,1)", "m2.expr" = "(4,3)" }
        act("p", "submitAnswer")
        expect { "p.creditAchieved" = 0.75 }
    }

    // An award's own splitSymbols and parseScientificNotation read its
    // content, over its answer's (ADR 0098).
    case "an award reads its content as it says" {
        doenet r#"<answer name="a"><mathInput name="m1"/><award parseScientificNotation>2E3</award></answer>
                  <answer name="b"><mathInput name="m2"/><award>2E3</award></answer>
                  <answer name="c"><mathInput name="m3"/><award splitSymbols="false">xy</award></answer>
                  <answer name="d" splitSymbols="false"><mathInput name="m4"/><award splitSymbols="true">xy</award></answer>"#;
        request { "m1.expr" = "2000", "m2.expr" = "2000", "m3.expr" = "x y", "m4.expr" = "x y" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 0, "c.credit" = 0, "d.credit" = 1 }
        diagnostics []
    }

    // Maths match without regard to case as the current core's do: each
    // side's symbols lower-cased (reference/award.mdx).
    case "caseInsensitiveMatch on a math answer" {
        doenet r#"<answer name="c"><award caseInsensitiveMatch>x^2</award></answer>
                  <answer name="d" type="math" caseInsensitiveMatch>A + b</answer>
                  <answer name="e"><award>x^2</award></answer>
                  <answer name="f"><mathInput name="m"/><award caseInsensitiveMatch><when>$m = (Y, z)</when></award></answer>"#;
        request { "c[1].expr" = "X^2", "d[1].expr" = "a + B", "e[1].expr" = "X^2", "m.expr" = "(y, Z)" }
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        act("e", "submitAnswer")
        act("f", "submitAnswer")
        expect { "c.credit" = 1, "d.credit" = 1, "e.credit" = 0, "f.credit" = 1 }
    }

    case "a when may compare a text input with text" {
        doenet r#"<textInput name="ti"/>
                  <answer name="a"><award><when>$ti = rain</when></award></answer>"#;
        request { "ti.value" = "rain" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    // ANSWERS-1.3, ADR 0076 §4.
    case "with no type, an answer's type follows its input" {
        doenet r#"<answer name="a"><textInput name="ti"/><award><text>hello</text></award></answer>
                  <answer name="b"><booleanInput name="bi"/><award><boolean>true</boolean></award></answer>
                  <answer name="c"><textInput name="tc"/>x</answer>"#;
        request { "ti.value" = "hello" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "ti.value" = "bye" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        act("b", "submitAnswer")
        expect { "b.credit" = 0 }
        request { "bi.value" = 1 }
        act("b", "submitAnswer")
        expect { "b.credit" = 1 }
        request { "tc.value" = "x" }
        act("c", "submitAnswer")
        expect { "c.credit" = 1 }
    }

    case "a boolean answer compares a checkbox" {
        doenet r#"<answer name="a1" type="boolean">true</answer>
                  <answer name="a2" type="boolean">not false</answer>
                  <answer name="a3"><boolean>true</boolean></answer>
                  <boolean hide name="b">false</boolean><answer name="a4" type="boolean">not $b</answer>
                  <answer name="a5"><award><boolean>true</boolean></award></answer>
                  <answer name="a6" type="boolean"><award>not false</award></answer>
                  <answer name="a7" type="boolean"><booleanInput name="bi"/>true</answer>
                  <answer name="f" type="boolean">false</answer>"#;
        request { "a1[1].value" = 1, "a2[1].value" = 1, "a3[1].value" = 1, "a4[1].value" = 1,
                  "a5[1].value" = 1, "a6[1].value" = 1, "bi.value" = 1, "f[1].value" = 1 }
        act("a1", "submitAnswer") act("a2", "submitAnswer") act("a3", "submitAnswer") act("a4", "submitAnswer")
        act("a5", "submitAnswer") act("a6", "submitAnswer") act("a7", "submitAnswer") act("f", "submitAnswer")
        expect { "a1.credit" = 1, "a2.credit" = 1, "a3.credit" = 1, "a4.credit" = 1,
                 "a5.credit" = 1, "a6.credit" = 1, "a7.credit" = 1, "f.credit" = 0 }
        request { "a1[1].value" = 0, "a2[1].value" = 0, "a3[1].value" = 0, "a4[1].value" = 0,
                  "a5[1].value" = 0, "a6[1].value" = 0, "bi.value" = 0, "f[1].value" = 0 }
        act("a1", "submitAnswer") act("a2", "submitAnswer") act("a3", "submitAnswer") act("a4", "submitAnswer")
        act("a5", "submitAnswer") act("a6", "submitAnswer") act("a7", "submitAnswer") act("f", "submitAnswer")
        expect { "a1.credit" = 0, "a2.credit" = 0, "a3.credit" = 0, "a4.credit" = 0,
                 "a5.credit" = 0, "a6.credit" = 0, "a7.credit" = 0, "f.credit" = 1 }
    }

    case "a referenced weight reaches every form" {
        doenet r#"<number name="w">3</number>
                  <answer name="m" weight="$w">x</answer>
                  <answer name="c" weight="$w"><choiceInput><choice credit="1">cat</choice><choice>dog</choice></choiceInput></answer>
                  <answer name="t" type="text" weight="$w"><textInput/><award>yes</award></answer>"#;
        expect { "m.weight" = 3, "c.weight" = 3, "t.weight" = 3 }
    }

    // A text answer's response is a string id, refused inside math.
    // In math, a text answer's response is the number it writes (none
    // for `hello`); ordered against a number it can never hold (VALUES-1.4).
    case "a text answer's response is read as a text" {
        doenet r#"<answer name="a" type="text"><textInput name="ti" prefill="hello"/><award>yes</award></answer>
                  <number name="n">$a.response + 1</number>
                  <boolean name="b">$a.response > 3</boolean>"#;
        expect { "n.value" = f64::NAN, "b.value" = 0 }
        diagnostics["doenet-w0204"]
    }

    // The parser writes its award, what shows its credit, and the submission
    // each time a segment is recorded.
    case "a videoWatched answer has the fraction of the video watched for credit" {
        doenet r#"<video name="v" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>
                  <answer name="a" type=" videoWatched " video="$v" videoCreditLabel="Seen"/>"#;
        diagnostics []
        act("v", "recordVideoReady", [100])
        expect { "a.creditAchieved" = 0, "a.numSubmissions" = 0 }
        act("v", "recordVideoWatched", [0, 30, 100])
        expect { "a.creditAchieved" = 0.3, "a.numSubmissions" = 1 }
        act("v", "recordVideoWatched", [30, 100, 100])
        expect { "a.creditAchieved" = 1, "a.numSubmissions" = 2 }
    }

    case "content of another type than the input gets one warning" {
        doenet r#"<setup><boolean name="b">true</boolean></setup><answer><booleanInput/><number>$b</number></answer>
                  <answer><booleanInput/><award><number>$b</number></award></answer>"#;
        diagnostics["doenet-w0203", "doenet-w0203"]
    }

    // The field is the reference as written, through the conditional (#3681).
    case "a response of an input in a case is read through the conditional" {
        doenet r#"<booleanInput name="b"/>
                  <conditionalContent name="cc">
                    <case condition="$b"><mathInput name="m" forAnswer="$a"/></case>
                    <else><mathInput name="m" forAnswer="$a" prefill="u"/></else>
                  </conditionalContent>
                  <answer name="a"><award><when>$cc.m = x</when></award></answer>
                  <text name="t">$a.currentResponses.cc.m, $a.submittedResponses.cc.m</text>"#;
        diagnostics []
        act("a", "submitAnswer")
        request { "b.value" = 1 }
        request { "cc.m.expr" = "x" }
        expect { "t.value" = "x, u" }
        act("a", "submitAnswer")
        expect { "t.value" = "x, x", "a.creditAchieved" = 1 }
    }

    // A math whose text holds a blank is never a number (#3701).
    case "a credit that names a written blank is a warning at it" {
        doenet r#"<setup><math name="z">()</math></setup>
                  <answer name="a"><award credit="$z"><when>true</when></award></answer>
                  <answer><choiceInput><choice credit="$z">a</choice><choice>b</choice></choiceInput></answer>"#;
        diagnostics["doenet-w0271", "doenet-w0271"]
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 0 }
    }

    // A blank before the first submission, a text after (#4487).
    case "a text response compares as a text" {
        doenet r#"<answer name="a"><textInput name="ti"/><award>hello</award></answer>
                  <boolean name="none">$a.submittedResponse = <text/></boolean>
                  <boolean name="hi">$a = hi and $a.currentResponse = <text>hi</text></boolean>"#;
        diagnostics []
        expect { "none.value" = 0, "hi.value" = 0 }
        act("a", "submitAnswer")
        expect { "none.value" = 1 }
        request { "ti.value" = "hi" }
        expect { "hi.value" = 0 }
        act("a", "submitAnswer")
        expect { "none.value" = 0, "hi.value" = 1 }
    }

    // How math is read is decided at load (TYPES-2.5, #2990, #3749).
    case "a reading setting by a reference is an error, and the answer is made without it" {
        doenet r#"<booleanInput name="f"/>
                  <answer name="a" splitSymbols="$f"><mathInput name="m"/>xyz</answer>
                  <answer><award splitSymbols="$f">x</award></answer>
                  <answer><award functionSymbols="$f">x</award></answer>"#;
        diagnostics["doenet-e0090", "doenet-e0090", "doenet-e0090"]
        request { "m.expr" = "x y z" }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 1 }
    }

    case "a type that names no type is a warning, and the content decides (ANSWERS-1.3)" {
        doenet r#"<answer name="a" type="video">true</answer>"#;
        diagnostics["doenet-w0078"]
    }

    // `numAwardsCredited` given by a reference is read at the submission
    // (#3760): a change of it changes nothing until the next.
    case "numAwardsCredited given by a reference, read at the submission" {
        doenet r#"<mathInput name="n" prefill="1"/><mathInput name="mi"/>
                  <answer name="ans" numAwardsCredited="$n">
                    <award name="g1" credit="0.5"><when>$mi > 1</when></award>
                    <award name="g2" credit="0.3"><when>$mi > 2</when></award>
                  </answer>"#;
        diagnostics["cells-setting-default"]
        request { "mi.expr" = "3" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.5, "g1.awarded" = 1, "g2.awarded" = 0 }
        request { "n.expr" = "2" }
        expect { "ans.credit" = 0.5, "g2.awarded" = 0 }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0.8, "g1.awarded" = 1, "g2.awarded" = 1 }
    }

    case "refused: an award's feedback" {
        doenet r#"<answer name="a"><award feedback="good">x</award></answer>"#;
        diagnostics["cells-unsupported"]
    }

    case "refused: choices beside other content" {
        doenet r#"<answer name="a"><choice>x</choice>y</answer>"#;
        diagnostics["cells-unsupported"]
    }

    case "refused: nothing to check" {
        doenet r#"<answer name="a"/>"#;
        diagnostics["cells-unsupported"]
    }

    case "an award outside an answer does nothing, and gets no warning" {
        doenet r#"<award>x</award>"#;
        diagnostics[]
    }

    case "refused: an award with both a when and content" {
        doenet r#"<answer name="a"><award><when>1=1</when>x</award></answer>"#;
        diagnostics["cells-unsupported"]
    }

    case "a text in an award decides a text answer (ANSWERS-1.3)" {
        doenet r#"<answer name="a"><award><text>x</text></award><award credit="0.5">y</award></answer>"#;
        expect { "a.credit" = 0 }
    }

    case "a text in a math answer's award is an error at it, and earns nothing (ANSWERS-1.3)" {
        doenet r#"<answer name="a"><mathInput name="mi"/><award><text>x</text></award></answer>"#;
        diagnostics["doenet-w0205"]
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.numSubmissions" = 1 }
    }

    case "an award extending one with a when is an error at it" {
        doenet r#"<mathInput name="mi"/><answer><award name="aw"><when>$mi=x</when></award><award extend="$aw" credit="0.5"/></answer>"#;
        diagnostics["doenet-e0078"]
    }

    case "an award extending another with content of its own is an error at it" {
        doenet r#"<answer><award name="aw">x</award><award extend="$aw">y</award></answer>"#;
        diagnostics["doenet-e0078"]
    }

    // A point named so is recorded too (ADR 0098), beside the input.
    case "referencesAreResponses may name a point" {
        doenet r#"<point name="P"/><mathInput name="mi"/>
                  <answer name="b"><award referencesAreResponses="$P"><when>$mi = $P.x</when></award></answer>"#;
        expect { "b.credit" = 0 }
    }

    // A reference through an index is a response where a when reads it
    // by the same path, however its index is written (#3679); one by
    // another index is no response.
    case "referencesAreResponses names an indexed reference a when reads" {
        doenet r#"<p name="inputs"><mathInput name="mi1"/><mathInput name="mi2"/></p>
                  <setup>
                    <collect name="mis" componentType="mathInput" from="$inputs"/>
                    <number name="k">1</number><number name="j">2</number>
                    <group name="holder"><number name="hk">1</number></group>
                  </setup>
                  <answer name="a1"><award referencesAreResponses="$mis[$k]"><when>$mis[$k] = 1</when></award></answer>
                  <answer name="a3"><award referencesAreResponses="$mis[$holder.hk]"><when>$mis[$hk] = 1</when></award></answer>
                  <answer name="b"><award referencesAreResponses="$mis[$j]"><when>$mis[$k] = 1</when></award></answer>"#;
        request { "mi1.expr" = "1" }
        act("a1", "submitAnswer") act("a3", "submitAnswer") act("b", "submitAnswer")
        expect {
            "a1.credit" = 1, "a3.credit" = 1, "b.credit" = 1,
            "a1.numSubmittedResponses" = 1, "a3.numSubmittedResponses" = 1,
            "b.numSubmittedResponses" = 0,
        }
    }

    case "referencesAreResponses names a reference through an index from an input" {
        doenet r#"<mathInput name="i" prefill="1"/>
                  <repeatForSequence name="r" length="3" valueName="v"><point name="q">($v,2)</point></repeatForSequence>
                  <answer name="a2"><award referencesAreResponses="$r[$i].q.x"><when>$r[$i].q.x = 1</when></award></answer>"#;
        diagnostics["doenet-i0054", "doenet-i0054"]
        act("a2", "submitAnswer")
        expect { "a2.credit" = 1, "a2.numSubmittedResponses" = 1 }
    }

    // An input a `<math extend>` in a when reads, which
    // `referencesAreResponses` names, is the one response (#3679).
    case "referencesAreResponses names an input a math extend in a when reads" {
        doenet r#"<mathInput name="mi" />
                  <answer name="a">
                    <award referencesAreResponses="$mi"><when><math extend="$mi" name="v" /> = x</when></award>
                    <award credit="0.9"><when>$v = y</when></award>
                  </answer>"#;
        request { "mi.expr" = "y" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.9, "a.numSubmittedResponses" = 1 }
    }

    // A `<when>` beside other content is content, which beside several
    // inputs is compared with none of them: a warning at the award, and
    // no credit (answer.when-condition, #3667).
    case "a when beside other content is content, compared with neither of two inputs" {
        doenet r#"<answer name="a"><mathInput name="mi"/><mathInput/><award><when>$mi = x</when> y</award></answer>"#;
        diagnostics["doenet-w0206"]
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    // Content beside a `<considerAsResponses>` of a `forAnswer` input, with
    // no award, is compared with no input: a warning that says so (#3667).
    case "content beside considerAsResponses of a forAnswer input is compared with none" {
        doenet r#"<mathInput name="mi2" forAnswer="$b"/>
                  <answer name="b"><considerAsResponses>$mi2</considerAsResponses>1</answer>"#;
        diagnostics["doenet-w0207"]
        request { "mi2.expr" = "1" }
        act("b", "submitAnswer")
        expect { "b.credit" = 0 }
    }

    // Beside several inputs, an award holding one reference to an
    // iteration of a repeat of whens has that when as its condition
    // (answer.when-condition, #3667).
    case "an indexed reference to a repeat of whens is a condition" {
        doenet r#"<repeat name="r" for="1 2" valueName="v"><when>$mi1 = $v</when></repeat>
                  <answer name="a"><mathInput name="mi1"/><mathInput/><award>$r[1]</award></answer>"#;
        request { "mi1.expr" = "1" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    // Content beside a `forAnswer` text input is compared with an input
    // the answer adds, a warning (#3667), of the content's type: the
    // `forAnswer` input types nothing (ANSWERS-1.3).
    case "content beside a forAnswer text input is compared with an input of its own type" {
        doenet r#"<textInput name="ti" forAnswer="$a"/>
                  <answer name="a">hello</answer>
                  <textInput name="ti3" forAnswer="$c"/>
                  <answer name="c"><award><text>hello</text></award></answer>"#;
        diagnostics["doenet-w0207", "doenet-w0207"]
        request { "a[1].expr" = "hello", "c[1].value" = "hello" }
        act("a", "submitAnswer")
        act("c", "submitAnswer")
        expect { "a.credit" = 1, "c.credit" = 1 }
    }

    // An index after a group of one reads into its component (LISTS-2.4,
    // #4584): `$g[1]` is the point's first coordinate, a response.
    case "referencesAreResponses naming an index into a group of one" {
        doenet r#"<group name="g"><point/></group><mathInput name="mi"/>
                  <answer><award referencesAreResponses="$g[1]"><when>$mi = 1</when></award></answer>"#;
        diagnostics[]
    }

    // A hand-graded answer (ADR 0098) records what is submitted and earns
    // nothing; a blank response, or white space, is no response.
    case "a hand-graded answer types into an input and earns nothing" {
        doenet r#"<answer handGraded name="m"/>
                  <answer handGraded name="t" type="text"/>
                  <answer handGraded name="x">x</answer>"#;
        expect {
            "m.handGraded" = 1, "t.handGraded" = 1, "x.handGraded" = 1,
            "m.responded" = 0, "t.responded" = 0, "x.responded" = 0,
        }
        request { "m[1].expr" = "x+1" }
        act("m", "submitAnswer")
        request { "t[1].value" = "because" }
        act("t", "submitAnswer")
        request { "x[1].expr" = "x" }
        act("x", "submitAnswer")
        expect {
            "m.creditAchieved" = 0, "t.creditAchieved" = 0, "x.creditAchieved" = 0,
            "m.responded" = 1, "t.responded" = 1, "x.responded" = 1,
            "m.numSubmissions" = 1, "t.numSubmissions" = 1, "x.numSubmissions" = 1,
        }
        request { "m[1].expr" = f64::NAN }
        act("m", "submitAnswer")
        request { "t[1].value" = "   " }
        act("t", "submitAnswer")
        expect { "m.responded" = 0, "t.responded" = 0 }
    }

    // A matrix input submitted as it was is no response (#5825), and any one
    // of several is: the second input written in it, one it considers.
    case "a hand-graded answer is complete once any response holds an entry" {
        doenet r#"<answer handGraded name="m"><matrixInput numRows="2"/></answer>
                  <answer handGraded name="s"><mathInput/><mathInput name="j"/></answer>
                  <mathInput name="i"/>
                  <answer handGraded name="c"><considerAsResponses>$i</considerAsResponses></answer>
                  <answer handGraded name="r"><repeat for="1 2" name="p"><matrixInput name="i"/></repeat></answer>
                  <answer name="g"><matrixInput name="k"/><award><when>$k != 1</when></award></answer>"#;
        act("m", "submitAnswer")
        act("s", "submitAnswer")
        act("c", "submitAnswer")
        act("r", "submitAnswer")
        act("g", "submitAnswer")
        expect {
            "m.responded" = 0, "s.responded" = 0, "c.responded" = 0, "r.responded" = 0,
            "g.creditAchieved" = 1,
        }
        request { "m[1][1][1][1].expr" = "x" }
        request { "j.expr" = "x" }
        request { "i.expr" = "x" }
        request { "p[2].i[1][1][1].expr" = "x" }
        expect { "m.responded" = 0, "s.responded" = 0, "c.responded" = 0, "r.responded" = 0 }
        act("m", "submitAnswer")
        act("s", "submitAnswer")
        act("c", "submitAnswer")
        act("r", "submitAnswer")
        expect { "m.responded" = 1, "s.responded" = 1, "c.responded" = 1, "r.responded" = 1 }
    }

    case "refused: a text answer with nothing to check" {
        doenet r#"<answer name="a" type="text"/>"#;
        diagnostics["cells-unsupported"]
    }

    case "refused: handGraded given by a reference to what can change" {
        doenet r#"<booleanInput name="b"><label>b</label></booleanInput><answer name="a" handGraded="$b"/>"#;
        diagnostics["doenet-e0090"]
    }

    case "a text answer compares with a text child that extends" {
        doenet r#"<text name="h">hello there</text>
                  <answer name="a"><text extend="$h"/></answer>"#;
        request { "a[1].value" = " hello  there " }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 1 }
        request { "a[1].value" = "hellothere" }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 0 }
    }

    // `forAnswer` (ADR 0094): the inputs outside an answer that name it
    // are its inputs, a response each, in document order; an answer with
    // content compares its first `forAnswer` input.
    case "inputs naming the answer by forAnswer are its responses" {
        doenet r#"<mathInput name="mi1" forAnswer="$ans1"/><mathInput name="mi2" forAnswer="$ans1"/>
                  <math name="a">x</math><math name="b">y</math>
                  <answer name="ans1"><award><when>$mi1=$a and $mi2=$b</when></award></answer>
                  <mathInput name="mi3" forAnswer="$nothing"/><mathInput name="mi4" forAnswer="$ans2"/>
                  <mathInput name="mi5"/>
                  <answer name="ans2"><award referencesAreResponses="$mi5"><when>$mi3=$a and $mi4=$b and $mi5=$a</when></award></answer>
                  <mathInput name="mi6" forAnswer="$ans3"/>
                  <answer name="ans3">x+1</answer>"#;
        // An input naming no answer is ignored.
        diagnostics["doenet-e0104", "doenet-w0207"]
        request { "mi1.expr" = "x", "mi2.expr" = "y" }
        act("ans1", "submitAnswer")
        expect { "ans1.credit" = 1 }
        // Content beside a `forAnswer` input is compared with an input the
        // answer adds, a warning at it (ANSWERS-1.3).
        request { "mi6.expr" = "x+1" }
        act("ans3", "submitAnswer")
        expect { "ans3.credit" = 0 }
    }

    // ANSWERS-1.3: what a `<when>` reads is not part of the answer's type, so its
    // inputs may be of several types where every award is a `<when>`; a
    // text among them compares as a text (VALUES-1.4), joined with
    // `and` and `or` (types.md's example).
    case "inputs of several types, each read by a when, grade" {
        doenet r#"<answer name="a"><mathInput name="m"/><booleanInput name="b"/>
                    <award><when>$m=1</when></award><award credit="0.5"><when>$b</when></award></answer>
                  <answer name="c"><mathInput name="mi"/><textInput name="ti"/>
                    <award><when>$mi = x and $ti = hi</when></award>
                    <award credit="0.5"><when>$mi = x or $ti = hi</when></award></answer>"#;
        request { "b.value" = 1 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "m.expr" = "1" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "x", "ti.value" = "hi" }
        expect { "c.credit" = 0 }
        act("c", "submitAnswer")
        expect { "c.credit" = 1 }
        request { "ti.value" = "ho" }
        act("c", "submitAnswer")
        expect { "c.credit" = 0.5 }
        request { "mi.expr" = "y" }
        act("c", "submitAnswer")
        expect { "c.credit" = 0 }
    }

    // ANSWERS-1.2: a field is the path to the input from the answer; the singular
    // names the one response of an answer that has one.
    case "an answer's responses are a record reached by name" {
        doenet r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
                    <award><when>$m1 = 1 and $m2 = 2</when></award></answer>
                  <answer name="b"><mathInput name="mb"/><award>x</award></answer>
                  <math name="r1">$a.submittedResponses.m1</math>
                  <math name="r2">$a.currentResponses.m2</math>
                  <math name="rb">$b.submittedResponse</math>
                  <math name="rbf">$b.submittedResponses.mb</math>"#;
        request { "m1.expr" = "1", "m2.expr" = "2" }
        expect { "r2.expr" = "2", "r1.expr" = "" }
        act("a", "submitAnswer")
        expect { "r1.expr" = "1" }
        request { "mb.expr" = "x" }
        act("b", "submitAnswer")
        expect { "rb.expr" = "x", "rbf.expr" = "x" }
    }

    case "refused: the singular response of an answer with several" {
        doenet r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
                    <award><when>$m1 = 1 and $m2 = 2</when></award></answer>
                  <math>$a.submittedResponse</math>"#;
        diagnostics["doenet-e0102"]
    }

    case "refused: a field of the responses naming no input" {
        doenet r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
                    <award><when>$m1 = 1 and $m2 = 2</when></award></answer>
                  <math name="z">1</math><math>$a.submittedResponses.z</math>"#;
        diagnostics["doenet-e0101"]
    }

    case "refused: an index after the responses" {
        doenet r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
                    <award><when>$m1 = 1 and $m2 = 2</when></award></answer>
                  <math>$a.submittedResponses[1]</math>"#;
        diagnostics["cells-banned"]
    }

    // ANSWERS-1.2: every input written in an answer that makes responses is
    // one of them, read by its awards or not.
    case "every input written in the answer is a response" {
        doenet r#"<answer name="a"><mathInput name="m1"/><mathInput name="m2"/>
                    <award><when>$m1 = 1</when></award></answer>
                  <math name="r2">$a.submittedResponses.m2</math>"#;
        request { "m2.expr" = "7" }
        act("a", "submitAnswer")
        expect { "r2.expr" = "7" }
    }

    case "a field may pass through a named element outside the answer" {
        doenet r#"<section name="s"><mathInput name="m" forAnswer="$a"/></section>
                  <answer name="a"><award><when>$s.m = 1</when></award></answer>
                  <math name="r">$a.currentResponses.s.m</math>"#;
        request { "s.m.expr" = "1" }
        expect { "r.expr" = "1" }
    }

    // ANSWERS-1.2: a `<when>` reads each one's submitted copy, an input in
    // a repeat one per iteration, and a field reaches it by its path from
    // the answer, an index included. Credit follows the submitted copies,
    // not what is typed.
    case "inputs inside composites in an answer are its responses" {
        doenet r#"<answer name="g"><group name="grp"><mathInput name="gi"/></group>
                    <award><when>$grp.gi = 1</when></award></answer>
                  <math name="gr">$g.submittedResponses.grp.gi</math>
                  <answer name="p"><p>Type: <mathInput name="pi"/></p><award>x</award></answer>
                  <answer name="a"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat>
                    <award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer>
                  <math name="s2">$a.submittedResponses.r[2].mi</math>
                  <math name="c1">$a.currentResponses.r[1].mi</math>"#;
        request { "gi.expr" = "1" }
        act("g", "submitAnswer")
        expect { "g.credit" = 1, "gr.expr" = "1" }
        request { "pi.expr" = "x" }
        act("p", "submitAnswer")
        expect { "p.credit" = 1 }
        request { "r[1].mi.expr" = "1", "r[2].mi.expr" = "2" }
        expect { "a.credit" = 0, "c1.expr" = "1", "s2.expr" = "" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "s2.expr" = "2" }
        request { "r[2].mi.expr" = "3" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    // ADR 0095: `numbers`, `numbersPreserveOrder` and `normalizeOrder`.
    case "simplifyOnCompare simplifies each side to its level" {
        doenet r#"<mathInput name="resp"/>
                  <math name="m">1x^2+2-0x^2+3+x^2+3x^2+7+4</math>
                  <answer name="a"><award symbolicEquality simplifyOnCompare="numbersPreserveOrder"><when>$resp=$m</when></award></answer>
                  <answer name="f"><award symbolicEquality simplifyOnCompare><when>$resp=$m</when></award></answer>"#;
        request { "resp.expr" = "x^2+5+x^2+3x^2+11" }
        act("a", "submitAnswer")
        act("f", "submitAnswer")
        expect { "a.credit" = 1, "f.credit" = 1 }
        // Reordered: the same by a full simplify, not by numbers in place.
        request { "resp.expr" = "x^2+x^2+3x^2+16" }
        act("a", "submitAnswer")
        act("f", "submitAnswer")
        expect { "a.credit" = 0, "f.credit" = 1 }
    }

    case "refused: a simplifyOnCompare the current core does not name" {
        doenet r#"<mathInput name="mi"/><answer><award symbolicEquality simplifyOnCompare="lots"><when>$mi = x</when></award></answer>"#;
        diagnostics["cells-unsupported"]
    }

    // ADR 0098: a literal `splitSymbols="false"` keeps what a student types
    // whole, and the math the answer compares it with.
    case "splitSymbols false reads its content and its input with symbols whole" {
        doenet r#"<answer name="whole" splitSymbols="false">xyz</answer>
                  <answer name="split">xyz</answer>"#;
        request { "split[1].expr" = "xyz" }
        act("split", "submitAnswer")
        expect { "split.creditAchieved" = 1 }
        request { "split[1].expr" = "x y z" }
        act("split", "submitAnswer")
        expect { "split.creditAchieved" = 1 }
        request { "whole[1].expr" = "x y z" }
        act("whole", "submitAnswer")
        expect { "whole.creditAchieved" = 0 }
    }

    // ADR 0098: where an answer has no response else, every value its whens
    // read is one, and credit follows the submitted copies.
    case "the values a when reads are responses where nothing else is" {
        doenet r#"<graph><point name="P">(-3.9,4.5)</point></graph>
                  <answer name="ans"><award><when>$P.x > 0 and $P.y > 0</when></award></answer>"#;
        expect { "ans.creditAchieved" = 0 }
        request { "P.coords" = (5.9, 3.5) }
        // Not yet submitted: the credit is what was submitted.
        expect { "ans.creditAchieved" = 0, "ans.justSubmitted" = 0 }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1, "ans.justSubmitted" = 1 }
        request { "P.coords" = (-1, 3.5) }
        expect { "ans.creditAchieved" = 1, "ans.justSubmitted" = 0 }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 0 }
    }

    case "points named as responses are recorded as tuples" {
        doenet r#"<point name="goal1">(-4.1, 7.4)</point>
                  <point name="goal2">(6.8, 9.1)</point>
                  <graph>
                    <point name="A" x="4.9" y="-1.1"/>
                    <point name="B" x="-2.3" y="-3.4"/>
                  </graph>
                  <answer name="ans">
                    <award matchPartial unorderedCompare referencesAreResponses="$A $B">
                      <when>($A, $B) = ($goal1, $goal2)</when>
                    </award>
                  </answer>"#;
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 0 }
        request { "A.coords" = (-4.1, 7.4) }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 0.5 }
        request { "B.coords" = (6.8, 9.1) }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1 }
        // Order does not matter.
        request { "A.coords" = (6.8, 9.1) }
        request { "B.coords" = (-4.1, 7.4) }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1 }
    }

    case "considerAsResponses records a point, and the when reads live values" {
        doenet r#"<point name="goal">(-4.1, 7.4)</point>
                  <number name="d2">($A.x - $goal.x)^2 + ($A.y - $goal.y)^2</number>
                  <graph><point name="A">(4.9, -1.1)</point></graph>
                  <answer name="ans">
                    <award><when>$d2 < 4</when></award>
                    <considerAsResponses>$A</considerAsResponses>
                  </answer>"#;
        request { "A.coords" = (-4, 7) }
        expect { "ans.justSubmitted" = 0 }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1, "ans.justSubmitted" = 1 }
        // Moving the point it records makes it no longer just submitted.
        request { "A.coords" = (4, 7) }
        expect { "ans.justSubmitted" = 0 }
    }

    case "considerAsResponses names inputs" {
        doenet r#"<mathInput name="P"/><mathInput name="Q"/>
                  <answer name="a">
                    <considerAsResponses>$P $Q</considerAsResponses>
                    <award><when>$Q > $P</when></award>
                  </answer>"#;
        request { "P.expr" = "2", "Q.expr" = "3" }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 1 }
    }

    case "a value considered a response beside an input" {
        doenet r#"<number name="n">3</number><mathInput name="mi"/>
                  <answer name="a"><considerAsResponses>$n</considerAsResponses>
                    <award><when>$mi = $n</when></award></answer>"#;
        request { "mi.expr" = "3" }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 1 }
    }

    case "considerAsResponses naming an entry records it (#3680)" {
        doenet r#"<number name="n">3</number><list type="number" name="l">5 6</list>
                  <answer name="a"><considerAsResponses>$n $l[2]</considerAsResponses>
                    <award><when>$n = 3</when></award></answer>"#;
        act("a", "submitAnswer")
        expect { "a.numResponses" = 2, "a.credit" = 1 }
    }

    case "considerAsResponses naming a text records it (ANSWERS-2.1)" {
        doenet r#"<number name="n">3</number><text name="t">hi</text>
                  <answer name="a"><considerAsResponses>$t</considerAsResponses>
                    <award><when>$n = 3</when></award></answer>"#;
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    // `answer.awards-credited`: an award with credit 0 that holds is used,
    // so it is awarded (#3718); `creditAchieved` is its part of its credit.
    case "an award of credit 0 that holds is awarded" {
        doenet r#"<answer name="a"><mathInput name="mi" prefill="y"/><award name="w1">x</award><award credit="0" name="w0">y</award></answer>"#;
        expect { "w1.awarded" = 0, "w0.awarded" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "w1.awarded" = 0, "w0.awarded" = 1, "w0.creditAchieved" = 0 }
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "w1.awarded" = 1, "w0.awarded" = 0, "w1.creditAchieved" = 1 }
    }

    // Only the awards the answer uses are awarded: one by default, the
    // first among equals.
    case "of two awards that hold, only the one used is awarded" {
        doenet r#"<answer name="a"><mathInput name="mi" prefill="x"/><award name="w1" credit="0.5">x</award><award name="w2" credit="0.5">x</award></answer>"#;
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5, "w1.awarded" = 1, "w2.awarded" = 0 }
    }

    // `simplifyOnCompare` applies to an award's or answer's content as to
    // a `<when>` (#3712).
    case "simplifyOnCompare simplifies both sides of a content comparison" {
        doenet r#"<answer name="a" symbolicEquality simplifyOnCompare="numbers"><mathInput name="ma"/>2+3+x</answer>
                  <answer name="b" symbolicEquality simplifyOnCompare="normalizeOrder"><mathInput name="mb"/>x+5</answer>
                  <answer name="c" symbolicEquality simplifyOnCompare><mathInput name="mc"/><award>2+3+x</award></answer>
                  <answer name="d" symbolicEquality><mathInput name="md"/>2+3+x</answer>"#;
        request { "ma.expr" = "x+5", "mb.expr" = "5+x", "mc.expr" = "x+5", "md.expr" = "x+5" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1, "c.credit" = 1, "d.credit" = 0 }
    }

    // As written, a simplification that folds numbers makes each number
    // its float first, `π` included, as the current core's
    // `checkEquality`: a response of decimals matches within the allowed
    // error (#3712); keeping the order, it must keep the order.
    case "simplifyOnCompare with an allowed error folds pi into numbers" {
        doenet r#"<answer name="p" symbolicEquality allowedErrorInNumbers="0.001" simplifyOnCompare="numbersPreserveOrder"><mathInput name="mp"/>(2pi+1x+4x+pi+6)^3</answer>
                  <answer name="n" symbolicEquality allowedErrorInNumbers="0.001" simplifyOnCompare="numbers"><mathInput name="mn"/>(2pi+1x+4x+pi+6)^3</answer>
                  <answer name="f" symbolicEquality allowedErrorInNumbers="0.001" simplifyOnCompare><mathInput name="mf"/>(2pi+1x+4x+pi+6)^3</answer>"#;
        request { "mp.expr" = "(6.28318+x+4x+9.14159)^3", "mn.expr" = "(6.28318+x+4x+9.13)^3", "mf.expr" = "(x+15.42478+4x)^3" }
        act("p", "submitAnswer")
        act("n", "submitAnswer")
        act("f", "submitAnswer")
        expect { "p.credit" = 1, "n.credit" = 1, "f.credit" = 1 }
        request { "mp.expr" = "(x+15.42478+4x)^3", "mn.expr" = "(x+15.4+4x)^3" }
        act("p", "submitAnswer")
        act("n", "submitAnswer")
        expect { "p.credit" = 0, "n.credit" = 0 }
    }

    // `caseInsensitiveMatch` on an answer of no `type` compares the texts
    // of its conditions without regard to case (#3640).
    case "caseInsensitiveMatch on an answer holding a text input" {
        doenet r#"<answer name="a" caseInsensitiveMatch><textInput name="c1"/><award><when>$c1 = red</when></award></answer>
                  <answer name="b"><textInput name="c2"/><award><when>$c2 = red</when></award></answer>"#;
        request { "c1.value" = "RED", "c2.value" = "RED" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 0 }
    }

    // `caseInsensitiveMatch` on an answer of no `type` compares the texts
    // of its conditions without regard to case (#3640).
    case "caseInsensitiveMatch on an answer holding a text input" {
        doenet r#"<answer name="a" caseInsensitiveMatch><textInput name="c1"/><award><when>$c1 = red</when></award></answer>
                  <answer name="b"><textInput name="c2"/><award><when>$c2 = red</when></award></answer>"#;
        request { "c1.value" = "RED", "c2.value" = "RED" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 0 }
    }

    // A unit in an answer's or award's content, `40%` or `$98.89`, is read
    // as a `<math>` reads it, not refused: the answers load (#4015).
    case "a unit in an answer's or an award's content" {
        doenet r#"<answer name="a"><mathInput name="ma"/>40%</answer>
                  <answer name="b"><mathInput name="mb"/><award>40%</award></answer>
                  <answer name="c"><mathInput name="mc"/>&dollar;98.89</answer>"#;
        expect { "a.credit" = 0, "b.credit" = 0, "c.credit" = 0 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0, "a.numSubmissions" = 1 }
    }

    case "an award's math beside a reference and text is one math (#3666)" {
        doenet r#"<setup><math name="x">x</math></setup>
                  <answer name="d"><mathInput name="mi"/><award>$x+<math>y</math></award></answer>"#;
        request { "mi.expr" = "x+y" }
        act("d", "submitAnswer")
        expect { "d.credit" = 1 }
        request { "mi.expr" = "x" }
        act("d", "submitAnswer")
        expect { "d.credit" = 0 }
    }

    case "an award's text beside text is one text (#3666)" {
        doenet r#"<setup><text name="h">hello</text></setup>
                  <answer name="e"><textInput name="te"/><award>$h <text>there</text></award></answer>
                  <answer name="f"><textInput name="tf"/><award><text>hello</text> there</award></answer>"#;
        request { "te.value" = "hello there" }
        request { "tf.value" = "hello there" }
        act("e", "submitAnswer")
        act("f", "submitAnswer")
        expect { "f.credit" = 1, "e.credit" = 1 }
    }

    case "an award's boolean beside text is one boolean (#3666)" {
        doenet r#"<answer name="j"><booleanInput name="bj"/><award>not <boolean>false</boolean></award></answer>"#;
        request { "bj.value" = 1 }
        act("j", "submitAnswer")
        expect { "j.credit" = 1 }
    }

    case "a boolean beside text decides a boolean answer (#3666)" {
        doenet r#"<answer name="j"><award>not <boolean>false</boolean></award></answer>
                  <answer name="f">not <boolean>false</boolean></answer>"#;
        expect { "j.credit" = 0, "f.credit" = 0 }
    }

    case "a math beside text in a text answer is read as text (#3666)" {
        doenet r#"<answer name="b"><textInput name="ti"/><math>x</math> y</answer>"#;
        request { "ti.value" = "x y" }
        act("b", "submitAnswer")
        expect { "b.credit" = 1 }
    }

    case "creditByAttempt lowers the credit after each incorrect submission (#3760)" {
        doenet r#"<answer name="a" creditByAttempt="1 0.8 0.7"><mathInput name="mi"/>x</answer>"#;
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "a.numIncorrectSubmissions" = 0 }
        request { "mi.expr" = "y" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.8, "a.numIncorrectSubmissions" = 1, "a.creditFactorUsed" = 0.8 }
        request { "mi.expr" = "z" }
        act("a", "submitAnswer")
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.7 }
        request { "mi.expr" = "z" }
        act("a", "submitAnswer")
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.7, "a.numIncorrectSubmissions" = 3 }
    }

    case "disableWrongChoices disables a choice submitted for less than full credit (#3760)" {
        doenet r#"<answer name="ans" disableWrongChoices>
                    <choiceInput name="ci">
                      <choice name="cA">A</choice>
                      <choice name="cB" credit="1">B</choice>
                      <choice name="cC" credit="0.5">C</choice>
                    </choiceInput>
                  </answer>"#;
        request { "ci.selectedIndex" = 2 }
        act("ans", "submitAnswer")
        expect { "cA.disabled" = 0, "cB.disabled" = 0, "ans.credit" = 1 }
        request { "ci.selectedIndex" = 1 }
        act("ans", "submitAnswer")
        expect { "cA.disabled" = 1, "cB.disabled" = 0, "ans.credit" = 0 }
        request { "ci.selectedIndex" = 3 }
        act("ans", "submitAnswer")
        expect { "cA.disabled" = 1, "cC.disabled" = 1, "ans.credit" = 0.5 }
    }

    // Its label as text (INHERITANCE-1.9, #2984).
    // A `<text>` reads it as text, its math written as text
    // (INHERITANCE-1.9, #5790).
    case "its label is its label child's text, math as text in a text" {
        doenet r#"<answer name="a2"><label>Enter <m>y</m>:</label><award>y</award></answer><text name="t">$a2.label</text>"#;
        expect { "t.value" = "Enter y:" }
    }

    case "its label is its name with labelIsName" {
        doenet r#"<answer name="enter_z" labelIsName>z</answer><text name="t">$enter_z.label</text>"#;
        expect { "t.value" = "enter z" }
    }

    case "the one input written in it takes its label" {
        doenet r#"<answer name="a1"><mathInput name="mi1"/><label>Enter x:</label><award>x</award></answer><text name="t">$mi1.label</text>"#;
        expect { "t.value" = "Enter x:" }
    }

    // A `<when>`'s own `matchPartial`.
    case "matchPartial on a when" {
        doenet r#"<answer name="a"><mathInput name="m"/><award><when matchPartial>$m = (x,y)</when></award></answer>
                  <answer name="b"><mathInput name="n"/><award><when>$n = (x,y)</when></award></answer>"#;
        request { "m.expr" = "(x,z)", "n.expr" = "(x,z)" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 0.5, "b.credit" = 0 }
    }

    // A `<when>`'s value is whether all of it holds, its
    // `fractionSatisfied` how much does (the current core's).
    case "a partly satisfied when" {
        doenet r#"<answer name="a"><mathInput name="m"/><award><when name="w" matchPartial>$m = (x,y)</when></award></answer>
                  <p><boolean name="v">$w</boolean> <number name="f">$w.fractionSatisfied</number></p>"#;
        request { "m.expr" = "(x,z)" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5, "v.value" = 0, "f.value" = 0.5 }
        request { "m.expr" = "(x,y)" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "v.value" = 1, "f.value" = 1 }
    }

    // `conditionSatisfied`, the current core's name of a `<when>`'s value.
    case "a when's conditionSatisfied is its value" {
        doenet r#"<answer name="a"><mathInput name="m"/><award><when name="w" matchPartial>$m = (x,y)</when></award></answer>
                  <p><boolean name="c">$w.conditionSatisfied</boolean></p>"#;
        request { "m.expr" = "(x,z)" }
        act("a", "submitAnswer")
        expect { "c.value" = 0 }
        request { "m.expr" = "(x,y)" }
        act("a", "submitAnswer")
        expect { "c.value" = 1 }
    }

    // ANSWERS-1.9, ANSWERS-1.2: inputs in a repeat's iterations are its
    // responses, so nothing entered in any of them earns nothing.
    case "nothing entered in the inputs of a repeat earns no credit" {
        doenet r#"<answer name="a"><repeat name="r" for="1 2"><mathInput name="mi"><label>m</label></mathInput></repeat>
                    <award><when>$r[1].mi != 5</when></award></answer>
                  <answer name="b"><mathInput name="o"><label>o</label></mathInput><repeat name="s" for="1 2"><mathInput name="mj"><label>t</label></mathInput></repeat>
                    <award><when>$s[1].mj != 5 and $o != 3</when></award></answer>
                  <answer name="c" matchBlanks><repeat name="u" for="1 2"><mathInput name="mi"><label>m</label></mathInput></repeat>
                    <award><when>$u[1].mi != 5</when></award></answer>"#;
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        expect { "a.credit" = 0, "b.credit" = 0, "c.credit" = 1 }
        request { "r[2].mi.expr" = "3", "s[1].mj.expr" = "y" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1 }
    }

    // ANSWERS-1.9: an award's own `matchBlanks`, else its answer's.
    case "matchBlanks on an award is that award's" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <answer name="a"><award matchBlanks><when>$mi != 1</when></award></answer>
                  <answer name="b"><award credit="0.5" matchBlanks><when>$mi != 1</when></award><award><when>$mi != 2</when></award></answer>
                  <answer name="c" matchBlanks><award matchBlanks="false"><when>$mi != 1</when></award></answer>"#;
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 0.5, "c.credit" = 0 }
        request { "mi.expr" = "3" }
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        expect { "b.credit" = 1, "c.credit" = 1 }
    }

    case "a boolean response compared with a condition (VALUES-1.3, #2992)" {
        doenet r#"<boolean name="b">true</boolean><number name="n">3</number>
                  <answer name="a"><booleanInput name="i"/><award><when>$i = not $b</when></award></answer>
                  <answer name="c"><booleanInput name="j"/><award><when>$j = ($n > 2)</when></award></answer>
                  <answer name="d"><booleanInput name="k"/><award><when>($n > 5) = $k</when></award></answer>"#;
        act("a", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 1, "c.credit" = 0, "d.credit" = 1 }
        request { "i.value" = 1, "j.value" = 1, "k.value" = 1 }
        act("a", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        expect { "a.credit" = 0, "c.credit" = 1, "d.credit" = 0 }
    }

    case "an award holding an empty text or math matches a blank with matchBlanks (#4488)" {
        doenet r#"<answer name="a"><textInput name="i"/><award><text></text></award></answer>
                  <answer name="b" matchBlanks><textInput name="j"/><award><text></text></award></answer>
                  <answer name="c" matchBlanks><mathInput name="k"/><award><math></math></award></answer>"#;
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        expect { "a.credit" = 0, "b.credit" = 1, "c.credit" = 1 }
    }

    case "a math and an input written in the answer read math as it says (#3740, #3704)" {
        doenet r#"<answer name="a" splitSymbols="false"><mathInput name="i" prefill="xyz"/><award><math>xyz</math></award></answer>
                  <answer name="b"><mathInput name="j" splitSymbols="false" prefill="xyz"/><award><math splitSymbols="false">xyz</math></award></answer>
                  <answer name="c" splitSymbols="false"><mathInput name="k" prefill="xyz"/><award splitSymbols="true">xyz</award></answer>
                  <answer name="d" splitSymbols="false"><mathInput name="l" splitSymbols="true" prefill="xyz"/><award><math splitSymbols="true">xyz</math></award></answer>
                  <answer name="e" parseScientificNotation><mathInput name="m" prefill="4E3"/><award><math>4000</math></award></answer>
                  <answer name="f"><mathInput name="n" prefill="x/2"/><award><math format="latex">\frac{x}{2}</math></award></answer>"#;
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        act("d", "submitAnswer")
        act("e", "submitAnswer")
        act("f", "submitAnswer")
        expect { "i.expr" = "xyz", "l.expr" = "x y z", "a.credit" = 1, "b.credit" = 1, "c.credit" = 0,
                 "d.credit" = 1, "e.credit" = 1, "f.credit" = 1 }
    }

    case "a container's maxNumAttempts passes to an answer that writes none, whose own write stays its own (#3221)" {
        doenet r#"<section name="s" maxNumAttempts="2">
                    <answer name="a"><mathInput name="i"/><award>x</award></answer>
                    <answer name="b" maxNumAttempts="5"><mathInput name="j"/><award>x</award></answer>
                  </section>
                  <updateValue name="u" target="$a.maxNumAttempts" newValue="1"/>"#;
        expect { "a.maxNumAttempts" = 2, "a.numAttemptsLeft" = 2, "b.maxNumAttempts" = 5 }
        act("a", "submitAnswer")
        expect { "a.numAttemptsLeft" = 1 }
        act("u", "updateValue")
        expect { "a.maxNumAttempts" = 1, "a.numAttemptsLeft" = 0, "s.maxNumAttempts" = 2 }
        act("a", "submitAnswer")
        expect { "a.numSubmissions" = 1 }
    }

    case "the factors of creditByAttempt are numbers to an operator" {
        doenet r#"<answer name="a" creditByAttempt="1 0.5 0.2"><mathInput/><award>x</award></answer>
                  <sum name="s">$a.creditByAttempt</sum><max name="m">$a.creditByAttempt 3</max>"#;
        expect { "s.value" = 1.7, "m.value" = 3 }
    }

    case "a value in a text answer's <text> is the text it shows" {
        doenet r#"<number name="n" displayDigits="5">1/3</number><math name="m">x+1</math><boolean name="b">true</boolean>
                  <answer name="a"><textInput name="ti"/><award><text>$n</text></award>
                  <award credit="0.5"><text>a$n</text></award><award credit="0.25"><text>$m</text></award>
                  <award credit="0.125"><text>$b</text></award></answer>"#;
        request { "ti.value" = "0.33333" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "ti.value" = "a0.33333" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "ti.value" = "x + 1" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.25 }
        request { "ti.value" = "true" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.125 }
    }

    case "an evaluation of a function is an answer's or an award's content" {
        doenet r#"<function name="f">x^2</function>
                  <answer name="a"><mathInput name="mi"/>$$f(2)</answer>
                  <answer name="b"><mathInput name="mj"/><award>x+$$f(2)</award></answer>"#;
        request { "mi.expr" = "4", "mj.expr" = "x+4" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 1 }
    }

    // Its argument is the submitted response, of a plain function, which
    // is inlined, and of any other.
    case "a when evaluates a function" {
        doenet r#"<function name="f">x^2</function><function name="g" symbolic="false">x^2</function>
                  <mathInput name="mi"/>
                  <answer name="a"><award><when>$mi = $$f(3)</when></award></answer>
                  <answer name="b"><award><when>$$f($mi) = 81</when></award></answer>
                  <answer name="c"><award><when>$$g($mi) = 81</when></award></answer>"#;
        request { "mi.expr" = "9" }
        expect { "a.credit" = 0, "b.credit" = 0, "c.credit" = 0 }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        request { "mi.expr" = "5" }
        expect { "a.credit" = 1, "b.credit" = 1, "c.credit" = 1 }
        act("b", "submitAnswer")
        act("c", "submitAnswer")
        expect { "a.credit" = 1, "b.credit" = 0, "c.credit" = 0 }
    }

    case "a text never equals a math" {
        doenet r#"<text name="t">x</text><answer name="a"><mathInput name="mi"/>
                  <award><when>$mi = $t</when></award></answer>"#;
        request { "mi.expr" = "x" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    case "an answer that can't be built earns nothing, so its document has not full credit" {
        doenet r#"<document name="d"><section name="s" aggregateScores>
                  <answer><award><when><mathInput/> = 3</when></award></answer></section>
                  <answer name="b"><mathInput name="mi"/>3</answer></document>"#;
        diagnostics["doenet-e0100"]
        expect { "s.creditAchieved" = 0, "d.creditAchieved" = 0 }
        request { "mi.expr" = "3" }
        act("b", "submitAnswer")
        expect { "d.creditAchieved" = 0.5 }
    }

    // #3709: one there is the answer's, beside written ones too.
    case "an award a repeat holds is the answer's, with its value in it" {
        doenet r#"<answer name="a"><mathInput name="mi"/><repeatForSequence from="1" to="4" valueName="v">
                  <award credit="$v/4"><when>$mi = $v</when></award></repeatForSequence><award>9</award></answer>
                  <list type="number" name="l">4 5</list><answer name="b"><mathInput name="mb"/><group>
                  <repeat for="$l" valueName="v" indexName="i"><award credit="1/$i">$v</award></repeat></group></answer>"#;
        diagnostics[]
        request { "mi.expr" = "3", "mb.expr" = "5" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.credit" = 0.75, "b.credit" = 0.5 }
        request { "mi.expr" = "9" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    case "an award a case holds is the answer's while the case is shown, as of a submission" {
        doenet r#"<booleanInput name="b"/><answer name="a"><mathInput name="mi"/><conditionalContent>
                  <case condition="$b"><award>1</award></case>
                  <case condition="$mi < 3"><award credit="0.5">1</award><award>2</award></case>
                  <else><award>4</award></else></conditionalContent></answer>"#;
        diagnostics[]
        request { "mi.expr" = "1" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5 }
        request { "b.value" = 1 }
        expect { "a.credit" = 0.5 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
        request { "mi.expr" = "2" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        request { "b.value" = 0, "mi.expr" = "4" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    case "an award in the option picked is the answer's, and an extend's" {
        doenet r#"<answer name="a"><mathInput name="mi"/><select><option selectWeight="0"><award>1</award></option>
                  <option><award>2</award><award credit="0.5">1</award></option></select></answer>
                  <answer extend="$a" name="e"/>"#;
        diagnostics["doenet-i0025"]
        request { "mi.expr" = "1" }
        act("a", "submitAnswer")
        expect { "a.credit" = 0.5, "e.credit" = 0.5 }
        request { "mi.expr" = "2" }
        act("a", "submitAnswer")
        expect { "a.credit" = 1, "e.credit" = 1 }
    }

    // As many as the count says now (ANSWERS-1.3); a count past what is
    // written is refused, not left unread.
    case "awards of a repeat whose count an input gives are as many as it says" {
        doenet r#"<mathInput name="n" prefill="2"/><answer name="a"><mathInput name="mi"/>
                  <repeatForSequence length="$n" valueName="v"><award>$v</award></repeatForSequence><award>9</award></answer>"#;
        diagnostics["cells-parameter-may-empty"]
        request { "mi.value" = 3 }
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
        request { "n.value" = 3 }
        act("a", "submitAnswer")
        expect { "a.credit" = 1 }
    }

    // #3715: a word beside one is (#3540).
    case "a text and a math with nothing that compares them are false, and no warning" {
        doenet r#"<mathInput name="mi" prefill="1"/><textInput name="ti" prefill="t"/><answer name="a"><award><when>
                  <math isResponse>$mi</math> <text isResponse>$ti</text></when></award></answer>"#;
        diagnostics[]
        act("a", "submitAnswer")
        expect { "a.credit" = 0 }
    }

    // answer.credit-formula (#5984): a credit written empty is 0.
    case "an award with an empty credit gives none, with a warning at it" {
        doenet r#"<answer name="a"><mathInput name="m"/><award credit=""><when>$m = x</when></award></answer>
                  <answer name="b"><mathInput name="n"/><award><when>$n = x</when></award></answer>"#;
        diagnostics["doenet-e0072"]
        request { "m.expr" = "x", "n.expr" = "x" }
        act("a", "submitAnswer")
        act("b", "submitAnswer")
        expect { "a.creditAchieved" = 0, "b.creditAchieved" = 1 }
    }
}
