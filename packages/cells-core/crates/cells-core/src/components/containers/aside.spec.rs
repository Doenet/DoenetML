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

    // As a section's untitled heading: its name and number unless its
    // flags leave them out.
    case "an untitled aside's title follows its title flags" {
        doenet r#"<aside name="a" includeAutoNameIfNoTitle="false"/><aside name="b" noAutoTitle includeAutoName/>
                  <aside name="c" includeAutoName includeAutoNumber><title>T</title></aside>
                  <text name="ta">$a.title</text><text name="tb">$b.title</text><text name="tc">$c.title</text>"#;
        expect { "ta.value" = "1", "tb.value" = "Aside", "tc.value" = "T" }
    }

    // Its full number, after its parent's under includeParentNumber, as a
    // section's; a subsection inside an aside can include the aside's.
    case "an aside's sectionNumber" {
        doenet r#"<section/><section><aside name="a"/><aside name="b" includeParentNumber>
                  <subsection name="c" includeParentNumber/></aside></section><aside name="d"/>
                  <text name="t">$a.sectionNumber|$b.sectionNumber|$c.sectionNumber|$d.sectionNumber|$b.title</text>"#;
        expect { "t.value" = "1|2.2|2.2.1|1|Aside 2.2", "c.number" = 1 }
    }

    // Its asList is a sectioning tag's own attribute, no old name of
    // `displayWithCommas` (#4092): accepted off, with no warning; on,
    // which would make the sections in it items of a list, is refused
    // rather than ignored.
    case "an aside's asList: off is accepted, on refused" {
        doenet r#"<aside name="a" displayWithCommas="false"/><aside asList="false"/><text name="t">$a.asList</text>"#;
        expect { "t.value" = "false" }
        diagnostics []
    }

    case "a proof's asList on is refused" {
        doenet r#"<proof displayWithCommas/>"#;
        diagnostics ["cells-unsupported"]
    }
}
