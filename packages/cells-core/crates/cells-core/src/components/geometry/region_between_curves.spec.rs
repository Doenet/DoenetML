//! `<regionBetweenCurves>`: its interval and functions, and a point
//! constrained to it, held between the graphs over the interval
//! (`regionBetweenCurves.test.ts`, "constrain point to region between two
//! curves").

use crate::spec;

spec! {
    region_between_curves;

    case "its interval and functions" {
        doenet r#"<graph>
                    <function name="f1">sin(x)</function>
                    <function name="f2">cos(x)</function>
                    <regionBetweenCurves name="r" boundaryValues="-3 5">$f1 $f2</regionBetweenCurves>
                    <regionBetweenCurves name="s">$f1 $f2</regionBetweenCurves>
                  </graph>"#;
        expect { "r.boundaryValues" = (-3, 5), "r.haveFunctions" = 1, "r.flipFunctions" = 0,
                 "s.boundaryValues" = (0, 1),
                 // Its functions sampled from the lesser end on, for a
                 // renderer to shade between.
                 "r.samples1" = crate::fmath::sin(-3.0), "r.samples2" = crate::fmath::cos(-3.0) }
    }

    case "a point constrained to it" {
        doenet r#"<mathInput name="a" prefill="-6"/>
                  <mathInput name="b" prefill="4"/>
                  <graph>
                    <function name="f1">sin(pi x/4)</function>
                    <function name="f2">cos(pi x/4)</function>
                    <regionBetweenCurves name="r" boundaryValues="$a $b">$f1 $f2</regionBetweenCurves>
                    <point name="P">(0,5)<constrainTo>$r</constrainTo></point>
                  </graph>"#;
        // A value a reader decides is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "P.coords" = (0, 1), "P.constraintUsed" = 1 }
        // Below, to the upper left, the lower left, the left.
        request { "P.coords" = (-2, -6) }
        expect { "P.coords" = (-2, -1) }
        request { "P.coords" = (-9, 3) }
        expect { "P.coords" = (-6, 1) }
        request { "P.coords" = (-10, 0.4) }
        expect { "P.coords" = (-6, 0.4) }
        // The right, the upper and the lower right.
        request { "P.coords" = (10, -0.2) }
        expect { "P.coords" = (4, -0.2) }
        request { "P.coords" = (6, -9) }
        expect { "P.coords" = (4, -1) }
        // The interval moves.
        request { "a.value" = -8, "b.value" = -2 }
        expect { "P.coords" = (-2, -1) }
        request { "P.coords" = (5, 4) }
        expect { "P.coords" = (-2, 0) }
        request { "P.coords" = (-5.2, 0.1) }
        expect { "P.coords" = (-5.2, 0.1) }
        request { "P.coords" = (-9.2, 0.6) }
        expect { "P.coords" = (-8, 0.6) }
    }

    case "functions as elements, or references written together" {
        doenet r#"<graph>
                    <function name="f1">x</function>
                    <function name="f2">-x</function>
                    <regionBetweenCurves name="r" boundaryValues="1 2">$f1$f2</regionBetweenCurves>
                    <regionBetweenCurves name="s" boundaryValues="1 2"><function>x</function><function>-x</function></regionBetweenCurves>
                    <point name="P">(5,5)<constrainTo>$r</constrainTo></point>
                    <point name="Q">(5,5)<constrainTo>$s</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (2, 2), "Q.coords" = (2, 2) }
    }

    case "flipped, the functions of y" {
        doenet r#"<graph>
                    <function name="f1">0</function>
                    <function name="f2">2</function>
                    <regionBetweenCurves name="r" boundaryValues="1 3" flipFunctions>$f1 $f2</regionBetweenCurves>
                    <point name="P">(5,0)<constrainTo>$r</constrainTo></point>
                  </graph>"#;
        expect { "r.flipFunctions" = 1, "P.coords" = (2, 1) }
        request { "P.coords" = (1, 2) }
        expect { "P.coords" = (1, 2) }
    }

    case "a point held in its interior" {
        doenet r#"<graph>
                    <function name="f">4</function><function name="g">-x</function>
                    <regionBetweenCurves name="r" boundaryValues="1 3">$f $g</regionBetweenCurves>
                    <point name="P" x="2" y="9"><constrainToInterior>$r</constrainToInterior></point>
                  </graph>"#;
        expect { "P.coords" = (2, 4), "P.constraintUsed" = 1 }
        request { "P.coords" = (5, -6) }
        expect { "P.coords" = (3, -3) }
        request { "P.coords" = (1.5, 2) }
        expect { "P.coords" = (1.5, 2) }
    }
}
