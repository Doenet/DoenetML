//! `<aside>`: numbered among the divisions around it, as the current core's
//! `sectioning.test.ts` ("the types of division share one sequence").

use crate::spec;

spec! {
    aside;

    case "an aside is numbered among the titled blocks, not the sections (PROPERTIES-2.2)" {
        doenet r#"<section name="a"/><aside name="b" startOpen><title>More</title></aside><section name="c"/>"#;
        expect { "a.number" = 1, "b.number" = 1, "c.number" = 2, "b.includeParentNumber" = 0 }
    }

    case "the sections inside an aside count from 1" {
        doenet r#"<section name="a"/><aside name="b"><subsection name="c"/></aside>"#;
        expect { "b.number" = 1, "c.number" = 1 }
    }

    case "includeParentNumber is a literal" {
        doenet r#"<section><aside name="b" includeParentNumber/></section>"#;
        expect { "b.includeParentNumber" = 1, "b.number" = 1 }
    }

    // Its default title is its word and number, as the current core's
    // (CORE-REQUESTS 106); a title child is its title.
    case "an untitled aside's title is Aside and its number" {
        doenet r#"<aside name="a1"><p>x</p></aside><aside name="a2"><title>Mine</title><p>y</p></aside>
                  <text name="t">$a1.title|$a2.title</text>"#;
        expect { "t.value" = "Aside 1|Mine" }
    }
}
