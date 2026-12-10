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
}
