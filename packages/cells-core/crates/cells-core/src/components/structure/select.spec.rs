//! `<select>`: `numToSelect` of its options, drawn at load from the
//! document seed without replacement (or with `withReplacement`), each
//! pick read by its place (`$s[2].v`). Its parameters are document
//! constants (ADR 0037). The spec loads at one seed: which options it
//! draws there is what a case pins, not the draw.

use crate::spec;

spec! {
    select;

    case "numToSelect options, none twice" {
        doenet r#"<select name="s" numToSelect="2">
                    <option><number name="v">1</number></option>
                    <option><number name="v">2</number></option>
                    <option><number name="v">3</number></option>
                    <option><number name="v">4</number></option>
                  </select>
                  <number name="a">$s[1].v</number>
                  <number name="b">$s[2].v</number>"#;
        expect { "a.value" = 4, "b.value" = 3 }
    }

    case "with replacement, an option may be drawn again" {
        doenet r#"<mathInput prefill="a" name="x"/>
                  <select name="s" withReplacement numToSelect="3"><option><math name="v">$x</math></option></select>"#;
        expect { "s[1].v.expr" = "a", "s[2].v.expr" = "a", "s[3].v.expr" = "a" }
        request { "x.expr" = "b" }
        expect { "s[2].v.expr" = "b" }
    }

    case "numToSelect may read a number" {
        doenet r#"<number name="n">3</number>
                  <select name="s" numToSelect="$n" withReplacement>
                    <option><number name="v">1</number></option>
                    <option><number name="v">1</number></option>
                  </select>
                  <number name="c">$s[3].v</number>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023"]
        expect { "c.value" = 1 }
    }

    case "more picks than options is refused" {
        doenet r#"<number name="n">3</number>
                  <select numToSelect="$n"><option><number>1</number></option><option><number>2</number></option></select>"#;
        diagnostics["doenet-e0035"]
    }

    case "options all of weight 0 are refused" {
        doenet r#"<select name="s"><option selectWeight="0"><number>1</number></option></select>"#;
        diagnostics["cells-unsupported"]
    }

    case "a numToSelect a student can change is refused" {
        doenet r#"<select name="s" numToSelect="$n"><option><number>1</number></option></select><numberInput name="n"/>"#;
        diagnostics["doenet-e0070"]
    }

    // CHOICES-2.5: with options that name variants, the count is how many
    // name each, at every value it can take (#5394).
    case "a numToSelect that varies beside options that name variants is refused" {
        doenet r#"<variantControl numVariants="2" variantNames="a b"/><selectFromSequence name="n" from="1" to="2"/>
                  <p><select numToSelect="$n"><option selectForVariants="a b">u</option><option selectForVariants="a b">v</option></select></p>"#;
        diagnostics["doenet-e0073"]
    }

    // One that differs and that its options cover picks as many (ADR 0129).
    case "a numToSelect that some iteration can't draw is refused" {
        doenet r#"<repeatForSequence length="4" indexName="i">
                    <select numToSelect="$i"><option><number>1</number></option><option><number>2</number></option><option><number>3</number></option></select>
                  </repeatForSequence>"#;
        diagnostics["doenet-e0073"]
    }

    // LISTS-2.4: a pick holding one component stands for it (#3894).
    case "an index into a pick holding one number indexes the number, which has no places" {
        doenet r#"<select name="s" numToSelect="2">
                    <option><number name="v">1</number></option>
                    <option><number name="v">2</number></option>
                  </select>
                  <number>$s[1][1]</number>"#;
        diagnostics["cells-not-indexable"]
    }

    case "a place inside a pick of several components is refused" {
        doenet r#"<select name="s" numToSelect="2">
                    <option><number name="v">1</number><number>3</number></option>
                    <option><number name="v">2</number><number>4</number></option>
                  </select>
                  <number>$s[1][1]</number>"#;
        diagnostics["doenet-w0191"]
    }

    case "a name through it needs one pick" {
        doenet r#"<select name="s" numToSelect="2">
                    <option><number name="v">1</number></option>
                    <option><number name="v">2</number></option>
                  </select>
                  <number>$s.v</number>"#;
        diagnostics["doenet-w0200"]
    }

    case "with one pick, a name through it is the pick's" {
        doenet r#"<select name="s"><option><number name="v">7</number></option><option><number name="v">7</number></option></select>
                  <number name="c">$s.v + 1</number>"#;
        expect { "c.value" = 8 }
    }

    case "with one pick, a bare name is the pick's (CHOICES-1.5)" {
        doenet r#"<select name="s"><option><number name="v">7</number></option><option><number name="v">7</number></option></select>
                  <number name="c">$v + 1</number>"#;
        expect { "c.value" = 8 }
    }

    case "with several picks, a bare name stays private" {
        doenet r#"<select numToSelect="2"><option><number name="v">7</number></option><option><number name="v">7</number></option></select>
                  <number name="c">$v</number>"#;
        diagnostics["doenet-e0104"]
    }

    case "pieces written in it are options of math" {
        doenet r#"<select name="s">x y z</select><math name="m">$s</math>"#;
        expect { "m.expr" = "z" }
    }

    case "pieces are options of its type" {
        doenet r#"<select name="n" type="number" numToSelect="3">5 5 5</select>
                  <select name="t" type="text" numToSelect="2">a a</select>
                  <select name="b" type="boolean">true</select>
                  <number name="nn">$n[3]</number>
                  <text name="tt">$t[2]</text>
                  <boolean name="bb">$b</boolean>"#;
        expect { "nn.value" = 5, "tt.value" = "a", "bb.value" = 1 }
    }

    case "pieces of no type load" {
        doenet r#"<select name="s" type="nothing">x</select>"#;
        diagnostics["doenet-e0099"]
    }

    case "hide hides its picks" {
        doenet r#"<select name="s" hide><option><number>1</number></option></select>
                  <select name="t"><option><number>1</number></option></select>"#;
        expect { "s.hide" = 1, "t.hide" = 0 }
    }

    case "with one option, a name through it is that option's, with no warning" {
        doenet r#"<select name="s"><option><number name="v">7</number></option></select>
                  <number name="c">$s.v + 1</number>"#;
        expect { "c.value" = 8 }
    }

    // A select's interface takes a path too.
    case "a path inside a pick" {
        doenet r#"<select name="s"><option><group name="h"><number name="k">4</number></group></option><option><group name="h"><number name="k">4</number></group></option></select>
                  <number name="x">$s.h.k</number>"#;
        expect { "x.value" = 4 }
    }

    // Only the picked options' answers count toward the document's credit.
    case "only picked options are scored" {
        doenet r#"<document name="d"><select name="s"><option><mathInput name="m"/><answer name="a" response="$m">1</answer></option><option><mathInput name="m"/><answer name="a" response="$m">1</answer></option></select></document>"#;
        expect { "d.creditAchieved" = 0 }
        request { "s[1].m.expr" = "1" }
        act("s[1].a", "submitAnswer")
        expect { "d.creditAchieved" = 1 }
    }

    // In a select of one option every pick is that option, so a select in
    // it is the same in each pick: an index after its name picks from the
    // pick's own draws, also two selects deep (#3894).
    case "an index after the name of a select in a pick picks from it" {
        doenet r#"<select name="o" numToSelect="2" withReplacement>
                    <option><select name="s" numToSelect="2" type="text">a e i o u</select></option>
                  </select>
                  <select name="o3" numToSelect="2" withReplacement>
                    <option><select name="p" numToSelect="2" withReplacement>
                      <option><select type="text" name="s" numToSelect="2">a e i o u</select></option>
                    </select></option>
                  </select>
                  <text name="x">$o[2].s[1]</text><text name="y">$o[2].s[2]</text><text name="z">$o3[2].p[1].s[2]</text>
"#;
        expect { "x.value" = "o", "y.value" = "u", "z.value" = "u" }
    }

    // A tag made from a pick of a select of one option holds that pick's
    // content, reached through its own name (#3894).
    case "a group made from a pick holds its content" {
        doenet r#"<select name="o" numToSelect="2" withReplacement>
                    <option><text name="q">a</text><number name="n">7</number></option>
                  </select>
                  <group extend="$o[2]" name="g"/>
                  <text name="x">$g.q</text><number name="y">$g.n</number>"#;
        expect { "x.value" = "a", "y.value" = 7 }
    }

    // A select in a copy of a pick takes that pick's draws (CHOICES-1.1),
    // so it reads the same through the copy's name (#3894).
    case "a select in a group made from a pick has the pick's draws" {
        doenet r#"<select name="o" numToSelect="2" withReplacement>
                    <option><select name="s" numToSelect="2" type="text">a e i o u</select></option>
                  </select>
                  <group extend="$o[2]" name="g"/>
                  <text name="a">$o[2].s[1]</text><text name="b">$g.s[1]</text>
                  <text name="c">$o[2].s[2]</text><text name="d">$g.s[2]</text>"#;
        expect { "a.value" = "o", "b.value" = "o", "c.value" = "u", "d.value" = "u" }
    }

    // A whole pick of a select in a pick names a select, which is no
    // value: refused at load, as `$p[1]` is.
    case "a whole pick holding a select, reached through a pick, is refused" {
        doenet r#"<select name="o" numToSelect="2" withReplacement>
                    <option><select name="p" numToSelect="2" withReplacement>
                      <option><select type="text" name="s" numToSelect="2">a e</select></option>
                    </select></option>
                  </select>
                  <p name="q">$o[2].p[1]</p>"#;
        diagnostics["cells-banned"]
    }

    // A copy of a pick of a select of several options holds whichever
    // option that pick is, with its draws, its names reached through the
    // copy's (#3894).
    case "a copy of a pick of several options is that pick" {
        doenet r#"<select name="o" numToSelect="3" withReplacement>
                    <option><p>|<text name="q">a</text>-<text name="r">b</text>|</p></option>
                    <option><p>|<setup><select name="s" type="text" numToSelect="2">e i o u</select></setup><text extend="$s[1]" name="q"/>-<text extend="$s[2]" name="r"/>|</p></option>
                  </select>
                  <p extend="$o[2]" name="e"/>
                  <text name="x">$o[2].r</text><text name="y">$e.r</text><text name="z">$e.q</text>"#;
        expect { "x.value" = "b", "y.value" = "b", "z.value" = "a" }
    }

    // DIAGNOSTICS-2.8, #3072: a `type` that names no type is an error at
    // it, where the options are written; the parser reports one where it
    // read text as options (`doenet-e0099`), so it is not reported twice.
    case "a select's type that names no type is an error at it" {
        doenet r#"<p><select type="banana"><option><math name="m">x+x</math></option></select></p>
                  <p><select type="nothing">a b</select></p>"#;
        diagnostics["cells-bad-keyword", "doenet-e0099"]
    }

    // INHERITANCE-1.5, DIAGNOSTICS-2.8, #3072: a styleNumber that is no
    // number is an error at it, read as not written.
    case "a styleNumber that isn't a number is an error, read as not written" {
        doenet r#"<p styleNumber="3"><text name="t" styleNumber="two">a</text></p>"#;
        expect { "t.styleNumber" = 3 }
        diagnostics["doenet-i0051"]
    }

    // Variants are chosen at load: an option's selectForVariants written
    // with a reference is an error at it, and the selection is made
    // (DIAGNOSTICS-2.8, #5234).
    case "an option's selectForVariants from a reference is an error at it" {
        doenet r#"<variantControl uniqueVariants="false"/><textInput name="ti" prefill="a"><label>t</label></textInput>
                  <select name="s"><option selectForVariants="$ti"><text>u</text></option><option><text>u</text></option></select>
                  <text name="t">$s</text>"#;
        diagnostics["doenet-w0106"]
        expect { "t.value" = "u" }
    }
}
