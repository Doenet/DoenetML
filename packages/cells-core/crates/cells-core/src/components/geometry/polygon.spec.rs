//! `<polygon>`: its vertices are a list as long as the author gave.

use crate::spec;

spec! {
    polygon;

    case "a polygon holds the vertices given, and nothing past them" {
        doenet r#"<graph><polygon name="p" vertices="(1,2) (3,5) (-5,2)"/></graph>
                  <number name="past">$p.x4</number>"#;
        // An entry read by its deprecated name (PROPERTIES-1.5, #3448).
        diagnostics["cells-entry-name"]
        expect {
            "p.numVertices" = 3, "p.vertex2" = (3, 5), "p.x3" = -5, "p.y1" = 2,
            "p.vertices" = [1, 2, 3, 5, -5, 2], "past.value" = crate::program::MISSING,
        }
        request { "p.x2" = 4, "p.y2" = 6 }
        expect { "p.vertex2" = (4, 6), "p.vertex1" = (1, 2) }
    }

    case "a whole-shape drag moves every vertex by the same shift" {
        doenet r#"<graph><polygon name="p" vertices="(0,0) (2,0) (2,2) (0,2)"/></graph>"#;
        request { "p.vertex1" = (1, 1), "p.vertex2" = (3, 1), "p.vertex3" = (3, 3), "p.vertex4" = (1, 3) }
        expect { "p.vertices" = [1, 1, 3, 1, 3, 3, 1, 3] }
    }

    case "twenty vertices, past the old cap of sixteen" {
        doenet r#"<graph><polygon name="p" vertices="(1,1) (2,4) (3,2) (4,2) (5,4) (6,1) (7,0) (8,1) (9,4) (10,2) (11,2) (12,4) (13,1) (14,0) (15,1) (16,4) (17,2) (18,2) (19,4) (20,1)"/></graph>"#;
        expect { "p.numVertices" = 20, "p.vertex20" = (20, 1), "p.x17" = 17 }
        request { "p.x20" = 30 }
        expect { "p.vertex20" = (30, 1), "p.x19" = 19 }
    }

    case "a vertex from the others, by index and by coordinate name" {
        // A parallelogram's fourth vertex from its first three.
        doenet r#"<graph>
                    <polygon name="pg" vertices="(1,2) (3,4) (-5,6) ($pg.vertex3[1]+$pg.vertex2[1]-$pg.vertex1[1], $pg.vertex3.y+$pg.vertex2.y-$pg.vertex1.y)"/>
                  </graph>"#;
        // An entry read by its deprecated name (PROPERTIES-1.5, #3448).
        diagnostics["cells-entry-name", "cells-entry-name", "cells-entry-name", "cells-entry-name", "cells-entry-name", "cells-entry-name"]
        expect { "pg.vertex4" = (-3, 8) }
        request { "pg.x1" = 0, "pg.y1" = 0 }
        expect { "pg.vertex4" = (-2, 10) }
    }

    case "over a repeat's points, one vertex per iteration (ADR 0075)" {
        doenet r#"<numberInput name="n" value="3"/>
                  <graph>
                    <setup><sequence name="s" from="1" to="$n"/></setup>
                    <repeat name="r" for="$s" valueName="v"><point x="$v" y="2$v"/></repeat>
                    <polygon name="p" vertices="$r"/>
                  </graph>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "p.numVertices" = 3, "p[3].y" = 6 }
        request { "n.value" = 2 }
        expect { "p.numVertices" = 2 }
    }

    case "a bare copy holds its referent's vertices" {
        doenet r#"<graph>
                    <polygon name="p" vertices="(0,0) (2,0) (1,1)"/>
                    <polygon name="q" extend="$p"/>
                  </graph>"#;
        expect { "q.numVertices" = 3, "q.vertex3" = (1, 1) }
        request { "q.x3" = 5 }
        expect { "p.vertex3" = (5, 1) }
    }

    case "the center is the vertices' mean, and a request on it translates them" {
        doenet r#"<graph><polygon name="p" vertices="(0,0) (4,0) (4,2) (0,2)"/></graph>"#;
        expect { "p.center" = (2, 1) }
        request { "p.center" = (5, -1) }
        expect { "p.vertices" = [3, -2, 7, -2, 7, 0, 3, 0], "p.center" = (5, -1) }
    }

    case "a center request moves the points the vertices are" {
        doenet r#"<graph>
                    <point name="a">(1,1)</point>
                    <polygon name="p" vertices="$a (3,1) (2,4)"/>
                  </graph>"#;
        expect { "p.center" = (2, 2) }
        request { "p.center" = (3, 0) }
        expect { "a.coords" = (2, -1), "p.vertices" = [2, -1, 4, -1, 3, 2] }
    }

    case "vertices of vector arithmetic: a vertex drag writes what it is of" {
        // As the current core's `polygon.test.ts` ("polygon from vector
        // operations", ADR 0083).
        doenet r#"<math name="m" fixed>(-3,2)</math>
                  <graph>
                    <point name="P">(2,1)</point>
                    <polygon vertices="2(2,-3)+(3,4) 3$P $P+2$m" name="p" />
                  </graph>"#;
        expect { "p.vertices" = [7, -2, 6, 3, -4, 5], "p.center" = (3, 2) }
        request { "p.vertex1" = (3, 5) }
        expect { "p.vertices" = [3, 5, 6, 3, -4, 5] }
        request { "p.vertex2" = (-9, -6) }
        expect { "p.vertices" = [3, 5, -9, -6, -9, 2] }
        request { "p.vertex3" = (-3, 1) }
        expect { "p.vertices" = [3, 5, 9, -9, -3, 1], "P.coords" = (3, -3) }
    }

    case "a center request one shift cannot make is dropped; a whole drag deforms" {
        // `3$P` and `$P+2$m` move by different shifts when `P` moves, so
        // no value of `P` moves both by the shift asked: a request on the
        // center is dropped (ADR 0006), where the later write to `P` would
        // land it elsewhere. Every vertex asked at once, the renderer's
        // whole drag, takes what the writes give, the first to `P` kept
        // (INTERACTION-1.4).
        doenet r#"<math name="m" fixed>(-3,2)</math>
                  <graph>
                    <point name="P">(2,1)</point>
                    <polygon vertices="2(2,-3)+(3,4) 3$P $P+2$m" name="p" />
                  </graph>"#;
        request { "p.center" = (100, -2) }
        dropped(1)
        request { "p.cx" = -3.7 }
        dropped(1)
        request { "p.vertex1" = (8, -1), "p.vertex2" = (7, 4), "p.vertex3" = (-3, 6) }
        expect { "p.vertices" = [8.0, -1.0, 7.0, 4.0, -11.0 / 3.0, 16.0 / 3.0] }
    }

    case "a whole drag moves a point two vertices share by one shift" {
        // `$P` and `$P+(2,0)` move by the same shift as `P`: both write it
        // the same value.
        doenet r#"<graph>
                    <point name="P">(1,1)</point>
                    <polygon vertices="$P $P+(2,0) (0,4)" name="p" />
                  </graph>"#;
        expect { "p.center" = (4.0 / 3.0, 2) }
        request { "p.center" = (7.0 / 3.0, 3) }
        expect { "P.coords" = (2, 2), "p.vertices" = [2, 2, 4, 2, 1, 5] }
    }

    case "a rigid polygon's center translates it" {
        doenet r#"<graph><polygon name="p" rigid vertices="(0,0) (3,0) (0,3)"/></graph>"#;
        expect { "p.center" = (1, 1) }
        request { "p.center" = (2, 3) }
        expect { "p.vertices" = [1, 2, 4, 2, 1, 5] }
    }

    // #3016: up to `MAX_VERTICES`, through the wide input buffer.
    case "past 32 vertices it has a center, a perimeter and an area" {
        doenet r#"<graph><polygon name="p" vertices="(1,0) (2,0) (3,0) (4,0) (5,0) (6,0) (7,0) (8,0) (9,0) (10,0) (11,0) (12,0) (13,0) (14,0) (15,0) (16,0) (17,0) (18,0) (19,0) (20,0) (21,0) (22,0) (23,0) (24,0) (25,0) (26,0) (27,0) (28,0) (29,0) (30,0) (31,0) (32,0) (33,0)"/></graph>"#;
        expect { "p.numVertices" = 33, "p.x33" = 33, "p.center" = (17, 0), "p.perimeter" = 64, "p.area" = 0 }
        request { "p.center" = (18, 1) }
        expect { "p.x1" = 2, "p.y1" = 1, "p.x33" = 34 }
    }

    case "a rigid polygon drags as one shape" {
        doenet r#"<graph><polygon name="p" rigid vertices="(0,0) (2,0) (0,2)"/></graph>"#;
        request { "p.vertex1" = (1, 1), "p.vertex2" = (3, 1), "p.vertex3" = (1, 3) }
        expect { "p.vertices" = [1, 1, 3, 1, 1, 3] }
    }

    // INTERACTION-1.4, #4142.
    case "a rigid polygon with vertices on a grid turns only to where they all land on it" {
        doenet r#"<graph>
                    <point name="b">(2,0)<constrainToGrid/></point><point name="c">(1,3)<constrainToGrid/></point>
                    <polygon name="p" rigid vertices="(0,0) $b $c"/>
                  </graph>"#;
        request { "p.vertex1" = (0.4, -0.28) }
        dropped(1)
        expect { "p.vertices" = [0, 0, 2, 0, 1, 3] }
        request { "p.vertex1" = (1.81, -0.16) }
        expect { "p.vertices" = [2, 0, 2, 2, -1, 1], "b.coords" = (2, 2) }
    }

    case "with a vertex held in place, one that may not translate stays" {
        doenet r#"<graph>
                    <point name="b" fixed>(2,0)</point>
                    <polygon name="p" rigid allowTranslation="false" vertices="(0,0) $b (1,3)"/>
                    <polygon name="q" preserveSimilarity rotateAround="vertex" rotationVertex="1" vertices="(0,0) (2,0) (1,3)"/>
                  </graph>"#;
        request { "p.vertex1" = (2, 2) }
        dropped(1)
        expect { "p.vertices" = [0, 0, 2, 0, 1, 3] }
        // The vertex it scales about scales, and turns, nothing.
        request { "q.vertex1" = (2, 2) }
        dropped(1)
        expect { "q.vertices" = [0, 0, 2, 0, 1, 3] }
    }

    case "a rigid polygon has at most 31 vertices" {
        doenet r#"<graph><polygon name="p" rigid vertices="(1,0) (2,0) (3,0) (4,0) (5,0) (6,0) (7,0) (8,0) (9,0) (10,0) (11,0) (12,0) (13,0) (14,0) (15,0) (16,0) (17,0) (18,0) (19,0) (20,0) (21,0) (22,0) (23,0) (24,0) (25,0) (26,0) (27,0) (28,0) (29,0) (30,0) (31,0) (32,0)"/></graph>"#;
        diagnostics["cells-unsupported"]
    }

    case "a rigid polygon turns about its centroid when one vertex is dragged" {
        // The centroid is (1, 3). Vertex 2, (-4, -1), asked for (3, 0.5):
        // a quarter turn counterclockwise, at half the length.
        doenet r#"<graph name="g1">
                    <point name="p1">(3,7)</point><point name="p2">(-4,-1)</point>
                    <point name="p3">(8,2)</point><point name="p4">(-3,4)</point>
                    <polygon vertices="$p1 $p2 $p3 $p4" name="pg" rigid/>
                  </graph>
                  <graph name="g2">
                    <polygon extend="$g1.pg" name="pg"/>
                    <list type="point" extend="$pg.vertices" name="vs"/>
                  </graph>
                  <graph extend="$g2" name="g3"/>"#;
        expect { "g1.pg.numVertices" = 4 }
        request { "g1.pg.x2" = 3, "g1.pg.y2" = 0.5 }
        expect {
            "p1.coords" = (-3, 5), "p2.coords" = (5, -2),
            "p3.coords" = (2, 10), "p4.coords" = (0, -1),
            // The copies see the same vertices.
            "g3.pg.x1" = -3, "g3.vs[2].coords" = (5, -2),
        }
        // Every vertex of the copy asked for a different shift: it moves
        // by the smallest, (3, 2).
        request {
            "g3.pg.x1" = 0, "g3.pg.y1" = 7, "g3.pg.x2" = 9, "g3.pg.y2" = 2,
            "g3.pg.x3" = 7, "g3.pg.y3" = 16, "g3.pg.x4" = 6, "g3.pg.y4" = 7,
        }
        expect {
            "p1.coords" = (0, 7), "p2.coords" = (8, 0),
            "p3.coords" = (5, 12), "p4.coords" = (3, 1),
        }
    }

    case "its perimeter and the area it encloses follow its vertices" {
        doenet r#"<graph><polygon name="p" vertices="(0,0) (5,0) (6,1) (5,2) (0,10)"/><triangle name="t"/></graph>"#;
        expect {
            "p.area" = 31, "p.perimeter" = 15.0 + 2.0 * 2f64.sqrt() + 89f64.sqrt(),
            "t.area" = 0.5, "t.perimeter" = 2.0 + 2f64.sqrt(),
        }
        request { "p.vertex2" = (-8, -4) }
        expect { "p.area" = 36.5, "p.perimeter" = 80f64.sqrt() + 221f64.sqrt() + 2f64.sqrt() + 89f64.sqrt() + 10.0 }
    }

    case "whether its reflect action may reflect it" {
        doenet r#"<graph><polygon name="p" vertices="(0,0) (1,0) (0,1)" allowReflection="false"/><triangle name="t"/><polyline name="l"/></graph>"#;
        expect { "p.allowReflection" = 0, "t.allowReflection" = 1, "l.allowReflection" = 1 }
    }

    // How many vertices, a property of the list of them (#3852).
    case "its vertices count themselves" {
        doenet r#"<graph><polygon name="p" vertices="(0,0) (1,0) (1,1) (0,1)"/><polyline name="l" vertices="(0,0) (1,0)"/></graph>
                  <number name="n">$p.vertices.numItems + 10 $l.vertices.numItems</number>"#;
        expect { "n.value" = 24 }
    }

    // A shape that names two of its own points, or two that name each
    // other's, is asked of once, not twice as often at each step (fuzz
    // round 5: the load ran out of memory).
    case "vertices that name the shape's own load" {
        doenet r#"<graph><polygon name="q" vertices="(1,2) (3,4) (5, $q.vertices[2]+$q.vertices[1])"/>
                  <polygon name="a" vertices="$b.vertices[1] $b.vertices[2]"/><polygon name="b" vertices="$a.vertices[1] $a.vertices[2]"/></graph>"#;
        diagnostics["cells-bad-math", "doenet-e0005", "doenet-e0005", "doenet-e0005", "doenet-e0005"]
    }
}
