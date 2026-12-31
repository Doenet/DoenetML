//! `<regionBetweenCurveXAxis>`: a point constrained to it is held between
//! the graph and the axis, and left alone when a coordinate is no number
//! (`regionBetweenCurves.test.ts`, "constraining to a region leaves a point
//! with a non-numeric coordinate alone").

use crate::spec;

spec! {
    region_between_curve_x_axis;

    case "its interval and function" {
        doenet r#"<graph>
                    <function name="f">4</function>
                    <regionBetweenCurveXAxis name="r" function="$f" boundaryValues="1 3"/>
                  </graph>"#;
        expect { "r.boundaryValues" = (1, 3), "r.haveFunction" = 1,
                 // Its function sampled from the lesser end on.
                 "r.samples1" = 4 }
    }

    // No function is an error at it, boxing it (DIAGNOSTICS-2.1, #5235).
    case "no function is an error" {
        doenet r#"<graph><regionBetweenCurveXAxis name="s"/></graph>"#;
        diagnostics["cells-missing-attribute"]
    }

    case "a point held in it, or left alone" {
        doenet r#"<mathInput name="mi"/>
                  <graph>
                    <function name="f">4</function>
                    <regionBetweenCurveXAxis name="r" function="$f" boundaryValues="1 3"/>
                    <point name="blank" x="$mi" y="9"><constrainTo>$r</constrainTo></point>
                    <point name="numeric" x="2" y="9"><constrainTo>$r</constrainTo></point>
                    <point name="symbolic" x="a" y="9"><constrainTo>$r</constrainTo></point>
                  </graph>"#;
        // A region places no blank x: an info at it (DIAGNOSTICS-2.9).
        diagnostics["cells-position-from-input"]
        expect { "numeric.coords" = (2, 4), "numeric.constraintUsed" = 1,
                 "symbolic.y" = 9, "blank.y" = 9, "blank.constraintUsed" = 0 }
        request { "mi.value" = 2 }
        expect { "blank.coords" = (2, 4) }
        request { "numeric.coords" = (5, -1) }
        expect { "numeric.coords" = (3, 0) }
        request { "numeric.coords" = (1.5, 2) }
        expect { "numeric.coords" = (1.5, 2) }
    }

    case "below the axis" {
        doenet r#"<graph>
                    <function name="f">x - 3</function>
                    <regionBetweenCurveXAxis name="r" function="$f" boundaryValues="0 2"/>
                    <point name="P" x="1" y="1"><constrainTo>$r</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (1, 0) }
        request { "P.coords" = (1, -5) }
        expect { "P.coords" = (1, -2) }
    }

    case "a point held in its interior" {
        doenet r#"<graph>
                    <function name="f">4</function><function name="g">-x</function>
                    <regionBetweenCurveXAxis name="r" function="$f" boundaryValues="1 3"/>
                    <point name="P" x="2" y="9"><constrainToInterior>$r</constrainToInterior></point>
                  </graph>"#;
        expect { "P.coords" = (2, 4), "P.constraintUsed" = 1 }
        request { "P.coords" = (5, -6) }
        expect { "P.coords" = (3, 0) }
        request { "P.coords" = (1.5, 2) }
        expect { "P.coords" = (1.5, 2) }
    }
}
