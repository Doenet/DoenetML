//! `<odeSystem>`: its numerical solution and its LaTeX, as the current
//! core's (`odesystem.test.ts`).

use crate::spec;

spec! {
    ode_system;

    case "1D linear system: the solution follows its parameter and initial condition" {
        doenet r#"<mathInput name="a" prefill="1"/>
                  <mathInput name="ic" prefill="1"/>
                  <odeSystem name="ode" initialConditions="$ic">
                    <rightHandSide simplify="full">$a x</rightHandSide>
                  </odeSystem>
                  <function extend="$ode.numericalSolution" name="f" />
                  <evaluate name="e0" function="$f" input="0" />
                  <evaluate name="e1" function="$f" input="1" />
                  <evaluate name="e3" function="$f" input="3" />
                  <evaluate name="e5" function="$f" input="5" />
                  <boolean name="ok1">abs($e1 - $ic e^($a)) < 10^(-6) max(1, abs($ic e^($a)))</boolean>
                  <boolean name="ok3">abs($e3 - $ic e^(3 $a)) < 10^(-6) max(1, abs($ic e^(3 $a)))</boolean>
                  <boolean name="ok5">abs($e5 - $ic e^(5 $a)) < 10^(-6) max(1, abs($ic e^(5 $a)))</boolean>"#;
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  x\notag\\x(0) &= 1\notag",
            "e0.value" = 1, "ok1.value" = 1, "ok3.value" = 1, "ok5.value" = 1,
            "ode.numDimensions" = 1,
        }
        request { "ic.expr" = "3" }
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  x\notag\\x(0) &= 3\notag",
            "e0.value" = 3, "ok1.value" = 1, "ok3.value" = 1, "ok5.value" = 1,
        }
        request { "a.expr" = "-2" }
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  -2 x\notag\\x(0) &= 3\notag",
            "ok1.value" = 1, "ok3.value" = 1, "ok5.value" = 1,
        }
        request { "ic.expr" = "0" }
        expect { "e0.value" = 0, "ok5.value" = 1 }
    }

    case "max iterations and chunk size decide how far it reaches" {
        doenet r#"<mathInput name="T" prefill="10"/>
                  <mathInput name="maxIter" prefill="1000"/>
                  <mathInput name="chunkSize" prefill="10"/>
                  <odeSystem name="ode" initialConditions="1" maxIterations="$maxIter" chunkSize="$chunkSize">
                    <rightHandSide>x</rightHandSide>
                  </odeSystem>
                  <evaluate name="fT" function="$ode.numericalSolution" input="$T" />
                  <boolean name="ok">abs($fT - e^$T) < 10^(-6) e^$T</boolean>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect { "ok.value" = 1 }
        request { "T.expr" = "20" }
        expect { "ok.value" = 0, "fT.value" = f64::NAN }
        request { "maxIter.expr" = "2000" }
        expect { "ok.value" = 1 }
        request { "maxIter.expr" = "1000" }
        expect { "ok.value" = 0 }
        request { "chunkSize.expr" = "1" }
        expect { "ok.value" = 1 }
    }

    case "variables: the solution is missing past t0 while they are not distinct symbols" {
        doenet r#"<mathInput name="iVar" prefill="t"/>
                  <mathInput name="dVar" prefill="x"/>
                  <odeSystem name="ode" initialConditions="1" independentVariable="$iVar" variables="$dVar">
                    <rightHandSide>$dVar</rightHandSide>
                  </odeSystem>
                  <function extend="$ode.numericalSolution" name="f" />
                  <evaluate name="e0" function="$f" input="0" />
                  <evaluate name="e2" function="$f" input="2" />
                  <boolean name="ok">abs($e2 - e^2) < 10^(-5)</boolean>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  x\notag\\x(0) &= 1\notag",
            "e0.value" = 1, "ok.value" = 1,
        }
        request { "iVar.expr" = "s" }
        expect {
            "ode.latex" = r"\frac{dx}{ds} &=  x\notag\\x(0) &= 1\notag",
            "ok.value" = 1,
        }
        request { "iVar.expr" = "1" }
        expect { "e0.value" = 1, "e2.value" = f64::NAN }
        request { "iVar.expr" = "v" }
        expect { "ok.value" = 1 }
        request { "dVar.expr" = "v" }
        expect { "e0.value" = 1, "e2.value" = f64::NAN }
        request { "dVar.expr" = "v_1" }
        expect {
            "ode.latex" = r"\frac{dv_{1}}{dv} &=  v_{1}\notag\\v_{1}(0) &= 1\notag",
            "ok.value" = 1,
        }
        request { "dVar.expr" = "ab" }
        expect { "e0.value" = 1, "e2.value" = f64::NAN }
    }

    case "display digits round its LaTeX" {
        doenet r#"<mathInput name="digits" prefill="10"/>
                  <odeSystem name="ode" displayDigits="$digits" initialConditions="9.87654321987654321">
                    <rightHandSide>0.123456789123456789x</rightHandSide>
                  </odeSystem>"#;
        // Read from an input: an info at load (#3494).
        diagnostics["cells-setting-default"]
        expect { "ode.latex" = r"\frac{dx}{dt} &=  0.1234567891 x\notag\\x(0) &= 9.87654322\notag" }
        request { "digits.value" = 2 }
        expect { "ode.latex" = r"\frac{dx}{dt} &=  0.12 x\notag\\x(0) &= 9.9\notag" }
    }

    case "an initial time of its own" {
        doenet r#"<mathInput name="t0" prefill="0"/>
                  <odeSystem name="ode" initialConditions="1" initialIndependentVariableValue="$t0">
                    <rightHandSide>x</rightHandSide>
                  </odeSystem>
                  <math name="t3">$t0 + 3</math>
                  <math name="tm">$t0 - 1</math>
                  <evaluate name="after" function="$ode.numericalSolution" input="$t3" />
                  <evaluate name="before" function="$ode.numericalSolution" input="$tm" />
                  <boolean name="ok">abs($after - e^3) < 10^(-6) e^3</boolean>"#;
        diagnostics["cells-setting-default"]
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  x\notag\\x(0) &= 1\notag",
            "ode.initialIndependentVariableValue" = 0, "ok.value" = 1,
            "before.value" = f64::NAN,
        }
        request { "t0.expr" = "-5" }
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  x\notag\\x(-5) &= 1\notag",
            "ode.initialIndependentVariableValue" = -5, "ok.value" = 1,
        }
    }

    case "hideInitialCondition leaves the initial conditions out of its LaTeX" {
        doenet r#"<booleanInput name="showic" prefill="true"/>
                  <odeSystem name="ode" initialConditions="1" hideInitialCondition="!$showic">
                    <rightHandSide>x</rightHandSide>
                  </odeSystem>
                  <odeSystem name="ode2" hideInitialCondition>
                    <rightHandSide>x</rightHandSide>
                  </odeSystem>"#;
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  x\notag\\x(0) &= 1\notag",
            "ode2.latex" = r"\frac{dx}{dt} &=  x\notag",
        }
        request { "showic.value" = 0 }
        expect { "ode.latex" = r"\frac{dx}{dt} &=  x\notag" }
    }

    case "2D linear system: functions of its solutions" {
        doenet r#"<mathInput name="ic1" prefill="1"/>
                  <mathInput name="ic2" prefill="3"/>
                  <odeSystem name="ode" initialConditions="$ic1 $ic2">
                    <rightHandSide>-0.2y</rightHandSide>
                    <rightHandSide>0.1x + 0.3y</rightHandSide>
                  </odeSystem>
                  <graph>
                    <function extend="$ode.numericalSolutions[1]" name="f1" />
                    <function extend="$ode.numericalSolutions[2]" name="f2" />
                  </graph>
                  <evaluate name="x4" function="$f1" input="4" />
                  <evaluate name="y4" function="$f2" input="4" />
                  <evaluate name="y4b" function="$ode.numericalSolution2" input="4" />
                  <boolean name="ok">abs($x4 - (8 e^0.4 - 7 e^0.8)) < 10^(-5)
                    and abs($y4 - (-4 e^0.4 + 7 e^0.8)) < 10^(-5)</boolean>
                  <boolean name="ok2">abs($y4b - (-4 e^0.4 + 7 e^0.8)) < 10^(-5)</boolean>"#;
        // An entry read by its deprecated name (PROPERTIES-1.5, #3448).
        diagnostics["cells-entry-name"]
        expect {
            "ode.latex" = r"\frac{dx}{dt} &=  -0.2 y\notag\\\frac{dy}{dt} &=  0.1 x + 0.3 y\notag\\x(0) &= 1\notag\\y(0) &= 3\notag",
            "ok.value" = 1, "ok2.value" = 1, "ode.numDimensions" = 2,
        }
        request { "ic1.expr" = "3", "ic2.expr" = "-1" }
        expect { "ok.value" = 0 }
    }

    case "more than three equations: x_1, x_2, ... where variables names none" {
        doenet r#"<odeSystem name="ode" initialConditions="a b c d" variables="j k">
                    <rightHandSide>q</rightHandSide>
                    <rightHandSide>r</rightHandSide>
                    <rightHandSide>s</rightHandSide>
                    <rightHandSide>u</rightHandSide>
                  </odeSystem>"#;
        expect {
            "ode.latex" = r"\frac{dj}{dt} &=  q\notag\\\frac{dk}{dt} &=  r\notag\\\frac{dx_{3}}{dt} &=  s\notag\\\frac{dx_{4}}{dt} &=  u\notag\\j(0) &= a\notag\\k(0) &= b\notag\\x_{3}(0) &= c\notag\\x_{4}(0) &= d\notag",
        }
    }

    case "its right-hand sides and initial conditions, copied" {
        doenet r#"<odeSystem name="ode" initialConditions="c 3">
                    <rightHandSide>a*x*y+z</rightHandSide>
                    <rightHandSide>x/y</rightHandSide>
                  </odeSystem>
                  <math extend="$ode.rhs" name="rhs1" />
                  <math extend="$ode.rightHandSide" name="rhs1b" />
                  <math extend="$ode.rhss[2]" name="rhs2" />
                  <math extend="$ode.initialCondition" name="ic1" />
                  <math extend="$ode.initialConditions[2]" name="ic2" />
                  <odeSystem name="odeswap" initialConditions="$(ode.initialConditions)">
                    <rightHandSide>$ode.rhss[2]</rightHandSide>
                    <rightHandSide>$ode.rhs</rightHandSide>
                  </odeSystem>"#;
        expect {
            "rhs1.expr" = "a x y + z", "rhs1b.expr" = "a x y + z", "rhs2.expr" = "x/y",
            "ic1.expr" = "c", "ic2.expr" = "3",
            "odeswap.latex" = r"\frac{dx}{dt} &=  \frac{x}{y}\notag\\\frac{dy}{dt} &=  a x y + z\notag\\x(0) &= c\notag\\y(0) &= 3\notag",
        }
    }

    case "a number right-hand side" {
        doenet r#"<odeSystem name="ode" initialConditions="2">
                    <rightHandSide>3</rightHandSide>
                  </odeSystem>
                  <evaluate name="v" function="$ode.numericalSolution" input="1" />
                  <boolean name="ok">abs($v - 5) < 10^(-9)</boolean>"#;
        expect { "ode.latex" = r"\frac{dx}{dt} &=  3\notag\\x(0) &= 2\notag", "ok.value" = 1 }
    }

    case "warnings: a variable that is the independent variable, two the same" {
        doenet r#"<odeSystem name="o1" variables="y" independentVariable="y">
                    <rightHandSide>5y</rightHandSide>
                  </odeSystem>
                  <odeSystem name="o2" variables="x x">
                    <rightHandSide>5x</rightHandSide>
                    <rightHandSide>3x</rightHandSide>
                  </odeSystem>"#;
        diagnostics["doenet-w0045", "doenet-w0046"]
    }

    // With no `<rightHandSide>` it shows nothing, with a warning
    // (odeSystem.no-equation, #5592); a copy takes its referent's.
    case "one with no right-hand side warns" {
        doenet r#"<odeSystem name="a"/><odeSystem name="b" variables="x" initialConditions="1"/>
                  <odeSystem name="o"><rightHandSide>x</rightHandSide></odeSystem><odeSystem name="c" extend="$o"/>"#;
        diagnostics["cells-ode-no-equation", "cells-ode-no-equation"]
    }

    // A missing initial condition shows as a blank (VALUES-1.2, #5560).
    case "an initial condition from an empty input shows a blank" {
        doenet r#"<mathInput name="ic"/>
                  <odeSystem name="ode" initialConditions="$ic"><rightHandSide>x</rightHandSide></odeSystem>"#;
        expect { "ode.latex" = "\\frac{dx}{dt} &=  x\\notag\\\\x(0) &= \u{ff3f}\\notag" }
    }

    // A chunkSize, a tolerance or a maxIterations that is no number is an
    // error at the attribute, read as not written (DIAGNOSTICS-2.8, #5571).
    case "a limit that is no number is read as not written" {
        doenet r#"<odeSystem name="c" initialConditions="1" chunkSize="x"><rightHandSide>x</rightHandSide></odeSystem>
                  <odeSystem name="m" initialConditions="1" maxIterations="x"><rightHandSide>x</rightHandSide></odeSystem>
                  <odeSystem name="t" initialConditions="1" tolerance="x"><rightHandSide>x</rightHandSide></odeSystem>
                  <text name="s">$$(c.numericalSolution)(1) $$(m.numericalSolution)(1) $$(t.numericalSolution)(1)</text>"#;
        diagnostics["doenet-i0051", "doenet-i0051", "doenet-i0051"]
        expect { "s.value" = "2.72 2.72 2.72" }
    }

    // avoidScientificNotation writes its numbers out (INHERITANCE-1.8,
    // #5537).
    case "avoidScientificNotation writes a large and a small number out" {
        doenet r#"<odeSystem name="b" initialConditions="0.000000000007" avoidScientificNotation><rightHandSide>2000000000000000000000x</rightHandSide></odeSystem>"#;
        expect { "b.latex" = "\\frac{dx}{dt} &=  2000000000000000000000 x\\notag\\\\x(0) &= 0.000000000007\\notag" }
    }

    // An independent variable that is no variable is an error, read as not
    // written (DIAGNOSTICS-2.8, #5537).
    case "an independent variable that is an expression is read as not written" {
        doenet r#"<odeSystem name="a" hideInitialCondition variables="y" independentVariable="sin(x)"><rightHandSide>5y</rightHandSide></odeSystem>"#;
        diagnostics["doenet-w0017"]
        expect { "a.latex" = "\\frac{dy}{dt} &=  5 y\\notag" }
    }

    // A value of its solution takes its display settings (PROPERTIES-1.1,
    // #5537).
    case "a value of its solution takes its displayDigits" {
        doenet r#"<odeSystem name="ode" displayDigits="5" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
                  <text name="s">$$(ode.numericalSolution)(1) $$ode.numericalSolutions[1](1)</text>"#;
        expect { "s.value" = "2.7183 2.7183" }
    }

    // One solution is one function, with no entries (DIAGNOSTICS-2.7,
    // NAMES-1.3, #5537).
    case "an index into a solution names nothing" {
        doenet r#"<odeSystem name="ode" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
                  <text name="s">$ode.numericalSolution[2]</text><text name="t">$ode.numericalSolutions[1][2]</text>
                  <text name="u">$$ode.numericalSolutions[1](1)</text>"#;
        diagnostics["cells-no-entry", "cells-path-too-deep"]
        expect { "u.value" = "2.72" }
    }

    // Blank while what it is computed from is (VALUES-2.3, #5590): a blank
    // right-hand side away from the start, a blank initial condition or
    // start everywhere; a blank maxIterations is read as not written.
    case "a blank input gives a blank solution" {
        doenet r#"<mathInput name="a"/><mathInput name="ic" prefill="1"/><mathInput name="mi" prefill="1000"/>
                  <odeSystem name="ode" initialConditions="$ic" maxIterations="$mi"><rightHandSide>$a x</rightHandSide></odeSystem>
                  <text name="s">$$(ode.numericalSolution)(0) $$(ode.numericalSolution)(1)</text>"#;
        diagnostics["cells-setting-default"]
        expect { "s.value" = "1 \u{ff3f}" }
        request { "a.expr" = "1" }
        expect { "s.value" = "1 2.72" }
        request { "a.expr" = "q" }
        expect { "s.value" = "1 NaN" }
        request { "a.expr" = "1", "mi.expr" = "" }
        expect { "s.value" = "1 2.72" }
        request { "ic.expr" = "" }
        expect { "s.value" = "\u{ff3f} \u{ff3f}" }
    }
}
