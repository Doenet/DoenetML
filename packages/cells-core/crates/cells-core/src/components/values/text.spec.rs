//! `<text>`: literal text, or one reference: a text's value, or a number,
//! boolean or list shown as text (ADR 0053).

use crate::spec;

spec! {
    text;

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
        doenet r#"<text name="t">a <asList>x</asList></text>"#;
        diagnostics["cells-unsupported"]
    }
}
