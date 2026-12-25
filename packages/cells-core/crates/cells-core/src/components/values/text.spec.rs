//! `<text>`: literal text, or one reference: a text's value, or a number,
//! boolean or list shown as text (ADR 0053).

use crate::spec;

spec! {
    text;

    // CHOICES-1.3 (#3837): a text holding a conditional is the text of
    // the case shown, the empty text while none holds.
    case "a conditional in a text is the case it shows" {
        doenet r#"<mathInput name="n" prefill="3"/>
                  <text name="h"><conditionalContent><case condition="$n > 9">A</case><else>$n</else></conditionalContent></text>
                  <setup><text name="animal">fox</text></setup><booleanInput name="b"/>
                  <text name="t">[<conditionalContent condition="$b">The $animal <text>jumps</text>.</conditionalContent>]</text>"#;
        expect { "h.value" = "3", "t.value" = "[]" }
        request { "n.value" = 12, "b.value" = 1 }
        expect { "h.value" = "A", "t.value" = "[The fox jumps.]" }
    }

    // LISTS-1.1 (#4311): a list written displayWithCommas="false" is its
    // items with nothing between them, in a text as on the page.
    case "a list written without commas is its items with nothing between them" {
        doenet r#"<list name="l" type="text" displayWithCommas="false">0x 2 A</list>
                  <sequence name="s" from="1" to="3" displayWithCommas="false"/>
                  <list name="b" type="boolean" displayWithCommas="false">true false</list>
                  <text name="t">$l</text><text name="u">$s</text><text name="v">$b</text>
                  <text name="w">x $l y</text>"#;
        expect { "t.value" = "0x2A", "u.value" = "123", "v.value" = "truefalse", "w.value" = "x 0x2A y" }
    }

    case "a copy of a number as a text is the number's text (COPIES-1.8)" {
        doenet r#"<numberInput name="n" value="3"/><text name="t" copy="$n"/>"#;
        // It reads the number as an extend does, so a later change to
        // the number reaches it too, which COPIES-1.1 says it shouldn't.
        expect { "t.value" = "3" }
    }

    // Its default digits too, as the current core's (#3582).
    case "a number reference is shown as its source's display settings round it (VALUES-2.1)" {
        doenet r#"<number name="n" displayDigits="5">5.123456</number><text name="t">$n</text>
                  <number name="d" displayDecimals="1">0.6666</number><text name="u">$d</text>
                  <number name="p">0.6666</number><text name="w">$p</text>"#;
        expect { "t.value" = "5.1235", "u.value" = "0.7", "w.value" = "0.667" }
    }

    case "literal text is its value, no text the empty one" {
        doenet r#"<text name="t">hello there</text><text name="e"/>"#;
        expect { "t.value" = "hello there", "e.value" = "" }
    }

    case "an input bound to it writes it" {
        doenet r#"<text name="e"/><textInput name="ei" bindValueTo="$e"><label>e</label></textInput>"#;
        request { "ei.value" = "filled" }
        expect { "e.value" = "filled" }
    }

    case "a reference to a list is its entries joined" {
        doenet r#"<list type="text" name="tl">apple banana</list>
                  <text name="t">$tl</text>
                  <list type="number" name="nl">1 2.5 3</list>
                  <text name="n">$nl</text>
                  <list type="boolean" name="bl">true false</list>
                  <text name="b">$bl</text>
                  <list name="ml">x y+1</list>
                  <text name="m">$ml</text>
                  <list type="text" name="one">pear</list>
                  <text name="o">$one</text>"#;
        expect {
            "t.value" = "apple, banana", "n.value" = "1, 2.5, 3", "b.value" = "true, false",
            "m.value" = "x, y + 1", "o.value" = "pear",
        }
    }

    case "a reference to a number or a boolean is its text, following it" {
        doenet r#"<numberInput name="ni" value="2"><label>n</label></numberInput>
                  <booleanInput name="bi"><label>b</label></booleanInput>
                  <text name="n">$ni</text>
                  <text name="b">$bi</text>"#;
        expect { "n.value" = "2", "b.value" = "false" }
        request { "ni.value" = 7, "bi.value" = 1 }
        expect { "n.value" = "7", "b.value" = "true" }
    }

    // Numeric math reads a text as the number it writes (ADR 0064 §3).
    case "a text inside math is the number it writes" {
        doenet r#"<text name="t">3</text><number name="n">$t + 1</number>"#;
        expect { "n.value" = 4 }
    }

    case "a reference to a math is its expression, following it" {
        doenet r#"<math name="m">x+1</math><text name="t">$m</text>
                  <mathInput name="mi" prefill="y^2"><label>m</label></mathInput>
                  <text name="u">$mi</text>"#;
        expect { "t.value" = "x + 1", "u.value" = "y²" }
        request { "mi.expr" = "2z" }
        expect { "u.value" = "2 z" }
    }

    // A text of text and references joins them, each as it shows.
    case "a text of text and references joins them" {
        doenet r#"<mathInput name="mi" prefill="x+1"><label>m</label></mathInput>
                  <textInput name="ti" prefill="there"><label>t</label></textInput>
                  <number name="n">3</number>
                  <boolean name="b">true</boolean>
                  <text name="t">Hello $ti, $n is $mi or $b.</text>
                  <text name="t2">$n$n</text>
                  <setup><list name="tl">a b</list><list name="nl">1 2</list></setup>
                  <text name="t3">[$tl] [$nl]</text>
                  <text name="verb">is</text><text name="animal">fox</text>
                  <text name="t4">$verb $animal</text>
                  <booleanInput name="bi"><label>b</label></booleanInput>
                  <text name="t5">You are hungry. $bi</text>"#;
        expect {
            "t.value" = "Hello there, 3 is x + 1 or true.", "t2.value" = "33",
            "t3.value" = "[a, b] [1, 2]", "t4.value" = "is fox",
            "t5.value" = "You are hungry. false",
        }
        request { "ti.value" = "you" }
        expect { "t.value" = "Hello you, 3 is x + 1 or true." }
    }

    case "a text of a list follows its entries, and of a number its value" {
        doenet r#"<textInput name="ti" prefill="kiwi"><label>t</label></textInput>
                  <numberInput name="ni" value="2"><label>n</label></numberInput>
                  <list type="text" name="tl">apple $ti</list>
                  <text name="t">$tl</text>
                  <text name="n">$ni</text>"#;
        expect { "t.value" = "apple, kiwi", "n.value" = "2" }
        request { "ti.value" = "fig" }
        expect { "t.value" = "apple, fig" }
        request { "ni.value" = 7 }
        expect { "n.value" = "7" }
    }

    // An element among its children is built and joined as it shows in
    // text (ADR 0053, amended): a value through its text, markup by its
    // delimiters and children.
    case "an element inside is built and joined as it shows in text" {
        doenet r#"<text name="a">Hello</text> <text name="b">there</text>
                  <text name="t">We <text>could</text> be $b.</text>
                  <text name="v"><boolean>true</boolean>, <number>5-2</number>, <math>5-2</math></text>
                  <text name="q"><q>Hello,</q> said the <em>cow</em>. <lsq/>x<rsq/><ndash/></text>"#;
        expect {
            "t.value" = "We could be there.", "v.value" = "true, 3, 5 - 2",
            "q.value" = "\"Hello,\" said the cow. \u{2018}x\u{2019}\u{2013}",
        }
    }

    case "an element inside follows its value" {
        doenet r#"<numberInput name="ni" value="2"><label>n</label></numberInput>
                  <text name="t">n is <number>$ni</number>, <text>$ni</text></text>"#;
        expect { "t.value" = "n is 2, 2" }
        request { "ni.value" = 7 }
        expect { "t.value" = "n is 7, 7" }
    }

    case "refused: an element inside that shows in no text" {
        doenet r#"<text name="t">a <group displayWithCommas>x</group></text>"#;
        diagnostics["cells-unsupported"]
    }

    // VALUES-2.5, VALUES-2.4: `valueOnBlank` is the text when it would be `＿`
    // or empty.
    case "valueOnBlank" {
        doenet r#"<textInput name="ti"><label>t</label></textInput>
                  <text name="t" valueOnBlank="none yet">$ti</text>
                  <text name="e" valueOnBlank="empty"></text>
                  <text name="w" valueOnBlank="unused">word</text>"#;
        expect { "t.value" = "none yet", "e.value" = "empty", "w.value" = "word" }
        request { "ti.value" = "rain" }
        expect { "t.value" = "rain" }
    }

    // CORE-REQUESTS row 122: a text has no label of its own, so a
    // `<label>` in it is its content.
    case "a label in a text is its content" {
        doenet r#"<p><text name="t"><label>LAB</label> more</text></p>"#;
        expect { "t.value" = "LAB more" }
    }

    // A text read as LaTeX (a `<text isLatex>`, a math's `latex`) is the
    // math its LaTeX writes wherever a math or a number reads it: made
    // from it, holding it, or written in it (VALUES-2.7, #4336).
    case "a text with isLatex is read as LaTeX by a math and a number" {
        doenet r#"<setup><text name="t" isLatex>\frac{1}{2}</text><math name="m">1/4</math></setup>
                  <textInput name="ti" prefill="\frac{6}{2}"/>
                  <number name="a" extend="$t"/><number name="b">$t</number><number name="c" extend="$m.latex"/>
                  <math name="d" extend="$t"/><math name="e">1+<text isLatex>\frac{1}{2}</text></math>
                  <number name="f"><text extend="$ti.value" isLatex/></number>
                  <number name="g"><text extend="$ti.value"/></number>"#;
        expect { "a.value" = 0.5, "b.value" = 0.5, "c.value" = 0.25, "d.expr" = "1/2", "e.expr" = "1 + 1/2", "f.value" = 3, "g.value" = crate::program::MISSING }
        request { "ti.value" = "\\frac{1}{4}" }
        expect { "f.value" = 0.25 }
    }

    // An empty list has no items, so its text is empty (LISTS-1.2, #4563).
    case "the text of an empty list is empty" {
        doenet r#"<list name="e" type="text"/><list name="n" type="number"/>
                  <text name="t">$e</text><text name="u">a$n b</text>"#;
        expect { "t.value" = "", "u.value" = "a b" }
    }

    // A change is passed on to the one text written in it (#3581).
    case "a text of one text written in it passes a change on" {
        doenet r#"<text name="w"><text name="inner">in</text></text>
                  <textInput name="ti" bindValueTo="$w"><label>a</label></textInput>"#;
        expect { "w.value" = "in" }
        request { "ti.value" = "out" }
        expect { "w.value" = "out", "inner.value" = "out" }
    }

    // VALUES-2.5, INTERACTION-1.1 (#4492).
    case "a text or a math showing its valueOnBlank takes a change" {
        doenet r#"<text name="t" valueOnBlank="none"/>
                  <textInput name="ti" bindValueTo="$t"><label>a</label></textInput>
                  <mathInput name="mi"><label>b</label></mathInput>
                  <math name="m" valueOnBlank="0">$mi</math>
                  <mathInput name="bm" bindValueTo="$m"><label>c</label></mathInput>"#;
        expect { "t.value" = "none", "m.expr" = "0" }
        request { "ti.value" = "hi" }
        request { "bm.expr" = "5" }
        expect { "t.value" = "hi", "m.expr" = "5", "mi.expr" = "5" }
        request { "ti.value" = "" }
        expect { "t.value" = "none" }
    }

    // The number, as text, to the text it reads (#4452).
    case "a number that reads a text writes the text" {
        doenet r#"<text name="t">4</text><number name="a" extend="$t"/><number name="b">$t+1</number>
                  <mathInput name="ia" bindValueTo="$a"><label>a</label></mathInput>
                  <mathInput name="ib" bindValueTo="$b"><label>b</label></mathInput>"#;
        request { "ia.value" = 9 }
        expect { "t.value" = "9", "b.value" = 10 }
        request { "ib.value" = 0.5 }
        expect { "t.value" = "-0.5", "a.value" = -0.5 }
    }
}
