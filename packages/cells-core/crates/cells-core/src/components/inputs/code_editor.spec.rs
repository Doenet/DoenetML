//! `<codeEditor>`: its value, its edit in progress and their commit, as
//! the current core's (`codeEditor.test.ts`).

use crate::spec;

spec! {
    code_editor;

    case "with no arguments: an edit is its immediate value until committed" {
        doenet r#"<codeEditor name="editor" />
                  <text name="p1">$editor.immediateValue</text>
                  <text name="p2">$editor.value</text>"#;
        expect {
            "editor.value" = "", "editor.immediateValue" = "",
            "p1.value" = "", "p2.value" = "",
            "editor.valueChanged" = 0, "editor.immediateValueChanged" = 0,
        }
        act_text("editor", "updateImmediateValue", "Hello")
        expect {
            "editor.immediateValue" = "Hello", "editor.value" = "",
            "p1.value" = "Hello", "p2.value" = "",
            "editor.valueChanged" = 0, "editor.immediateValueChanged" = 1,
        }
        act("editor", "updateValue")
        expect {
            "editor.immediateValue" = "Hello", "editor.value" = "Hello",
            "p2.value" = "Hello", "editor.valueChanged" = 1,
        }
        act_text("editor", "updateImmediateValue", "Hello\nMore here.")
        expect { "editor.immediateValue" = "Hello\nMore here.", "editor.value" = "Hello" }
        act("editor", "updateValue")
        expect { "editor.immediateValue" = "Hello\nMore here.", "editor.value" = "Hello\nMore here." }
    }

    case "bound to a text input: its immediate value follows the value" {
        doenet r#"<codeEditor name="ce" bindValueTo="$ti" />
                  <textInput name="ti" prefill="Hello!"><label>t</label></textInput>
                  <text name="pv">value: $ce</text>"#;
        expect { "ce.value" = "Hello!", "ce.immediateValue" = "Hello!", "pv.value" = "value: Hello!" }
        request { "ti.value" = "Hello!\nSelam!" }
        expect { "ce.value" = "Hello!\nSelam!", "ce.immediateValue" = "Hello!\nSelam!" }
        act_text("ce", "updateImmediateValue", "Hello!\nSelam!\nKaixo!")
        expect {
            "ce.immediateValue" = "Hello!\nSelam!\nKaixo!", "ce.value" = "Hello!\nSelam!",
            "ti.value" = "Hello!\nSelam!",
        }
        act("ce", "updateValue")
        expect { "ce.value" = "Hello!\nSelam!\nKaixo!", "ti.value" = "Hello!\nSelam!\nKaixo!" }
        // An edit, then the bound value changed: the edit is dropped.
        act_text("ce", "updateImmediateValue", "draft")
        request { "ti.value" = "other" }
        expect { "ce.immediateValue" = "other", "ce.value" = "other" }
    }

    // Its sizes are presentation, no properties: a reference to one is
    // an error at it (codeEditor.md, #5238).
    case "its sizes aren't properties" {
        doenet r#"<codeEditor name="b" width="600px" height="20%"/>
                  <text name="t">[$b.width] [$b.height]</text>"#;
        diagnostics ["doenet-e0106", "doenet-e0106"]
        expect { "t.value" = "[＿] [＿]" }
    }

    case "prefill" {
        doenet r#"<codeEditor name="ce" prefill="apple" />
                  <codeEditor name="ce2" bindValueTo="$ce.immediateValue" />"#;
        expect { "ce.value" = "apple", "ce.immediateValue" = "apple", "ce2.value" = "apple" }
        act_text("ce", "updateImmediateValue", "cherry")
        expect { "ce.value" = "apple", "ce2.value" = "cherry", "ce2.valueChanged" = 0 }
    }

    // `prefill` reads as written, whatever is typed; `text` is the
    // current core's name for the value.
    case "its prefill and its text" {
        doenet r#"<codeEditor name="ce" prefill="apple" />
                  <codeEditor name="ce2" />"#;
        expect { "ce.prefill" = "apple", "ce.text" = "apple", "ce2.prefill" = "" }
        act_text("ce", "updateImmediateValue", "cherry")
        act("ce", "updateValue")
        expect { "ce.prefill" = "apple", "ce.text" = "cherry" }
    }

    case "its children are its text, not components, the indentation they share removed" {
        doenet r#"<codeEditor name="ce">
                    <text name="t1">hello</text> <text>there</text>
                    <p name="p1">More</p>
                  </codeEditor>
                  <text name="pv">$ce</text>"#;
        expect {
            "ce.value" = "<text name=\"t1\">hello</text> <text>there</text>\n<p name=\"p1\">More</p>\n",
            "ce.immediateValue" = "<text name=\"t1\">hello</text> <text>there</text>\n<p name=\"p1\">More</p>\n",
        }
        act_text("ce", "updateImmediateValue", "<p>Change</p>\n")
        expect { "ce.value" = "<text name=\"t1\">hello</text> <text>there</text>\n<p name=\"p1\">More</p>\n" }
        act("ce", "updateValue")
        expect { "ce.value" = "<p>Change</p>\n", "pv.value" = "<p>Change</p>\n" }
    }

    case "presentation it reads as the current core does" {
        doenet r#"<codeEditor name="ce" resultsLocation="End" initialOpenTab="bogus" width="50%" height="200px" showResults readOnly />"#;
        expect { "ce.resultsLocation" = "end", "ce.initialOpenTab" = "first" }
        diagnostics["cells-bad-keyword"]
    }

    case "a name in its content names nothing in the document" {
        doenet r#"<codeEditor name="ce"><text name="t1">hi</text></codeEditor>
                  <text name="t">$t1</text>"#;
        expect { "ce.value" = "<text name=\"t1\">hi</text>\n" }
        diagnostics["doenet-e0104"]
    }

    // Markup the parser cannot read in its content is another document's
    // to report: the editor is drawn holding it, as the current core
    // draws it, with no error and no box, and its text is the source as
    // written, which its viewer's document reports (CORE-REQUESTS row 84).
    case "invalid markup in its content is its text, with no error" {
        doenet "<codeEditor name=\"ce\" showResults>\n<p>mismatched</div>\n</codeEditor>";
        expect { "ce.value" = "<p>mismatched</div>\n" }
        diagnostics[]
    }

    case "its text keeps what is written: a comment, quotes, an entity, a stray end tag" {
        doenet "<codeEditor name=\"ce\">\n  <p a='1'>a &lt; b</b> c<!-- why --></p>\n  </q>\n</codeEditor><codeEditor name=\"cf\">  </codeEditor><codeEditor name=\"cg\"><!-- a --><p/><!-- b --></codeEditor>";
        expect { "ce.value" = "<p a='1'>a &lt; b</b> c<!-- why --></p>\n</q>\n", "cf.value" = "  \n", "cg.value" = "<p/>\n" }
        diagnostics[]
    }
}
