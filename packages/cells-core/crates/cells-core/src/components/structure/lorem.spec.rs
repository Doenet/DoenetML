//! `<lorem>`: placeholder paragraphs, sentences or words, one text per
//! item, drawn from the document's seed (`lorem.test.ts`).

use crate::spec;

spec! {
    lorem;

    case "words, sentences and paragraphs, as many as asked" {
        doenet r#"<p><lorem name="w" generateWords="3"/></p>
                  <p><lorem name="s" generateSentences="2"/></p>
                  <lorem name="g" generateParagraphs="1"/>"#;
        expect {
            "w.count" = 3, "w.unit" = 0, "s.count" = 2, "s.unit" = 1,
            "g.count" = 1, "g.unit" = 2,
            "w[1].value" = "nisi", "w[3].value" = "ullamco",
            "s[2].value" = "Minim aliquip consectetur culpa labore occaecat.",
        }
    }

    case "the count follows a value, and an item keeps its text" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <lorem name="l" generateSentences="$n"/>"#;
        expect { "l.count" = 2, "l[2].value" = "Officia elit anim aliqua ea cillum ullamco." }
        request { "n.expr" = "3" }
        expect { "l.count" = 3, "l[2].value" = "Officia elit anim aliqua ea cillum ullamco.", "l[3].value" = "Mollit laborum laboris cillum ad exercitation adipisicing deserunt." }
        request { "n.expr" = "x" }
        expect { "l.count" = 0 }
    }

    case "the first of paragraphs, sentences and words given counts" {
        doenet r#"<lorem name="l" generateWords="5" generateParagraphs="2"/>"#;
        expect { "l.count" = 2, "l.unit" = 2 }
    }

    case "a count that is no whole number from 1 makes none" {
        doenet r#"<lorem name="a" generateWords="2.5"/><lorem name="b" generateWords="-1"/>"#;
        expect { "a.count" = 0, "b.count" = 0 }
    }

    // Told no count, an error at it, boxing it (DIAGNOSTICS-2.1, #5557).
    case "told nothing is an error" {
        doenet r#"<lorem name="c"/>"#;
        diagnostics["cells-missing-attribute"]
    }

    case "a sentence has as many words as its bounds allow" {
        doenet r#"<lorem name="l" generateSentences="1" minWordsPerSentence="2" maxWordsPerSentence="2"/>"#;
        expect { "l.minWordsPerSentence" = 2, "l[1].value" = "Ullamco qui." }
    }

    case "an extend and a clone in a copied paragraph have the same text" {
        doenet r#"<p name="p"><lorem name="l" generateWords="2"/></p>
                  <lorem name="m" extend="$l"/>
                  <p name="q" extend="$p"/>"#;
        expect { "m[2].value" = "aliqua", "q.l[2].value" = "aliqua" }
    }

    case "a parameter read from a section's number" {
        doenet r#"<section/><section name="s"/>
                  <lorem name="l" generateParagraphs="$s.sectionNumber"/>"#;
        expect { "l.count" = 2 }
    }

    case "a bare reference shows the same words, a clone of its table" {
        doenet r#"<lorem name="l" generateWords="2"/><p>$l</p>"#;
        // Its items follow its table alone (ADR 0091): the reference is a
        // clone of it with an item of its own (CORE-REQUESTS row 13).
        expect { "l.count" = 2 }
    }

    // A collect of paragraphs gathers those it writes, beside those written
    // (lorem.count, collect.follows, #5507).
    case "a collect gathers its paragraphs, as many as its count" {
        doenet r#"<mathInput name="n" prefill="3"/>
                  <section name="s"><p>a</p><lorem name="l" generateParagraphs="$n"/><p><lorem generateSentences="2"/></p></section>
                  <collect name="ps" from="$s" componentType="p"/>
                  <collect name="qs" from="$ps" componentType="p"/>
                  <text name="a">$ps[3].text</text><text name="b">$l[2]</text><boolean name="ok">$a = $b</boolean>"#;
        expect { "ps.count" = 5, "qs.count" = 5, "ok.value" = 1 }
        request { "n.expr" = "1" }
        expect { "ps.count" = 3, "qs.count" = 3 }
        request { "n.expr" = "0" }
        expect { "ps.count" = 2 }
    }

    case "a collect gathers a copy's paragraphs, and no sentence" {
        doenet r#"<lorem name="l" generateParagraphs="2"/><lorem name="w" generateSentences="2"/>
                  <section name="s"><lorem extend="$l"/><lorem extend="$w"/></section>
                  <section name="t" extend="$s"/>
                  <collect name="ps" from="$s" componentType="p"/>
                  <collect name="qs" from="$t" componentType="p"/>
                  <collect name="one" from="$l" componentType="p" maxNumber="1"/>
                  <text name="a">$qs[1].text</text><text name="b">$l[1]</text><boolean name="ok">$a = $b</boolean>"#;
        expect { "ps.count" = 2, "qs.count" = 2, "one.count" = 1, "ok.value" = 1 }
    }
}
