//! `<list type="text">`: entries from text pieces and references (ADR 0041),
//! their count, their texts and their index. How a paragraph shows them is
//! checked in `tests/sequence.rs`.

use crate::spec;

spec! {
    text_list;

    case "a piece of text per entry, brackets kept together" {
        doenet r#"<list type="text" name="l">a (b c) d</list>"#;
        expect { "l.numComponents" = 3, "l.numValues" = 3 }
    }

    case "a reference is an entry" {
        doenet r#"<text name="t">x</text><list type="text" name="l">$t y</list>
                  <text name="first">$l[1]</text>"#;
        expect { "l.numComponents" = 2 }
    }

    case "an entry is a text, by a literal or by a cell" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <list type="text" name="l">a b c</list>
                  <text name="first">$l[1]</text><text name="byK">$l[$k]</text>"#;
        // An index from an input can name nothing: a permanent info (#3949).
        diagnostics["doenet-i0054"]
        expect { "l.text3" = "c", "first.value" = "a", "byK.value" = "b" }
        request { "k.value" = 3 }
        expect { "byK.value" = "c" }
    }

    case "nested lists contribute their entries" {
        doenet r#"<list type="text" name="a">b c</list>
                  <list type="text" name="l">a $a <text>d</text> <list type="text">e f</list></list>"#;
        expect {
            "l.numComponents" = 6, "l.text1" = "a", "l.text2" = "b", "l.text4" = "d",
            "l.text6" = "f",
        }
    }
}
