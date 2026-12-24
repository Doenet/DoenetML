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

    case "content other than one reference is refused" {
        doenet r#"<textInput name="ti">hello</textInput>"#;
        diagnostics["cells-unsupported"]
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
}
