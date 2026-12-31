//! `<line>`: by two points, by a point and a slope or direction, or by an
//! equation; what it shows, and where a drag of a point or the whole line
//! lands.

use crate::spec;

spec! {
    line;

    case "no attributes: through (1, 0) and (0, 0), both free" {
        doenet r#"<graph><line name="l"/></graph>"#;
        expect {
            "l.point1" = (1, 0), "l.point2" = (0, 0), "l.slope" = 0,
            "l.basedOnDirection" = 0,
        }
        request { "l.point2" = (0, 2) }
        expect { "l.point1" = (1, 0), "l.point2" = (0, 2), "l.slope" = -2 }
    }

    case "two points: slope, intercepts and coefficients follow" {
        doenet r#"<graph><line name="l" through="(1, 3) (3, 7)"/></graph>"#;
        expect {
            "l.points" = [1, 3, 3, 7], "l.slope" = 2,
            "l.xIntercept" = -0.5, "l.yIntercept" = 1,
            // As the current core gives them: y1 - y2, x2 - x1, x1 y2 - x2 y1.
            "l.coeffvar1" = -4, "l.coeffvar2" = 2, "l.coeff0" = -2,
        }
        // The whole line dragged: both points by the same shift.
        request { "l.point1" = (2, 3), "l.point2" = (4, 7) }
        expect { "l.points" = [2, 3, 4, 7], "l.yIntercept" = -1 }
    }

    case "one point: the other at the origin" {
        doenet r#"<graph><line name="l" through="(2, 4)"/></graph>"#;
        expect { "l.point1" = (2, 4), "l.point2" = (0, 0), "l.slope" = 2 }
    }

    case "points from points: a drag moves them" {
        doenet r#"<graph>
                    <point name="a">(0, 0)</point><point name="b">(2, 2)</point>
                    <line name="l" through="$a $b"/>
                  </graph>"#;
        expect { "l.slope" = 1 }
        request { "l.point2" = (2, 6) }
        expect { "b.coords" = (2, 6), "a.coords" = (0, 0), "l.slope" = 3 }
    }

    case "a point and a slope: the second point a unit along it" {
        doenet r#"<graph><line name="l" through="(1, 2)" slope="0"/></graph>"#;
        expect {
            "l.point1" = (1, 2), "l.point2" = (2, 2), "l.slope" = 0,
            "l.basedOnDirection" = 1,
        }
        // Dragging the first point carries the second.
        request { "l.point1" = (3, 3) }
        expect { "l.point2" = (4, 3), "l.slope" = 0 }
    }

    case "a point and a slope: both points dragged together keep the slope" {
        doenet r#"<graph><line name="l" through="(1, 2)" slope="2"/></graph>"#;
        // The whole line translated by (1, 0): the second point keeps its
        // place a unit along the slope from the first.
        request {
            "l.point1" = (2, 2),
            "l.point2" = (2.0 + 1.0 / 5f64.sqrt(), 2.0 + 2.0 / 5f64.sqrt()),
        }
        expect {
            "l.point1" = (2, 2),
            "l.point2" = (2.0 + 1.0 / 5f64.sqrt(), 2.0 + 2.0 / 5f64.sqrt()),
            "l.slope" = 2,
        }
    }

    case "a slope alone: through the origin" {
        doenet r#"<graph><line name="l" slope="1"/></graph>"#;
        expect { "l.point1" = (0, 0), "l.slope" = 1, "l.yIntercept" = 0 }
    }

    case "a slope from a number" {
        doenet r#"<number name="m">-2</number>
                  <graph><line name="l" through="(0, 1)" slope="$m"/></graph>"#;
        expect { "l.slope" = -2, "l.yIntercept" = 1 }
    }

    case "parallel to another line, following it" {
        doenet r#"<graph>
                    <line name="m" through="(0, 0) (1, 1)"/>
                    <line name="l" through="(2, 0)" parallelTo="$m"/>
                  </graph>"#;
        expect { "l.slope" = 1, "l.point1" = (2, 0), "l.basedOnDirection" = 1 }
        request { "m.point2" = (1, 3) }
        expect { "l.slope" = 3, "l.point1" = (2, 0) }
    }

    case "parallel to a segment" {
        doenet r#"<graph>
                    <lineSegment name="s" endpoints="(0, 0) (2, -2)"/>
                    <line name="l" through="(0, 5)" parallelTo="$s"/>
                  </graph>"#;
        expect { "l.slope" = -1, "l.yIntercept" = 5 }
    }

    case "perpendicular to a vector" {
        doenet r#"<graph><line name="l" through="(1, 1)" perpendicularTo="(1, 1)"/></graph>"#;
        expect { "l.slope" = -1, "l.point1" = (1, 1) }
    }

    case "perpendicular to a point's coordinates" {
        doenet r#"<graph>
                    <point name="v">(0, 1)</point>
                    <line name="l" through="(0, 3)" perpendicularTo="$v"/>
                  </graph>"#;
        expect { "l.slope" = 0, "l.yIntercept" = 3 }
        request { "v.coords" = (1, 1) }
        expect { "l.slope" = -1 }
    }

    case "an equation attribute: coefficients are the state" {
        doenet r#"<graph><line name="l" equation="y = 2x + 1"/></graph>
                  <mathInput name="c0" bindValueTo="$l.coeff0"/>"#;
        expect {
            "l.slope" = 2, "l.yIntercept" = 1, "l.xIntercept" = -0.5,
            "l.coeffvar1" = -2, "l.coeffvar2" = 1, "l.coeff0" = -1,
            "l.basedOnDirection" = 0,
        }
        request { "c0.value" = -3 }
        expect { "l.yIntercept" = 3, "l.slope" = 2 }
    }

    case "an equation as the line's text" {
        doenet r#"<graph><line name="l">y = 2x + 1</line></graph>"#;
        expect { "l.slope" = 2, "l.yIntercept" = 1 }
    }

    case "an equation in other variables" {
        doenet r#"<graph><line name="l" variables="s t">t = 3s - 6</line></graph>"#;
        expect { "l.slope" = 3, "l.xIntercept" = 2, "l.yIntercept" = -6 }
    }

    case "variables that are not two are x and y" {
        doenet r#"<graph><line name="l" variables="s">y = -x</line></graph>"#;
        expect { "l.slope" = -1 }
    }

    case "an equation over a number" {
        doenet r#"<number name="k">4</number>
                  <graph><line name="l">y = $k x</line></graph>"#;
        expect { "l.slope" = 4, "l.yIntercept" = 0 }
    }

    case "a nonlinear equation is not a line" {
        doenet r#"<graph><line name="l">y = x^2</line></graph>"#;
        diagnostics["doenet-w0004"]
        expect {
            "l.slope" = crate::program::MISSING, "l.coeffvar1" = crate::program::MISSING,
            "l.coeffvar2" = crate::program::MISSING, "l.coeff0" = crate::program::MISSING,
        }
    }

    case "an equation without one '=' is a blank line, with a warning (#4170)" {
        doenet r#"<graph><line name="l">y + x</line></graph>"#;
        diagnostics["doenet-w0004"]
        expect { "l.slope" = crate::program::MISSING, "l.coeff0" = crate::program::MISSING }
    }

    case "points past the second are ignored, with a warning at through" {
        doenet r#"<graph><line name="l" through="(0,0) (1,1) (2,2)"/></graph>"#;
        diagnostics["cells-attribute-ignored"]
        expect { "l.slope" = 1 }
    }

    case "a bare copy shares the line" {
        doenet r#"<graph>
                    <line name="l" through="(0, 0) (1, 2)"/>
                    <line name="c" extend="$l"/>
                  </graph>"#;
        expect { "c.slope" = 2 }
        request { "c.point2" = (1, 5) }
        expect { "l.point2" = (1, 5), "c.slope" = 5 }
    }

    case "a copy of an equation line takes its equation" {
        doenet r#"<graph>
                    <line name="l">y = 2x + 1</line>
                    <line name="c" extend="$l" fixed="false"/>
                  </graph>"#;
        expect { "c.slope" = 2, "c.yIntercept" = 1 }
    }

    case "a copy given points is a two-point line" {
        doenet r#"<graph>
                    <line name="l">y = 2x + 1</line>
                    <line name="c" extend="$l" through="(0, 0) (1, 3)"/>
                  </graph>"#;
        expect { "c.slope" = 3, "l.slope" = 2 }
    }

    case "a copy overriding the slope shares the point" {
        doenet r#"<graph>
                    <line name="l" through="(1, 2)" slope="3"/>
                    <line name="c" extend="$l" slope="-1"/>
                  </graph>"#;
        expect { "c.point1" = (1, 2), "c.slope" = -1, "l.slope" = 3 }
        request { "c.point1" = (4, 4) }
        expect { "l.point1" = (4, 4), "c.slope" = -1, "l.slope" = 3 }
    }

    case "a copy of a defaulted line shares both points" {
        doenet r#"<graph>
                    <line name="l"/>
                    <line name="c" extend="$l" fixed="false"/>
                  </graph>"#;
        request { "c.point1" = (5, 5) }
        expect { "l.point1" = (5, 5) }
        request { "c.point2" = (6, 7) }
        expect { "l.point2" = (6, 7) }
    }

    case "fixed: drags are refused" {
        doenet r#"<graph><line name="l" through="(1, 2) (3, 4)" fixed/></graph>"#;
        request { "l.point1" = (0, 0) }
        dropped(2)
        expect { "l.point1" = (1, 2) }
    }

    case "two points from points, and a point list of them: an entry's drag moves its point" {
        doenet r#"<graph name="g">
                    <point name="a">(1,2)</point><point name="b">(4,7)</point>
                    <line name="l" through="$a $b"/>
                    <list type="point" extend="$l.points" name="Ps"/>
                  </graph>"#;
        expect { "l.slope" = 5.0 / 3.0, "l.yIntercept" = 1.0 / 3.0, "l.xIntercept" = -0.2 }
        // A drag of one of the line's own points moves that point only.
        request { "g.Ps[2].x" = 0, "g.Ps[2].y" = 0 }
        expect { "b.coords" = (0, 0), "a.coords" = (1, 2) }
        // The whole line dragged: both points move.
        request { "l.point1" = (5, 5), "l.point2" = (7, 9) }
        expect { "a.coords" = (5, 5), "b.coords" = (7, 9) }
    }

    case "a point and a slope from an input: a drag of the second point writes the slope" {
        doenet r#"<mathInput name="m" prefill="1"/>
                  <graph>
                    <point name="a">(1,2)</point>
                    <line name="l" through="$a" slope="$m"/>
                  </graph>"#;
        // A value a reader clears is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect {
            "l.point2" = (1.0 + 0.5f64.sqrt(), 2.0 + 0.5f64.sqrt()),
            "l.basedOnDirection" = 1,
        }
        request { "l.point2" = (1, 7) }
        expect { "m.value" = f64::INFINITY, "l.point2" = (1, 7) }
        request { "l.point2" = (-4, 2) }
        expect { "m.value" = 0, "l.point2" = (-4, 2) }
        // A new slope keeps the distance, 5, and the sign of dx.
        request { "m.value" = 1 }
        expect { "l.point2" = (1.0 - 5.0 * 0.5f64.sqrt(), 2.0 - 5.0 * 0.5f64.sqrt()) }
        // Moving the first point translates the line.
        request { "a.coords" = (3, 3) }
        expect { "l.point2" = (3.0 - 5.0 * 0.5f64.sqrt(), 3.0 - 5.0 * 0.5f64.sqrt()) }
    }

    case "a point and a slope, the second point dragged onto the first: the slope undefined" {
        doenet r#"<graph><line name="l" through="$p" slope="$m"/></graph>
                  <point name="p">(1,7)</point><mathInput name="m" prefill="1"/>"#;
        // A value a reader clears is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        request { "l.point2" = (1, 12) }
        expect { "l.slope" = f64::INFINITY }
        // The points coincide, as the current core has them, not missing.
        request { "l.point2" = (1, 7) }
        expect { "l.point2" = (1, 7), "l.slope" = crate::program::MISSING }
    }

    case "two points, one on a grid: a whole drag moves both by the snapped shift" {
        doenet r#"<graph>
                    <point name="a">(0,0)<constrainToGrid dx="2" dy="3"/></point>
                    <point name="b">(5,5)</point>
                    <line name="l" through="$a $b"/>
                  </graph>"#;
        // A shift of (0.7, 1.4): a snaps back to (0, 0), so b stays.
        request { "l.point1" = (0.7, 1.4), "l.point2" = (5.7, 6.4) }
        expect { "a.coords" = (0, 0), "b.coords" = (5, 5) }
        // A shift of (1.2, 1.9): a snaps to (2, 3), and b follows by (2, 3).
        request { "l.point1" = (1.2, 1.9), "l.point2" = (6.2, 6.9) }
        expect { "a.coords" = (2, 3), "b.coords" = (7, 8) }
    }

    case "a second point from the line's own first" {
        doenet r#"<graph>
                    <point name="A">(1,2)</point>
                    <line name="l" through="$A ($l.point1.y, $l.point1.x)"/>
                  </graph>"#;
        // An entry read by its deprecated name (PROPERTIES-1.5, #3448).
        diagnostics["cells-entry-name", "cells-entry-name"]
        expect { "l.point2" = (2, 1) }
    }

    case "an equation: its coefficients, and a translation moves only the constant" {
        // Its points are (11/29, -16/29), nearest the origin, and a step along it.
        doenet r#"<graph><line name="l">5x-2y=3</line></graph>"#;
        expect {
            "l.coeffvar1" = 5, "l.coeffvar2" = -2, "l.coeff0" = -3,
            "l.slope" = 2.5, "l.xIntercept" = 0.6, "l.yIntercept" = -1.5,
            "l.point1" = (11.0 / 29.0, -16.0 / 29.0), "l.point2" = (13.0 / 29.0, -11.0 / 29.0),
        }
        request {
            "l.point1" = (11.0 / 29.0 + 1.0, -16.0 / 29.0 + 2.0),
            "l.point2" = (13.0 / 29.0 + 1.0, -11.0 / 29.0 + 2.0),
        }
        expect { "l.coeffvar1" = 5, "l.coeffvar2" = -2, "l.coeff0" = -4 }
    }

    case "an equation over inputs: a translation writes the intercept's input" {
        // Its points are (-0.8, -0.6) and (-0.6, -0.2).
        doenet r#"<mathInput name="m" prefill="2"/><mathInput name="b" prefill="1"/>
                  <graph><line name="l">y = $m x + $b</line></graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "l.slope" = 2, "l.yIntercept" = 1 }
        request { "l.point1" = (-0.8, 2.4), "l.point2" = (-0.6, 2.8) }
        expect { "b.value" = 4, "m.value" = 2 }
    }

    case "an equation reads the source of maths it names, with free symbols" {
        doenet r#"<number name="k">1</number><math name="a">x</math>
                  <math name="b">2$a + x - x + $k</math>
                  <graph><line name="l">y = $b</line></graph>"#;
        expect { "l.slope" = 2, "l.yIntercept" = 1 }
    }

    case "an equation from a math" {
        doenet r#"<math name="eq">y = 3x - 2</math>
                  <graph><line name="l">$eq</line></graph>"#;
        expect { "l.slope" = 3, "l.yIntercept" = -2 }
    }

    // A math value's equation (ADR 0083): its coefficients read in the tick.
    case "an equation typed into a math input" {
        doenet r#"<mathInput name="equation" prefill="y=2x+1"/>
                  <graph><line name="l">$equation</line></graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "l.slope" = 2, "l.yIntercept" = 1 }
        request { "equation.expr" = "y=-1/2x+3" }
        expect { "l.slope" = -0.5, "l.yIntercept" = 3 }
        // Not linear: no line.
        request { "equation.expr" = "y=x^2" }
        expect { "l.slope" = crate::program::MISSING }
        request { "equation.expr" = "5x - 2y = 3" }
        expect { "l.coeffvar1" = 5, "l.coeffvar2" = -2, "l.coeff0" = -3 }
    }

    case "an equation attribute from an input, in the line's own variables" {
        doenet r#"<mathInput name="equation">5u-2v=3</mathInput>
                  <graph><line name="l" variables="u v" equation="$equation"/></graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "l.coeffvar1" = 5, "l.coeffvar2" = -2, "l.coeff0" = -3 }
        request { "equation.expr" = "u = 4" }
        expect { "l.coeffvar1" = 1, "l.coeffvar2" = 0, "l.coeff0" = -4 }
    }

    // The equation is written back, as the current core does (#4102).
    case "a drag of a line of a math value writes the math" {
        doenet r#"<mathInput name="equation">5x-2y=3</mathInput>
                  <graph><line name="l" equation="$equation"/></graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        request {
            "l.point1" = (11.0 / 29.0 + 1.0, -16.0 / 29.0),
            "l.point2" = (13.0 / 29.0 + 1.0, -11.0 / 29.0),
        }
        expect { "l.coeffvar1" = 5, "l.coeffvar2" = -2, "l.coeff0" = -8 }
    }

    // A two-point line's intercepts read its first point along two paths
    // (through the slope too); as in the current core they have no
    // inverse, so a point placed at one loads quietly and a drag of it is
    // dropped (CORE-REQUESTS row 35, #2999).
    case "a point at a line's intercept loads quietly and a drag of it is dropped" {
        doenet r#"<graph><line name="l" through="(-8,-2) (4,4)"/>
                  <point name="p">($l.xIntercept, 0)</point>
                  <point name="q">(0, $l.yIntercept)</point></graph>"#;
        expect { "p.coords" = (-4, 0), "q.coords" = (0, 2) }
        request { "p.coords" = (-2, 0) }
        dropped(1)
        expect { "p.coords" = (-4, 0), "l.points" = [-8, -2, 4, 4] }
        request { "q.coords" = (0, 3) }
        dropped(1)
        expect { "q.coords" = (0, 2), "l.points" = [-8, -2, 4, 4] }
    }
}
