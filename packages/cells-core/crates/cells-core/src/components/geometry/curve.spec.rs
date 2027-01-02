//! `<curve>` and `<equilibriumCurve>` (ADR 0049): a function's graph, a
//! parametric curve and a Bézier spline, as the current core draws them
//! (`curve.function.test.ts`, `curve.parametrized.test.ts`,
//! `curve.bezier.test.ts`, `equilibriumcurve.test.ts`).

use crate::spec;

spec! {
    curve;

    case "a function's graph, cut to its domain" {
        doenet r#"<graph xMin="-2" xMax="2">
                    <curve name="c"><function domain="[-1, 5]">x^2</function></curve>
                  </graph>"#;
        expect {
            "c.curveType" = "function", "c.xmin" = -1, "c.xmax" = 2.4, "c.parMin" = -1,
            "c.samples" = 1, "c.parametric" = 0,
        }
    }

    case "a function's graph flipped is sampled over the graph's y-range (ADR 0092), its parameter range that range (curve.function-range, #4778)" {
        doenet r#"<graph yMin="-2" yMax="3">
                    <curve name="c" flipFunction><function>x^2</function></curve>
                  </graph>"#;
        expect {
            "c.curveType" = "function", "c.flipFunction" = 1, "c.parametric" = 1,
            "c.parMin" = -2, "c.parMax" = 3, "c.samplesX" = 6.25, "c.samples" = -2.5,
        }
    }

    case "a point rides a flipped graph by its y (ADR 0092)" {
        doenet r#"<graph>
                    <curve name="c" flipFunction><function variables="u">u^2 - 1</function></curve>
                    <point name="P" x="5" y="3"><constrainTo>$c</constrainTo></point>
                  </graph>"#;
        expect { "P.x" = 8, "P.y" = 3 }
        request { "P.y" = 2 }
        expect { "P.x" = 3, "P.y" = 2 }
    }

    case "a parametric curve written as a tuple in its variable" {
        doenet r#"<graph>
                    <curve name="c" variable="t" parMin="-1" parMax="0.5">(5t^3, 3t^5)</curve>
                  </graph>"#;
        expect {
            "c.curveType" = "parameterization", "c.parMin" = -1, "c.parMax" = 0.5,
            "c.samplesX" = -5, "c.samples" = -3, "c.parametric" = 1,
        }
    }

    case "a parametric curve of two functions, each in its own variable" {
        doenet r#"<graph>
                    <curve name="c">
                      <function variables="q">5q^3</function>
                      <function variables="u">3u^5</function>
                    </curve>
                  </graph>"#;
        expect { "c.curveType" = "parameterization", "c.parMin" = -10, "c.samplesX" = -5000, "c.samples" = -300000 }
    }

    case "a parametric curve of a function returning a tuple" {
        doenet r#"<graph>
                    <curve name="c" parMin="1" parMax="2">
                      <function variables="q">(q + 1, 2q)</function>
                    </curve>
                  </graph>"#;
        expect { "c.samplesX" = 2, "c.samples" = 2 }
    }

    case "a parameter range that follows an input" {
        doenet r#"<numberInput name="n" value="2"/>
                  <graph><curve name="c" parMin="$n" parMax="3">(x, x^2)</curve></graph>"#;
        // A value a reader decides is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "c.samplesX" = 2, "c.samples" = 4 }
        request { "n.value" = -1 }
        expect { "c.samplesX" = -1, "c.samples" = 1 }
    }

    case "a spline through points, which a drag moves" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4) (-5, 6) (2, 1)"/>
                  </graph>"#;
        expect {
            "c.curveType" = "bezier", "c.parMin" = 0, "c.parMax" = 3,
            "c.samplesX" = 1, "c.samples" = 2,
            "c.throughPoints" = [1, 2, 3, 4, -5, 6, 2, 1],
        }
        request { "c.throughPoint1" = (0, -1) }
        expect { "c.samplesX" = 0, "c.samples" = -1 }
    }

    case "a spline extrapolated past each end, as the current core's (#2999)" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4) (-5, 6) (2, 1)" extrapolateBackward extrapolateForward/>
                  </graph>
                  <p>$c.extrapolateBackwardMode $c.extrapolateForwardMode</p>"#;
        expect {
            "c.extrapolateBackward" = 1, "c.extrapolateForward" = 1,
            "c.extrapolateBackwardMode" = "parabolaVertical",
            "c.extrapolateForwardMode" = "parabolaVertical",
            "c.parMin" = -3, "c.parMax" = 6,
            "c.samplesX" = -4.3580111488085524, "c.samples" = -28.716022297617098,
        }
    }

    case "extrapolated as a boolean input says, its parameter range with it" {
        doenet r#"<booleanInput name="b"/>
                  <graph><curve name="c" through="(1, 2) (3, 4) (-5, 6) (2, 1)" extrapolateBackward="$b"/></graph>
                  <p>$c.extrapolateBackwardMode</p>"#;
        expect {
            "c.extrapolateBackward" = 0, "c.extrapolateBackwardMode" = "",
            "c.parMin" = 0, "c.parMax" = 3, "c.samplesX" = 1, "c.samples" = 2,
        }
        request { "b.value" = 1 }
        expect {
            "c.extrapolateBackward" = 1, "c.extrapolateBackwardMode" = "parabolaVertical",
            "c.parMin" = -3, "c.parMax" = 3,
            "c.samplesX" = -4.3580111488085524, "c.samples" = -28.716022297617098,
        }
    }

    case "a spline extrapolated forward only, as a horizontal parabola" {
        doenet r#"<graph><curve name="c" through="(0,0) (1,1) (2,0)" extrapolateForward periodic/></graph>
                  <p>$c.extrapolateBackwardMode $c.extrapolateForwardMode</p>"#;
        expect {
            "c.extrapolateBackward" = 0, "c.periodic" = 1,
            "c.extrapolateForwardMode" = "parabolaHorizontal",
            "c.parMin" = 0, "c.parMax" = 4, "c.samplesX" = 0, "c.samples" = 0,
        }
    }

    case "a straight spline extrapolated as lines, to the graph's edge" {
        doenet r#"<graph><curve name="c" through="(0,0) (1,0) (2,0)" extrapolateBackward extrapolateForward/></graph>
                  <p>$c.extrapolateBackwardMode $c.extrapolateForwardMode</p>"#;
        expect {
            "c.extrapolateBackwardMode" = "line", "c.extrapolateForwardMode" = "line",
            "c.parMin" = -2, "c.parMax" = 4, "c.samplesX" = -20, "c.samples" = 0,
        }
    }

    case "outside a graph, extrapolated at its own speed" {
        doenet r#"<curve name="c" through="(0,0) (1,1) (2,4)" extrapolateBackward/>
                  <p>$c.extrapolateBackwardMode $c.extrapolateForwardMode</p>"#;
        expect {
            "c.extrapolateBackwardMode" = "parabolaVertical", "c.extrapolateForwardMode" = "",
            "c.parMin" = -2, "c.parMax" = 2,
            "c.samplesX" = -1.6000000000000003, "c.samples" = -3.697381663323821,
        }
    }

    case "its spline's tension, as written" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4)"/>
                    <curve name="u" splineForm="uniform" splineTension="0.4" through="(1, 2) (3, 4)"/>
                  </graph>"#;
        expect { "c.splineTension" = 0.8, "u.splineTension" = 0.4 }
    }

    // ADR 0100: centripetal unless given, a function's graph too.
    case "its spline form, as written" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4)" />
                    <curve name="u" splineForm="uniform" through="(1, 2) (3, 4)" />
                    <curve name="f"><function>x^2</function></curve>
                  </graph>"#;
        expect { "c.splineForm" = "centripetal", "u.splineForm" = "uniform", "f.splineForm" = "centripetal" }
    }

    case "control vectors written as vectors" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4)">
                      <bezierControls>(3,1) (-1,5)</bezierControls>
                    </curve>
                    <curve name="d" through="(1, 2) (3, 4)">
                      <bezierControls>
                        <controlVectors direction="both">(0,0) (2,0)</controlVectors>
                        <controlVectors pointNumber="2"><vector>(-1,5)</vector></controlVectors>
                      </bezierControls>
                    </curve>
                  </graph>"#;
        expect { "c.samplesX" = 1, "c.samples" = 2, "d.samplesX" = 1 }
    }

    case "a control vector direction it does not know is an error" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4)">
                      <bezierControls>
                        <controlVectors direction="sideways">(0,0)</controlVectors>
                      </bezierControls>
                    </curve>
                  </graph>"#;
        diagnostics["cells-bad-keyword"]
    }

    case "its control directions, vectors and points, by its points (ADR 0091)" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4) (-5, 6)">
                      <bezierControls>
                        <controlVectors>(3,1)</controlVectors>
                        <controlVectors direction="both">(1,0) (0,1)</controlVectors>
                      </bezierControls>
                    </curve>
                    <curve name="d" through="(1, 2) (3, 4)"/>
                  </graph>"#;
        expect {
            "c.vectorControlDirections" = [4, 1, 0],
            // The last, none, from the spline through its one neighbor.
            // Each side a list of points, x then y (ADR 0091).
            "c.previousControls" = [3.0, 1.0, 1.0, 0.0, 32.0 / 15.0, -8.0 / 15.0],
            "c.nextControls" = [-3.0, -1.0, 0.0, 1.0, -32.0 / 15.0, 8.0 / 15.0],
            "c.previousControlPoints" = [4.0, 3.0, 4.0, 4.0, -43.0 / 15.0, 82.0 / 15.0],
            "c.nextControlPoints" = [-2.0, 1.0, 3.0, 5.0, -107.0 / 15.0, 98.0 / 15.0],
            "d.vectorControlDirections" = [0, 0],
        }
    }

    case "a control vector or point by its side and point, or by the current core's indexing (ADR 0091)" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4) (-5, 6)">
                      <bezierControls>
                        <controlVectors>(3,1)</controlVectors>
                        <controlVectors direction="both">(1,0) (0,1)</controlVectors>
                      </bezierControls>
                    </curve>
                  </graph>
                  <point name="a" extend="$c.controlVectors[1][2]"/>
                  <point name="b" extend="$c.controlVectors[2][2]"/>
                  <number name="c1">$c.controlVectors[1][2][2]</number>
                  <number name="c2">$c.controlVectors[2][1].x</number>
                  <point name="d" extend="$c.controlPoints[1][1]"/>
                  <number name="e">$c.controlPoints[2][1].y</number>"#;
        expect {
            "a.x" = -3, "a.y" = -1, "b.x" = 0, "b.y" = 1, "c1.value" = -1,
            "c2.value" = 1, "d.x" = 4, "d.y" = 3, "e.value" = 4,
        }
    }

    case "a list of its critical points is a list of points, as the current core's (CORE-REQUESTS row 192)" {
        doenet r#"<graph decorative><curve name="c" through="(-2,6) (0,0) (1,1) (-6,3)"/>
                  <list name="l" extend="$c.xCriticalPoints" styleNumber="2"/></graph>
                  <number name="n">$c.numXCriticalPoints</number>"#;
        expect { "l.numComponents" = 1, "n.value" = 1 }
    }

    case "both control vectors at a point have no list of their own" {
        doenet r#"<graph><curve name="c" through="(1, 2) (3, 4)"/></graph>
                  <p>$c.controlVectors[1]</p>"#;
        diagnostics["cells-unsupported"]
    }

    case "the settings of its controls read back, and how many vectors are given" {
        doenet r#"<graph><curve through="(0,0) (1,2) (3,1)"><bezierControls name="b" alwaysVisible>
                    <controlVectors name="one">(1,1)</controlVectors>
                    <controlVectors name="two" direction="both">(1,1)<vector>(2,0)</vector></controlVectors></bezierControls></curve>
                  <curve through="(0,0) (1,2)"><bezierControls name="e">(1,1) (2,0)</bezierControls></curve></graph>"#;
        expect {
            "b.alwaysVisible" = 1, "e.alwaysVisible" = 0,
            "one.numItems" = 1, "one.numVectors" = 1, "two.numVectors" = 2,
        }
    }

    // ADR 0091, amended: every one, each point's two sides in turn.
    case "all its control vectors, and points, are a list of points" {
        doenet r#"<graph><curve name="c" through="(0,0) (1,2)"><bezierControls>(1,1) (2,0)</bezierControls></curve><curve name="f">x^2</curve></graph>
                  <list name="l" extend="$c.controlPoints"/><text name="t">$c.controlVectors</text><text name="none">[$f.controlPoints]</text>
                  <number name="n">$l.numItems</number><number name="x">$l[3].x</number>"#;
        expect {
            "t.value" = "(1, 1), (-1, -1), (2, 0), (-2, 0)", "none.value" = "[]",
            "n.value" = 4, "x.value" = 3,
        }
    }

    // It has no formula: its pieces are drawn and ridden.
    case "the graph of an interpolated function" {
        doenet r#"<function name="f" maxima="(2,5)" minima="(-2,-3)"/>
                  <graph><curve name="c">$f</curve><curve name="d" flipFunction>$f</curve>
                    <point name="P" x="2" y="8"><constrainTo>$c</constrainTo></point>
                    <point name="Q" x="8" y="2"><constrainTo>$d</constrainTo></point></graph>"#;
        expect { "P.x" = 2, "P.y" = 5, "Q.x" = 5, "Q.y" = 2 }
        request { "P.x" = -2 }
        expect { "P.x" = -2, "P.y" = -3 }
    }

    // A `<list>` writing no attribute among its vectors is what it holds;
    // one with attributes is no vector, an error (#2995).
    case "control vectors a list holds" {
        doenet r#"<math name="a">(-5,1)</math><math name="b">(3,4)</math>
                  <graph>
                    <curve name="c" through="(-5,0) (0,5) (5,0)">
                      <bezierControls>
                        <controlVectors>(-2,2)</controlVectors>
                        <controlVectors direction="both"><list>$a $b</list></controlVectors>
                        <controlVectors>(1,7)</controlVectors>
                      </bezierControls>
                    </curve>
                  </graph>
                  <text name="t">$c.controlVectors</text>"#;
        expect { "t.value" = "(-2, 2), (2, -2), (-5, 1), (3, 4), (1, 7), (-1, -7)" }
        diagnostics []
    }

    case "a list with attributes among control vectors is an error" {
        doenet r#"<graph>
                    <curve name="c" through="(1, 2) (3, 4)">
                      <bezierControls>
                        <controlVectors><list type="math">(1,0)</list></controlVectors>
                      </bezierControls>
                    </curve>
                  </graph>"#;
        diagnostics["cells-unsupported"]
    }

    // Up an axis that goes down (graph.crossed-bounds), the range is still from
    // the smaller number to the larger (curve.function-range).
    case "a function's curve between reversed bounds has its range in order" {
        doenet r#"<graph xMin="8" xMax="-6"><curve name="c"><function>x^2</function></curve>
                    <curve name="d"><function domain="(0,30)">x^2</function></curve></graph>"#;
        diagnostics["cells-graph-bounds-cross"]
        expect { "c.parMin" = -6, "c.parMax" = 8, "d.parMin" = 0, "d.parMax" = 8 }
    }

    // A parameter range that is no number is an error at it, and the curve
    // is drawn as if it weren't written; an infinite one is a number
    // (DIAGNOSTICS-2.8, #5234).
    case "a parMin or a parMax that is no number is read as not written" {
        doenet r#"<graph><curve name="c" parMin="a"><function>x^2</function></curve>
                    <curve name="d" parMax="a"><function>3x</function><function>x^2</function></curve>
                    <curve name="e" parMin="-infinity" parMax="2"><function>x^2</function></curve></graph>"#;
        diagnostics["cells-bad-attribute-value", "cells-bad-attribute-value"]
        expect { "c.parMin" = -10, "d.parMin" = -10, "d.parMax" = 10, "e.parMin" = f64::NEG_INFINITY, "e.parMax" = 2 }
    }

    // A pointNumber that isn't a positive whole number is an error at it,
    // and names no point (DIAGNOSTICS-2.8, #3072); one fixed through a
    // reference names its point; one a reader decides is refused, named
    // or not, not a crash (#5336).
    case "a pointNumber that is no positive whole number names no point" {
        doenet r#"<number name="n">2</number><graph>
                    <curve name="a" through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="0">(1,1)</controlVectors></bezierControls></curve>
                    <curve name="b" through="(1,2) (3,4)"><bezierControls><controlVectors>(1,2)</controlVectors><controlVectors pointNumber="-1">(1,1)</controlVectors></bezierControls></curve>
                    <curve name="c" through="(1,2) (3,4)"><bezierControls><controlVectors name="cv" pointNumber="abc">(1,1)</controlVectors></bezierControls></curve>
                    <curve name="d" through="(1,2) (3,4)"><bezierControls><controlVectors name="dv" pointNumber="$n">(1,0)</controlVectors></bezierControls></curve></graph>
                  <p name="p">$a.controlVectors[1][1] $b.controlVectors[2][1] $c.controlVectors[1][1] $d.controlVectors[2][1] $dv.pointNumber</p><text name="t">$p.text</text>"#;
        diagnostics["cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value"]
        expect { "t.value" = "(1, 1) (1, 1) (1, 1) (1, 0) 2" }
    }

    case "a pointNumber a reader decides is followed" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <graph><curve name="c" through="(1,2) (3,4)"><bezierControls><controlVectors name="v" pointNumber="$n">(1,0)</controlVectors></bezierControls></curve>
                  <curve through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="$n">(1,0)</controlVectors></bezierControls></curve></graph>
                  <text name="t">$c.controlVectors[2][1] $v.pointNumber</text>"#;
        expect { "t.value" = "(1, 0) 2" }
    }

    // Its form and its tension from other values (#3010): each as if it
    // weren't written while it is none a spline takes, and a drag of a
    // control goes to the form shown.
    case "a spline's form and tension follow the values they are read from" {
        doenet r#"<textInput name="f" prefill="uniform"/><mathInput name="t" prefill="0.8"/>
                  <graph><curve name="c" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineForm="$f" splineTension="$t"/>
                    <curve name="u" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineForm="uniform"/>
                    <curve name="d" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)"/>
                    <point name="P" x="0" y="9"><constrainTo>$c</constrainTo></point>
                    <point name="U" x="0" y="9"><constrainTo>$u</constrainTo></point>
                    <point name="D" x="0" y="9"><constrainTo>$d</constrainTo></point></graph>
                  <boolean name="u1">$c.controlVectors = $u.controlVectors and $P.x = $U.x and $P.y = $U.y</boolean>
                  <boolean name="d1">$c.controlVectors = $d.controlVectors and $P.x = $D.x and $P.y = $D.y</boolean>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect { "u1.value" = 1, "d1.value" = 0, "c.splineForm" = "uniform" }
        request { "f.value" = "zigzag", "t.expr" = "a" }
        expect { "u1.value" = 0, "d1.value" = 1, "c.splineForm" = "centripetal", "c.splineTension" = 0.8 }
    }
}
