//! `<piecewiseFunction>`: the first piece whose domain holds `x`, as the
//! current core evaluates and draws it (`piecewisefunction.test.ts`).

use crate::spec;

spec! {
    piecewise_function;

    case "a step: each piece on its domain, the last everywhere else" {
        doenet r#"<graph xmin="-2" xmax="2">
                    <piecewiseFunction name="f">
                      <function domain="(0, Infinity)">1</function>
                      <function>0</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect {
            "f.domainMin" = f64::NEG_INFINITY, "f.domainMax" = f64::INFINITY,
            "f.xmin" = -2, "f.xmax" = 2, "f.samples" = 0,
        }
    }

    case "its domain is its pieces' hull, closed where one closes it" {
        doenet r#"<graph>
                    <piecewiseFunction name="f">
                      <function domain="(0, 1]">x</function>
                      <function domain="[-3, 0]">x^2</function>
                      <function domain="(1, 4)">2</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect {
            "f.domainMin" = -3, "f.domainMax" = 4,
            "f.domainMinClosed" = 1, "f.domainMaxClosed" = 0,
            "f.xmin" = -3, "f.xmax" = 4, "f.samples" = 9,
        }
    }

    case "a piece whose domain is no number is left out" {
        doenet r#"<graph xmin="8" xmax="12">
                    <piecewiseFunction name="f">
                      <function domain="(s, t)">x</function>
                      <function domain="[8, 10]">x^2</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.domainMin" = 8, "f.domainMax" = 10, "f.samples" = 64 }
    }

    case "its own domain cuts its pieces" {
        doenet r#"<graph xmin="-5" xmax="5">
                    <piecewiseFunction name="f" domain="[1, 3]">
                      <function>x</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.xmin" = 1, "f.xmax" = 3, "f.samples" = 1 }
    }

    case "pieces in variables of their own" {
        doenet r#"<graph xmin="-1" xmax="1">
                    <piecewiseFunction name="f">
                      <function variables="t" domain="[-1, 0)">t + 5</function>
                      <function variables="u">u^2</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.samples" = 4 }
    }

    case "its formula is its pieces as cases, in its variable (ADR 0104)" {
        doenet r#"<graph>
                    <piecewiseFunction name="f" variables="t">
                      <function domain="(0, Infinity)">x</function>
                      <function variables="u">2 - u</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.expr" = "piecewise((t, t > 0), (2 - t, true))" }
    }

    case "a math reads its formula" {
        doenet r#"<graph><piecewiseFunction name="f"><function>x</function></piecewiseFunction></graph>
                  <math name="m">$f + 1</math>"#;
        expect { "m.expr" = "x + 1" }
    }

    case "its extrema: its pieces' and its corners' (ADR 0061)" {
        doenet r#"<piecewiseFunction name="f">
                    <function domain="(-Infinity, 0)">-x</function>
                    <function domain="[0, 2]">x^2-2x</function>
                    <function domain="(2, Infinity)">x-2</function>
                  </piecewiseFunction>"#;
        // At 0 it falls through, from the left and to the right: no maximum.
        expect { "f.minima" = "(1, -1)", "f.maxima" = "", "f.globalMinimum" = "(1, -1)" }
    }

    case "math reads its formula, and a copy is one" {
        doenet r#"<piecewiseFunction name="f">
                    <function domain="(0,Infinity)">x</function>
                    <function>0</function>
                  </piecewiseFunction>
                  <math name="m">$f</math>
                  <piecewiseFunction name="g" extend="$f"/>"#;
        expect {
            "f.expr" = "piecewise((x, x > 0), (0, true))",
            "m.expr" = "piecewise((x, x > 0), (0, true))",
            "g.expr" = "piecewise((x, x > 0), (0, true))",
        }
    }
}
