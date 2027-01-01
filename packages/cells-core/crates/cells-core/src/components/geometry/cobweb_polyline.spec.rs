//! `<cobwebPolyline>`: the scenarios of the current core's
//! `cobwebpolyline.test.ts`.

use crate::spec;

spec! {
    cobweb_polyline;

    case "a logistic cobweb, vertices placed, attracted and graded" {
        doenet r#"<function name="f" variables="x">1/3*x*(3-x)+x</function>
                  <numberInput name="n" value="1"/>
                  <point name="P1" x="-1.5" y="0">
                    <attractToGrid dx="0.2" xThreshold="0.05"/>
                  </point>
                  <graph xMin="-2" xMax="5" yMin="-2.2" yMax="4.5" name="g">
                    <cobwebPolyline name="cw" attractThreshold="0.2" numPoints="$n"
                        function="$f" initialPoint="$P1" numIterationsRequired="3"/>
                  </graph>"#;
        diagnostics["cells-setting-default"]
        expect { "cw.numPoints" = 1, "cw.numVertices" = 1, "cw.vertex1" = (-1.5, 0),
                 "cw.numIterateValues" = 1,
                 "cw.numGradedVertices" = 0, "cw.fractionCorrectVerticesAdjusted" = 0,
                 "cw.numGradedVerticesAdjusted" = 5, "cw.initialPoint" = (-1.5, 0) }
        // The first vertex is the initial point, attracted to the grid.
        request { "cw.vertex1" = (1.02, 0) }
        expect { "P1.coords" = (1, 0), "cw.vertex1" = (1, 0) }
        // A new vertex starts at the graph's center.
        request { "n.value" = 2 }
        expect { "cw.numPoints" = 2, "cw.vertex2" = (1.5, 1.15),
                 "cw.numIterateValues" = 2, "cw.numGradedVertices" = 1 }
        request { "cw.vertex2" = (3, 4) }
        expect { "cw.vertex2" = (3, 4), "cw.numCorrectVertices" = 0 }
        // Within the threshold: on the graph.
        request { "cw.vertex2" = (1, 1.6) }
        expect { "cw.vertex2" = (1, 5.0 / 3.0), "cw.numCorrectVertices" = 1,
                 "cw.fractionCorrectVertices" = 1, "cw.fractionCorrectVerticesAdjusted" = 0.2 }
        request { "n.value" = 3 }
        expect { "cw.vertex3" = (1.5, 1.15), "cw.fractionCorrectVerticesAdjusted" = 0.2 }
        // On the diagonal.
        request { "cw.vertex3" = (1.6, 1.6) }
        expect { "cw.vertex3" = (5.0 / 3.0, 5.0 / 3.0), "cw.fractionCorrectVerticesAdjusted" = 0.4 }
        request { "n.value" = 4 }
        request { "cw.vertex4" = (1, 2) }
        expect { "cw.vertex4" = (1, 2),
                 "cw.fractionCorrectVerticesAdjusted" = 0.4 }
        request { "cw.vertex4" = (1.6, 2.4) }
        expect { "cw.vertex4" = (5.0 / 3.0, 65.0 / 27.0), "cw.fractionCorrectVerticesAdjusted" = 0.6 }
        // A vertex taken away is remembered.
        request { "n.value" = 3 }
        expect { "cw.fractionCorrectVerticesAdjusted" = 0.4, "cw.numIterateValues" = 2 }
        request { "n.value" = 4 }
        expect { "cw.vertex4" = (5.0 / 3.0, 65.0 / 27.0), "cw.fractionCorrectVerticesAdjusted" = 0.6 }
        request { "n.value" = 5 }
        request { "cw.vertex5" = (2.4, 2.4) }
        expect { "cw.vertex5" = (65.0 / 27.0, 65.0 / 27.0), "cw.fractionCorrectVerticesAdjusted" = 0.8 }
        request { "n.value" = 6 }
        request { "cw.vertex6" = (2.4, 3) }
        expect { "cw.fractionCorrectVerticesAdjusted" = 1 }
        request { "n.value" = 7 }
        request { "cw.vertex7" = (3, 1) }
        expect { "cw.fractionCorrectVerticesAdjusted" = 5.0 / 6.0 }
    }

    case "a bad initial point, locked to the solution" {
        doenet r#"<function name="f">x^2</function>
                  <mathInput name="x0"/>
                  <graph>
                    <cobwebPolyline name="cw" numPoints="18" function="$f"
                        initialPoint="$x0" lockToSolution/>
                  </graph>"#;
        diagnostics["cells-setting-default"]
        // A locked vertex is where it belongs whatever is asked: a request
        // on one is dropped.

        expect { "cw.numPoints" = 18, "cw.lockToSolution" = 1, "cw.fractionCorrectVertices" = 1,
                 // From a blank, a blank (VALUES-2.3, #5535).
                 "cw.vertex2" = (crate::program::MISSING, crate::program::MISSING),
                 "cw.vertex18" = (crate::program::MISSING, crate::program::MISSING) }
        request { "x0.expr" = "0.9" }
        expect { "cw.vertex1" = (0.9, 0), "cw.vertex2" = (0.9, 0.81),
                 "cw.vertex3" = (0.81, 0.81) }
        // A drag is dropped: the vertex stays where it belongs.
        request { "cw.vertex2" = (3, 3) }
        dropped(2)
        expect { "cw.vertex2" = (0.9, 0.81) }
        request { "x0.expr" = "(1.1,3)" }
        expect { "cw.vertex1" = (1.1, 3), "cw.vertex2" = (1.1, 1.2100000000000002) }
    }

    // `lockToSolution` from a value that changes (#3010, ATTRIBUTES-1.2):
    // held where they belong while it is true, back where they were placed
    // once it isn't. One past a live count is no part of either.
    case "locked while an input says so" {
        doenet r#"<function name="f">x/2</function><booleanInput name="L" prefill="true"/>
                  <mathInput name="n" prefill="3"/>
                  <graph>
                    <cobwebPolyline name="cw" numPoints="3" function="$f" initialPoint="(4,0)" lockToSolution="$L"/>
                    <cobwebPolyline name="cv" numPoints="$n" function="$f" initialPoint="(4,0)" lockToSolution="not $L"/>
                  </graph>"#;
        diagnostics["cells-setting-default"]
        expect { "cw.lockToSolution" = 1, "cw.vertex2" = (4, 2), "cw.vertex3" = (2, 2),
                 "cw.fractionCorrectVertices" = 1, "cv.lockToSolution" = 0,
                 "cv.vertex2" = (0, 0), "cv.fractionCorrectVertices" = 0.5 }
        request { "cw.vertex2" = (7, 7) }
        dropped(2)
        expect { "cw.vertex1" = (4, 0), "cw.vertex2" = (4, 2), "cw.vertex3" = (2, 2) }
        request { "L.value" = 0 }
        expect { "cw.vertex2" = (0, 0), "cw.fractionCorrectVertices" = 0.5,
                 "cv.vertex2" = (4, 2), "cv.vertex3" = (2, 2), "cv.fractionCorrectVertices" = 1 }
        request { "cw.vertex2" = (4.1, 2.1) }
        expect { "cw.vertex2" = (4, 2), "cw.fractionCorrectVertices" = 0.5 }
        request { "cw.vertex3" = (7, 7) }
        expect { "cw.vertex3" = (7, 7) }
        request { "L.value" = 1 }
        expect { "cw.vertex3" = (2, 2), "cw.fractionCorrectVertices" = 1 }
    }

    case "more points than a cobweb holds" {
        doenet r#"<function name="f">x^2</function>
                  <graph>
                    <cobwebPolyline name="cw" numPoints="130" function="$f"
                        initialPoint="(0.5, 0)" lockToSolution/>
                  </graph>"#;
        diagnostics["cells-limit-reached"]
        expect { "cw.numPoints" = 100, "cw.vertex2" = (0.5, 0.25) }
    }

    // CORE-REQUESTS row 246: every vertex asked for is there, whether the
    // count is written or a value's.
    case "a cobweb of many points" {
        doenet r#"<function name="f">x+1</function>
                  <graph>
                    <cobwebPolyline name="cw" numPoints="100" function="$f" initialPoint="(0, 0)" lockToSolution/>
                    <cobwebPolyline name="cv" numPoints="$n" function="$f" initialPoint="(0, 0)" lockToSolution/>
                  </graph>
                  <mathInput name="n" prefill="20"/>"#;
        diagnostics["cells-setting-default"]
        expect { "cw.numPoints" = 100, "cw.vertex100" = (49, 50), "cw.fractionCorrectVertices" = 1,
                 "cv.numPoints" = 20, "cv.vertex20" = (9, 10) }
        request { "n.value" = 60 }
        expect { "cv.numPoints" = 60, "cv.vertex60" = (29, 30) }
    }

    // Past the most it holds, it is drawn with as many.
    case "a count from an input past what a cobweb holds" {
        doenet r#"<function name="f">x+1</function>
                  <graph><cobwebPolyline name="cv" numPoints="$n" function="$f" initialPoint="(0, 0)" lockToSolution/></graph>
                  <mathInput name="n" prefill="20"/>"#;
        diagnostics["cells-setting-default"]
        request { "n.value" = 130 }
        expect { "cv.numPoints" = 100 }
        request { "n.value" = 5 }
        expect { "cv.numPoints" = 5, "cv.vertex5" = (2, 2) }
    }

    case "a count from an input past what a cobweb holds at the load" {
        doenet r#"<function name="f">x+1</function>
                  <graph><cobwebPolyline name="cv" numPoints="$n" function="$f" initialPoint="(0, 0)" lockToSolution/></graph>
                  <mathInput name="n" prefill="130"/>"#;
        diagnostics["cells-limit-reached", "cells-setting-default"]
        expect { "cv.numPoints" = 100, "cv.vertex100" = (49, 50) }
    }

    case "the center of a cobweb of many points" {
        doenet r#"<function name="f">x+1</function>
                  <graph><cobwebPolyline name="cw" numPoints="100" function="$f" initialPoint="(0, 0)" lockToSolution/></graph>
                  <number name="m">$cw.center.x</number>"#;
        expect { "m.value" = 24.5 }
    }

    case "a vertex with no numeric value is never marked correct" {
        doenet r#"<function name="f">3x(1-x)</function>
                  <graph>
                    <cobwebPolyline name="cw" function="$f" numPoints="3"
                        initialPoint="(0.5,0)" defaultPoint="(a,b)" attractThreshold="0.5"/>
                  </graph>"#;
        expect { "cw.correctVertices" = [0.0, 0.0, f64::NAN] }
        request { "cw.vertex2" = (0.5, 0.75) }
        expect { "cw.correctVertices" = [1.0, 0.0, f64::NAN],
                 "cw.numCorrectVertices" = 1 }
    }

    case "without an initial point, the first vertex is its own" {
        doenet r#"<function name="f">x/2</function>
                  <graph><cobwebPolyline name="cw" function="$f" numPoints="3"/></graph>"#;
        expect { "cw.vertex1" = (0, 0), "cw.vertex2" = (0, 0),
                 // Its function's curve, drawn with it, over the graph's
                 // x-range.
                 "cw.curve" = 1, "cw.xmin" = -10, "cw.xmax" = 10, "cw.samples" = -5 }
        request { "cw.vertex1" = (2, 0) }
        request { "cw.vertex2" = (2, 1) }
        request { "cw.vertex3" = (1, 1) }
        expect { "cw.vertices" = [2, 0, 2, 1, 1, 1], "cw.initialPoint" = (2, 0),
                 "cw.iterateValues" = [2.0, 1.0, f64::NAN], "cw.correctVertices" = [1.0, 1.0, f64::NAN] }
    }

    case "a repeat over its iterate values counts their live length" {
        doenet r#"<function name="f">x/2</function>
                  <graph><cobwebPolyline name="cw" function="$f" numPoints="3" initialPoint="(2,0)"/></graph>
                  <repeat name="r" for="$cw.iterateValues" valueName="x" indexName="i">
                    <number name="k">$x</number>
                  </repeat>"#;
        expect { "cw.numIterateValues" = 2, "r.count" = 2, "r[1].k.value" = 2 }
        request { "cw.vertex2" = (2, 1) }
        expect { "r[2].k.value" = 1 }
    }

    // `variable` names the iterates for a renderer, the function's
    // variable without it; what is iterated is the same.
    case "the variable the iterates are named by" {
        doenet r#"<function name="f" variables="x">x^2</function>
                  <graph>
                    <cobwebPolyline name="cw" function="$f" initialPoint="(0.5, 0)" variable="z"/>
                    <cobwebPolyline name="dw" function="$f" initialPoint="(0.5, 0)"/>
                  </graph>"#;
        expect { "cw.variable" = "z", "dw.variable" = "x" }
    }

    // Its first vertex is the initial point, which is not graded: moving
    // it with no other shown can't change a credit that reads the
    // fraction, so the answer stays just submitted (row 218); with a
    // graded one shown, it can.
    case "a vertex not graded leaves an answer just submitted" {
        doenet r#"<function name="f">x(4-x)</function><mathInput name="n" prefill="1"/>
                  <setup><point name="ip" x="0" y="0"/></setup>
                  <graph><cobwebPolyline name="cw" function="$f" numPoints="$n" initialPoint="$ip"/></graph>
                  <answer name="a"><award credit="$cw.fractionCorrectVerticesAdjusted"><when>true</when></award>
                    <considerAsResponses><number>$cw.numIterateValues</number>$cw.vertices</considerAsResponses></answer>"#;
        diagnostics["cells-setting-default"]
        act("a", "submitAnswer")
        expect { "a.justSubmitted" = 1, "a.credit" = 0 }
        request { "cw.vertex1" = (1, 0) }
        expect { "ip.x" = 1, "a.justSubmitted" = 1 }
        request { "n.expr" = "2" }
        expect { "a.justSubmitted" = 0 }
        act("a", "submitAnswer")
        expect { "a.justSubmitted" = 1 }
        request { "cw.vertex1" = (2, 0) }
        expect { "a.justSubmitted" = 0 }
    }
}
