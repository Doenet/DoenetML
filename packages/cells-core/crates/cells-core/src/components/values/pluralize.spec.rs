//! `<pluralize>` (`pluralize.test.ts`): its value is a string id, so what
//! it shows is checked by the tests in `pluralize.rs`; here, that each
//! shape of text loads, its `basedOnNumber`, and what is refused.

use crate::spec;

spec! {
    pluralize;

    case "one word, and a number and a word, load" {
        doenet r#"<p><pluralize name="a">dog</pluralize>
                     <pluralize name="b">two mouse</pluralize>
                     <pluralize name="c" pluralForm="cheetahs">one thousand bus</pluralize></p>"#;
        expect { "a.basedOnNumber" = f64::NAN, "b.basedOnNumber" = f64::NAN }
    }

    case "basedOnNumber, literal or referred to" {
        doenet r#"<numberInput name="k" value="1"><label>k</label></numberInput>
                  <pluralize name="a" basedOnNumber="3">dog</pluralize>
                  <pluralize name="b" basedOnNumber="$k">goose</pluralize>"#;
        diagnostics["cells-setting-default"]
        expect { "a.basedOnNumber" = 3, "b.basedOnNumber" = 1 }
        request { "k.value" = 2 }
        expect { "b.basedOnNumber" = 2 }
    }

    case "text whose nouns only a part-of-speech model finds is refused" {
        doenet r#"<pluralize>two dog run fast</pluralize>"#;
        diagnostics["cells-unsupported"]
    }

    case "a reference alone is read as it runs" {
        doenet r#"<text name="t">dog</text><pluralize name="p">$t</pluralize>"#;
        expect { "p.value" = "dogs" }
        diagnostics []
    }

    case "a reference and one word, the reference the number" {
        doenet r#"<numberInput name="n" value="2"/><pluralize name="p">$n mouse</pluralize>"#;
        expect { "p.value" = "2 mice" }
        request { "n.value" = 1 }
        expect { "p.value" = "1 mouse" }
    }

    case "a reference and words whose noun can't be told is refused" {
        doenet r#"<number name="n">2</number><pluralize>$n dog run fast</pluralize>"#;
        diagnostics["cells-unsupported"]
    }

    // Its text and its counts, as a `<text>`'s (#2988).
    case "its text and counts read back as a text's" {
        doenet r#"<pluralize name="p">two cherry</pluralize>
                  <text name="t">$p.text</text><number name="c" extend="$p.numCharacters"/>
                  <number name="w" extend="$p.numWords"/><number name="l" extend="$p.numListItems"/>"#;
        expect { "t.value" = "two cherries", "c.value" = 12, "w.value" = 2, "l.value" = 1 }
    }

    // Its text's pieces, and its text read as math and that math's number,
    // as a `<text>`'s (#2866).
    case "its pieces, math and number" {
        doenet r#"<pluralize name="p">dog</pluralize><latex name="l">\frac{1}{2}, x</latex>
                  <text name="t">[$p.words][$p.characters][$p.math][$p.number][$l.words[2]]</text>"#;
        expect { "t.value" = "[dogs][d, o, g, s][d o g s][NaN][x]" }
        diagnostics []
    }
}
