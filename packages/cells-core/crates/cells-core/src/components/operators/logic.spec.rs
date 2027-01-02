//! `<and>`, `<or>`, `<xor>`, `<iff>` and `<implies>`: a boolean over their
//! operands, text pieces and references (ADR 0041).

use crate::spec;

spec! {
    logic;

    case "over boolean inputs, and a literal among them" {
        doenet r#"<booleanInput name="b1"><label>1</label></booleanInput>
                  <booleanInput name="b2"><label>2</label></booleanInput>
                  <and name="and1">$b1 $b2</and>
                  <and name="and2">$b1 $b2 true</and>
                  <or name="or1">$b1 $b2</or>
                  <or name="or2">$b1 $b2 true</or>
                  <xor name="xor1">$b1 $b2</xor>
                  <xor name="xor2">$b1 $b2 true</xor>
                  <iff name="iff">$b1 $b2</iff>
                  <implies name="imp">$b1 $b2</implies>"#;
        expect {
            "and1.value" = 0, "and2.value" = 0, "or1.value" = 0, "or2.value" = 1,
            "xor1.value" = 0, "xor2.value" = 1, "iff.value" = 1, "imp.value" = 1,
        }
        request { "b1.value" = 1 }
        expect {
            "and1.value" = 0, "or1.value" = 1, "xor1.value" = 1, "xor2.value" = 0,
            "iff.value" = 0, "imp.value" = 0,
        }
        request { "b2.value" = 1 }
        expect {
            "and1.value" = 1, "and2.value" = 1, "xor1.value" = 0, "iff.value" = 1,
            "imp.value" = 1,
        }
    }

    // LISTS-1.6, #4726.
    case "a comparison among them, by commas" {
        doenet r#"<mathInput name="x" prefill="3"/><boolean name="t">true</boolean>
                  <or name="o">false, $x = 3</or>
                  <and name="a">$x$x = 9, $t</and>
                  <and name="n">1 < 2, 3 > 2, !false</and>
                  <xor name="e">$x = 3, $t</xor>"#;
        expect { "o.value" = 1, "a.value" = 1, "n.value" = 1, "e.value" = 0 }
        request { "x.value" = 4 }
        expect { "o.value" = 0, "a.value" = 0, "n.value" = 1, "e.value" = 1 }
    }

    case "literals, whatever their case" {
        doenet r#"<and name="a">TRUE true</and>
                  <or name="o">false False</or>"#;
        expect { "a.value" = 1, "o.value" = 0 }
    }

    case "of no operands, and of an implication of one" {
        doenet r#"<and name="a"/><or name="o"/><xor name="x"/><iff name="i"/>
                  <implies name="i0"/><implies name="i1">true</implies>"#;
        expect {
            "a.value" = 1, "o.value" = 0, "x.value" = 0, "i.value" = 1,
            "i0.value" = 1, "i1.value" = 0,
        }
    }

    // #4839: it was false, with nothing said.
    case "an implication of three operands is an error" {
        doenet r#"<implies>false false false</implies>"#;
        diagnostics["cells-banned"]
    }

    // A boolean cannot hold a blank, so one made from a missing operand is
    // missing, whatever the other operands are (VALUES-2.3, ADR 0046).
    case "a blank operand is not true, and the boolean is never blank (VALUES-1.3)" {
        doenet r#"<list type="boolean" name="l">true</list>
                  <mathInput name="mi"><label>m</label></mathInput>
                  <and name="a">$l[2] true</and>
                  <or name="o">$l[2] true</or>
                  <and name="b">$mi true</and>
                  <or name="c">$mi false</or>"#;
        expect { "a.value" = 0, "o.value" = 1, "b.value" = 0, "c.value" = 0 }
        // A math is not true or false either, filled in or not (VALUES-1.4).
        diagnostics["cells-no-entry", "cells-no-entry", "doenet-w0203", "doenet-w0203"]
    }

    case "a copy has its value" {
        doenet r#"<or name="o">false true</or><or name="c" extend="$o"/>
                  <boolean name="b">$o</boolean>"#;
        expect { "c.value" = 1, "b.value" = 1 }
    }

    // A word is not true or false: an error at the tag, and not true
    // (VALUES-1.4, #5734).
    case "a piece that is no boolean is not true, with an error" {
        doenet r#"<and name="a">true x</and><or name="o">x true</or>"#;
        diagnostics["doenet-w0203", "doenet-w0203"]
        expect { "a.value" = 0, "o.value" = 1 }
    }

    // Its value as the word it shows, as a `<boolean>`'s `text`.
    case "its text is true or false" {
        doenet r#"<and name="a"><boolean>true</boolean><boolean>false</boolean></and>
                  <implies name="i"><boolean>false</boolean><boolean>false</boolean></implies>
                  <text name="at">$a.text</text><text name="it">$i.text</text>"#;
        expect { "at.value" = "false", "it.value" = "true" }
    }

    // The compare attributes, which it compares nothing by: taken, and
    // read back, changing nothing, as in the current core.
    case "it takes the compare attributes, which change nothing" {
        doenet r#"<and name="a" symbolicEquality allowedErrorInNumbers="0.1" matchBlanks><boolean>true</boolean><boolean>true</boolean></and>
                  <isInteger name="i" numSignErrorsMatched="1">2</isInteger>
                  <text name="at">$a.symbolicEquality $a.allowedErrorInNumbers $i.numSignErrorsMatched</text>"#;
        diagnostics []
        expect { "a.value" = 1, "i.value" = 1, "at.value" = "true 0.1 1" }
    }

    // A number written is not true or false: an error at the tag, and not
    // true (VALUES-1.4, #5596).
    case "a number written is not true, with an error" {
        doenet r#"<and name="a">1 true</and><or name="o">1 false</or><not name="n">1</not>
                  <implies name="i">true 1</implies>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "a.value" = 0, "o.value" = 0, "n.value" = 1, "i.value" = 0 }
    }
}
