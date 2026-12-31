//! `<fractionInput>`: its owned numerator and denominator inputs and the
//! fraction they make, typing into a box, and the fraction input bound to
//! a value or as an answer's input, as the current core's
//! `fractioninput.test.ts`.

use crate::spec;

spec! {
    fraction_input;

    // The least width of each box, a whole number of pixels from 0
    // (#2996).
    case "minComponentWidth is a size, 20px by default, and a negative one an error read as not written" {
        doenet r#"<fractionInput name="f"/><fractionInput name="g" minComponentWidth="40.4"/>
                  <fractionInput name="h" minComponentWidth="-3"/>"#;
        diagnostics ["cells-bad-size"]
        expect { "f.minComponentWidth" = "20px", "g.minComponentWidth" = "40.4px", "h.minComponentWidth" = "20px" }
    }

    case "the prefills make the fraction" {
        doenet r#"<fractionInput name="fi" prefillNumerator="6" prefillDenominator="4"/>
                  <number name="n">$fi + 1</number>"#;
        expect { "fi.value" = 1.5, "n.value" = 2.5 }
    }

    // Blank inputs make a blank fraction, whose value is missing: a number
    // cannot hold a blank (VALUES-2.3, ADR 0046).
    case "with no prefill the fraction is blank" {
        doenet r#"<fractionInput name="fi"/>"#;
        expect { "fi.value" = crate::program::MISSING, "fi.expr" = "＿" }
    }

    case "one blank box shows in the fraction" {
        doenet r#"<fractionInput name="fi" prefillNumerator="2"/>"#;
        expect { "fi.expr" = "2/＿" }
    }

    // `fi[1]` is the numerator's box, `fi[2]` the denominator's.
    case "typing into its boxes makes the fraction" {
        doenet r#"<fractionInput name="fi"/>
                  <math extend="$fi.numerator" name="num"/> <math extend="$fi.denominator" name="den"/>"#;
        request { "fi[1].expr" = "2" }
        request { "fi[2].expr" = "3" }
        expect {
            "fi.numerator" = "2", "fi.denominator" = "3", "fi.expr" = "2/3",
            "fi.value" = 2.0 / 3.0, "num.expr" = "2", "den.expr" = "3",
        }
        request { "fi[1].expr" = "x+1" }
        expect { "fi.expr" = "(x + 1)/3", "fi.value" = f64::NAN }
    }

    case "the prefills start each box" {
        doenet r#"<fractionInput name="fi" prefillNumerator="5" prefillDenominator="x"/>"#;
        expect { "fi.numerator" = "5", "fi.denominator" = "x", "fi.expr" = "5/x" }
    }

    case "it is an answer's input" {
        doenet r#"<answer name="ans"><fractionInput name="fi"/><award><math>2/3</math></award></answer>"#;
        request { "fi[1].expr" = "2" }
        request { "fi[2].expr" = "3" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1 }
        request { "fi[1].expr" = "1" }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0 }
    }

    // Each box is its numerator or denominator as the current core splits
    // it, a negated fraction's sign in the numerator; not a fraction, over
    // 1. Typing into a box writes the value with that part replaced.
    case "bound to a value, its boxes split it" {
        doenet r#"<math name="src">2/3</math><fractionInput name="fi" bindValueTo="$src"/>
                  <math name="neg">-2/3</math><fractionInput name="fn" bindValueTo="$neg"/>
                  <mathInput name="mi" prefill="x"/><fractionInput name="fm">$mi</fractionInput>"#;
        expect {
            "fi.numerator" = "2", "fi.denominator" = "3", "fn.numerator" = "-2",
            "fn.expr" = "-2/3", "fm.expr" = "x/1",
        }
        request { "fi[2].expr" = "5" }
        expect { "src.expr" = "2/5" }
        request { "fn[2].expr" = "7" }
        expect { "neg.expr" = "-2/7" }
        request { "fm[1].expr" = "y" }
        expect { "mi.expr" = "y/1" }
    }

    // A number cell holds no expression to write.
    case "bound to a number, it shows it over 1" {
        doenet r#"<math name="five">5</math><fractionInput name="f5" bindValueTo="$five"/>"#;
        expect { "f5.expr" = "5/1" }
        // A box's change makes it a fraction, `5/2` (#5246).
        request { "f5[2].expr" = "2" }
        expect { "f5.expr" = "5/2", "f5.denominator" = "2" }
    }

    // An element child binds it as a reference to the element would
    // (ADR 0113, PLACEMENT-1.1), and a box typed into writes through it.
    case "a math child binds it as a reference does" {
        doenet r#"<fractionInput name="fi"><math name="m">2/3</math></fractionInput>"#;
        expect { "fi.numerator" = "2", "fi.denominator" = "3" }
        request { "fi[2].expr" = "5" }
        expect { "m.expr" = "2/5" }
    }

    // Each box follows its own prefill until an entry in it
    // (INTERACTION-1.2, #3649).
    case "prefills with references are followed until an entry" {
        doenet r#"<mathInput name="m" prefill="2"/>
                  <fractionInput name="f" prefillNumerator="$m" prefillDenominator="$m+y"/>"#;
        expect { "f.expr" = "2/(2 + y)" }
        request { "m.expr" = "5" }
        expect { "f.expr" = "5/(5 + y)" }
        request { "f[1].expr" = "7" }
        expect { "m.expr" = "5", "f.expr" = "7/(5 + y)" }
        request { "m.expr" = "3" }
        expect { "f.expr" = "7/(3 + y)" }
    }
}
