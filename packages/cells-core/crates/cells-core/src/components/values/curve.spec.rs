//! `<function>` and `<derivative>`: a function's variable and domain
//! (ADR 0049), as the current core evaluates, samples and constrains to
//! them (`functionTag.test.ts`).

use crate::spec;

spec! {
    function;

    // A derivative by a subscripted variable, of a tuple, and of an
    // interpolated function in a subscripted variable (derivative.variables,
    // derivative.tuple, derivative.interpolated).
    case "derivatives by a subscript, of a tuple, and of an interpolated function" {
        doenet r#"<setup><function name="g" variables="x_1 x_2 x_3">sin(x_1+x_2^2)x_3</function><derivative name="d5" derivVariable="x_2">$g</derivative>
          <function name="tf">(sin(x), cos(x))</function><derivative name="dt">$tf</derivative><derivative name="dt2"><math>(x^2, x^3)</math></derivative>
          <function name="h" variable="x_1" minima="(3,4)"/><derivative name="dh">$h</derivative></setup>
          <text name="u">[$d5.formula] [$dt.formula] [$$dt(0)] [$$dt2(2)] [$$dh(1)] [$$h(1)]</text>"#;
        expect { "u.value" = "[2 x₂ x₃ cos(x₂² + x₁)] [(cos(x), -sin(x))] [(1, 0)] [(4, 12)] [-4] [8]" }
    }

    case "a closed domain: missing outside it, given at its ends" {
        doenet r#"<function name="f" domain="[-4, 7]">x^2</function>
                  <evaluate forceNumeric name="a" function="$f" input="-4"/>
                  <evaluate forceNumeric name="b" function="$f" input="7"/>
                  <evaluate forceNumeric name="c" function="$f" input="7.5"/>
                  <evaluate forceNumeric name="d" function="$f" input="2"/>"#;
        expect {
            "f.domainMin" = -4, "f.domainMax" = 7,
            "f.domainMinClosed" = 1, "f.domainMaxClosed" = 1,
            "a.value" = 16, "b.value" = 49, "c.value" = crate::program::MISSING, "d.value" = 4,
        }
    }

    case "an open domain: missing at its ends" {
        doenet r#"<function name="f" domain="(-4, 7)">x^2</function>
                  <evaluate forceNumeric name="a" function="$f" input="-4"/>
                  <evaluate forceNumeric name="b" function="$f" input="6.5"/>"#;
        expect { "f.domainMinClosed" = 0, "a.value" = crate::program::MISSING, "b.value" = 42.25 }
    }

    case "an infinite end, written as a word" {
        doenet r#"<function name="f" domain="(-Infinity, 0]">x+1</function>
                  <evaluate forceNumeric name="a" function="$f" input="-1000"/>
                  <evaluate forceNumeric name="b" function="$f" input="0.5"/>"#;
        expect { "f.domainMin" = f64::NEG_INFINITY, "a.value" = -999, "b.value" = crate::program::MISSING }
    }

    case "an endpoint that is no number is no bound" {
        doenet r#"<function name="f" domain="[a, 3]">x</function>
                  <evaluate forceNumeric name="a" function="$f" input="-100"/>
                  <evaluate forceNumeric name="b" function="$f" input="4"/>"#;
        expect { "a.value" = -100, "b.value" = crate::program::MISSING }
    }

    case "an endpoint written as constant math is its value" {
        doenet r#"<function name="f" domain="(-sqrt(2), sqrt(10))">x</function>
                  <evaluate forceNumeric name="a" function="$f" input="3"/>
                  <evaluate forceNumeric name="b" function="$f" input="3.2"/>"#;
        expect {
            "f.domainMin" = -std::f64::consts::SQRT_2, "f.domainMax" = 10f64.sqrt(),
            "a.value" = 3, "b.value" = crate::program::MISSING,
        }
    }

    case "an endpoint that follows an input" {
        doenet r#"<numberInput name="n" value="1"/>
                  <function name="f" domain="[0, $n]">x</function>
                  <evaluate forceNumeric name="a" function="$f" input="2"/>"#;
        // A domain a reader changes is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "f.domainMax" = 1, "a.value" = crate::program::MISSING }
        request { "n.value" = 3 }
        expect { "f.domainMax" = 3, "a.value" = 2 }
    }

    case "no domain: the whole line, open at its infinite ends" {
        doenet r#"<function name="f">x^2</function>
                  <evaluate forceNumeric name="a" function="$f" input="-1000"/>"#;
        expect {
            "f.domainMin" = f64::NEG_INFINITY, "f.domainMax" = f64::INFINITY,
            "f.domainMinClosed" = 0, "a.value" = 1000000,
        }
    }

    case "a domain that is not one interval is an error at domain, and ignored" {
        doenet r#"<function name="f" domain="(-1,2) (0,3)">x</function>
                  <evaluate forceNumeric name="a" function="$f" input="5"/>"#;
        diagnostics["doenet-w0039"]
        expect { "f.domainMin" = f64::NEG_INFINITY, "a.value" = 5 }
    }

    case "a variable of its own" {
        doenet r#"<function name="f" variables="q">q^2 + 1</function>
                  <evaluate forceNumeric name="a" function="$f" input="3"/>
                  <derivative name="df">$f</derivative>
                  <evaluate forceNumeric name="b" function="$df" input="3"/>"#;
        expect { "a.value" = 10, "b.value" = 6 }
    }

    case "a derivative keeps its function's domain" {
        doenet r#"<function name="f" domain="[0, 2]">x^3</function>
                  <derivative name="df">$f</derivative>
                  <evaluate forceNumeric name="a" function="$df" input="1"/>
                  <evaluate forceNumeric name="b" function="$df" input="3"/>"#;
        expect { "df.domainMax" = 2, "a.value" = 3, "b.value" = crate::program::MISSING }
    }

    case "the curve is cut to the domain" {
        doenet r#"<graph xMin="-10" xMax="10">
                    <function name="f" domain="[-4, 7)">x</function>
                    <function name="g" domain="(20, 30)">x</function>
                  </graph>"#;
        expect { "f.xmin" = -4, "f.xmax" = 7, "f.samples" = -4, "g.samples" = crate::program::MISSING }
    }

    case "a point constrained to it is held in a closed domain" {
        doenet r#"<graph>
                    <function name="f" domain="[-4, 7]">x^2/10</function>
                    <point name="P" x="1" y="2"><constrainTo>$f</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (1, 0.1) }
        request { "P.coords" = (-8, 8) }
        expect { "P.coords" = (-4, 1.6) }
        request { "P.coords" = (9, 0) }
        expect { "P.coords" = (7, 4.9) }
    }

    // #4298: a domain named, an interval's, a list's or a function's, read as
    // the document runs; the whole line while it is no interval.
    case "a domain given as references to intervals" {
        doenet r#"<mathInput name="a" prefill="2"/><math name="m">(0,1)</math><interval name="i">[0,$a)</interval><list type="interval" name="l">(0,1) (3,4]</list>
                  <function name="f" domain="$i">x^2</function><function name="g" domain="$l[2]">x</function><function name="h" variables="x y" domain="$l">x+y</function>
                  <function name="k" variables="x y" domain="$i [0,$a]">x+y</function><function name="n" domain="$f.domain">x</function>
                  <evaluate name="f1" function="$f" input="1"/><evaluate name="f2" function="$f" input="2"/><evaluate name="g2" function="$g" input="2"/><evaluate name="g4" function="$g" input="4"/>
                  <evaluate name="h1" function="$h" input="0.5 4"/><evaluate name="h2" function="$h" input="4 0.5"/><evaluate name="k1" function="$k" input="1 2"/><evaluate name="k2" function="$k" input="2 1"/><evaluate name="n2" function="$n" input="2"/>"#;
        diagnostics ["cells-setting-default", "cells-setting-default", "cells-setting-default"]
        expect { "f.xmin" = 0, "f1.value" = 1, "f2.value" = crate::program::MISSING, "g2.value" = crate::program::MISSING, "g4.value" = 4, "h1.value" = 4.5, "h2.value" = crate::program::MISSING, "k1.value" = 3, "k2.value" = crate::program::MISSING, "n2.value" = crate::program::MISSING }
        request { "a.value" = 3 }
        expect { "f2.value" = 4, "k2.value" = 3, "n2.value" = 2 }
    }

    case "a point constrained to it stays a step inside an open domain" {
        doenet r#"<graph>
                    <function name="f" domain="(-4, 7)">x</function>
                    <point name="P" x="1" y="2"><constrainTo>$f</constrainTo></point>
                  </graph>"#;
        request { "P.coords" = (-8, 8) }
        expect { "P.coords" = (-3.999996, -3.999996) }
    }

    case "its extrema, searched as the current core searches them (ADR 0061)" {
        doenet r#"<function name="f">x^4-8x^2+8</function>
                  <number name="nmin" extend="$f.numMinima"/>
                  <number name="nmax" extend="$f.numMaxima"/>
                  <number name="next" extend="$f.numExtrema"/>
                  <math name="m2" extend="$f.minima[2][1]"/>
                  <math name="mv" extend="$f.maxima[1][2]"/>
                  <math name="gl" extend="$f.globalMinimum[1]"/>
                  <math name="gm" extend="$f.globalMaximum[1]"/>
                  <math name="a" extend="$f.minima[2]"/>
                  <math name="d" extend="$f.globalMinimum[2]"/>"#;
        expect {
            "f.minima" = "(-2, -8), (2, -8)",
            "f.maxima" = "(0, 8)",
            "f.extrema" = "(-2, -8), (0, 8), (2, -8)",
            "f.globalMinimum" = "(-2, -8)",
            "f.globalSupremum" = "(-∞, ∞)",
            "nmin.value" = 2, "nmax.value" = 1, "next.value" = 3,
            "m2.expr" = "2", "mv.expr" = "8", "gl.expr" = "-2", "gm.expr" = "＿",
            "a.expr" = "(2, -8)", "d.expr" = "-8",
        }
    }

    case "extrema that follow an input, on a domain" {
        doenet r#"<numberInput name="p" value="10"/>
                  <function name="f" domain="[0, 20]">sin(2 pi x/$p)</function>"#;
        expect { "f.numMaxima" = 2, "f.numMinima" = 2 }
        request { "p.value" = 5 }
        expect { "f.numMaxima" = 4, "f.numMinima" = 4 }
    }

    // A tuple is one input, which it is at (LISTS-1.7, #4759).
    case "an evaluation is symbolic: its input substituted, then simplified (ADR 0081)" {
        doenet r#"<function name="f">x^2</function>
                  <evaluate name="a" function="$f" input="y"/>
                  <evaluate name="b" function="$f" input="3"/>
                  <evaluate name="c" function="$f" input="(1, 2)"/>"#;
        expect {
            "f.symbolic" = 1, "f.numInputs" = 1, "f.numOutputs" = 1,
            "a.expr" = "y^2", "b.expr" = "9", "c.expr" = "(1, 2)^2",
        }
    }

    case "a symbolic evaluation: the blank outside the domain, a symbol substituted" {
        doenet r#"<function name="f" domain="(-4, 4)" simplify="none">2x</function>
                  <evaluate name="a" function="$f" input="4"/>
                  <evaluate name="b" function="$f" input="10y"/>
                  <evaluate name="c" function="$f" input="3"/>"#;
        expect { "a.expr" = "＿", "b.expr" = "2 * 10 y", "c.expr" = "2 * 3" }
    }

    case "symbolic false: numeric, a symbol no number; forced either way" {
        doenet r#"<function name="f" symbolic="false">x^2</function>
                  <evaluate name="a" function="$f" input="y"/>
                  <evaluate name="b" function="$f" input="3"/>
                  <evaluate name="c" function="$f" input="y" forceSymbolic/>
                  <function name="g">x^2</function>
                  <evaluate name="d" function="$g" input="3" forceNumeric/>"#;
        expect {
            "f.symbolic" = 0, "a.value" = f64::NAN, "b.value" = 9,
            "c.expr" = "y^2", "d.value" = 9,
        }
    }

    case "a variable a reference names" {
        doenet r#"<math name="v">q</math>
                  <function name="f" variables="$v">q^2+1</function>
                  <evaluate name="a" function="$f" input="3"/>"#;
        expect { "a.expr" = "10" }
    }

    case "a variable that is no name is an error at variables, and the default used" {
        doenet r#"<function name="f" variables="sin(x)">x+1</function>
                  <evaluate name="a" function="$f" input="1"/>"#;
        diagnostics["doenet-w0017"]
        expect { "a.expr" = "2" }
    }

    case "a function of a function: in its variable, on its domain" {
        doenet r#"<function name="f0" variable="q" domain="[0, 5]">q^2</function>
                  <function name="f">$f0</function>
                  <evaluate name="a" function="$f" input="3"/>
                  <evaluate name="b" function="$f" input="6"/>"#;
        expect { "a.expr" = "9", "b.expr" = "＿" }
    }

    case "an interpolated function evaluates numerically, through its pieces" {
        doenet r#"<function name="f" through="(1,2) (3,4)"/>
                  <evaluate name="a" function="$f" input="3"/>
                  <evaluate name="b" function="$f" input="y"/>"#;
        expect { "f.symbolic" = 1, "a.value" = 4, "b.value" = f64::NAN }
    }

    // A tuple is one input, so a function of two variables given one, or
    // given one number, is a blank, with a warning (LISTS-1.7, #4759).
    case "a function of two variables: inputs a list or one by one (ADR 0081)" {
        doenet r#"<function name="f" variables="x y">x^2/y^3</function>
                  <evaluate name="a" function="$f" input="2 3"/>
                  <evaluate name="b" function="$f" input="(2, 3)"/>
                  <evaluate name="c" function="$f" input="2, z"/>
                  <evaluate name="d" function="$f" input="2"/>
                  <function name="g" variables="x y" symbolic="false">x+y</function>
                  <evaluate name="e" function="$g" input="2 3"/>
                  <evaluate name="h" function="$g" input="2 z"/>
                  <evaluate name="i" function="$f" input="2 3" forceNumeric/>"#;
        expect {
            "f.numInputs" = 2, "f.variablesExpr" = "(x, y)",
            "a.expr" = "4/27", "b.expr" = "＿", "c.expr" = "4/z^3", "d.expr" = "＿",
            "e.expr" = "5", "h.expr" = "NaN", "i.expr" = "0.14814814814814814",
        }
        diagnostics ["doenet-w0249", "doenet-w0249"]
    }

    case "a function returning a tuple returns a vector" {
        doenet r#"<function name="f">(x, x^2)</function>
                  <evaluate name="a" function="$f" input="3"/>
                  <evaluate name="b" function="$f" input="t" forceNumeric/>"#;
        expect { "f.numOutputs" = 2, "a.expr" = "(3, 9)", "b.expr" = "(NaN, NaN)" }
    }

    case "a function of two variables on a domain in each" {
        doenet r#"<function name="f" variables="x y" domain="(-4, 2] [1, 3)">x+y</function>
                  <evaluate name="a" function="$f" input="2 1"/>
                  <evaluate name="b" function="$f" input="-4 1"/>
                  <evaluate name="c" function="$f" input="0 z"/>
                  <evaluate name="d" function="$f" input="0 3" forceNumeric/>"#;
        expect { "a.expr" = "3", "b.expr" = "＿", "c.expr" = "z", "d.expr" = "＿" }
    }

    // The current core's `variables` and `domain` (docs/tags/function.md).
    // Its formula as text and LaTeX, and how it is simplified, as the
    // current core's.
    case "its text, latex, simplify and expand" {
        doenet r#"<function name="f">x^2/3+0.123456</function>
                  <function name="g" simplify="none" expand>(x+1)^2</function>
                  <derivative name="d">$f</derivative>
                  <text name="o">$f.text | $f.latex | $d.text | $f.simplify $f.expand $g.simplify $g.expand</text>"#;
        expect { "o.value" = "x²/3 + 0.123 | \\frac{x^{2}}{3} + 0.123 | 2 x/3 | full false none true" }
    }

    // Its minima's, maxima's and extrema's locations and values, each a
    // list, as the current core's.
    case "its extrema's locations and values" {
        doenet r#"<function name="f">x^3-3x</function><function name="g">x^2+1</function>
                  <piecewiseFunction name="p"><function domain="(-Infinity,0)">x^2</function><function domain="[0,Infinity)">(x-2)^2</function></piecewiseFunction>
                  <text name="o">$f.minimumLocations | $f.minimumValues | $f.maximumLocations | $f.maximumValues | $f.extremumLocations | $f.extremumValues | $g.maximumLocations | $p.minimumLocations | $f.extremumLocations[2]</text>"#;
        // Spaces that meet in a text are one (VALUES-2.10).
        expect { "o.value" = "1 | -2 | -1 | 2 | -1, 1 | 2, -2 | | 2 | 1" }
    }

    // A derivative's one derivative and the variable it is by.
    case "a coordinate of one of its extrema, by its name" {
        doenet r#"<function name="f">x^2-2x</function><mathInput name="k" prefill="1"><label>k</label></mathInput>
                  <text name="p">$f.minima[1].x, $f.extrema[$k].y, $f.minima[2].x</text>
                  <math name="m">$f.minima[1].y+1</math><point name="P" x="$f.minima[1].x" y="4"/>"#;
        diagnostics["doenet-i0054"]
        expect { "p.value" = "1, -1, ＿", "P.x" = 1 }
    }

    case "a list of its extrema is a list of points, as the current core's (CORE-REQUESTS row 192)" {
        doenet r#"<function name="f">x^3-3x</function>
                  <graph decorative><list name="l" extend="$f.extrema" styleNumber="2"/></graph>
                  <list name="m">$f.minima</list>
                  <number name="x2" extend="$l[2].x"/><number name="y1" extend="$m[1].y"/>"#;
        expect { "l.numComponents" = 2, "x2.value" = 1, "m.numComponents" = 1, "y1.value" = -2 }
    }

    case "a derivative's numDerivatives and derivVariables" {
        doenet r#"<function name="g" variables="s t">s t</function><derivative name="e">$g</derivative>
                  <text name="o">$e.numDerivatives [$e.derivVariables] $e.derivVariables[1]</text>"#;
        expect { "o.value" = "1 [s] s" }
    }

    // What it differentiates by, as the current core's: its formula by
    // its first variable (`variables`), else by each of `derivVariables`
    // in turn, in them when no variables are written; a function by its
    // own variable, or by `derivVariables`, keeping its variables.
    case "its variables and derivVariables" {
        doenet r#"<derivative name="a" variables="t">x cos(t)</derivative>
                  <function name="f" variables="x z">sec(z) + 3x^2</function>
                  <derivative name="b2" derivVariables="z">$f</derivative>
                  <derivative name="c" variables="x t" derivVariables="x x t">x^2 cos(t)</derivative>
                  <derivative name="d" derivVariables="x x">x^2 cos(t)</derivative>
                  <derivative name="e" derivVariables="t x">x^2 cos(t)</derivative>
                  <function name="g" variable="s">s^3</function>
                  <derivative name="h" derivVariables="s s">$g</derivative>
                  <derivative name="l" derivVariable="t">x^2 cos(t)</derivative>
                  <text name="o">[$a.formula][$b2.formula][$c.formula][$d.formula][$e.formula][$h.formula][$l.formula]</text>
                  <text name="o2">[$a.numInputs $a.variables][$c.numInputs $c.variables $c.numDerivatives $c.derivVariables][$d.numInputs $d.variables $d.numDerivatives][$e.numInputs $e.variables][$h.numDerivatives $h.derivVariables $h.variables][$l.variables $l.derivVariables]</text>
                  <text name="o3">[$$a(2)][$$e(1,2)][$$h(2)]</text>"#;
        expect {
            "o.value" = "[-x sin(t)][sec(z) tan(z)][-2 sin(t)][2 cos(t)][-2 x sin(t)][6 s][-x² sin(t)]",
            "o2.value" = "[1 t][2 x, t 3 x, x, t][1 x 2][2 t, x][2 s, s s][t t]",
            "o3.value" = "[-x sin(2)][-4 sin(1)][12]"
        }
        diagnostics []
    }

    // Written on a `<function>`, they are no attribute of its.
    case "a function's derivVariables is refused" {
        doenet r#"<function name="f" derivVariables="x">x^2</function>"#;
        expect { "f.formula" = "x^2" }
        diagnostics ["cells-unsupported-attribute"]
    }

    // Whether it writes `expand`, its extend's too; a derivative's never.
    case "its expandSpecified" {
        doenet r#"<function name="f" expand>(x+1)^2</function><function name="g">x</function>
                  <function name="h" extend="$f"/><derivative name="d" expand="false">$g</derivative>
                  <text name="o">$f.expandSpecified $g.expandSpecified $h.expandSpecified $d.expandSpecified</text>"#;
        expect { "o.value" = "true false true false" }
    }

    // A comma separates its variables as a space does (#4687).
    case "its variables separated by commas" {
        doenet r#"<function name="f" variables="x, y">x - y</function>
                  <function name="g" variables="s,t">s - t</function>
                  <text name="o">$f.numInputs $$f(2, 3) $$g(2, 3) $f.variables</text>"#;
        expect { "o.value" = "2 -1 -1 x, y" }
    }

    case "its variables and its domain read as lists" {
        doenet r#"<function name="f" variables="s t">s+t</function>
                  <function name="g" domain="[0,2)">x^2</function>
                  <function name="h">x^2</function>
                  <function name="k" variables="u v" domain="[0,1] (2,3)">u+v</function>
                  <derivative name="d">$g</derivative>
                  <text name="p">$f.variables | $f.variables[2] | $g.variables | $d.variables</text>
                  <text name="q">$h.domain | $g.domain[1] | $k.domain | $k.domain[2] | $f.domain | $d.domain</text>"#;
        expect {
            "p.value" = "s, t | t | x | x",
            "q.value" = "(-∞, ∞) | [0, 2) | [0, 1], (2, 3) | (2, 3) | (-∞, ∞), (-∞, ∞) | [0, 2)",
        }
    }

    case "a function of four variables: x_1 to x_4 by default" {
        doenet r#"<function name="f" numInputs="4">x_3/x_2+x_1 x_4</function>
                  <evaluate name="a" function="$f" input="1 2 3 4"/>
                  <evaluate name="b" function="$f" input="1 2 3 4" forceNumeric/>"#;
        expect { "f.variablesExpr" = "(x_1, x_2, x_3, x_4)", "a.expr" = "11/2", "b.expr" = "5.5" }
    }

    // ADR 0095.
    case "a point constrained to an interpolated function rides it" {
        doenet r#"<function maxima="(5,6)" through="(0,5) (8,4)" name="f" />
                  <graph><point x="1" y="2" name="P"><constrainTo>$f</constrainTo></point></graph>
                  <evaluate name="v" function="$f" input="1"/>"#;
        expect { "v.value" = 5.36, "P.y" = 5.36 }
        request { "P.x" = 5 }
        expect { "P.y" = 6 }
    }

    // A function holding an unknown tag is in error: a blank where it is
    // evaluated, nothing more reported (DIAGNOSTICS-2.4, #5080).
    case "a function holding an unknown tag is a blank where it is evaluated" {
        doenet r#"<setup><function name="f"><foo/></function></setup>
                  <text name="t">[$$f(2)]</text><evaluate name="e" function="$f" input="2"/>"#;
        diagnostics["doenet-e0002"]
        expect { "t.value" = "[＿]", "e.value" = crate::program::MISSING }
    }
}
