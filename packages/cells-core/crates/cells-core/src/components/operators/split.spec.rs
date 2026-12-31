//! `<split>` (`split.test.ts`): the pieces of a text, each a `<text>`.

use crate::spec;

spec! {
    split;

    case "by letter, word and comma" {
        doenet r#"<split name="default">abc,def ghi</split>
                  <split name="word" splitBy="word">abc,def ghi</split>
                  <split name="comma" splitBy="comma">abc,def ghi</split>"#;
        expect {
            "default.numComponents" = 11,
            "default[1].value" = "a",
            "default[4].value" = ",",
            "default[8].value" = " ",
            "word.numComponents" = 2,
            "word[1].value" = "abc,def",
            "word[2].value" = "ghi",
            "comma.numComponents" = 2,
            "comma[1].value" = "abc",
            "comma[2].value" = "def ghi"
        }
    }

    case "a text that follows a value" {
        doenet r#"<textInput name="ti" prefill="hello"/>
                  <split name="s">$ti</split>"#;
        expect { "s.numComponents" = 5, "s[1].value" = "h", "s[5].value" = "o" }
        request { "ti.value" = "bye" }
        expect { "s.numComponents" = 3, "s[1].value" = "b", "s[3].value" = "e" }
    }

    // A text's pieces read whole by a text: each trimmed, joined by `, `,
    // as the current core's list of texts shows (#2988); an index takes
    // one, and they follow the text.
    case "a text's pieces as a text" {
        doenet r#"<textInput name="ti" prefill="Hi  there, you"/><text name="t">$ti</text>
                  <text name="w">$t.words</text><text name="ch">$t.characters</text>
                  <text name="l">$t.list</text><text name="mixed">[$t.words]</text>
                  <text name="two">$t.words[2]</text>"#;
        expect {
            "w.value" = "Hi, there,, you",
            // One space for the two of the prefill (VALUES-2.10).
            "ch.value" = "H, i, , t, h, e, r, e, ,, , y, o, u",
            "l.value" = "Hi there, you",
            "mixed.value" = "[Hi, there,, you]",
            "two.value" = "there,"
        }
        request { "ti.value" = "a b" }
        expect { "w.value" = "a, b", "ch.value" = "a, , b", "l.value" = "a b", "two.value" = "b" }
    }
}
