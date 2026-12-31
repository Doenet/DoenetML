//! `<men>`: a displayed equation, numbered among the document's equations
//! (ADR 0044, amended): its `equationNumber` is an aggregate over the numbered
//! equations up to it, through every container, repeat and choice, and
//! its `equationTag` that number as text.

use crate::spec;

spec! {
    numbered_equation;

    case "numbered in document order, its tag the number as text" {
        doenet r#"<men name="a">\sin(x)</men>
                  <section><men name="b"><math simplify>z+z</math></men></section>
                  <me name="u">y</me>
                  <p><men name="c">\tan(x)</men></p>
                  <p><text extend="$b.equationTag" name="t"/> and <text name="j">($c.equationTag)</text></p>"#;
        expect {
            "a.equationNumber" = 1, "b.equationNumber" = 2, "c.equationNumber" = 3,
            "a.equationTag" = "1", "c.equationTag" = "3",
            "t.value" = "2", "j.value" = "(3)",
        }
    }

    case "a repeat's equations count as its count changes" {
        doenet r#"<numberInput name="n" value="2"><label>n</label></numberInput>
                  <setup><sequence name="s" length="$n"/></setup>
                  <men name="x">x</men>
                  <repeat for="$s" name="r" indexName="i"><men name="eq">$i</men></repeat>
                  <men name="z">z</men>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "x.equationTag" = "1", "r[2].eq.equationTag" = "3", "z.equationTag" = "4" }
        request { "n.value" = 4 }
        expect { "r[4].eq.equationTag" = "5", "z.equationTag" = "6" }
        request { "n.value" = 0 }
        expect { "z.equationTag" = "2" }
    }

    case "a case's equations count while it is active" {
        doenet r#"<booleanInput name="b"><label>b</label></booleanInput>
                  <conditionalContent condition="$b"><men name="y">y</men></conditionalContent>
                  <men name="z">z</men>"#;
        expect { "z.equationNumber" = 1 }
        request { "b.value" = 1 }
        expect { "y.equationNumber" = 1, "z.equationNumber" = 2 }
    }
}
