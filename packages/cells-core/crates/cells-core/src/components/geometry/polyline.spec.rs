//! `<polyline>`: a polygon that is not closed, its vertices a list as long
//! as the author gave, or as a repeat it names has iterations.

use crate::spec;

spec! {
    polyline;

    case "a polyline holds the vertices given, and its length is its edges'" {
        doenet r#"<graph><polyline name="p" vertices="(0,0) (3,4) (3,0)"/></graph>"#;
        expect {
            "p.numVertices" = 3, "p.vertex2" = (3, 4), "p.x3" = 3,
            "p.vertices" = [0, 0, 3, 4, 3, 0], "p.length" = 9,
        }
        request { "p.x2" = 0 }
        expect { "p.vertex2" = (0, 4), "p.length" = 9 }
    }

    case "vertices that are points move the points" {
        doenet r#"<graph>
                    <point name="a">(1,1)</point>
                    <polyline name="p" vertices="$a (3,1) (2,4)"/>
                    <polyline name="q" extend="$p"/>
                  </graph>"#;
        expect { "q.numVertices" = 3, "q.vertex1" = (1, 1) }
        request { "q.x1" = 5, "q.y1" = 6 }
        expect { "a.coords" = (5, 6), "p.vertex1" = (5, 6) }
    }

    case "over a repeat's points: one vertex per iteration, rebuilt with the count (ADR 0075)" {
        doenet r#"<numberInput name="n" value="3"/>
                  <graph>
                    <setup><sequence name="s" from="1" to="$n"/></setup>
                    <repeat name="r" for="$s" valueName="v"><point x="$v" y="0"/></repeat>
                    <polyline name="p" vertices="$r"/>
                  </graph>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "p.numVertices" = 3, "p[2].x" = 2, "p[3].y" = 0 }
        // A vertex's request writes the point it is.
        request { "p[2].y" = 5 }
        expect { "r[2][1].y" = 5, "p[2].y" = 5 }
        request { "n.value" = 4 }
        expect { "p.numVertices" = 4, "p[4].x" = 4, "p[2].y" = 5 }
    }

    case "points beside a repeat's are vertices before and after its, each written by a request (#4852, ADR 0075)" {
        doenet r#"<numberInput name="n" value="2"/>
                  <graph>
                    <point name="A">(7,7)</point>
                    <repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence>
                    <polygon name="p" vertices="(2,5) (0,6) $r $A"/>
                    <polyline name="q" vertices="$r (9,9)"/>
                  </graph>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "p.numVertices" = 5, "p[1].x" = 2, "p[2].y" = 6, "p[3].x" = 1, "p[4].x" = 2, "p[5].y" = 7,
                 "q.numVertices" = 3, "q[1].x" = 1, "q[3].x" = 9 }
        // A written vertex holds what a request writes; one of the repeat's
        // writes its point; one a point gives writes that point.
        request { "p[2].y" = 8 }
        expect { "p[2].y" = 8 }
        request { "p[4].y" = 3 }
        expect { "r[2][1].y" = 3, "p[4].y" = 3, "q[2].y" = 3 }
        request { "q[3].x" = 4 }
        expect { "q[3].x" = 4 }
        request { "p[5].coords" = (4, 8) }
        expect { "A.x" = 4, "A.y" = 8 }
        request { "q[3].y" = 1 }
        expect { "q[3].y" = 1 }
        request { "n.value" = 3 }
        expect { "p.numVertices" = 6, "p[1].x" = 2, "p[2].y" = 8, "p[5].x" = 3, "p[6].x" = 4,
                 "q.numVertices" = 4, "q[4].x" = 4, "q[4].y" = 1 }
    }

    case "a repeat of several points an iteration gives each as a vertex, in order, alone or beside others (#4852, ADR 0075)" {
        doenet r#"<numberInput name="n" value="2"/>
                  <graph name="g">
                    <repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point><point>($v,1)</point></repeatForSequence>
                    <polyline name="p" vertices="(2,5) $r (0,6)"/>
                    <polygon name="q" vertices="$r"/>
                    <polyline name="e" extend="$p"/>
                  </graph>
                  <graph name="h" copy="$g"/>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "p.numVertices" = 6, "p[1].y" = 5, "p[2].x" = 1, "p[2].y" = 0, "p[3].x" = 1, "p[3].y" = 1,
                 "p[4].x" = 2, "p[4].y" = 0, "p[5].x" = 2, "p[5].y" = 1, "p[6].y" = 6,
                 "q.numVertices" = 4, "q[2].y" = 1, "q[3].x" = 2, "e.numVertices" = 6, "e[5].x" = 2,
                 "h.p.numVertices" = 6, "h.p[5].x" = 2, "h.q[4].y" = 1 }
        // A request on a vertex writes the point it is; a copied graph's,
        // the copy's.
        request { "p[5].y" = 3 }
        expect { "r[2][2].y" = 3, "q[4].y" = 3, "e[5].y" = 3, "p[4].y" = 0, "h.p[5].y" = 1 }
        request { "h.q[3].y" = 7 }
        expect { "h.p[4].y" = 7, "p[4].y" = 0 }
        request { "p[6].x" = 4 }
        expect { "p[6].x" = 4 }
        request { "n.value" = 3 }
        expect { "p.numVertices" = 8, "p[5].y" = 3, "p[6].x" = 3, "p[7].y" = 1, "p[8].x" = 4, "q.numVertices" = 6, "q[6].x" = 3 }
        request { "n.value" = 0 }
        expect { "p.numVertices" = 2, "p[2].x" = 4, "q.numVertices" = 0 }
    }

    case "a vertex beside a repeat's that reads its count refuses a request on that coordinate of every vertex (#4852)" {
        doenet r#"<math name="n">2</math>
                  <graph>
                    <repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence>
                    <polygon name="p" vertices="($n,5) (0,6) $r"/>
                  </graph>"#;
        // A request writes one cell of the vertex the shape's iterations
        // share: one that could change how many there are is refused.
        diagnostics["cells-request-reaches-its-source-twice"]
        expect { "p.numVertices" = 4, "p[1].x" = 2, "p[4].x" = 2 }
        request { "p[3].x" = 5 }
        dropped(1)
        expect { "n.value" = 2, "r[1][1].x" = 1 }
        request { "p[3].y" = 5 }
        expect { "r[1][1].y" = 5 }
    }

    case "an extend of one, and a clone in a copied graph, follow it (ADR 0075)" {
        doenet r#"<numberInput name="n" value="2"/>
                  <graph name="g1">
                    <setup><sequence name="s" from="1" to="$n"/></setup>
                    <repeat name="r" hide for="$s" valueName="v"><point x="$v" y="1"/></repeat>
                    <polyline name="p" vertices="$r"/>
                  </graph>
                  <graph name="g2"><polyline name="p" extend="$g1.p"/></graph>
                  <graph name="g3" extend="$g2"/>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "g2.p.numVertices" = 2, "g3.p.numVertices" = 2, "g3.p[2].x" = 2, "r.hide" = 1 }
        request { "g3.p[1].y" = 7 }
        expect { "g1.p[1].y" = 7, "g2.p[1].y" = 7 }
        request { "n.value" = 3 }
        expect { "g3.p.numVertices" = 3, "g3.p[3].x" = 3, "g3.p[1].y" = 7 }
    }

    case "a repeat of anything but points is no structural sequence of points" {
        doenet r#"<graph>
                    <repeat name="r" for="1 2" valueName="v"><point>($v, 0)</point><circle/></repeat>
                    <polyline name="p" vertices="$r"/>
                  </graph>"#;
        // Read as a value, a repeat is the list of its iterations' values
        // (#3822), which holds no point's coordinates: the seal's arity
        // error (f9fc78d45, #3444).
        diagnostics["cells-arity-mismatch"]
    }

    case "vertices of vector arithmetic; a whole drag one shift cannot make is dropped" {
        // `$P` and `3$P` move by different shifts when `P` moves: a
        // request on the center is dropped (ADR 0006), where the later
        // write to `P` would land it elsewhere.
        doenet r#"<graph>
                    <point name="P">(2,1)</point>
                    <polyline vertices="$P 3$P ( 1 , 2 )" name="p" />
                  </graph>"#;
        expect { "p.vertices" = [2, 1, 6, 3, 1, 2], "p.center" = (3, 2) }
        request { "p.cx" = -3.7 }
        dropped(1)
        request { "p.center" = (100, -2) }
        dropped(1)
        expect { "p.vertices" = [2, 1, 6, 3, 1, 2] }
        // A vertex drag writes the point.
        request { "p.vertex2" = (3, 6) }
        expect { "P.coords" = (1, 2), "p.vertices" = [1, 2, 3, 6, 1, 2] }
    }

    case "a whole drag moves every vertex" {
        doenet r#"<graph><polyline name="p" vertices="(0,0) (2,0) (2,2)"/></graph>"#;
        request { "p.vertex1" = (1, 1), "p.vertex2" = (3, 1), "p.vertex3" = (3, 3) }
        expect { "p.vertices" = [1, 1, 3, 1, 3, 3], "p.center" = (7.0 / 3.0, 5.0 / 3.0) }
    }
}
