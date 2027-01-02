//! `<clampFunction>` and `<wrapFunctionPeriodic>`: a function's values held
//! between, or wrapped into, two bounds, as the current core computes them
//! (`functionoperators.test.ts`).

use crate::spec;

spec! {
    function_operators;

    // Its variables, domain, simplify and extrema's locations and values,
    // as a `<function>`'s; a stretch held at a bound far out is no
    // extremum, as the current core's exact operator gives it.
    case "its variables, domain, simplify and extrema's locations and values" {
        doenet r#"<function name="f">x^3-3x</function>
                  <clampFunction name="c" lowerValue="-1" upperValue="1">$f</clampFunction>
                  <clampFunction name="c3" lowerValue="-5" upperValue="5">$f</clampFunction>
                  <text name="o">$c.simplify | [$c.variables] | $c.domain | $c.numMinima [$c.minimumLocations] | $c3.extremumLocations | $c3.extremumValues</text>"#;
        expect { "o.value" = "full | [x] | (-∞, ∞) | 0 [] | -1, 1 | 2, -2" }
    }

    case "clamp: between 0 and 1 by default" {
        doenet r#"<function name="f">x^3</function>
                  <clampFunction name="c">$f</clampFunction>
                  <evaluate forceNumeric name="a" function="$c" input="-2"/>
                  <evaluate forceNumeric name="b" function="$c" input="0.5"/>
                  <evaluate forceNumeric name="d" function="$c" input="2"/>"#;
        expect {
            "c.lowerValue" = 0, "c.upperValue" = 1,
            "a.value" = 0, "b.value" = 0.125, "d.value" = 1,
        }
    }

    case "clamp: given bounds, and bounds that follow an input" {
        doenet r#"<function name="f">x^3</function>
                  <numberInput name="lo" value="-3"/>
                  <clampFunction name="c" lowerValue="$lo" upperValue="5">$f</clampFunction>
                  <evaluate forceNumeric name="a" function="$c" input="-2"/>
                  <evaluate forceNumeric name="b" function="$c" input="1.5"/>
                  <evaluate forceNumeric name="d" function="$c" input="2"/>"#;
        expect { "a.value" = -3, "b.value" = 3.375, "d.value" = 5 }
        request { "lo.value" = -10 }
        expect { "c.lowerValue" = -10, "a.value" = -8, "d.value" = 5 }
    }

    case "clamp: of math in x, not a function" {
        doenet r#"<clampFunction name="c" lowerValue="-1" upperValue="1">2 sin(x)</clampFunction>
                  <evaluate forceNumeric name="a" function="$c" input="0.25"/>
                  <evaluate forceNumeric name="b" function="$c" input="1"/>"#;
        expect { "a.value" = 0.4948079185090459, "b.value" = 1 }
    }

    case "clamp: its derivative, where the clamp lets the function through" {
        doenet r#"<function name="f">x^3</function>
                  <clampFunction name="c">$f</clampFunction>
                  <derivative name="dc">$c</derivative>
                  <evaluate forceNumeric name="a" function="$dc" input="0.5"/>"#;
        expect { "a.value" = 0.75 }
    }

    case "clamp: a point constrained to it rides its graph" {
        doenet r#"<graph>
                    <function name="f">x^3</function>
                    <clampFunction name="c">$f</clampFunction>
                    <point name="P" x="2" y="0"><constrainTo>$c</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (2, 1) }
        // A drag's y is where the point is asked to be; it shows f(x).
        request { "P.coords" = (0.5, 7) }
        expect { "P.coords" = (0.5, 0.125) }
    }

    case "wrap: into [0, 1) by default" {
        doenet r#"<function name="f">x^3</function>
                  <wrapFunctionPeriodic name="w">$f</wrapFunctionPeriodic>
                  <evaluate forceNumeric name="a" function="$w" input="1.2"/>
                  <evaluate forceNumeric name="b" function="$w" input="-1"/>"#;
        expect { "a.value" = 0.7279999999999998, "b.value" = 0 }
    }

    case "wrap: into given bounds" {
        doenet r#"<function name="f">x^3</function>
                  <wrapFunctionPeriodic name="w" lowerValue="-2" upperValue="3">$f</wrapFunctionPeriodic>
                  <evaluate forceNumeric name="a" function="$w" input="1.6"/>
                  <evaluate forceNumeric name="b" function="$w" input="-1.2"/>
                  <evaluate forceNumeric name="d" function="$w" input="2"/>"#;
        expect {
            "a.value" = -0.903999999999999, "b.value" = -1.728, "d.value" = -2,
        }
    }

    // As the DoenetML shows them, reversed or equal bounds leave no period
    // (wrapFunctionPeriodic.impossible, #5195), and reversed ones hold no
    // value (clampFunction.impossible); ones that a value gives may.
    case "bounds that can't work are an error; bounds read from elsewhere are not" {
        doenet r#"<wrapFunctionPeriodic lowerValue="2" upperValue="2">x</wrapFunctionPeriodic>
                  <wrapFunctionPeriodic lowerValue="3" upperValue="-2">x</wrapFunctionPeriodic>
                  <wrapFunctionPeriodic lowerValue="1">x</wrapFunctionPeriodic>
                  <clampFunction lowerValue="5" upperValue="1">x</clampFunction>
                  <clampFunction lowerValue="10">x</clampFunction>
                  <clampFunction name="c" lowerValue="3" upperValue="3">x</clampFunction>
                  <number name="two">2</number>
                  <wrapFunctionPeriodic name="w" lowerValue="$two" upperValue="2">x</wrapFunctionPeriodic>
                  <evaluate forceNumeric name="a" function="$c" input="7"/>
                  <evaluate forceNumeric name="b" function="$w" input="7"/>"#;
        expect { "a.value" = 3, "b.value" = 2 }
        diagnostics [
            "cells-wrap-empty-range", "cells-wrap-empty-range", "cells-wrap-empty-range",
            "cells-clamp-empty-range", "cells-clamp-empty-range",
        ]
    }

    // How its function evaluates, as the current core's: its function
    // child's, else one input, symbolic, and its math's entries as outputs.
    case "it says how its function evaluates" {
        doenet r#"<function name="f" symbolic="false">x^2</function><function name="g">(x,2x)</function>
                  <clampFunction name="c">$f</clampFunction><wrapFunctionPeriodic name="w">$g</wrapFunctionPeriodic>
                  <clampFunction name="m">(x, 1)</clampFunction>
                  <text name="p">$c.symbolic $c.numInputs $w.numOutputs $m.symbolic $m.numInputs $m.numOutputs</text>"#;
        expect { "p.value" = "false 1 2 true 1 2" }
    }

    // `formula` is its expression, its label its `<label>` child's, and
    // `applyStyleToLabel` reads back as written, as the current core's.
    case "formula, label and applyStyleToLabel read as a function's" {
        doenet r#"<graph decorative><clampFunction name="c" applyStyleToLabel lineStyle="dashed"><label>C</label>x</clampFunction>
                  <wrapFunctionPeriodic name="w">x</wrapFunctionPeriodic></graph>
                  <text name="p">$c.formula|$c.label|$c.applyStyleToLabel|$w.applyStyleToLabel</text>"#;
        expect { "p.value" = "(|x - 0| - |x - 1| + 0 + 1)/2|C|true|false" }
    }

    // Its extrema, as the current core searches a function operator's: by
    // its values alone, so a stretch held at a bound is no local extremum,
    // and its global ones where the search first meets them (the current
    // core's numbers, `find_local_global_minima`).
    case "its extrema leave out the stretches held at a bound" {
        doenet r#"<function name="f">x^2</function><function name="s">2sin(x)</function><function name="i">x</function>
                  <clampFunction name="c" lowerValue="0" upperValue="4">$f</clampFunction>
                  <clampFunction name="d" lowerValue="-1" upperValue="1">$s</clampFunction>
                  <wrapFunctionPeriodic name="w" lowerValue="0" upperValue="1">$i</wrapFunctionPeriodic>
                  <number name="cmax">$c.globalMaximum[1]</number>
                  <number name="dmin">$d.globalMinimum[1]</number>
                  <number name="dmax">$d.globalMaximum[1]</number>
                  <number name="wmax">$w.globalMaximum[1]</number>
                  <text name="p">$c.minima|$c.numMaxima|$d.numExtrema|$w.numExtrema|$w.globalMinimum</text>"#;
        expect {
            "p.value" = "(0, 0)|0|0|0|(-99, 0)",
            "cmax.value" = -99.80013711468735, "dmin.value" = -96.84702606748854,
            "dmax.value" = -99.80013711468735, "wmax.value" = -4.0346886824380654e-7,
        }
    }

    // Its yScale, which the current core's reads only where a function is
    // made through points, is read back (#2866).
    case "a yScale is read back" {
        doenet r#"<function name="f">x^2</function>
                  <clampFunction name="c" yScale="3" upperValue="5">$f</clampFunction>
                  <wrapFunctionPeriodic name="w" yScale="2" upperValue="5">$f</wrapFunctionPeriodic>
                  <text name="p">$c.yScale $w.yScale $$c(2) $$w(3)</text>"#;
        expect { "p.value" = "3 2 4 4" }
    }

    // Math in it, of the variable written and on the domain written.
    case "its variable and its domain, written on it" {
        doenet r#"<clampFunction name="c" variable="t" domain="[0,3]" upperValue="2">t^2</clampFunction>
                  <wrapFunctionPeriodic name="w" variables="s" upperValue="2">3s</wrapFunctionPeriodic>
                  <text name="o">$$c(1) $$c(2) $$c(5) $c.variables $c.domain $$w(1) $w.variables</text>"#;
        expect { "o.value" = "1 2 ＿ t [0, 3] 1 s" }
    }

    // A function in it has its own variable, which isn't replaced here; a
    // domain limits it within that function's (wrapFunctionPeriodic.domain,
    // #5196).
    case "a variable over a function is refused, and a domain limits it" {
        doenet r#"<function name="f" variable="s" domain="[0,1]">s^2</function>
                  <clampFunction name="c" domain="[0,3]" upperValue="2">$f</clampFunction>
                  <clampFunction name="d" variable="t">$f</clampFunction>
                  <clampFunction name="g" variables="x y">x y</clampFunction>
                  <text name="o">$$c(1) $$c(2) $c.domain $d.variables</text>"#;
        diagnostics["cells-unsupported-attribute", "cells-unsupported-attribute"]
        expect { "o.value" = "1 ＿ [0, 1] s" }
    }

    case "one input and one output are taken, and any other is refused, and symbolic is as a function's (#6002)" {
        doenet r#"<clampFunction name="a" upperValue="5" numInputs="1" numOutputs="1" symbolic>2x</clampFunction>
                  <clampFunction name="b" upperValue="5" numInputs="2" numOutputs="2" symbolic="false">2x</clampFunction>
                  <number name="n">$$a(2)</number>"#;
        expect { "n.value" = 4.0, "a.symbolic" = 1.0, "b.symbolic" = 0.0 }
        diagnostics["cells-unsupported", "cells-unsupported"]
    }

    case "one describes its style as a function does" {
        doenet r#"<clampFunction name="a" lineStyle="dashed">2x</clampFunction>
                  <text name="t">$a.styleDescriptionWithNoun</text>"#;
        expect { "t.value" = "thick dashed blue function" }
    }
}
