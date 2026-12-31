//! `<proof>`: a division that takes no number, whose sections are numbered
//! among themselves (`sectioning.test.ts`, "a <proof> bounds the sequence").

use crate::spec;

spec! {
    proof;

    case "a proof bounds the sequence and takes no place in it" {
        doenet r#"<section name="s">
                    <subsection name="a"/>
                    <proof startOpen><subsection name="inProof" includeParentNumber="false"/></proof>
                    <subsection name="b"/>
                  </section>"#;
        expect { "a.number" = 1, "inProof.number" = 1, "b.number" = 2 }
    }

    case "a proof in a list is numbered as its items are, and nowhere else" {
        doenet r#"<problems><problem name="a"/><proof name="p"/><problem name="b"/></problems><proof name="q"/>
                  <problem><part name="c"/><proof name="r"/><part name="d"/></problem>"#;
        expect {
            "a.number" = 1, "p.number" = 2, "p.ownNumber" = 2, "b.number" = 3,
            "q.number" = crate::program::MISSING, "q.ownNumber" = crate::program::MISSING,
            "c.number" = 1, "r.number" = crate::program::MISSING, "d.number" = 3,
        }
    }

    case "a theorem after a proof follows the theorem before it" {
        doenet r#"<theorem name="t1"/><proof boxed><title>Proof of the first</title><p>Clear.</p></proof><theorem name="t2"/>"#;
        expect { "t1.number" = 1, "t2.number" = 2 }
    }

    case "a proof's title: its title child, else Proof, renamed or left out as its flags say" {
        doenet r#"<proof name="a"/><proof name="b"><title>Why</title></proof><proof name="c" renameTo="Sketch"/>
                  <proof name="d" includeAutoNameIfNoTitle="false"/>
                  <text name="t">$a.title|$b.title|$c.title|$d.title</text>"#;
        expect { "t.value" = "Proof|Why|Sketch|" }
    }
}
