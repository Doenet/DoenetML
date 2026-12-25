//! `<round>`: to decimal places or significant digits, halves away from
//! zero, and a request through it.

use crate::spec;

spec! {
    round;

    // Its text and LaTeX show 14 digits where no setting says, as it does.
    case "its text and latex show as it does" {
        doenet r#"<round name="r" numDecimals="5">3.14159265</round>
                  <round name="v" numDigits="20">1.123456789123456789</round>
                  <round name="t" displayDecimals="1" numDecimals="5">3.14159265</round>
                  <p name="p">$r.text|$r.latex|$v.text|$t.text</p>"#;
        expect { "p.text" = "3.14159|3.14159|1.1234567891235|3.1" }
    }

    case "to an integer by default, halves away from zero" {
        doenet r#"<round name="a">55.3252326</round>
                  <round name="b">0.5</round>
                  <round name="c">-2.5</round>"#;
        expect { "a.value" = 55, "b.value" = 1, "c.value" = -3, "a.numDecimals" = 0 }
    }

    case "to decimal places, through the shortest decimal spelling" {
        doenet r#"<round name="a" numDecimals="1">55.3252326</round>
                  <round name="b" numDecimals="3">0.5555</round>
                  <round name="c" numDecimals="3">1/3</round>
                  <round name="d" numDecimals="-6">1524031234</round>"#;
        expect { "a.value" = 55.3, "b.value" = 0.556, "c.value" = 0.333, "d.value" = 1524000000 }
    }

    case "to significant digits" {
        doenet r#"<round name="a" numDigits="3">55.3252326</round>
                  <round name="b" numDigits="5">0.555555</round>
                  <round name="c" numDigits="4">2/7</round>"#;
        expect { "a.value" = 55.3, "b.value" = 0.55556, "c.value" = 0.2857, "a.numDigits" = 3 }
    }

    case "places from a reference, and a copy" {
        doenet r#"<number name="k">2</number>
                  <round name="a" numDecimals="$k">2.71828</round>
                  <round name="b" extend="$a"/>"#;
        expect { "a.value" = 2.72, "b.value" = 2.72 }
    }

    case "a request writes the asked value rounded" {
        doenet r#"<number name="n">1.04</number>
                  <round name="r" numDecimals="1">$n</round>
                  <mathInput name="mi" bindValueTo="$r"><label>m</label></mathInput>"#;
        expect { "r.value" = 1 }
        request { "mi.value" = 2.47 }
        expect { "n.value" = 2.5, "r.value" = 2.5 }
    }

    case "over math: every number in it rounded, constants floated" {
        doenet r#"<round name="a">log(31)</round>
                  <round name="b" numDecimals="2">log(31)</round>
                  <round name="c" numDigits="3">sin(55.3252326 x)</round>
                  <round name="d" numDecimals="-6">exp(20) pi</round>"#;
        expect {
            "a.expr" = "3", "a.value" = 3, "b.value" = 3.43, "c.expr" = "sin(55.3 x)",
            "d.value" = 1524000000,
        }
    }

    // A round shows what it rounds to: 14 digits by default, not a
    // value's 3, and never its child's display settings, as the current
    // core's.
    case "a round shows what it rounds to" {
        doenet r#"<number name="n" displayDigits="2">1.23456</number>
                  <text name="t"><round numDecimals="3">3.14159</round> <round numDecimals="4">$n</round></text>"#;
        expect { "t.value" = "3.142 1.2346" }
    }

    // An attribute that takes one number, written empty, is read as not
    // written, with a warning at it (DIAGNOSTICS-2.8, #3250).
    case "an empty numDecimals is read as not written, with a warning" {
        doenet r#"<round name="a" numDecimals="">3.14159</round>
                  <round name="b" numDecimals=" ">2.5</round>"#;
        expect { "a.value" = 3, "b.value" = 3 }
        diagnostics ["doenet-e0072", "doenet-e0072"]
    }

    // Digits not written are the blank, not a number that isn't one.
    case "numDigits not written is blank" {
        doenet r#"<round name="r">2.6</round><text name="t">[$r.numDigits]</text>"#;
        expect { "t.value" = "[＿]" }
    }

    // A number of places or digits that isn't whole is rounded to the
    // nearest one, over a number, math and a value alike (#4231).
    case "places that are not whole are rounded" {
        doenet r#"<number name="n">1.5</number><round name="a" numDecimals="1.5">3.14159</round>
                  <round name="b" numDecimals="$n">3.14159</round><round name="c" numDecimals="1.5">3.14159x</round>
                  <round name="d" numDigits="2.6">3.14159</round><round name="e" numDecimals="1.4">3.14159</round>
                  <text name="t">$c</text>"#;
        expect { "a.value" = 3.14, "b.value" = 3.14, "t.value" = "3.14 x", "d.value" = 3.14, "e.value" = 3.1 }
    }
}
