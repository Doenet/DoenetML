//! `<piecewiseFunction>`: the first piece whose domain holds `x`, as the
//! current core evaluates and draws it (`piecewisefunction.test.ts`).

use crate::spec;

spec! {
    piecewise_function;

    // Evaluated in its own variable, its first piece's, and on its own
    // domain, as the current core's.
    case "an evaluate of one whose pieces are in t, and outside its domain" {
        doenet r#"<piecewiseFunction name="p">
                    <function variables="t" domain="(-Infinity,0)">t^2</function>
                    <function variables="u" domain="[0,Infinity)">u+1</function>
                  </piecewiseFunction>
                  <piecewiseFunction name="d" domain="(-5,5)"><function>x^2</function></piecewiseFunction>
                  <evaluate name="e1" function="$p" input="-2"/>
                  <evaluate name="e2" function="$p" input="3"/>
                  <evaluate name="e3" function="$d" input="7"/>
                  <evaluate name="e4" function="$d" input="2"/>
                  <text name="o">$e1 $e2 $e3 $e4</text>"#;
        expect { "o.value" = "4 4 ＿ 4" }
    }

    case "a step: each piece on its domain, the last everywhere else" {
        doenet r#"<graph xMin="-2" xMax="2">
                    <piecewiseFunction name="f">
                      <function domain="(0, Infinity)">1</function>
                      <function>0</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect {
            "f.domainMin" = f64::NEG_INFINITY, "f.domainMax" = f64::INFINITY,
            "f.xmin" = -2.4, "f.xmax" = 2.4, "f.samples" = 0,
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
        doenet r#"<graph xMin="8" xMax="12">
                    <piecewiseFunction name="f">
                      <function domain="(s, t)">x</function>
                      <function domain="[8, 10]">x^2</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.domainMin" = 8, "f.domainMax" = 10, "f.samples" = 64 }
    }

    case "its own domain cuts its pieces" {
        doenet r#"<graph xMin="-5" xMax="5">
                    <piecewiseFunction name="f" domain="[1, 3]">
                      <function>x</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.xmin" = 1, "f.xmax" = 3, "f.samples" = 1 }
    }

    case "pieces in variables of their own" {
        doenet r#"<graph xMin="-1" xMax="1">
                    <piecewiseFunction name="f">
                      <function variables="t" domain="[-1, 0)">t + 5</function>
                      <function variables="u">u^2</function>
                    </piecewiseFunction>
                  </graph>"#;
        expect { "f.samples" = 1.44 }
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

    // An evaluation at an input is the value of the piece whose domain
    // holds it, a number, as the current core's (`symbolic` false), and
    // missing where no piece's does (CORE-REQUESTS 155).
    case "an evaluation is the number of the piece at the input" {
        doenet r#"<piecewiseFunction name="f">
                    <function domain="(-infinity,-5)">x</function>
                    <function domain="[-5,3)">1/4 x^2</function>
                    <function domain="[3,4]">9/4</function>
                  </piecewiseFunction>
                  <math name="a">$$f(-8)</math><math name="b">$$f(1)</math>
                  <number name="c">$$f(5)</number><evaluate name="d" function="$f" input="3"/>"#;
        expect { "a.value" = -8, "b.value" = 0.25, "c.value" = crate::program::MISSING, "d.value" = 2.25 }
    }

    // How it evaluates, its variables and label, as the current core's
    // (#2866): one input, its first piece's outputs, numerical unless
    // written symbolic; `variable` names its variable as `variables` does.
    case "it says how it evaluates, its variables and its label" {
        doenet r#"<piecewiseFunction name="f" variable="t"><function variables="t" domain="(-Infinity,0]">t^2</function><function>2</function></piecewiseFunction>
                  <piecewiseFunction name="g" symbolic="false"><label>G</label><function>(x, 1)</function></piecewiseFunction>
                  <piecewiseFunction name="e"/>
                  <text name="p">$f.variables|$f.numInputs|$f.numOutputs|$f.symbolic|$g.variables[1]|$g.numOutputs|$g.symbolic|$g.label|$e.numOutputs</text>"#;
        expect { "p.value" = "t|1|1|false|x|2|false|G|1" }
    }

    // A piece interpolated through points is evaluated on its domain, as
    // the current core's; its formula, which can't write the piece, is
    // the blank, and it has no extrema (#3163).
    case "a piece interpolated through points is evaluated on its domain" {
        doenet r#"<piecewiseFunction name="h"><function through="(0,0) (1,1) (2,0)" domain="(-2,2)"/><function>x^2</function></piecewiseFunction>
                  <text name="o">$$h(-1.5) $$h(0.5) $$h(3) $$h(-2)|<evaluate function="$h" input="1.5"/>|$h.formula|$h.numMaxima</text>"#;
        expect { "o.value" = "-3 0.75 9 4|0.75|＿|0" }
    }

    // Its yScale, which the current core's reads only where a function is
    // made through points, is read back (#2866).
    case "a yScale is read back" {
        doenet r#"<piecewiseFunction name="c" yScale="3"><function>x^2</function></piecewiseFunction>
                  <text name="p">$c.yScale $$c(2)</text>"#;
        expect { "p.value" = "3 4" }
    }

    // Its simplify and expand, read back, change no value of it, as in
    // the current core.
    case "simplify and expand change no value of it" {
        doenet r#"<piecewiseFunction name="c" simplify="none" expand><function>x(x+1)</function></piecewiseFunction>
                  <text name="p">$c.simplify $c.expand $$c(2)</text>"#;
        expect { "p.value" = "none true 6" }
    }
}
