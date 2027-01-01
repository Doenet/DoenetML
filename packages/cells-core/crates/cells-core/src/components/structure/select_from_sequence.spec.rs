//! `<selectFromSequence>`: numbers of a sequence drawn at load from the
//! document seed (`selectfromsequence.test.ts`), the parameters the check
//! refuses (ADR 0037), and what a copy draws (ADR 0059).

use crate::spec;

spec! {
    select_from_sequence;

    case "one number of the sequence, read as a number" {
        doenet r#"<selectFromSequence name="s" from="3" to="3"/>
                  <number name="n">$s + 1</number>
                  <math name="m">$s x + 1</math>"#;
        expect { "s.value" = 3, "s.values" = 3, "s.numItems" = 1, "n.value" = 4, "m.expr" = "3 x + 1" }
    }

    case "1 to 10 by default" {
        doenet r#"<selectFromSequence name="s"/>
                  <isBetween name="in" limits="1 10">$s</isBetween>"#;
        expect { "in.value" = 1 }
    }

    case "a length counts the sequence" {
        doenet r#"<selectFromSequence name="s" from="5" step="2" length="1"/>"#;
        expect { "s.value" = 5 }
    }

    case "several, no value twice, sorted" {
        doenet r#"<selectFromSequence name="s" from="1" to="3" numToSelect="3" sort="increasing"/>"#;
        expect { "s.values" = [1, 2, 3], "s.numItems" = 3, "s.value" = 1 }
    }

    case "several, decreasing, less what it excludes" {
        doenet r#"<selectFromSequence name="s" from="-4" to="4" step="2" exclude="0" numToSelect="4" sort="decreasing"/>"#;
        expect { "s.values" = [4, 2, -2, -4] }
    }

    case "with replacement, a value may come again" {
        doenet r#"<selectFromSequence name="s" from="7" to="7" numToSelect="3" withReplacement/>"#;
        expect { "s.values" = [7, 7, 7] }
    }

    case "more than the sequence holds, without replacement, is refused" {
        doenet r#"<selectFromSequence name="s" from="1" to="3" numToSelect="4"/>"#;
        diagnostics["doenet-e0036"]
    }

    // A count may be a reference to a component whose content is a
    // number written: still decided at load, but the unique variants can't
    // be counted, an info (ADR 0028, as amended).
    case "numToSelect from a number written elsewhere" {
        doenet r#"<number name="k">3</number>
                  <selectFromSequence name="s" from="1" to="3" numToSelect="$k" sort/>"#;
        expect { "s.values" = [1, 2, 3], "s.numItems" = 3 }
        diagnostics["doenet-i0023"]
    }

    // A copy of a module passes its own count: the copy chooses again
    // with it (COPIES-1.1, PLACEMENT-1.3).
    case "a copy of a module passes its own count" {
        doenet r#"<module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence name="s" from="1" to="$k" numToSelect="$k" sort/></p></module>
                  <module name="c" copy="$m" k="4"/>"#;
        expect { "m.s.values" = [1, 2], "c.s.values" = [1, 2, 3, 4], "c.s.numItems" = 4 }
        diagnostics["doenet-i0023"]
    }

    // A copyWithState keeps the choices it copies: a count it passes
    // changes none, a warning at it, while `k` shows what is passed
    // (COPIES-1.3).
    case "a copyWithState of a module keeps its source's count" {
        doenet r#"<module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence name="s" from="1" to="$k" numToSelect="$k" sort/></p></module>
                  <module name="c" copyWithState="$m" k="4"/>"#;
        expect { "m.s.values" = [1, 2], "c.s.values" = [1, 2], "c.k.value" = 4 }
        diagnostics["doenet-i0023", "doenet-w0186"]
    }

    // A count read through a reference is a collection of its picks
    // even when it is 1: an index picks the item (CHOICES-1.8,
    // LISTS-1.3).
    case "numToSelect of 1 from a reference is a collection of one" {
        doenet r#"<number name="k">1</number>
                  <selectFromSequence name="s" from="5" to="5" numToSelect="$k"/>
                  <number name="i">$s[1]</number>"#;
        expect { "s.values" = 5, "s.numItems" = 1, "i.value" = 5 }
        diagnostics["doenet-i0023"]
    }

    // A count computed from a value is a capped list's live length (ADR
    // 0129): a constant of its scope, which the check makes sure of.
    case "numToSelect from a computed value draws as many" {
        doenet r#"<number name="k">3</number><number name="j">$k + 1</number>
                  <selectFromSequence name="s" from="1" to="9" numToSelect="$j"/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023"]
        expect { "s.numItems" = 4, "s.number5" = crate::program::MISSING }
    }

    case "a parameter from a constant" {
        doenet r#"<number name="n">10</number>
                  <selectFromSequence name="s" from="$n" to="$n + 2" numToSelect="3" sort/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0027"]
        expect { "s.values" = [10, 11, 12] }
    }

    case "a parameter a student can change is refused" {
        doenet r#"<numberInput name="n" value="10"><label>n</label></numberInput>
                  <selectFromSequence name="s" to="$n"/>"#;
        diagnostics["doenet-e0070"]
    }

    case "hidden" {
        doenet r#"<selectFromSequence name="s" from="2" to="2" hide/>"#;
        expect { "s.hide" = 1, "s.value" = 2 }
    }

    case "an entry by index" {
        doenet r#"<selectFromSequence name="s" from="1" to="2" numToSelect="2" sort/>
                  <number name="b">$s[2]</number>"#;
        expect { "b.value" = 2 }
    }

    case "more than sixteen, sorted" {
        doenet r#"<selectFromSequence name="s" numToSelect="20" sort from="1" to="20"/>"#;
        expect { "s.values" = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20] }
    }

    case "a math value of the sequence (ADR 0074)" {
        doenet r#"<selectFromSequence name="s" type="math" from="x" step="y" length="1"/>
                  <selectFromSequence name="t" type="math" from="2x" length="1"/>"#;
        expect { "s.value" = "x", "s.number1" = "x", "t.value" = "2 x" }
    }

    case "letters, a draw too large for the run, is refused (ADR 0074)" {
        doenet r#"<selectFromSequence name="s" type="letters" from="a" to="b" numToSelect="3"/>"#;
        diagnostics["doenet-e0036"]
    }

    case "excluded combinations are avoided, `_` any value (ADR 0079)" {
        doenet r#"<selectFromSequence name="s" from="1" to="2" numToSelect="2" excludeCombinations="(1 2)"/>
                  <selectFromSequence name="t" from="1" to="3" numToSelect="2" excludeCombinations="(1 _) (_ 1)" sort="increasing"/>
                  <list type="number" name="ec">1 3</list>
                  <number name="e">3</number>
                  <selectFromSequence name="u" from="1" to="3" numToSelect="2" excludeCombinations="$ec ($e 1) (2 1) (2 3) (3 2)"/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0032", "doenet-i0032", "doenet-i0032"]
        expect { "s.values" = [2, 1], "t.values" = [2, 3], "u.values" = [1, 2] }
    }

    case "combinations excluding over 70% of the draws are refused (ADR 0079)" {
        doenet r#"<selectFromSequence name="s" from="1" to="3" numToSelect="3" excludeCombinations="(1 _ _) (_ 1 _) (_ _ 1)"/>"#;
        diagnostics["doenet-e0044"]
    }

    case "coprime values share no factor (ADR 0079)" {
        doenet r#"<selectFromSequence name="s" from="2" to="3" numToSelect="2" coprime sort="increasing"/>
                  <selectFromSequence name="t" from="1" to="1" numToSelect="2" coprime withReplacement/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0026", "doenet-i0026"]
        expect { "s.values" = [2, 3], "t.values" = [1, 1] }
    }

    case "coprime values from values that all share a factor are refused (ADR 0079)" {
        doenet r#"<selectFromSequence name="s" from="2" to="4" exclude="3" numToSelect="2" coprime/>"#;
        diagnostics["doenet-e0045"]
    }

    case "coprime beside excludeCombinations or on letters is ignored, with a warning (ADR 0079)" {
        doenet r#"<selectFromSequence name="s" type="letters" from="a" to="b" numToSelect="2" coprime/>"#;
        diagnostics["doenet-w0051"]
    }

    // A numToSelect read from elsewhere: a capped list whose live length
    // is the count (ADR 0129).
    case "a numToSelect from another selection draws as many" {
        doenet r#"<selectFromSequence name="n" from="2" to="2"/><selectFromSequence name="s" from="1" to="10" numToSelect="$n"/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023"]
        expect { "s.numItems" = 2, "s.number3" = crate::program::MISSING }
    }

    case "a numToSelect past the cap is refused" {
        doenet r#"<selectFromSequence name="n" from="300" to="300"/><selectFromSequence name="s" from="1" to="1000" numToSelect="$n"/>"#;
        diagnostics["doenet-e0073"]
    }

    case "a numToSelect past what the sequence holds is refused" {
        doenet r#"<selectFromSequence name="n" from="1" to="4"/><selectFromSequence name="s" from="1" to="3" numToSelect="$n"/>"#;
        diagnostics["doenet-e0036"]
    }

    case "coprime beside one number drawn does nothing, a warning at it (#3933)" {
        doenet r#"<selectFromSequence name="s" from="4" to="8" step="4" coprime/>"#;
        diagnostics["cells-coprime-one"]
    }

    // So is one beside a computed count that is always one (#3012).
    case "coprime beside a computed count of one does nothing, a warning at it" {
        doenet r#"<selectFromSequence name="n" from="1" to="1"/><selectFromSequence name="s" from="4" to="8" step="4" numToSelect="$n" coprime/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["cells-coprime-one", "doenet-i0023"]
    }

    // An index past the first iterations' count is an info (#3012).
    case "an index past the count of some iterations is an info" {
        doenet r#"<repeatForSequence name="r" length="2" indexName="i"><p><selectFromSequence name="s" from="5" to="5" numToSelect="$i" withReplacement/> [$s[2]]</p></repeatForSequence>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023", "doenet-i0054"]
    }

    // From a value to the same one, the sequence is that one (#3012).
    case "a sequence from an index to itself is never empty" {
        doenet r#"<repeatForSequence name="r" from="1" to="3" indexName="i"><selectFromSequence name="s" from="$i" to="$i"/></repeatForSequence>
                  <number name="b">$r[3].s</number>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0027"]
        expect { "b.value" = 3 }
    }

    // A capped list read whole is its live entries (ADR 0041 decision 2):
    // one entry is that entry.
    case "a computed numToSelect of one read whole in math is its one value" {
        doenet r#"<selectFromSequence name="one" from="1" to="1"/><selectFromSequence name="d" from="5" to="5" numToSelect="$one"/><math name="m">$d+1</math><boolean name="b">$d = $d[1]</boolean>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023"]
        expect { "m.expr" = "5 + 1", "b.value" = 1 }
    }

    case "a computed numToSelect of two read whole in math is a list of two" {
        doenet r#"<selectFromSequence name="two" from="2" to="2"/><selectFromSequence name="c" from="5" to="6" sort numToSelect="$two"/><math name="m">$c</math>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023"]
        expect { "m.expr" = "5, 6" }
    }

    case "a selection of letters read whole in a comparison is its letter" {
        doenet r#"<selectFromSequence type="letters" name="l" from="a" to="a"/><boolean name="b">$l = a</boolean>"#;
        expect { "b.value" = 1 }
    }

    // Ten combinations of ten entries are read by one draw, past what
    // most vector operators read (#4638).
    case "ten values each left out at its own place are all different, none in its place" {
        doenet r#"<variantControl uniqueVariants="false"/><selectFromSequence name="d" from="1" to="10" numToSelect="10" excludeCombinations="(1 _ _ _ _ _ _ _ _ _) (_ 2 _ _ _ _ _ _ _ _) (_ _ 3 _ _ _ _ _ _ _) (_ _ _ 4 _ _ _ _ _ _) (_ _ _ _ 5 _ _ _ _ _) (_ _ _ _ _ 6 _ _ _ _) (_ _ _ _ _ _ 7 _ _ _) (_ _ _ _ _ _ _ 8 _ _) (_ _ _ _ _ _ _ _ 9 _) (_ _ _ _ _ _ _ _ _ 10)"/><boolean name="b">$d[1] != 1 and $d[2] != 2 and $d[3] != 3 and $d[4] != 4 and $d[5] != 5 and $d[6] != 6 and $d[7] != 7 and $d[8] != 8 and $d[9] != 9 and $d[10] != 10</boolean>"#;
        expect { "b.value" = 1 }
    }

    // A `length` read from elsewhere, with no `to`: the sequence is worked
    // out as the document runs, as a `<sequence>`'s (#3896).
    case "a length read from another selection" {
        doenet r#"<selectFromSequence name="m" from="3" to="3"/><selectFromSequence name="s" length="$m" numToSelect="3" sort/><math name="x">$s</math>"#;
        diagnostics["doenet-i0027"]
        expect { "x.expr" = "1, 2, 3" }
    }

    case "a from read from another selection, with a length and a step" {
        doenet r#"<selectFromSequence name="f" from="5" to="5"/><selectFromSequence name="s" from="$f" length="4" step="2" numToSelect="4" sort/><math name="x">$s</math>"#;
        diagnostics["doenet-i0027"]
        expect { "x.expr" = "5, 7, 9, 11" }
    }

    case "a length and a numToSelect that read an input are an error each" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput><mathInput name="m" prefill="3"><label>m</label></mathInput><selectFromSequence withReplacement length="$m" numToSelect="$n"/>"#;
        diagnostics["doenet-e0070", "doenet-e0070"]
    }
}
