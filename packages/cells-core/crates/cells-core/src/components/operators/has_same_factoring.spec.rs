//! `<hasSameFactoring>` (`factoring.test.ts`): whether two maths are
//! factored the same way.

use crate::spec;

spec! {
    has_same_factoring;

    case "the factoring of x^2 - 1, by each mode" {
        doenet r#"<math name="poly">(x-1)(x+1)</math>
                  <mathInput name="resp" prefill="x^2-1"/>
                  <hasSameFactoring name="d">$resp $poly</hasSameFactoring>
                  <hasSameFactoring name="rd" restrictDivision>$resp $poly</hasSameFactoring>
                  <hasSameFactoring name="mm" monomialFactorMustMatch>$resp $poly</hasSameFactoring>
                  <hasSameFactoring name="sd" allowOnlySignDifferences>$resp $poly</hasSameFactoring>"#;
        expect { "d.value" = 0, "rd.value" = 0, "mm.value" = 0, "sd.value" = 0 }
        request { "resp.expr" = "(x-1)(x+1)" }
        expect { "d.value" = 1, "rd.value" = 1, "mm.value" = 1, "sd.value" = 1 }
        request { "resp.expr" = "(1-x)(x+1)" }
        expect { "d.value" = 0, "rd.value" = 0, "mm.value" = 0, "sd.value" = 0 }
        request { "resp.expr" = "-(1-x)(x+1)" }
        expect { "d.value" = 1, "rd.value" = 1, "mm.value" = 1, "sd.value" = 1 }
        request { "resp.expr" = "(x^2-1)x/x" }
        expect { "d.value" = 0, "rd.value" = 0, "mm.value" = 0, "sd.value" = 0 }
        request { "resp.expr" = "(2x-2)(x+1)/2" }
        expect { "d.value" = 1, "rd.value" = 0, "mm.value" = 0, "sd.value" = 0 }
        request { "resp.expr" = "(2x-2)(x+1)(1/2)" }
        expect { "d.value" = 1, "rd.value" = 1, "mm.value" = 0, "sd.value" = 0 }
        request { "resp.expr" = "(x/3-1/3)(3x+3)" }
        expect { "d.value" = 1, "rd.value" = 1, "mm.value" = 1, "sd.value" = 0 }
    }

    case "text is split as a list's is; anything but two maths is false" {
        doenet r#"<mathInput name="mi" prefill="(y-2)(y+2)"/>
                  <hasSameFactoring name="h" variable="y">$mi y^2-4</hasSameFactoring>
                  <hasSameFactoring name="t">(x-2)(x+2)</hasSameFactoring>
                  <hasSameFactoring name="s">(x-1)(x+1) (x+1)(x-1)</hasSameFactoring>
                  <hasSameFactoring name="c">(x-1)(x+1), x^2-1</hasSameFactoring>
                  <hasSameFactoring name="e"><math>(x+1)^2</math><math>(x+1)(1+x)</math></hasSameFactoring>"#;
        diagnostics["cells-content-needed"]
        expect { "h.value" = 0, "t.value" = 0, "s.value" = 1, "c.value" = 0, "e.value" = 1 }
    }

    case "pi, e and i are numbers, unless one is the variable" {
        doenet r#"<hasSameFactoring name="p"><math>pi(x-1)(x+1)</math><math>(x-1)(pi x+pi)</math></hasSameFactoring>
                  <hasSameFactoring name="e"><math>e(x-1)(x+1)</math><math>(x-1)(e x+e)</math></hasSameFactoring>
                  <hasSameFactoring name="i"><math>i(x-1)(x+1)</math><math>(x-1)(i x+i)</math></hasSameFactoring>
                  <hasSameFactoring name="m" monomialFactorMustMatch><math>pi(x-1)(x+1)</math><math>(x-1)(pi x+pi)</math></hasSameFactoring>
                  <hasSameFactoring name="y"><math>y(x-1)(x+1)</math><math>(x-1)(y x+y)</math></hasSameFactoring>"#;
        diagnostics []
        expect { "p.value" = 1, "e.value" = 1, "i.value" = 1, "m.value" = 0, "y.value" = 0 }
    }

    case "in an answer's condition" {
        doenet r#"<mathInput name="mi"/>
                  <answer name="a"><award><when><hasSameFactoring>$mi (x-1)(x+1)</hasSameFactoring></when></award></answer>"#;
        request { "mi.expr" = "(x+1)(x-1)" }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 1 }
        request { "mi.expr" = "x^2-1" }
        act("a", "submitAnswer")
        expect { "a.creditAchieved" = 0 }
    }

    // The allowed error in numbers where the two are compared, as the
    // current core's; the compare attributes it compares nothing by are
    // taken, changing nothing; numSignErrorsMatched, which it does, is
    // refused.
    case "it compares within an allowed error" {
        doenet r#"<hasSameFactoring name="a"><math>(x+1)(x+2.001)</math><math>(x+1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="b" allowedErrorInNumbers="0.01"><math>(x+1)(x+2.001)</math><math>(x+1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="d" allowedErrorInNumbers="0.002" allowedErrorIsAbsolute><math>(x+1)(x+2.001)</math><math>(x+1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="e" allowOnlySignDifferences allowedErrorInNumbers="0.01"><math>(1-x)(x+2.001)</math><math>(x-1)(-x-2)</math></hasSameFactoring>
                  <hasSameFactoring name="f" symbolicEquality matchBlanks><math>(x+1)(x+2)</math><math>(x+2)(x+1)</math></hasSameFactoring>"#;
        expect { "a.value" = 0, "b.value" = 1, "d.value" = 1, "e.value" = 1, "f.value" = 1 }
    }

    // The two compared first forgive exactly that many sign errors, as
    // the current core's (`equalSpecifiedSignErrors`); then the factors
    // are compared.
    case "it compares forgiving sign errors" {
        doenet r#"<hasSameFactoring name="s00" numSignErrorsMatched="0"><math>x</math><math>x</math></hasSameFactoring>
                  <hasSameFactoring name="s01" numSignErrorsMatched="0"><math>(x-1)(x+2)</math><math>(1-x)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s02" numSignErrorsMatched="0"><math>(x-1)(x+2)</math><math>(1-x)(-x-2)</math></hasSameFactoring>
                  <hasSameFactoring name="s03" numSignErrorsMatched="0"><math>(x-1)(x+2)</math><math>(x-1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s04" numSignErrorsMatched="0"><math>(x-1)(x+2)</math><math>-(x-1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s10" numSignErrorsMatched="1"><math>x</math><math>x</math></hasSameFactoring>
                  <hasSameFactoring name="s11" numSignErrorsMatched="1"><math>(x-1)(x+2)</math><math>(1-x)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s12" numSignErrorsMatched="1"><math>(x-1)(x+2)</math><math>(1-x)(-x-2)</math></hasSameFactoring>
                  <hasSameFactoring name="s13" numSignErrorsMatched="1"><math>(x-1)(x+2)</math><math>(x-1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s14" numSignErrorsMatched="1"><math>(x-1)(x+2)</math><math>-(x-1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s20" numSignErrorsMatched="2"><math>x</math><math>x</math></hasSameFactoring>
                  <hasSameFactoring name="s21" numSignErrorsMatched="2"><math>(x-1)(x+2)</math><math>(1-x)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s22" numSignErrorsMatched="2"><math>(x-1)(x+2)</math><math>(1-x)(-x-2)</math></hasSameFactoring>
                  <hasSameFactoring name="s23" numSignErrorsMatched="2"><math>(x-1)(x+2)</math><math>(x-1)(x+2)</math></hasSameFactoring>
                  <hasSameFactoring name="s24" numSignErrorsMatched="2"><math>(x-1)(x+2)</math><math>-(x-1)(x+2)</math></hasSameFactoring>"#;
        diagnostics []
        expect { "s00.value" = 1, "s01.value" = 0, "s02.value" = 1, "s03.value" = 1, "s04.value" = 0, "s10.value" = 0, "s11.value" = 1, "s12.value" = 0, "s13.value" = 0, "s14.value" = 1, "s20.value" = 1, "s21.value" = 1, "s22.value" = 1, "s23.value" = 1, "s24.value" = 1 }
    }
}
