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

    // As the current core's: its address is `#` and the name of the
    // component it names, else `to` as written; its text its children's,
    // else what it names' title, else its address.
    case "its address and its text" {
        doenet r#"<section name="sec"><p name="p">A paragraph</p></section>
                  <p><ref name="r1" to="$p">See paragraph</ref></p>
                  <p><ref name="r2" to="$sec" /></p>
                  <p>A ref to <ref name="r3" to="https://doenet.org" />.</p>
                  <p><ref name="r4" to="doenet:abc?cid=def">link</ref></p>"#;
        expect {
            "r1.url" = "#p", "r1.linkText" = "See paragraph",
            "r2.url" = "#sec", "r2.linkText" = "Section 1",
            "r3.linkText" = "https://doenet.org",
            "r4.activityId" = "abc", "r4.activityUrlPostfix" = "?cid=def",
        }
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
        diagnostics["cells-parameter-may-empty", "doenet-i0054"]
        expect { "a.linkText" = "(3)" }
        request { "n.value" = 1 }
        expect { "a.linkText" = "???" }
    }

    // ref.text (#4150): what has no title or number to show is `???`, with
    // a warning to write the link's text.
    case "to what shows nothing a link could name, ??? with a warning" {
        doenet r#"<p name="p">x</p><p><ref name="r" to="$p"/></p>"#;
        expect { "r.linkText" = "???" }
        diagnostics["cells-ref-no-text"]
    }

    case "a ref to a titled section whose heading shows its name and number shows them" {
        doenet r#"<section/><section name="s" includeAutoName includeAutoNumber><title>Intro</title></section>
                  <section name="u" includeAutoName><title>Other</title></section>
                  <ref name="r" to="$s"/><ref name="q" to="$u"/>"#;
        expect { "r.linkText" = "Section 2", "q.linkText" = "Other" }
    }

    case "its text is what it shows" {
        doenet r#"<ref name="r" to="https://a.b">hi there</ref><ref name="q" to="https://a.b"/>
                  <text name="t">[$r.text] [$q.text]</text>"#;
        expect { "t.value" = "[hi there] [https://a.b]" }
    }
}
