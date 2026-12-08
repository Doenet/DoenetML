//! `<ref to="...">`: a link around its content. `to` is the renderer's,
//! not refused, whether an address or a reference to a component; what
//! it holds is computed and named as anywhere else.

use crate::spec;

spec! {
    reference;

    case "to an address, around content" {
        doenet r#"<p><ref name="r" to="https://doenet.org">Doenet <number name="n">3</number></ref></p>
                  <number name="m">$n + 1</number>"#;
        expect { "n.value" = 3, "m.value" = 4 }
    }

    case "to a component" {
        doenet r#"<section name="sec"><p>there</p></section>
                  <p><ref to="$sec">see <number name="n">2</number></ref></p>"#;
        expect { "n.value" = 2 }
    }

    case "to a numbered equation, its tag in parentheses" {
        doenet r#"<men name="e1">x</men><mdn><mrow name="r1">y</mrow><mrow name="r2" number="false">z</mrow></mdn>
                  <p>See <ref to="$e1" name="a"/> and <ref to="$r1" name="b"/>.</p>"#;
        expect { "a.linkText" = "(1)", "b.linkText" = "(2)" }
    }

    case "to an equation of a repeat's iteration, its tag" {
        doenet r#"<numberInput name="n" value="2"><label>n</label></numberInput>
                  <setup><sequence name="s" length="$n"/></setup>
                  <men>x</men><repeat for="$s" name="r"><men name="eq">y</men></repeat>
                  <p><ref to="$r[2].eq" name="a"/></p>"#;
        expect { "a.linkText" = "(3)" }
        request { "n.value" = 1 }
        expect { "a.linkText" = "(＿)" }
    }
}
