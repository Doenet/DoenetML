//! `<textInput>`: text a student types, starting at its `prefill`; bound
//! by `bindValueTo` or a reference child to the text it names.

use crate::spec;

spec! {
    text_input;

    case "starts at its prefill" {
        doenet r#"<textInput name="ti" prefill="hello"><label>t</label></textInput>"#;
        expect { "ti.value" = "hello" }
        request { "ti.value" = "bye" }
        expect { "ti.value" = "bye" }
    }

    case "without a prefill it starts empty" {
        doenet r#"<textInput name="ti"><label>t</label></textInput>"#;
        expect { "ti.value" = "" }
        request { "ti.value" = "bye" }
        expect { "ti.value" = "bye" }
    }

    case "bindValueTo writes through to the text" {
        doenet r#"<text name="t1">hello</text>
                  <textInput name="ti" bindValueTo="$t1"><label>t</label></textInput>
                  <text name="copy">$ti</text>"#;
        expect { "ti.value" = "hello", "copy.value" = "hello" }
        request { "ti.value" = "bye" }
        expect { "t1.value" = "bye", "copy.value" = "bye" }
    }

    case "a reference child binds it as bindValueTo does" {
        doenet r#"<text name="t1">a</text><textInput name="ti">$t1<label>t</label></textInput>"#;
        expect { "ti.value" = "a" }
        request { "ti.value" = "b" }
        expect { "t1.value" = "b" }
    }

    case "a reference child wins over bindValueTo" {
        doenet r#"<text name="t1">hello</text><text name="ignored">ignore me</text>
                  <textInput name="ti" bindValueTo="$ignored">$t1<label>t</label></textInput>"#;
        expect { "ti.value" = "hello" }
        request { "ti.value" = "bye" }
        expect { "t1.value" = "bye", "ignored.value" = "ignore me" }
    }

    // INTERACTION-1.1, #3634.
    case "text written in place is a value it is bound to, before bindValueTo" {
        doenet r#"<text name="k">ignore</text><textInput name="ti" bindValueTo="$k" prefill="no"> hello  there </textInput>
                  <textInput name="x" extend="$ti"/><textInput name="c" copy="$ti"/>"#;
        expect { "ti.value" = " hello  there ", "x.value" = " hello  there ", "c.value" = " hello  there " }
        request { "x.value" = "bye" }
        expect { "ti.value" = "bye", "c.value" = " hello  there ", "k.value" = "ignore" }
    }

    case "text and references written in place are what they show, which takes no entry" {
        doenet r#"<textInput name="t" prefill="ab"/><textInput name="ti">hello $t</textInput>"#;
        diagnostics["cells-request-lands-nowhere"]
        expect { "ti.value" = "hello ab" }
        request { "ti.value" = "bye" } dropped(1)
        expect { "ti.value" = "hello ab" }
        request { "t.value" = "c" }
        expect { "ti.value" = "hello c" }
    }

    // `text` is its value, as the current core's (no port of its own).
    case "its text is its value" {
        doenet r#"<textInput name="ti" prefill="hello"/>"#;
        expect { "ti.text" = "hello" }
        request { "ti.value" = "bye" }
        expect { "ti.text" = "bye" }
    }

    // Text and references mixed are followed as one reference is, until an
    // entry (INTERACTION-1.2, #3649).
    case "a prefill of text and references is followed until an entry" {
        doenet r#"<textInput name="a" prefill="hi"/><textInput name="b" prefill="$a there"/>
                  <number name="k">3</number><textInput name="c" prefill="k is $k"/>"#;
        expect { "b.value" = "hi there", "c.value" = "k is 3" }
        request { "a.value" = "yo" }
        expect { "b.value" = "yo there" }
        request { "b.value" = "mine" }
        expect { "a.value" = "yo", "b.value" = "mine" }
        request { "a.value" = "zz" }
        expect { "b.value" = "mine" }
    }

    // Bound to a boolean, it shows the word, and takes it in any case
    // (#3552, #3543).
    case "bound to a boolean, it shows its word and takes one" {
        doenet r#"<boolean name="b">false</boolean><textInput name="ti">$b</textInput>"#;
        expect { "ti.value" = "false" }
        request { "ti.value" = " tRuE " }
        expect { "b.value" = 1, "ti.value" = "true" }
        request { "ti.value" = "0" }
        dropped(1)
        expect { "b.value" = 1, "ti.value" = "true" }
        request { "ti.value" = "FALSE" }
        expect { "b.value" = 0, "ti.value" = "false" }
    }

    // The build lowers these maths to numbers, and an entry is still written
    // through them (INTERACTION-1.3).
    case "bound to a math of numbers, it shows it as written and an entry is written through it" {
        doenet r#"<math name="m">3</math><number name="n">1</number><math name="e">$n+1</math>
                  <textInput name="t">$m</textInput><textInput name="u">$e</textInput><text name="s">$m</text>"#;
        expect { "t.value" = "3", "u.value" = "1 + 1" }
        request { "t.value" = "y+1" }
        expect { "s.value" = "y + 1", "t.value" = "y + 1" }
        request { "t.value" = "7" }
        expect { "s.value" = "7" }
        request { "u.value" = "5" }
        expect { "n.value" = 4.0, "u.value" = "4 + 1" }
        request { "u.value" = "x" }
        dropped(1)
        expect { "n.value" = 4.0 }
    }

    // As the number or math itself shows, with one setting given or none.
    case "bound to a number or a math, it is rounded as that is" {
        doenet r#"<math name="a" displayDigits="3">1/3+1.23456</math><math name="b" displayDecimals="1">x+1.23456</math>
                  <number name="c" displayDigits="5">1.23456</number><number name="d">1.23456</number>
                  <textInput name="ta">$a</textInput><textInput name="tb">$b</textInput><textInput name="tc">$c</textInput><textInput name="td">$d</textInput>"#;
        expect { "ta.value" = "1/3 + 1.23", "tb.value" = "x + 1.2", "tc.value" = "1.2346", "td.value" = "1.23" }
    }
}
