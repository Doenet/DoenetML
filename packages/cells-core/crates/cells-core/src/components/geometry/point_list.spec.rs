//! `<list type="point">`: a static sequence of points, each entry a row (ADR 0041,
//! decision 4).

use crate::spec;

spec! {
    point_list;

    case "pieces of text are the points, by every name" {
        doenet r#"<graph><list type="point" name="pl">(1,2) (3,4) (5, 6)</list></graph>"#;
        expect {
            "pl.numPoints" = 3, "pl.points" = [1, 2, 3, 4, 5, 6], "pl.point2" = (3, 4),
            "pl.x3" = 5, "pl.y1" = 2, "pl[2].coords" = (3, 4), "pl[3].x" = 5,
        }
    }

    // #4058: a list of points named whole in a shape's points gives one
    // point per entry.
    case "a list named whole as a shape's points gives one per entry" {
        doenet r#"<list type="point" name="pts">(1,2) (3,5) (5,0)</list>
                  <list type="point" name="two">(1,2) (3,5)</list>
                  <graph>
                    <polygon name="p" vertices="$pts"/>
                    <triangle name="t" vertices="$pts"/>
                    <line name="l" through="$two"/>
                    <circle name="c" through="$pts"/>
                  </graph>"#;
        expect {
            "p.numVertices" = 3, "p.vertex3" = (5, 0), "t.vertex2" = (3, 5),
            "l.point2" = (3, 5),
        }
        request { "p.vertex2" = (4, 6) }
        expect { "pts.point2" = (4, 6), "t.vertex2" = (4, 6) }
    }

    // #4255: a point's constraint written in a list of points constrains
    // each of its points, as it would a point (ADR 0080).
    case "a constraint in the list constrains each point" {
        doenet r#"<graph><list type="point" name="pl"><constrainToGrid/>(1.2,2.1) (3.4,4.4)</list></graph>"#;
        expect { "pl[1].x" = 1, "pl[1].y" = 2, "pl[2].x" = 3, "pl[2].y" = 4 }
        request { "pl[2].x" = -2.6, "pl[2].y" = 5.3 }
        expect { "pl[1].x" = 1, "pl[1].y" = 2, "pl[2].x" = -3, "pl[2].y" = 5 }
    }

    case "a drag of an entry lands on the list's own piece" {
        doenet r#"<graph><list type="point" name="pl">(1,2) (3,4)</list></graph>"#;
        request { "pl[2].x" = -3, "pl[2].y" = -4 }
        expect { "pl.points" = [1, 2, -3, -4], "pl.point1" = (1, 2) }
    }

    case "an authored point is its own entry, and a reference's entry is its source's" {
        doenet r#"<point name="P">(9,10)</point>
                  <graph><list type="point" name="pl"><point name="A">(1,2)</point>(3,4) $P</list></graph>"#;
        expect { "pl.points" = [1, 2, 3, 4, 9, 10], "pl[1].x" = 1, "A.x" = 1 }
        request { "pl[1].x" = -1, "pl[1].y" = -2 }
        expect { "A.coords" = (-1, -2), "pl.point1" = (-1, -2) }
        request { "pl[3].x" = -9, "pl[3].y" = -10 }
        expect { "P.coords" = (-9, -10), "pl.point3" = (-9, -10) }
    }

    case "a point list among the children gives its points" {
        doenet r#"<graph><list type="point" name="pl">(1,2) (3,4)</list>
                  <list type="point" name="pl2">$pl (7,8)</list></graph>"#;
        expect { "pl2.numPoints" = 3, "pl2.points" = [1, 2, 3, 4, 7, 8] }
        request { "pl2[2].x" = 0, "pl2[2].y" = 0 }
        expect { "pl.points" = [1, 2, 0, 0], "pl2.point2" = (0, 0) }
    }

    case "maxNumber keeps the first points" {
        doenet r#"<graph><list type="point" name="pl" maxNumber="2">(1,2) (3,4) (5,6)</list></graph>"#;
        expect { "pl.numPoints" = 2, "pl.points" = [1, 2, 3, 4] }
    }

    case "a copy has the referent's points, and a drag of its entry moves them" {
        doenet r#"<graph><list type="point" name="pl">(1,2) (3,4)</list></graph>
                  <graph><list name="c" extend="$pl"/></graph>"#;
        expect { "c.points" = [1, 2, 3, 4], "c.numPoints" = 2 }
        request { "c[1].x" = 5, "c[1].y" = 6 }
        expect { "pl.point1" = (5, 6), "c.point1" = (5, 6) }
    }

    case "a click on an entry presses what names it, the authored point and the list" {
        doenet r#"<graph><list type="point" name="pl"><point name="A">(1,2)</point> (3,4)</list></graph>
                  <number name="nA">0</number><number name="nAp">$nA + 1</number>
                  <number name="n2">0</number><number name="n2p">$n2 + 1</number>
                  <number name="nl">0</number><number name="nlp">$nl + 1</number>
                  <updateValue name="ua" target="$nA" newValue="$nAp" triggerWhenObjectsClicked="$A"/>
                  <updateValue name="u2" target="$n2" newValue="$n2p" triggerWhenObjectsClicked="$pl[2]"/>
                  <updateValue name="ul" target="$nl" newValue="$nlp" triggerWhenObjectsClicked="$pl[1] $pl[5]"/>
                  <number name="nw">0</number><number name="nwp">$nw + 1</number>
                  <updateValue name="uw" target="$nw" newValue="$nwp" triggerWhenObjectsClicked="$pl"/>"#;
        diagnostics["cells-no-entry"]
        act("pl[2]", "pointClicked")
        expect { "nA.value" = 0, "n2.value" = 1, "nl.value" = 0, "nw.value" = 1 }
        act("pl[1]", "pointClicked")
        expect { "nA.value" = 1, "n2.value" = 1, "nl.value" = 1, "nw.value" = 2 }
    }

    case "a click on one made entry is not a click on another" {
        doenet r#"<point name="P">(9,10)</point>
                  <graph><list type="point" name="pl">(1,2) $P</list></graph>
                  <number name="n">0</number><number name="np">$n + 1</number>
                  <updateValue name="u" target="$n" newValue="$np" triggerWhenObjectsClicked="$pl[1]"/>"#;
        act("pl[2]", "pointClicked")
        expect { "n.value" = 0 }
        act("pl[1]", "pointClicked")
        expect { "n.value" = 1 }
    }

    // One past the points the DoenetML writes is an error at the reference
    // (DIAGNOSTICS-2.7, #3075), and does nothing.
    case "a callAction on an entry calls the row's action; one past the end is an error and does nothing" {
        doenet r#"<graph><list type="point" name="pl">(1,2) (3,4)</list></graph>
                  <number name="n">0</number><number name="np">$n + 1</number>
                  <updateValue name="u" target="$n" newValue="$np" triggerWhenObjectsClicked="$pl[2]"/>
                  <callAction name="ca" target="$pl[2]" actionName="pointClicked"><label>a</label></callAction>
                  <callAction name="cb" target="$pl[5]" actionName="pointClicked"><label>b</label></callAction>"#;
        diagnostics["cells-no-entry"]
        act("cb", "trigger")
        expect { "n.value" = 0 }
        act("ca", "trigger")
        expect { "n.value" = 1 }
    }

    case "an extend of a repeat of points is over them: an entry's drag writes the repeat's point (ADR 0091)" {
        doenet r#"<graph>
                    <repeat name="r" for="1 2 3" valueName="v"><point name="P">(0, 1)</point></repeat>
                    <list name="vs" extend="$r"/>
                  </graph>
                  <mathInput name="ix" bindValueTo="$vs[2].x"/><mathInput name="iy" bindValueTo="$vs[2].y"/>
                  <text name="t">$vs.numItems; $vs[3]; $vs</text>"#;
        expect { "t.value" = "3; (0, 1); (0, 1), (0, 1), (0, 1)" }
        request { "ix.expr" = "5", "iy.expr" = "4" }
        expect { "r[2].P.coords" = (5, 4), "r[1].P.coords" = (0, 1), "t.value" = "3; (0, 1); (0, 1), (5, 4), (0, 1)" }
    }

    case "a list of points among an operator's operands is its points" {
        doenet r#"<graph><polygon name="g" vertices="(3,4) (1,2) (5,0)"/></graph>
                  <sort name="o">$g.vertices</sort><max name="p2">$g.vertices</max>
                  <sum name="p3">$g.vertices (7,8)</sum><mean name="p4">$g.vertices</mean>
                  <sum name="p5" simplify>$g.vertices</sum>"#;
        expect { "o[1].coords" = (1, 2), "o[3].coords" = (5, 0), "p2.expr" = "max((3, 4), (1, 2), (5, 0))",
                 "p3.expr" = "(3, 4) + (1, 2) + (5, 0) + (7, 8)",
                 "p4.expr" = "((3, 4) + (1, 2) + (5, 0))/3", "p5.expr" = "(9, 6)" }
        request { "g.vertex1" = (0, 1) }
        expect { "p5.expr" = "(6, 3)" }
    }

    case "points written after a list of points of a live length follow its count" {
        doenet r#"<function name="f">x/2</function><mathInput name="n" prefill="2"/>
                  <graph><cobwebPolyline name="cw" function="$f" numPoints="$n" initialPoint="(2,0)"/></graph>
                  <pointList name="l">(9,9) $cw.vertices (7,8) (5,6)</pointList>"#;
        diagnostics["cells-setting-default", "doenet-w0267"]
        expect { "l.numPoints" = 5, "l.point4" = (7, 8), "l.point5" = (5, 6) }
        request { "n.expr" = "3" }
        expect { "l.numPoints" = 6, "l.point4" = (0, 0), "l.point5" = (7, 8), "l.point6" = (5, 6) }
        request { "l.point5" = (1, 1) }
        request { "n.expr" = "1" }
        expect { "l.numPoints" = 4, "l.point2" = (2, 0), "l.point3" = (1, 1) }
    }

    // #4389: a piece that is no pair makes the list one of its own pieces,
    // each its math; a sum of pairs is the pair it gives.
    case "pieces that are no pairs, with a reference, a symbol and sums" {
        doenet r#"<math name="a">3</math><list name="q" type="point">(1,2) $a+1</list>
                  <list name="r" type="point">x (1,2)+(1,1)</list><point name="P">(3,4)</point>
                  <list name="u" type="point">$P+(1,1) 2$P (1,2)+(1,1)</list>
                  <text name="t">$q; $q[2]; $q[1].x</text><text name="v">$r; $r[1]; $r[2].x</text>
                  <text name="w">$u; $u[1]; $u[2].x</text>"#;
        expect {
            "t.value" = "(1, 2), 4; 4; 1", "v.value" = "x, (2, 3); x; 2",
            "w.value" = "(4, 5), (6, 8), (2, 3); (4, 5); 6"
        }
    }

    case "a point and a vector of a list of several dimensions keep their symbols" {
        doenet r#"<list name="q" type="point">(a,1/2) (1,2,3)</list><list name="r" type="vector">(a,1/2) (1,2,3)</list>
                  <text name="t">$q; $q[1].x; $q[1].y; $r; $r[1].x</text>"#;
        expect { "t.value" = "(a, 1/2), (1, 2, 3); a; 1/2; (a, 1/2), (1, 2, 3); a" }
    }

    // It is its source's entries, then its own (REFERENCES-1.6, REFERENCES-1.9).
    case "a list made from a shape's points holds them wherever it is read, and adds to them" {
        doenet r#"<graph><polygon name="g" vertices="(1,2) (3,0) (4,4)"/></graph>
                  <list name="v" extend="$g.vertices"/><list name="u" extend="$v" maxNumber="1"/>
                  <list name="y" extend="$v">(8,8)</list><list name="z" extend="$g.vertices">(7,7)</list>
                  <text name="t">$u; $y; $z; $y[4].x; $u.numItems, $y.numItems</text>
                  <math name="m">($u, 4)</math><list name="l" type="point">(1,2) (3,0)</list><math name="b">($l, x)</math>
                  <text name="k">$b; $b[2]; $b[3]</text><list name="w">$v (5,6)</list>
                  <polygon name="h" vertices="$v (0,0)"/>"#;
        expect {
            "t.value" = "(1, 2); (1, 2), (3, 0), (4, 4), (8, 8); (1, 2), (3, 0), (4, 4), (7, 7); 8; 1, 4",
            "m.expr" = "((1, 2), 4)", "k.value" = "((1, 2), (3, 0), x); (3, 0); x", "w.numPoints" = 4, "w[4].coords" = (5, 6), "h.vertex4" = (0, 0)
        }
        request { "y[1].x" = 6 }
        expect { "g.vertex1" = (6, 2), "h.vertex1" = (6, 2), "z[1].x" = 6 }
    }

    case "an extend of a list of points that adds one makes a point of each" {
        doenet r#"<graph><list name="l"><point styleNumber="2" draggable="false">(1,2)</point> (3,0)</list>
                  <list name="y" extend="$l">(8,8)</list><list name="c" extend="$y"/></graph>"#;
        expect {
            "y[3].coords" = (8, 8), "c[3].coords" = (8, 8), "y[1].draggable" = 0, "y[3].draggable" = 1,
            "y[1].styleNumber" = 2
        }
    }

    case "entries added to points whose count a value gives are refused" {
        doenet r#"<number name="n">3</number><graph><regularPolygon name="g" numSides="$n"/></graph>
                  <list name="v" extend="$g.vertices"/><list name="y" extend="$v">(8,8)</list>"#;
        diagnostics["cells-unsupported"]
        expect { "v.numPoints" = 3 }
    }

    case "a point a reference puts in a list of points is dragged and fixed as that point" {
        doenet r#"<point name="B" draggable="false" fixed="true">(1,1)</point><list name="l">$B (4,4)</list>"#;
        expect {
            "l[1].draggable" = 0, "l[1].fixed" = 1, "l[2].draggable" = 1, "l[2].fixed" = 0
        }
    }

    // Pruned, no cell holds a constant style: the row's is what it names.
    case "a point a reference puts in a list is drawn in its style, and so is an extend's" {
        doenet r#"<graph><point name="B" styleNumber="2">(1,2)</point><list name="l">$B (3,0)</list></graph>
                  <graph><list name="m" extend="$l"/></graph>"#;
        expect { "l[1].styleNumber" = 2, "m[1].styleNumber" = 2 }
    }
}
