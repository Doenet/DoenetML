//! `<title>`: the heading of the document or of the division it sits in.
//! A division's `title` is its last `<title>`'s text (the current core's
//! `sectioning.test.ts`); one that holds more than text gives the division
//! no title text here (ADR 0058 leaves it open).

use crate::spec;

spec! {
    title;

    case "a division's title is its title's text" {
        doenet r#"<section name="s"><title>Vectors</title><p>a</p></section>
                  <problem name="p"><title>Warm up</title></problem>
                  <section name="u"/>"#;
        expect { "s.title" = "Vectors", "p.title" = "Warm up", "u.title" = "Section 3" }
    }

    case "the last title is the division's" {
        doenet r#"<section name="s"><title>First</title><title>Second</title></section>"#;
        expect { "s.title" = "Second" }
    }

    case "a title holding a value gives no title text" {
        doenet r#"<section name="s"><title>Radius <number name="r">2</number></title></section>"#;
        expect { "s.title" = f64::NAN, "r.value" = 2 }
    }

    case "a value in a title follows its source" {
        doenet r#"<numberInput name="k" value="1"><label>k</label></numberInput>
                  <section><title>Case <number name="n">$k+1</number></title></section>"#;
        expect { "n.value" = 2 }
        request { "k.value" = 4 }
        expect { "n.value" = 5 }
    }

    case "the document's title" {
        doenet r#"<title>Homework</title><section name="s"><title>One</title></section>"#;
        expect { "s.title" = "One", "s.number" = 1 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<section name="s"><title size="2">T</title></section><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
