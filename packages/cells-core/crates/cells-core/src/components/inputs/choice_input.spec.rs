//! `<choiceInput>`: `selectedIndex` the 1-based position of the chosen
//! `<choice>` as shown, missing for none; a request lands only when it
//! names a choice, and any other chooses none (ADR 0088).

use crate::spec;

/// The missing value (ADR 0046).
const M: f64 = crate::program::MISSING;

spec! {
    choice_input;

    // With `selectMultiple`, an entry of `selectedValues` or
    // `selectedIndices` written replaces the choice it held, past the
    // places chosen adds one, and one naming no choice is refused; the
    // places chosen run in the order shown (#3695).
    case "with selectMultiple, an entry written replaces the choice it held" {
        doenet r#"<choiceInput name="ci" selectMultiple><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
                  <textInput name="a">$ci.selectedValues[1]</textInput>
                  <textInput name="b">$ci.selectedValues[2]</textInput>
                  <mathInput name="d">$ci.selectedIndices[2]</mathInput>"#;
        diagnostics["doenet-i0054", "doenet-i0054", "doenet-i0054"]
        request { "a.value" = "maybe" }
        expect { "ci.selectedIndices" = [3.0, M, M], "a.value" = "maybe" }
        request { "b.value" = "no" }
        expect { "ci.selectedIndices" = [2.0, 3.0, M], "a.value" = "no", "b.value" = "maybe" }
        request { "b.value" = "bad" }
        dropped(1)
        expect { "ci.selectedIndices" = [2.0, 3.0, M] }
        request { "b.value" = "no" }
        expect { "ci.selectedIndices" = [2.0, M, M] }
        request { "d.value" = 1 }
        expect { "ci.selectedIndices" = [1.0, 2.0, M], "d.value" = 2 }
        request { "d.value" = 4 }
        dropped(1)
        expect { "ci.selectedIndices" = [1.0, 2.0, M] }
    }

    // A text written to its value chooses the choice whose text it is,
    // letter case and the spaces around it ignored; one naming none is
    // refused (#3695).
    case "a text written to its value chooses the choice it names" {
        doenet r#"<choiceInput name="ci"><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
                  <textInput name="a">$ci</textInput><textInput name="b">$ci.selectedValue</textInput>"#;
        request { "a.value" = "maybe" }
        expect { "ci.selectedIndex" = 3, "ci.selectedValue" = "maybe", "a.value" = "maybe" }
        request { "a.value" = "nothing" }
        dropped(1)
        expect { "ci.selectedIndex" = 3, "a.value" = "maybe" }
        request { "b.value" = " NO" }
        expect { "ci.selectedIndex" = 2, "b.value" = "no" }
    }

    case "none chosen at first; a request naming a choice lands" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        expect {
            "ci.selectedIndex" = crate::program::MISSING, "ci.selectedChoice" = 0,
            "ci.selectedValue" = crate::program::MISSING,
        }
        request { "ci.selectedIndex" = 2 }
        expect {
            "ci.selectedIndex" = 2, "ci.preliminaryIndex" = 2, "ci.selectedChoice" = 2,
            "ci.selectedValue" = "b",
        }
        request { "ci.selectedIndex" = 3 }
        expect { "ci.selectedIndex" = 3, "ci.selectedValue" = "c" }
        request { "ci.selectedIndex" = 1 }
        expect { "ci.selectedIndex" = 1, "ci.preliminaryIndex" = 1 }
    }

    // A sort among the choices orders them by their text when compiled,
    // and a shuffle draws its run's order at load, the rest in place
    // (#3694).
    case "a sort and a shuffle among the choices order them" {
        doenet r#"<choiceInput name="s"><label>s</label><sort sortByProp="text"><choice>mouse</choice><choice>dog</choice><choice>cat</choice></sort></choiceInput>
                  <choiceInput name="h"><label>h</label><choice>first</choice><shuffle><choice>a</choice><choice>b</choice></shuffle><choice>last</choice></choiceInput>"#;
        expect { "s.choiceOrder" = [3, 2, 1] }
        request { "s.selectedIndex" = 1 }
        expect { "s.selectedValue" = "cat" }
        request { "h.selectedIndex" = 4 }
        expect { "h.selectedValue" = "last" }
    }

    // PLACEMENT-1.2: a group is what it holds.
    case "a group's choices are the input's, in its place" {
        doenet r#"<choiceInput name="ci"><choice>owl</choice><group name="g"><label>l</label><choice name="c">cat</choice><group><choice>dog</choice></group></group><choice>ant</choice></choiceInput>
                  <text name="t">$ci.choiceTexts|$ci.label</text>"#;
        expect { "t.value" = "owl, cat, dog, ant|l", "ci.numChoices" = 4 }
        request { "ci.selectedIndex" = 2 }
        expect { "ci.selectedValue" = "cat", "c.selected" = 1.0 }
    }

    // One that does more than hold them is no choice of its own.
    case "a group with an attribute, one in a shuffle and a module among the choices are refused" {
        doenet r#"<choiceInput><label>l</label><choice>owl</choice><group hide><choice>cat</choice></group></choiceInput>
                  <choiceInput><label>l</label><shuffle><choice>owl</choice><group><choice>cat</choice><choice>dog</choice></group></shuffle></choiceInput>
                  <choiceInput><label>l</label><module><choice>cat</choice></module></choiceInput>"#;
        diagnostics["cells-unsupported", "cells-unsupported", "cells-unsupported"]
    }

    // choiceInput.choice-reference, #4574: a bare `$c` of a choice is
    // whether it was submitted.
    case "a bare reference to a choice among the choices adds none, with a warning" {
        doenet r#"<choice name="c1">cat</choice><choice name="c2">dog</choice>
                  <choiceInput name="ci"><label>c</label>$c1 $c2<choice name="c3">cow</choice><choice copy="$c1"/>$c3</choiceInput>
                  <text name="t">$ci.choiceTexts</text>"#;
        diagnostics["doenet-w0210", "doenet-w0210", "doenet-w0210"]
        expect { "t.value" = "cow, cat", "ci.choiceOrder" = [1, 2] }
        request { "ci.selectedIndex" = 2 }
        expect { "ci.selectedValue" = "cat" }
    }

    // choiceInput.write, #3721.
    case "a request naming no choice is refused" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = 2.5 }
        dropped(1)
        expect { "ci.selectedIndex" = 2, "ci.preliminaryIndex" = 2 }
        request { "ci.selectedIndex" = 7 }
        dropped(1)
        expect { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = -1 }
        dropped(1)
        expect { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = f64::NAN }
        dropped(1)
        expect { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = 0 }
        dropped(1)
        expect { "ci.selectedIndex" = 2, "ci.selectedChoice" = 2 }
    }

    case "an infinite request is dropped" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        request { "ci.selectedIndex" = 2 }
        request { "ci.selectedIndex" = f64::INFINITY }
        dropped(1)
        expect { "ci.selectedIndex" = 2 }
    }

    case "an input bound to the index is held to the choices too" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
                  <mathInput name="i" bindValueTo="$ci.selectedIndex"><label>i</label></mathInput>"#;
        request { "i.value" = 3 }
        expect { "ci.selectedIndex" = 3 }
        request { "i.value" = 2.5 }
        dropped(1)
        expect { "ci.selectedIndex" = 3, "i.value" = 3 }
    }

    case "selectedIndex chooses at first, when it names a choice" {
        doenet r#"<choiceInput name="ci" selectedIndex="7"><label>c</label><choice>a</choice><choice>b</choice></choiceInput>
                  <choiceInput name="cj" selectedIndex="2"><label>c</label><choice>a</choice><choice>b</choice></choiceInput>"#;
        expect { "ci.selectedIndex" = crate::program::MISSING, "cj.selectedIndex" = 2, "cj.selectedValue" = "b" }
    }

    case "the choices are shown in document order" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>"#;
        expect { "ci.choiceOrder" = [1, 2, 3] }
    }

    case "shuffled, a choice is chosen where it is shown" {
        doenet r#"<choiceInput name="ci" shuffleOrder preserveLastChoice><label>c</label><choice>a</choice><choice>b</choice></choiceInput>"#;
        // With two choices and the last kept last, the order is fixed.
        expect { "ci.choiceOrder" = [1, 2] }
        request { "ci.selectedIndex" = 2 }
        expect { "ci.selectedChoice" = 2, "ci.selectedValue" = "b" }
    }

    case "a bare reference is the text of its choice" {
        doenet r#"<choiceInput name="ci" selectedIndex="2"><label>c</label><choice>cat</choice><choice>dog</choice></choiceInput>
                  <text name="t" extend="$ci"/><text name="u">$ci</text><boolean name="b">$ci = dog</boolean>"#;
        expect { "t.value" = "dog", "u.value" = "dog", "b.value" = 1 }
        request { "ci.selectedIndex" = 1 }
        expect { "t.value" = "cat", "b.value" = 0 }
    }

    case "one chosen: the lists of what is chosen have one live entry" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
        expect { "ci.numSelectedIndices" = 0, "ci.selectMultiple" = 0,
                 "ci.selectedIndices" = [M, M, M] }
        request { "ci.selectedIndex" = 3 }
        expect { "ci.numSelectedIndices" = 1,
                 "ci.selectedIndices" = [3.0, M, M], "ci.selectedValue" = "c" }
    }

    case "selectMultiple: each choice holds whether it is chosen" {
        doenet r#"<choiceInput name="ci" selectMultiple><label>c</label><choice name="a">cat</choice><choice name="b">dog</choice><choice name="c">monkey</choice></choiceInput>"#;
        expect { "ci.selectMultiple" = 1, "ci.numSelectedIndices" = 0, "ci.selectedIndex" = M,
                 "ci.selectedValue" = crate::program::MISSING, "ci.selectedIndices" = [M, M, M] }
        act("ci", "updateSelectedIndices", [3, 1])
        // In the order chosen, as the current core keeps them.
        expect { "ci.numSelectedIndices" = 2, "ci.selectedIndices" = [3.0, 1.0, M],
                 "ci.selectedIndex" = 3, "ci.selectedValue" = "monkey", "ci.selectedChoice" = 3,
                 "a.selected" = 1, "b.selected" = 0,
                 "c.selected" = 1, "a.selectedRank" = 2, "c.selectedRank" = 1,
                 "ci.valueChanged" = 1 }
        act("ci", "updateSelectedIndices", [1, 3, 7, 1])
        expect { "ci.selectedIndices" = [1.0, 3.0, M], "ci.selectedValue" = "cat" }
        act("ci", "updateSelectedIndices", [3, 7])
        expect { "ci.numSelectedIndices" = 1, "ci.selectedIndices" = [3.0, M, M],
                 "ci.selectedValue" = "monkey", "a.selected" = 0 }
        act("ci", "updateSelectedIndices", [])
        expect { "ci.numSelectedIndices" = 0, "ci.selectedIndex" = M, "ci.selectedValue" = crate::program::MISSING }
        // A place written to its first entry chooses it there (#3695).
        request { "ci.selectedIndex" = 2 }
        expect { "ci.selectedIndices" = [2.0, M, M], "b.selected" = 1, "b.selectedRank" = 1 }
    }

    case "selectMultiple shuffled: the places chosen are as shown" {
        doenet r#"<choiceInput name="ci" selectMultiple shuffleOrder><label>c</label><choice name="a">cat</choice><choice name="b">dog</choice><choice name="c">monkey</choice></choiceInput><p name="v">$ci</p>"#;
        act("ci", "updateSelectedIndices", [2, 1])
        expect { "ci.numSelectedIndices" = 2, "ci.selectedIndices" = [2.0, 1.0, M] }
    }

    case "the selection action of an input that selects one" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice>cat</choice><choice>dog</choice></choiceInput>"#;
        act("ci", "updateSelectedIndices", [2])
        expect { "ci.selectedIndex" = 2, "ci.selectedValue" = "dog", "ci.valueChanged" = 1 }
        act("ci", "updateSelectedIndices", [])
        expect { "ci.selectedIndex" = M }
    }

    case "selectMultiple with a selectedIndex is refused" {
        doenet r#"<choiceInput name="ci" selectMultiple selectedIndex="1"><label>c</label><choice>a</choice><choice>b</choice></choiceInput>"#;
        diagnostics["cells-unsupported"]
    }

    // REFERENCES-1.9: an extend shares its referent's selection, so it
    // takes neither choices of its own nor shuffleOrder.
    case "choices written inside an extend are an error" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci"><choice>c</choice></choiceInput>"#;
        diagnostics["doenet-e0058"]
        expect { "ci.selectedIndex" = M }
    }

    case "shuffleOrder on an extend is an error" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci" shuffleOrder/>"#;
        diagnostics["doenet-e0059"]
        expect { "ci.selectedIndex" = M }
    }

    // An extend that writes only settings of its own, how it looks, whether
    // it shows and what holds it, is its source again: the two share one
    // selection, and each has its own setting (REFERENCES-1.9, #4989).
    case "an extend that writes settings shares its source's selection" {
        doenet r#"<choiceInput name="ci" disabled><choice>a</choice><choice>b</choice></choiceInput>
                  <choiceInput extend="$ci" name="s" styleNumber="2" hide="false" disabled="false"/>
                  <choiceInput extend="$ci" name="i" inline labelPosition="end"/>
                  <choiceInput extend="$s" name="t" hide/>
                  <text name="at">$i.labelPosition $ci.labelPosition</text>"#;
        expect { "s.disabled" = 0, "ci.disabled" = 1, "s.styleNumber" = 2, "i.inline" = 1,
                 "ci.inline" = 0, "at.value" = "end start", "t.hide" = 1 }
        request { "s.selectedIndex" = 2 }
        expect { "ci.selectedValue" = "b", "s.selectedValue" = "b", "i.selectedValue" = "b", "t.selectedValue" = "b" }
    }

    // One computed is computed beside its source, or in what it sits in
    // (#4989); directly in a repeat there is neither: refused, never a
    // choice input with a selection of its own.
    case "an extend with a computed setting has it, and its source's selection" {
        doenet r#"<choiceInput name="ci" hide="false"><choice>a</choice><choice>b</choice></choiceInput>
                  <choiceInput extend="$ci" name="h" hide="$ci.selectedIndex=1" fixed="$ci=b"/>
                  <choiceInput extend="$h" name="d" hide="false" disabled="$h.selectedIndex=1 or $h=b"/>
                  <repeat name="r" for="1 2" valueName="v"><p><choiceInput extend="$ci" name="e" disabled="$ci.selectedIndex=$v"/></p></repeat>"#;
        expect { "h.hide" = 0, "h.fixed" = 0, "d.disabled" = 0, "ci.fixed" = 0 }
        request { "h.selectedIndex" = 1 }
        expect { "ci.selectedValue" = "a", "h.hide" = 1, "h.fixed" = 0, "ci.hide" = 0, "d.hide" = 0,
                 "d.disabled" = 1, "ci.disabled" = 0, "r[1].e.disabled" = 1, "r[2].e.disabled" = 0 }
        request { "ci.selectedIndex" = 2 }
        expect { "h.selectedValue" = "b", "h.hide" = 0, "h.fixed" = 1, "ci.fixed" = 0,
                 "d.disabled" = 1, "r[1].e.disabled" = 0, "r[2].e.disabled" = 1 }
    }

    case "an extend with a computed setting directly in a repeat is refused" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><repeat for="1 2" valueName="v"><choiceInput extend="$ci" hide="$ci.selectedIndex=$v"/></repeat>"#;
        diagnostics["cells-unsupported"]
        expect { "ci.selectedIndex" = M }
    }

    case "an extend that writes its source's selectMultiple again is its source" {
        doenet r#"<choiceInput name="ci" selectMultiple><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
                  <choiceInput extend="$ci" name="s" styleNumber="2"/><choiceInput extend="$s" name="t" selectMultiple/>"#;
        act("t", "updateSelectedIndices", [1, 3])
        expect { "ci.numSelectedIndices" = 2, "t.numSelectedIndices" = 2, "ci.selectedValue" = "a", "t.selectedValue" = "a" }
    }

    // One selection held two ways, which the JS core does: refused, not a
    // selection of its own that says nothing of its source's.
    case "an extend that changes selectMultiple is refused" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci" selectMultiple/>
                  <choiceInput name="cm" selectMultiple><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$cm" selectMultiple="false"/>
                  <choiceInput extend="$ci" selectMultiple><label>again</label></choiceInput>"#;
        diagnostics["cells-unsupported", "cells-unsupported", "cells-unsupported"]
    }

    case "an extend writing a label is no error" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput name="e" extend="$ci"><label>again</label></choiceInput>"#;
        act("e", "updateSelectedIndices", [2])
        expect { "ci.selectedIndex" = 2 }
    }

    // A choice is submitted when its answer's last submission chose it,
    // and a bare reference to it is that (#3755, #3979).
    case "a choice is submitted once its answer submits it" {
        doenet r#"<answer name="ans"><choiceInput name="ci"><choice name="c1" credit="1">A</choice><choice name="c2">B</choice></choiceInput></answer>
                  <boolean name="b2">$c2</boolean>"#;
        expect { "c2.submitted" = 0, "b2.value" = 0 }
        request { "ci.selectedIndex" = 2 }
        expect { "c2.selected" = 1, "c2.submitted" = 0, "b2.value" = 0 }
        act("ans", "submitAnswer")
        expect { "c2.submitted" = 1, "c1.submitted" = 0, "b2.value" = 1 }
        request { "ci.selectedIndex" = 1 }
        expect { "c1.selected" = 1, "c1.submitted" = 0, "c2.submitted" = 1 }
    }

    case "a choice of an input selecting several is submitted as chosen at its answer's submission (#3755)" {
        doenet r#"<answer name="ans">
                    <choiceInput name="ci" selectMultiple>
                      <choice name="c1" credit="1">A</choice>
                      <choice name="c2" feedbackText="B is good">B</choice>
                      <choice name="c3">C</choice>
                    </choiceInput>
                  </answer>"#;
        expect { "c1.submitted" = 0, "c2.submitted" = 0 }
        act("ci", "updateSelectedIndices", [2, 3])
        expect { "c2.submitted" = 0 }
        act("ans", "submitAnswer")
        expect { "c1.submitted" = 0, "c2.submitted" = 1, "c3.submitted" = 1, "ci.feedbacks" = "B is good" }
        act("ci", "updateSelectedIndices", [1])
        expect { "c2.submitted" = 1 }
        act("ans", "submitAnswer")
        expect { "c1.submitted" = 1, "c2.submitted" = 0, "ci.feedbacks" = "" }
    }

    // An entry of `choiceTexts` is a text a condition compares, and the
    // whole sequence is every choice's text, spliced where a list is read
    // (#2995).
    case "choiceTexts entries compare as texts and the whole joins" {
        doenet r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
                  <boolean name="b">$ci.choiceTexts[1] = a and $ci.choiceTexts[2] = b</boolean>
                  <text name="t">$ci.choiceTexts</text>
                  <list type="text" name="l">$ci.choiceTexts</list>"#;
        expect { "b.value" = 1, "t.value" = "a, b", "l.numItems" = 2 }
    }

    // `choiceMaths` is each choice's math in the order shown, a blank for
    // a choice with none: a math an entry, the whole a list of maths.
    case "choiceMaths entries are maths, a blank for a choice with none" {
        doenet r#"<choiceInput name="ci"><choice><math>x^2</math></choice><choice><math>2x</math></choice><choice>c</choice></choiceInput>
                  <boolean name="b">$ci.choiceMaths[1] = x^2 and $ci.choiceMaths[2] = 2x</boolean>
                  <boolean name="blank">isBlank($ci.choiceMaths[3])</boolean>
                  <list type="math" name="l">$ci.choiceMaths</list>"#;
        expect { "b.value" = 1, "blank.value" = 1, "l.numItems" = 3 }
    }

    // A choice input whose every choice holds one math is a math: its
    // value the chosen choice's math, and a math written to it chooses
    // the choice it equals, one equal to none refused (#3731). Space
    // around a choice's math makes it a text, so the input a text one.
    case "a choice input of math choices is the math chosen, written by equality" {
        doenet r#"<choiceInput name="ci"><label>c</label><choice><math>x</math></choice><choice><number>2</number></choice><choice><m>z+z</m></choice></choiceInput>
                  <mathInput name="m"><label>m</label>$ci</mathInput>
                  <mathInput name="n"><label>n</label>$ci.selectedValue</mathInput>
                  <point name="P" extend="$ci.selectedValue"/>
                  <choiceInput name="w"><label>w</label><choice> <math>x</math> </choice><choice><math>y</math></choice></choiceInput>
                  <text name="t">$w</text>"#;
        diagnostics ["doenet-i0053"]
        request { "m.expr" = "2z" }
        expect { "ci.selectedIndex" = 3, "n.expr" = "z + z", "m.expr" = "z + z" }
        request { "n.expr" = "x" }
        expect { "ci.selectedIndex" = 1, "m.expr" = "x" }
        request { "n.expr" = "a" }
        dropped(1)
        expect { "ci.selectedIndex" = 1, "m.expr" = "x" }
        request { "m.expr" = "1+1" }
        expect { "ci.selectedIndex" = 2, "n.expr" = "2" }
        request { "w.selectedIndex" = 2 }
        expect { "t.value" = "y" }
    }

    // `labelPosition` places a dropdown's label alone (#3728).
    case "labelPosition on a list of buttons is a warning" {
        doenet r#"<choiceInput labelPosition="start"><label>P</label><choice>a</choice></choiceInput>
                  <choiceInput inline labelPosition="end"><label>P</label><choice>a</choice></choiceInput>"#;
        diagnostics["doenet-w0012"]
    }

    // The input a copied answer of `<choice>`s makes selects several as its
    // original's does.
    case "a copied answer of several choices selects several" {
        doenet r#"<answer name="a" selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>fox</choice></answer>
                  <answer copy="$a" name="b"/><text name="t">$b.submittedResponse</text>"#;
        act("b", "submitAnswer")
        expect { "b.numSubmissions" = 1, "a.numSubmissions" = 0, "b.credit" = 0, "t.value" = "" }
    }

    // #3984: a place for each value chosen.
    case "the values chosen are the targets of an indexOf" {
        doenet r#"<choiceInput name="ci" selectMultiple><label>l</label><choice preSelect>cat</choice><choice>dog</choice><choice preSelect>cow</choice></choiceInput>
                  <text name="t"><indexOf type="text" target="$ci.selectedValues">$ci.choiceTexts</indexOf>|<indexOf type="text" target="$ci">dog cow</indexOf></text>"#;
        expect { "t.value" = "1, 3|0, 2" }
        request { "ci.selectedIndex" = 2 }
        expect { "t.value" = "2, 3|1, 2" }
    }
}
