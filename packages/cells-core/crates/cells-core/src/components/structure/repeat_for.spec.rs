//! `<repeat for>`: one iteration per entry of what `for` names, a list
//! written in place (ADR 0074), a list, a sequence, a math's entries or a
//! function's iterates; the entry is its `valueName`, of the type of the
//! list's entries or of the repeat's `type`, its place its `indexName`.

use crate::spec;

spec! {
    repeat_for;

    case "a written list is math by default, one iteration per piece" {
        doenet r#"<repeat name="r" for="x^2 y^2" valueName="v"><math name="m">$v + 1</math></repeat>"#;
        expect { "r.count" = 2, "r[1].m.expr" = "x^2 + 1", "r[2].m.expr" = "y^2 + 1" }
    }

    case "a written list of numbers, texts or booleans, by type" {
        doenet r#"<repeat name="n" for="5 6" type="number" valueName="v"><number name="d">$v * 2</number></repeat>
                  <repeat name="t" for="hello there" type="text" valueName="w"><text name="c">$w</text></repeat>
                  <repeat name="bo" for="true false" type="boolean" valueName="b"><boolean name="c">not $b</boolean></repeat>"#;
        expect {
            "n[1].d.value" = 10, "n[2].d.value" = 12,
            "t.count" = 2, "t[1].c.value" = "hello", "t[2].c.value" = "there",
            "bo[1].c.value" = 0, "bo[2].c.value" = 1,
        }
    }

    case "the index counts from 1" {
        doenet r#"<repeat name="r" for="1 2 3" valueName="v" indexName="i"><number name="s">$v + $i</number></repeat>"#;
        expect { "r[1].s.value" = 2, "r[2].s.value" = 4, "r[3].s.value" = 6 }
    }

    case "without a valueName, one iteration per piece still" {
        doenet r#"<repeat name="r" for="1 2"><text name="h">hi</text></repeat>"#;
        expect { "r.count" = 2, "r[2].h.value" = "hi" }
    }

    case "a written piece may be a reference, and follows it" {
        doenet r#"<mathInput name="a" prefill="3"><label>a</label></mathInput>
                  <repeat name="r" for="$a 7" type="number" valueName="v"><number name="n">$v + 1</number></repeat>"#;
        expect { "r[1].n.value" = 4, "r[2].n.value" = 8 }
        request { "a.expr" = "10" }
        expect { "r[1].n.value" = 11, "r[2].n.value" = 8 }
    }

    case "a reference to a list among the pieces is its entries" {
        doenet r#"<list name="ml">1 2</list>
                  <sequence name="s" from="5" to="6"/>
                  <number name="n7">7</number>
                  <repeat name="p" for="$ml $s $n7 x" valueName="n"><math name="m">$n^2</math></repeat>
                  <repeat name="q" for="$s 9" type="number" valueName="n"><number name="m">$n^2</number></repeat>"#;
        expect {
            "p.count" = 6, "p[1].m.expr" = "1^2", "p[3].m.expr" = "5^2", "p[5].m.expr" = "7^2",
            "p[6].m.expr" = "x^2",
            "q.count" = 3, "q[1].m.value" = 25, "q[2].m.value" = 36, "q[3].m.value" = 81,
        }
    }

    case "its iterations are addressed by index" {
        doenet r#"<repeat name="r" for="4 9" type="number" valueName="v"><number name="sq">$v^2</number></repeat>
                  <number name="second">$r[2].sq</number>"#;
        expect { "second.value" = 81 }
    }

    case "over a value list, a static sequence and one whose count follows an input" {
        doenet r#"<numberInput name="n" value="2"/>
                  <list type="number" name="l">3 $n 7</list>
                  <sequence name="st" from="5" to="7"/>
                  <sequence name="sn" length="$n" step="10"/>
                  <repeat name="pl" for="$l" valueName="v" indexName="i"><number name="k">$v + $i</number></repeat>
                  <repeat name="pst" for="$st" valueName="v"><number name="k">2$v</number></repeat>
                  <repeat name="psn" for="$sn" valueName="v"><number name="k">$v + 1</number></repeat>"#;
        diagnostics["cells-parameter-may-empty"]
        expect {
            "pl.count" = 3, "pl[1].k.value" = 4, "pl[2].k.value" = 4, "pl[3].k.value" = 10,
            "pst.count" = 3, "pst[1].k.value" = 10, "pst[3].k.value" = 14,
            "psn.count" = 2, "psn[1].k.value" = 2, "psn[2].k.value" = 12,
        }
        request { "n.value" = 3 }
        expect {
            "pl[2].k.value" = 5,
            "psn.count" = 3, "psn[3].k.value" = 22,
        }
    }

    case "a write through the item lands on the list's entry" {
        doenet r#"<list type="number" name="l">1 2 3</list>
                  <repeat name="r" for="$l" valueName="v">
                    <mathInput name="x" bindValueTo="$v"/>
                  </repeat>"#;
        request { "r[2].x.value" = 9 }
        expect { "l.numbers" = [1, 9, 3] }
    }

    case "over a math input, one iteration per entry it holds" {
        doenet r#"<mathInput name="m" prefill="(1, x, 3)"/>
                  <repeat name="r" for="$m" valueName="v"><math name="d" simplify>2$v</math></repeat>"#;
        expect { "r.count" = 3, "r[1].d.expr" = "2", "r[2].d.expr" = "2 x", "r[3].d.expr" = "6" }
        request { "m.expr" = "(a, b)" }
        expect { "r.count" = 2, "r[1].d.expr" = "2 a", "r[2].d.expr" = "2 b" }
        request { "m.expr" = "y" }
        expect { "r.count" = 1, "r[1].d.expr" = "2 y" }
    }

    // REPEATS-2.1, #3826: each entry as the text it shows, alone.
    case "of type text over a math, one text per entry it holds" {
        doenet r#"<mathInput name="m" prefill="(a, b/2)"/>
                  <repeat name="r" for="$m" type="text" valueName="v"><text name="t">$v!</text></repeat>"#;
        expect { "r.count" = 2, "r[1].t.value" = "a!", "r[2].t.value" = "b/2!" }
        request { "m.expr" = "y" }
        expect { "r.count" = 1, "r[1].t.value" = "y!" }
    }

    // The type written types the item over a `for` in error too (#3311).
    case "of type boolean over what is in error, a type mix where a number reads it" {
        doenet r#"<collect name="c"/><repeat for="$c" type="boolean" valueName="v"><number>$v+1</number></repeat>"#;
        diagnostics["cells-bad-collect", "doenet-w0203"]
    }

    case "over a sequence whose count follows an input, its numbers" {
        doenet r#"<mathInput name="n" prefill="3"/><sequence name="s" from="2" to="$n"/>
                  <repeat name="r" for="$s" valueName="i"><number name="k">$i</number></repeat>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r.count" = 2, "r[1].k.value" = 2, "r[2].k.value" = 3 }
    }

    case "over a repeatForSequence of one component, each item is that component" {
        doenet r#"<list name="m">11 22 33 44</list>
                  <repeatForSequence from="2" to="3" valueName="i" name="rounded"><round>$m[$i]</round></repeatForSequence>
                  <p name="p"><repeat name="r" for="$rounded" valueName="i"><number name="n">$i</number></repeat></p>"#;
        diagnostics[]
        expect { "r[1].n.value" = 22, "r[2].n.value" = 33 }
    }

    case "over a repeatForSequence of several components, the item read whole is its iteration's" {
        doenet r#"<repeatForSequence from="2" to="3" valueName="i" name="two"><number>$i</number><text>a</text></repeatForSequence>
                  <p name="p"><repeat for="$two" valueName="i">[$i]</repeat></p>"#;
        diagnostics[]
    }

    case "several references are their items, of one type" {
        doenet r#"<list name="l">1 2</list><number name="a">3</number>
                  <p><repeat name="r" for="$l $a $l" valueName="v"><number name="n">$v</number></repeat></p>"#;
        diagnostics[]
        expect { "r.numItems" = 5, "r[3].n.value" = 3, "r[5].n.value" = 2 }
    }

    case "a group holding one repeat stands for it" {
        doenet r#"<setup><group name="g"><repeat for="4 5" valueName="x"><number>$x</number></repeat></group></setup>
                  <p><repeat name="r" for="$g" valueName="v"><number name="n">$v + 1</number></repeat></p>"#;
        diagnostics[]
        expect { "r.numItems" = 2, "r[1].n.value" = 5, "r[2].n.value" = 6 }
    }

    case "over a collect, each component it gathers" {
        doenet r#"<graph name="g"><point>(1,2)</point><point>(3,4)</point></graph>
                  <collect name="c" from="$g" componentType="point" hide/>
                  <p><repeat name="r" for="$c" valueName="v"><number name="n">$v.y</number></repeat></p>"#;
        expect { "r.numItems" = 2, "r[1].n.value" = 2, "r[2].n.value" = 4 }
    }

    case "over a select of several, each pick's component" {
        doenet r#"<setup><select name="s" numToSelect="2"><option><number>5</number></option><option><number>5</number></option></select></setup>
                  <p><repeat name="r" for="$s" valueName="v"><number name="n">$v</number></repeat></p>"#;
        diagnostics[]
        expect { "r.numItems" = 2, "r[1].n.value" = 5, "r[2].n.value" = 5 }
    }

    case "over a select of options of two types is an error at for" {
        doenet r#"<setup><select name="s"><option><math>1</math></option><option><text>a</text></option></select></setup>
                  <p><repeat for="$s" valueName="v">$v</repeat></p>"#;
        diagnostics["doenet-e0081"]
    }

    case "one number is one item" {
        doenet r#"<number name="n">3</number>
                  <p><repeat name="r" for="$n" valueName="v"><number name="m">$v + 1</number></repeat></p>"#;
        diagnostics[]
        expect { "r.numItems" = 1, "r[1].m.value" = 4 }
    }

    // A written type types every item: one of another value type
    // converts, as on a `<list>` (repeat.type, #3826).
    case "a written type converts every item to it" {
        doenet r#"<number name="n">3</number>
                  <p><repeat name="r" for="2 $n" type="text" valueName="v"><text name="x">[$v]</text></repeat></p>"#;
        expect { "r[1].x.value" = "[2]", "r[2].x.value" = "[3]" }
        diagnostics[]
    }

    case "items of several types are an error at for" {
        doenet r#"<number name="a">3</number><text name="t">x</text>
                  <p><repeat for="$a $t" valueName="v">$v</repeat></p>"#;
        diagnostics["doenet-e0081"]
    }

    case "hide hides it" {
        doenet r#"<repeat name="r" for="1 2" hide><text>hi</text></repeat>
                  <repeat name="s" for="1 2"><text>hi</text></repeat>"#;
        expect { "r.hide" = 1, "s.hide" = 0 }
    }
}
