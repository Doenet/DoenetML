//! `<regularPolygon>`: its vertices from a center, a vertex or two and a
//! size, its sizes, and where a request lands: one vertex turns and scales
//! it about its center, the center moves it. Its count is state, a
//! structural count (ADR 0091): a change rebuilds it, keeping the size
//! given.

use crate::fmath;
use crate::spec;
use std::f64::consts::PI;

spec! {
    regular_polygon;

    case "no attributes: a triangle about the origin, a vertex at (1, 0)" {
        doenet r#"<graph><regularPolygon name="p"/></graph>"#;
        expect {
            "p.numVertices" = 3, "p.numSides" = 3, "p[1].coords" = (1, 0),
            "p[2].coords" = (-0.5, 3f64.sqrt() / 2.0), "p.center" = (0, 0),
            "p.circumradius" = 1, "p.radius" = 1, "p.inradius" = 0.5,
        }
        // One vertex turns and scales it about the center.
        request { "p[2].coords" = (0, 2) }
        expect { "p[1].coords" = (3f64.sqrt(), -1), "p.center" = (0, 0), "p.circumradius" = 2 }
        // The center and the first vertex together: a whole drag.
        request { "p.center" = (1, 1), "p[1].coords" = (3f64.sqrt() + 1.0, 0) }
        expect { "p.center" = (1, 1), "p[2].coords" = (1, 3) }
        // The center alone translates it.
        request { "p.center" = (0, 0) }
        expect { "p[2].coords" = (0, 2), "p.circumradius" = 2 }
    }

    case "every vertex dragged together moves the center to their mean" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" center="(0,0)" circumRadius="1"/></graph>"#;
        // The renderer's whole drag (`movePolygon`): every vertex at once.
        request {
            "p[1].coords" = (2, 1), "p[2].coords" = (1, 2),
            "p[3].coords" = (0, 1), "p[4].coords" = (1, 0),
        }
        expect {
            "p.center" = (1, 1), "p.circumradius" = 1,
            "p[1].coords" = (2, 1), "p[3].coords" = (0, 1),
        }
        // Two of them, the others where they are: the mean of all four.
        request { "p[1].coords" = (4, 1), "p[3].coords" = (2, 1) }
        expect { "p.center" = (2, 1), "p[1].coords" = (4, 1) }
    }

    case "a square of a given area, and its sizes" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" area="100"/></graph>"#;
        expect {
            "p[1].coords" = (50f64.sqrt(), 0), "p.inradius" = 5, "p.apothem" = 5,
            "p.sideLength" = 10, "p.perimeter" = 40, "p.area" = 100,
        }
    }

    case "an area from a number, which a vertex drag writes" {
        doenet r#"<number name="a">2</number>
                  <graph><regularPolygon name="p" numVertices="4" area="$a"/></graph>"#;
        expect { "p[1].coords" = (1, 0) }
        request { "p[1].coords" = (0, 3) }
        expect { "a.value" = 18, "p[2].coords" = (-3, 0) }
    }

    case "a pentagon of a given side about a center" {
        doenet r#"<graph><regularPolygon name="p" numSides="5" sideLength="2" center="(4,2)"/></graph>"#;
        expect { "p[1].coords" = (4.0 + 1.0 / fmath::sin(PI / 5.0), 2), "p.sideLength" = 2 }
    }

    case "a hexagon of a given inradius" {
        doenet r#"<graph><regularPolygon name="p" numVertices="6" inRadius="3" center="(-2,5)"/></graph>"#;
        expect { "p[1].coords" = (-2.0 + 3.0 / fmath::cos(PI / 6.0), 5), "p.inradius" = 3 }
    }

    case "a center and a vertex; the sizes are not used" {
        doenet r#"<graph>
                    <point name="c">(1, 1)</point>
                    <regularPolygon name="p" center="$c" vertices="(3,1)" circumRadius="7"/>
                  </graph>"#;
        // The size the points give: a warning at `circumRadius` (#4071).
        diagnostics["cells-attribute-ignored"]
        expect { "p[2].coords" = (0, 1.0 + 3f64.sqrt()), "p.circumradius" = 2 }
        // A whole drag moves the center's point.
        request { "p.center" = (2, 2), "p[1].coords" = (4, 2) }
        expect { "c.coords" = (2, 2), "p[1].coords" = (4, 2) }
    }

    case "one vertex: the center a circumradius to its left" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" vertices="(2,3)"/></graph>"#;
        expect {
            "p.center" = (1, 3), "p[1].coords" = (2, 3), "p[2].coords" = (1, 4),
            "p[3].coords" = (0, 3), "p[4].coords" = (1, 2),
        }
        request { "p[3].coords" = (-1, 3) }
        expect { "p.center" = (1, 3), "p[1].coords" = (3, 3) }
    }

    case "two adjacent vertices, counterclockwise" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" vertices="(0,0) (1,0)"/></graph>"#;
        expect { "p.center" = (0.5, 0.5), "p[3].coords" = (1, 1), "p[4].coords" = (0, 1) }
        request { "p[3].coords" = (2, 2) }
        expect { "p[1].coords" = (-1, -1), "p[2].coords" = (2, -1), "p[4].coords" = (-1, 2) }
    }

    case "the circumradius, bound to an input, scales it" {
        doenet r#"<graph><regularPolygon name="p"/></graph>
                  <mathInput name="r" bindValueTo="$p.circumradius"/>"#;
        request { "r.value" = 2 }
        expect { "p[1].coords" = (2, 0), "p.center" = (0, 0) }
    }

    case "a circumradius from a number, which a vertex drag writes" {
        doenet r#"<number name="n">2</number>
                  <graph><regularPolygon name="p" numVertices="4" circumRadius="$n"/></graph>"#;
        expect { "p[2].coords" = (0, 2) }
        request { "p[1].coords" = (3, 0) }
        expect { "n.value" = 3, "p[3].coords" = (-3, 0) }
    }

    case "the count written is its first value: an input bound to it rebuilds it" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" circumRadius="2"/></graph>
                  <mathInput name="n" bindValueTo="$p.numVertices"/>
                  <mathInput name="s" bindValueTo="$p.numSides"/>"#;
        expect { "p.numVertices" = 4, "p[4].coords" = (0, -2) }
        request { "n.value" = 6 }
        expect { "p.numVertices" = 6, "p[6].coords" = (1, -3f64.sqrt()), "p.circumradius" = 2 }
        request { "s.value" = 3 }
        expect { "p.numVertices" = 3, "p[2].coords" = (-1, 3f64.sqrt()) }
    }

    case "a size given keeps its size when the count changes" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" area="16"/></graph>
                  <mathInput name="n" bindValueTo="$p.numVertices"/>"#;
        expect { "p.sideLength" = 4 }
        request { "n.value" = 6 }
        expect { "p.numVertices" = 6, "p.area" = 16 }
    }

    case "two vertices keep their places when the count changes" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" vertices="(0,0) (1,0)"/></graph>
                  <mathInput name="n" bindValueTo="$p.numVertices"/>"#;
        request { "n.value" = 6 }
        expect { "p[1].coords" = (0, 0), "p[2].coords" = (1, 0), "p.sideLength" = 1 }
    }

    case "a count from a number, which an input writes" {
        doenet r#"<number name="k">5</number>
                  <graph><regularPolygon name="p" numVertices="$k"/></graph>
                  <mathInput name="n" bindValueTo="$p.numVertices"/>"#;
        // A reader writes the count through the input (DIAGNOSTICS-2.9).
        diagnostics["cells-setting-default"]
        expect { "p.numVertices" = 5 }
        request { "n.value" = 8 }
        expect { "k.value" = 8, "p.numVertices" = 8, "p[3].coords" = (0, 1) }
    }

    case "its vertices by name, and a point list of them" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4"/>
                  <point name="v2" extend="$p.vertex2"/>
                  <point name="v3" extend="$p.vertices[3]"/>
                  <list type="point" name="vs" extend="$p.vertices"/></graph>"#;
        expect {
            "v2.coords" = (0, 1), "v3.coords" = (-1, 0), "vs.numPoints" = 4,
            "vs[4].coords" = (0, -1),
        }
        request { "vs[2].coords" = (0, 3) }
        expect { "p[1].coords" = (3, 0), "v3.coords" = (-3, 0) }
    }

    case "a copy and a clone in a copied graph share its state" {
        doenet r#"<graph name="g"><regularPolygon name="p" numVertices="4"/></graph>
                  <graph name="g2"><regularPolygon name="q" extend="$p"/></graph>
                  <graph name="g3" extend="$g2"/>
                  <mathInput name="n" bindValueTo="$p.numVertices"/>"#;
        expect { "q.numVertices" = 4, "g3.q[2].coords" = (0, 1) }
        request { "g3.q[1].coords" = (2, 0) }
        expect { "p[2].coords" = (0, 2), "q.circumradius" = 2 }
        request { "n.value" = 5 }
        expect { "g3.q.numVertices" = 5, "q[5].coords" = (2.0 * fmath::cos(0.4 * PI), -2.0 * fmath::sin(0.4 * PI)) }
    }

    // A vertex shown in text is its coordinates.
    case "a vertex shows its coordinates in text" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4"/></graph>
                  <text name="t">$p.vertex1 $p.vertices[1]</text>"#;
        expect { "t.value" = "(1, 0) (1, 0)" }
    }

    // Past the most vertices it holds it is drawn with as many, and says so.
    case "more vertices than a regular polygon holds" {
        doenet r#"<graph><regularPolygon name="p" numVertices="130"/></graph>"#;
        diagnostics["cells-limit-reached"]
        expect { "p.numVertices" = 100 }
    }

    case "more vertices from an input than a regular polygon holds" {
        doenet r#"<graph><regularPolygon name="p" numVertices="$n"/></graph><mathInput name="n" prefill="130"/>"#;
        diagnostics["cells-limit-reached", "cells-setting-default"]
        expect { "p.numVertices" = 100 }
        request { "n.value" = 4 }
        expect { "p.numVertices" = 4 }
        request { "n.value" = 200 }
        expect { "p.numVertices" = 100 }
    }

    // A size by its other name (`radius`) written empty is read as not
    // written (DIAGNOSTICS-2.8, #4169).
    case "an empty radius gives way to the area" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" radius="" area="8"/></graph>"#;
        diagnostics["doenet-e0072"]
        expect { "p[1].coords" = (2, 0) }
    }

    // A number is no center: an error at it, and the polygon is made
    // (#4070).
    case "a number for the center" {
        doenet r#"<graph><regularPolygon name="p" numVertices="4" center="3"/></graph><text name="t">$p.numVertices</text>"#;
        diagnostics["cells-bad-math"]
        expect { "t.value" = "4" }
    }
}
