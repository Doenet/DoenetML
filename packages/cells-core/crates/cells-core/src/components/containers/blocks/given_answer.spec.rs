//! `<givenAnswer>`: a `<solution>` named "Answer", revealed by the reader
//! (`sectioning.test.ts`).

use crate::spec;

spec! {
    given_answer;

    case "closed until revealed, and closed again" {
        doenet r#"<exercise>
                    <statement>The exercise</statement>
                    <givenAnswer name="g"><p>The correct <number name="n">1</number></p></givenAnswer>
                  </exercise>"#;
        expect { "g.open" = 0, "n.value" = 1 }
        request { "g.open" = 1 }
        expect { "g.open" = 1 }
        request { "g.open" = 0 }
        expect { "g.open" = 0 }
    }
}
