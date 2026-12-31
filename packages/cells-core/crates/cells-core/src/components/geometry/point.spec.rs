//! `<point>`: its coordinates from `coords`, `xs`, `x` and `y`, or `(a,
//! b)` children (arithmetic over pairs and points included, ADR 0083),
//! where a drag lands through them, and its constraints (ADR 0080):
//! applied in document order, each to the previous one's result, a drag
//! coming to rest where they put it, `constraintUsed` saying whether any
//! applied. The constraint scenarios are the current core's
//! (`point.test.ts`, `vector.test.ts`, `circle.test.ts`).

use crate::spec;

spec! {
    point;

    // CORE-REQUESTS row 175: a graph's bounds hold each coordinate apart,
    // so a coordinate may read the other.
    case "a coordinate that reads the other, held in a graph" {
        doenet r#"<graph><point name="Q">(1, <number fixed>$Q.x</number>)<constrainToGraph/></point></graph>"#;
        expect { "Q.coords" = (1, 1), "Q.constraintUsed" = 1 }
        request { "Q.x" = 30 }
        expect { "Q.coords" = (9.8, 9.8) }
    }

    // A point in a repeat is attracted to one outside it, named up the
    // template nesting.
    case "a point in a repeat attracted to a point outside it" {
        doenet r#"<graph><point name="g">(5,5)</point>
                  <repeatForSequence name="r" from="1" to="2" valueName="i"><point name="P" x="1" y="1"><attractTo>$g</attractTo></point></repeatForSequence></graph>"#;
        expect { "r[1].P.x" = 1, "r[2].P.x" = 1 }
        request { "r[2].P.x" = 4.8, "r[2].P.y" = 5.1 }
        expect { "r[2].P.x" = 5, "r[2].P.y" = 5, "r[1].P.x" = 1 }
    }

    // #2962: angles are of a point in the plane; a point of three isn't
    // constrained by them. A piece of their text that is no number is
    // dropped with a warning at the constraint.
    case "angles leave a point of three alone, and warn at the constraint" {
        doenet r#"<point name="T" x="3" y="4" z="2"><constrainToAngles>0</constrainToAngles></point>
                  <graph><point name="P">(-3,4)<constrainToAngles>0 / pi</constrainToAngles></point></graph>"#;
        diagnostics["doenet-w0222"]
        expect { "T.x" = 3, "T.y" = 4, "T.z" = 2, "P.x" = -5, "P.y" = 0 }
    }

    // A point of three coordinates, as the current core constrains it: a
    // grid holds each coordinate, an object in the plane has its third 0,
    // and a graph's bounds leave it.
    case "constraints on a point of three" {
        doenet r#"<graph><point name="A">(1.2,2.3,3.4)<constrainToGrid/></point>
                  <point name="B">(1.2,2.3,3.4)<constrainToGrid dz="2" zOffset="1.5"/></point>
                  <point name="C">(1.2,2.3,3.4)<constrainTo><line>y=x</line></constrainTo></point>
                  <point name="D">(1.2,20.3,3.4)<constrainToGraph/></point>
                  <point name="E">(1.2,20.3,3.4)<constrainToGraph/><constrainToGrid/></point></graph>"#;
        expect { "A.coords" = (1, 2, 3), "B.coords" = (1, 2, 3.5), "C.coords" = (1.75, 1.75, 0),
                 "D.coords" = (1.2, 9.8, 3.4), "E.coords" = (1, 10, 3), "A.constraintUsed" = 1 }
        request { "A.x" = 4.4, "A.y" = 4.6 }
        expect { "A.coords" = (4, 5, 3) }
    }

    case "a point of three attracted to a grid" {
        doenet r#"<graph><point name="A">(1.1,2.1,3.1)<attractToGrid/></point>
                  <point name="B">(1.1,2.1,3.4)<attractToGrid/></point>
                  <point name="C">(1.4,2.1,3.1)<attractToGrid/></point>
                  <point name="D">(1.4,2.1,3.1)<attractToGrid includeGridlines/></point>
                  <point name="E">(1.1,2.1,3.4)<attractToGrid name="g" zThreshold="0.5"/></point></graph>"#;
        expect { "A.coords" = (1, 2, 3), "B.coords" = (1.1, 2.1, 3.4), "C.coords" = (1.4, 2.1, 3.1),
                 "D.coords" = (1.4, 2, 3), "E.coords" = (1, 2, 3), "A.constraintUsed" = 1,
                 "B.constraintUsed" = 0, "C.constraintUsed" = 0, "g.zThreshold" = 0.5, "g.dz" = 1 }
        request { "C.x" = 0.9 }
        expect { "C.coords" = (1, 2, 3) }
    }

    case "a constraint that places no third coordinate is an error at it" {
        doenet r#"<graph><point name="A">(1.2,2.3,3.4)<constrainTo><point>(1,1)</point></constrainTo></point></graph>"#;
        diagnostics["cells-unsupported"]
        expect { "A.coords" = (1.2, 2.3, 3.4) }
    }

    // ADR 0139, amended: a sum of a coordinate that is a symbol is math, as
    // the current core's, through whatever passes the coordinate on; one of
    // numbers stays a number.
    case "arithmetic on a coordinate that is a symbol makes math" {
        doenet r#"<number name="n">2</number>
                  <graph><point name="P">(a,2)</point><point name="E" extend="$P"/><point name="G">(a,2)<constrainToGrid/></point>
                  <point name="Q">($P.x+1,$P.y+1)</point><point name="R">($Q.x*2,1)</point>
                  <point name="S">($E.x+1,$G.x+1)</point><point name="N">($P.y+$n,1)</point>
                  <lineSegment name="s" endpoints="(a,1) (b,2)"/><point name="M">($s.midpoint.x+1,0)</point>
                  <circle name="c" center="($P.x-1,0)"/></graph>
                  <repeat for="1 2" valueName="v"><graph><point name="A">(a+$v,1)</point><point>($A.x+1,1)</point></graph></repeat>
                  <text name="t">$Q $R $S $M $c.center</text><number name="k">$P.x+1</number>"#;
        expect {
            "t.value" = "(a + 1, 3) (2 (a + 1), 1) (a + 1, a + 1) (1 + (a + b)/2, 0) (a - 1, 0)",
            "N.x" = 4, "k.value" = f64::NAN,
        }
    }

    case "a constraint's attributes read back" {
        doenet r#"<graph><point>(1,2)<constrainToGrid name="g" dx="2" zOffset="0.5"/></point>
                  <point>(1,2)<constrainToGraph name="b" buffer="0.1"/></point>
                  <point>(1,2)<constrainTo name="t" relativeToGraphScales><line/></constrainTo></point>
                  <point>(1,2)<constrainToInterior name="i" relativeToGraphScales><circle/></constrainToInterior></point>
                  <point name="P">(1,2)<constrainToInterior name="j"><circle/></constrainToInterior></point></graph>"#;
        expect { "g.dx" = 2, "g.dy" = 1, "g.dz" = 1, "g.xOffset" = 0, "g.zOffset" = 0.5,
                 "b.buffer" = 0.1, "t.relativeToGraphScales" = 1,
                 "i.relativeToGraphScales" = 1, "j.relativeToGraphScales" = 0 }
    }

    // #4241: the point written whole, as an input bound to it writes it,
    // is constrained: its coordinates invert together, once.
    case "a constrained point written whole is constrained" {
        doenet r#"<graph><point name="P">(1.2,2.9)<constrainToGrid dx="2" dy="2"/></point></graph>
                  <mathInput name="mi" bindValueTo="$P"/>"#;
        expect { "P.x" = 2, "P.y" = 2 }
        request { "P.coords" = (3.4, 4.8) }
        expect { "P.x" = 4, "P.y" = 4 }
    }

    // DIAGNOSTICS-2.5 (#4240): a constraint with no object it can use is
    // an error at it, and the point is made, and dragged, without it.
    case "a constraint with no object is an error at it, and the point is drawn without it" {
        doenet r#"<graph><point name="P">(1.2,2.9)<constrainTo/></point>
                  <point name="Q">(3,4)<constrainToGrid/><attractTo/></point></graph>"#;
        diagnostics["cells-no-constraint-object", "cells-no-constraint-object"]
        expect { "P.x" = 1.2, "P.y" = 2.9, "Q.x" = 3, "Q.y" = 4 }
        request { "P.x" = -2.5, "P.y" = 7, "Q.x" = 1.4, "Q.y" = 2.6 }
        expect { "P.x" = -2.5, "P.y" = 7, "Q.x" = 1, "Q.y" = 3 }
    }

    // PLACEMENT-1.2: an object of a constraint in a group is one of its
    // objects.
    case "an object in a group in the constraint" {
        doenet r#"<graph><line name="l" through="(0,0) (1,0)"/><line name="k" through="(0,5) (1,5)"/>
                  <point name="P">(1.2,2.9)<constrainTo><group>$l</group></constrainTo></point>
                  <point name="Q">(1.2,2.9)<constrainTo><group>$l <group>$k</group></group></constrainTo></point></graph>"#;
        expect { "P.x" = 1.2, "P.y" = 0, "Q.x" = 1.2, "Q.y" = 5 }
    }

    // PLACEMENT-1.2: a group puts its children in its parent's, a
    // constraint among them.
    case "a constraint in a group applies" {
        doenet r#"<graph><point name="P">(1.2,2.9)<group><constrainToGrid/></group></point></graph>"#;
        expect { "P.x" = 1, "P.y" = 3 }
        request { "P.x" = -2.4, "P.y" = 7.1 }
        expect { "P.x" = -2, "P.y" = 7 }
    }

    // #3380: a repeat of objects written in the constraint: each
    // iteration's object a target, as many as the count has now. One of
    // more objects than a constraint reads is an error: none may be left
    // out unseen.
    case "constrained to the lines of a repeat" {
        doenet r#"<graph><point name="P">(1.2,2.9)<constrainTo><repeatForSequence from="1" to="2" valueName="v"><line through="(0,$v) (1,$v)"/></repeatForSequence></constrainTo></point></graph>"#;
        expect { "P.y" = 2 }
        request { "P.x" = 1, "P.y" = 1.2 }
        expect { "P.y" = 1 }
    }

    case "a repeat in a constraint whose count follows a value" {
        doenet r#"<graph><point name="P">(1.2,2.9)<constrainTo><repeatForSequence from="1" to="$n" valueName="v"><line through="(0,$v) (1,$v)"/></repeatForSequence></constrainTo></point></graph>
                  <mathInput name="n" prefill="0"/>"#;
        diagnostics["cells-parameter-may-empty", "cells-constraint-may-have-no-object"]
        expect { "P.y" = 2.9 }
        request { "n.value" = 2 }
        expect { "P.y" = 2 }
        request { "n.value" = 20 }
        expect { "P.y" = 3 }
        request { "P.x" = 1, "P.y" = 17.8 }
        expect { "P.y" = 18 }
        request { "n.value" = 5 }
        expect { "P.y" = 5 }
    }

    case "refused: a repeat of more objects than a constraint reads" {
        doenet r#"<graph><point name="P">(1.2,2.9)<constrainTo><repeatForSequence from="1" to="60" valueName="v"><line through="(0,$v) (1,$v)"/></repeatForSequence></constrainTo></point></graph>"#;
        diagnostics["cells-unsupported"]
    }

    // A coordinate that is a math list's entry is the number that entry
    // is, not its handle (#3818); a drag writes the entry.
    case "a coordinate read from a math list's entry is its number" {
        doenet r#"<list name="l">1 4 5</list><graph><point name="P">($l[2], $l[3])</point><point name="Q" x="$l[2]" y="2"/></graph>"#;
        expect { "P.x" = 4, "P.y" = 5, "Q.x" = 4 }
        request { "P.x" = 6, "P.y" = 5 }
        expect { "P.x" = 6, "Q.x" = 6 }
    }

    // A drag through a sum of two changeable values leaves that
    // coordinate as it is, the other landing (ADR 0026, amended).
    case "a drag through a sum of two changeable values leaves that coordinate" {
        doenet r#"<number name="a">1</number><number name="b">2</number><number name="c">3</number><graph><point name="P">($a+$b,$c)</point></graph>"#;
        request { "P.x" = 7, "P.y" = 8 }
        dropped(1)
        expect { "a.value" = 1, "b.value" = 2, "c.value" = 8 }
    }

    // #3852: numItems after xs counts the coordinates.
    case "numItems after xs counts the coordinates" {
        doenet r#"<point name="P1" xs="5" y="3"/><point name="P2" xs="5 6" z="3"/>
                  <number name="a">$P1.xs.numItems</number><number name="b">$P2.xs.numItems</number>"#;
        expect { "a.value" = 2, "b.value" = 3 }
    }

    // ATTRIBUTES-1.3, #3010: a hide written as a condition follows it.
    case "a hide written as a condition follows it" {
        doenet r#"<booleanInput name="bi"/><graph><point name="P" hide="not $bi">(1,2)</point>
                  <endpoint name="E" hide="$bi and true">(1,2)</endpoint></graph>"#;
        expect { "P.hide" = 1, "E.hide" = 0 }
        request { "bi.value" = 1 }
        expect { "P.hide" = 0, "E.hide" = 1 }
    }

    // A constraint in a case applies while its case is shown (ADR 0135).
    case "a constraint in a case applies while its case is shown" {
        doenet r#"<graph><point name="P">(1.2,2.9)<conditionalContent><case condition="$b"><constrainToGrid/></case></conditionalContent></point></graph>
                  <booleanInput name="b"/>"#;
        expect { "P.x" = 1.2, "P.y" = 2.9 }
        request { "b.value" = 1 }
        expect { "P.x" = 1, "P.y" = 3 }
        request { "b.value" = 0 }
        expect { "P.x" = 1.2, "P.y" = 2.9 }
    }

    // An object written in a constraint in a case is built as the point's
    // own, never drawn, as outside a case (ADR 0135): it was never
    // outlined, an internal error.
    case "an object written in a constraint in a case attracts while it is shown" {
        doenet r#"<graph><point name="P">(2.5,2.5)<conditionalContent><case condition="$b"><attractTo threshold="2"><point>(3,3)</point></attractTo></case></conditionalContent></point></graph>
                  <booleanInput name="b"/>"#;
        expect { "P.x" = 2.5, "P.y" = 2.5 }
        request { "b.value" = 1 }
        expect { "P.x" = 3, "P.y" = 3 }
        request { "P.x" = -3, "P.y" = -3 }
        expect { "P.x" = -3, "P.y" = -3 }
    }

    // A constraint's objects in a case: those of the case shown, and
    // those written beside the choice (ADR 0135).
    case "a constraint's objects in a case are those of the case shown" {
        doenet r#"<graph><line name="l" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/>
                  <point name="Q">(1.2,2.9)<constrainTo><conditionalContent><case condition="$b">$l</case><else>$k</else></conditionalContent></constrainTo></point>
                  <point name="R">(1.2,2.9)<constrainTo>$k <conditionalContent><case condition="$b">$l</case></conditionalContent></constrainTo></point></graph>
                  <booleanInput name="b"/>"#;
        expect { "Q.x" = 0, "Q.y" = 2.9, "R.x" = 0, "R.y" = 2.9 }
        request { "b.value" = 1 }
        expect { "Q.x" = 1.2, "Q.y" = 0, "R.x" = 0, "R.y" = 2.9 }
        request { "R.x" = 2, "R.y" = 0.5 }
        expect { "R.x" = 2, "R.y" = 0 }
    }

    // A target that stands for points (a repeat of them) constrains the
    // point to the nearest of its points.
    case "constrained to the points of a repeat, the nearest of them" {
        doenet r#"<graph><repeatForSequence name="pts" from="1" to="3" valueName="k"><point>($k, 0)</point></repeatForSequence>
                  <point name="P"><constrainTo>$pts</constrainTo>(2.2,0.4)</point></graph>"#;
        expect { "P.x" = 2, "P.y" = 0 }
        request { "P.x" = 2.9, "P.y" = 0.3 }
        expect { "P.x" = 3, "P.y" = 0 }
    }

    // A repeat over a sequence counted literally splices its points too.
    case "constrained to a line or the points of a repeat over a sequence" {
        doenet r#"<graph><line name="l" hide>y = x + 7</line>
                  <setup><sequence name="s" from="-3" to="3"/></setup>
                  <repeat name="r" for="$s" valueName="n"><point hide>($n,$n+2)</point></repeat>
                  <point name="P" xs="3 2"><constrainTo>$l $r</constrainTo></point></graph>"#;
        expect { "P.x" = 1, "P.y" = 3 }
        request { "P.x" = -2.5, "P.y" = 4.9 }
        expect { "P.x" = -2.3, "P.y" = 4.7 }
    }

    // Constraints to many points read more than most operators do: a
    // circle, then thirty points to attract to.
    case "on a circle, attracted to the points of a long repeat" {
        doenet r#"<graph><circle name="c" center="(0,0)" radius="10"/>
                  <repeatForSequence name="pts" from="1" to="30" valueName="k"><point>($k, 0)</point></repeatForSequence>
                  <point name="P"><constrainTo>$c</constrainTo><attractTo>$pts</attractTo>(9.8,0.3)</point></graph>"#;
        expect { "P.x" = 10, "P.y" = 0 }
        request { "P.x" = 0, "P.y" = 9 }
        expect { "P.x" = 0, "P.y" = 10 }
    }

    case "no attributes: the origin, free to drag" {
        doenet r#"<graph><point name="P"/></graph>"#;
        expect { "P.coords" = (0, 0), "P.constraintUsed" = 0, "P.draggable" = 1, "P.hide" = 0 }
        request { "P.coords" = (3, -2) }
        expect { "P.x" = 3, "P.y" = -2 }
    }

    case "children, coords, xs, and x and y" {
        doenet r#"<graph>
                    <point name="A">(1, 2)</point>
                    <point name="B" coords="(3, 4)"/>
                    <point name="C" xs="5 6"/>
                    <point name="D" x="7" y="8"/>
                    <point name="E" x="9"/>
                  </graph>"#;
        expect { "A.coords" = (1, 2), "B.coords" = (3, 4), "C.coords" = (5, 6),
                 "D.coords" = (7, 8), "E.coords" = (9, 0), "A.x1" = 1, "A.x2" = 2 }
        request { "A.coords" = (-1, -2) }
        request { "B.coords" = (-3, -4) }
        request { "C.coords" = (-5, -6) }
        request { "E.coords" = (-9, 1) }
        expect { "A.coords" = (-1, -2), "B.coords" = (-3, -4), "C.coords" = (-5, -6), "E.coords" = (-9, 1) }
    }

    case "x and y override coords and children" {
        doenet r#"<graph>
                    <point name="P" coords="(1, 2)" y="5"/>
                    <point name="Q" x="-4">(3, 4)</point>
                  </graph>"#;
        expect { "P.coords" = (1, 5), "Q.coords" = (-4, 4) }
    }

    case "coordinates from references: a drag moves what they name" {
        doenet r#"<graph>
                    <point name="A">(1, 2)</point>
                    <point name="P" x="$A.y" y="$A.x"/>
                  </graph>"#;
        expect { "P.coords" = (2, 1) }
        request { "P.coords" = (5, 6) }
        expect { "A.coords" = (6, 5) }
    }

    // VALUES-2.6: content its attributes give every coordinate of isn't
    // used, with a warning; an extend's attributes are its own.
    case "content coords, xs, or x and y override entirely is a warning" {
        doenet r#"<graph>
                    <point name="A" coords="(3,4)">(5,6)</point>
                    <point name="B" xs="3 4">(5,6)</point>
                    <point name="C" x="3" y="4">(5,6)</point>
                    <point name="D" x="3">(5,6)</point>
                    <point name="E" extend="$D" y="7"/>
                  </graph>"#;
        expect { "A.x" = 3, "B.y" = 4, "C.x" = 3, "D.y" = 6, "E.y" = 7 }
        diagnostics ["doenet-w0202", "doenet-w0202", "doenet-w0202"]
    }

    case "hide and draggable are flags" {
        doenet r#"<graph>
                    <point name="P" hide>(1, 2)</point>
                    <point name="Q" draggable="false">(1, 2)</point>
                  </graph>"#;
        expect { "P.hide" = 1, "P.draggable" = 1, "Q.hide" = 0, "Q.draggable" = 0, "Q.constraintUsed" = 0 }
    }

    case "a point of vector arithmetic has its value and drags" {
        doenet r#"<math name="m" fixed>(6,3)</math>
                  <graph>
                    <point name="P">(3,4) + 2(1,-1)</point>
                    <point name="Q">2$m - 3$P</point>
                  </graph>"#;
        expect { "P.coords" = (5, 2), "Q.coords" = (-3, 0) }
        request { "P.x" = 1, "P.y" = 4 }
        expect { "Q.coords" = (9, -6) }
        // A drag of Q writes P: the fixed math does not move.
        request { "Q.x" = -9, "Q.y" = 9 }
        expect { "P.coords" = (7, -1), "Q.coords" = (-9, 9) }
    }

    case "the midpoint of two points" {
        doenet r#"<graph><point name="P">(1,2)</point><point name="Q">(3,-4)</point>
                  <point name="M">($P+$Q)/2</point></graph>"#;
        expect { "M.coords" = (2, -1) }
    }

    case "a grid, then a line" {
        doenet r#"<graph><line name="l" equation="y=0" fixed/>
                  <point name="P" x="-1.5" y="7.9"><constrainToGrid/><constrainTo>$l</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (-1, 0) }
        request { "P.x" = 8.5, "P.y" = -6.2 }
        expect { "P.coords" = (9, 0), "P.constraintUsed" = 1 }
    }

    case "an attraction to a grid is used only when near" {
        doenet r#"<graph><point name="P" xs="-7.1 8.9"><attractToGrid/></point></graph>"#;
        expect { "P.coords" = (-7, 9), "P.constraintUsed" = 1 }
        request { "P.x" = 1.5, "P.y" = 3.9 }
        expect { "P.coords" = (1.5, 3.9), "P.constraintUsed" = 0 }
    }

    case "with grid lines, each coordinate near its own line snaps" {
        doenet r#"<graph><point name="P" xs="1.5 3.9"><attractToGrid includeGridlines/></point></graph>"#;
        expect { "P.coords" = (1.5, 4) }
        request { "P.x" = 2.1, "P.y" = 0.5 }
        expect { "P.coords" = (2, 0.5) }
    }

    case "a grid's parameters may be bound" {
        doenet r#"<mathInput name="dx" prefill="3"/>
                  <graph><point name="P" xs="4 1.2"><constrainToGrid dx="$dx"/></point></graph>"#;
        // A setting a reader can clear is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "P.coords" = (3, 1) }
        request { "dx.value" = 5 }
        expect { "P.coords" = (5, 1) }
    }

    case "a point is held inside its graph" {
        doenet r#"<graph><point name="A" x="1" y="2"><constrainToGraph/></point></graph>"#;
        request { "A.x" = 105, "A.y" = 3 }
        expect { "A.coords" = (10.0 - 0.2, 3) }
    }

    case "outside a graph, constrainToGraph holds nothing" {
        doenet r#"<point name="A" x="1" y="2"><constrainToGraph/></point>"#;
        request { "A.x" = 105, "A.y" = 3 }
        expect { "A.coords" = (105, 3) }
    }

    case "the nearest of several targets" {
        doenet r#"<graph><line name="l1">y = x + 7</line><line name="l2">y = x - 3</line>
                  <point name="P" xs="3 2"><constrainTo>$l1 $l2</constrainTo></point></graph>"#;
        // Nearer y = x - 3.
        expect { "P.coords" = (4, 1) }
        request { "P.x" = -5, "P.y" = 3 }
        expect { "P.coords" = (-4.5, 2.5) }
    }

    case "a vector is a segment, and a ray a half line" {
        doenet r#"<graph><vector name="v" tail="(1,1)" head="(3,1)"/>
                  <ray name="r" endpoint="(0,5)" through="(1,5)"/>
                  <point name="P" xs="5 4"><constrainTo>$v</constrainTo></point>
                  <point name="Q" xs="-3 4"><constrainTo>$r</constrainTo></point></graph>"#;
        expect { "P.coords" = (3, 1), "Q.coords" = (0, 5) }
        request { "P.x" = 2, "P.y" = -4 }
        expect { "P.coords" = (2, 1) }
    }

    case "an interior holds the point inside" {
        doenet r#"<graph><circle name="c" center="(0,0)" radius="2"/>
                  <point name="P" xs="1 0"><constrainToInterior>$c</constrainToInterior></point></graph>"#;
        expect { "P.coords" = (1, 0) }
        request { "P.x" = 0, "P.y" = 5 }
        expect { "P.coords" = (0, 2) }
    }

    case "a polygon's edges and interior, and a polyline's edges" {
        doenet r#"<graph><polygon name="s" vertices="(0,0) (4,0) (4,4) (0,4)"/>
                  <polyline name="o" vertices="(0,10) (4,10) (4,14)"/>
                  <point name="P" xs="1 1.5"><constrainTo>$s</constrainTo></point>
                  <point name="Q" xs="1 1"><constrainToInterior>$s</constrainToInterior></point>
                  <point name="R" xs="0 14"><constrainTo>$o</constrainTo></point></graph>"#;
        // A polyline does not close: its nearest point is on its first edge.
        expect { "P.coords" = (0, 1.5), "Q.coords" = (1, 1), "R.coords" = (0, 10) }
        request { "Q.x" = 6, "Q.y" = 2 }
        expect { "Q.coords" = (4, 2) }
    }

    case "constrained to a function, a point rides its graph" {
        doenet r#"<graph><function name="h">x^2 - 2x</function><point name="P" x="2" y="5"><constrainTo>$h</constrainTo></point></graph>"#;
        expect { "P.coords" = (2, 0), "P.constraintUsed" = 1 }
        request { "P.x" = 1 }
        expect { "P.coords" = (1, -1) }
        // A y off the graph changes nothing: the function decides it.
        request { "P.y" = 7 }
        expect { "P.coords" = (1, -1) }
    }

    // point.constraints: the nearest point of the graph, where the function
    // has no value over the point; and where it is asked to be, near no
    // point of it.
    case "over no point of a function's graph, a point goes to the nearest" {
        doenet r#"<graph><function name="k" domain="[1,3]">x^2-2</function><function name="g">$$k(x)+1</function><function name="n">sqrt(-1-x^2)</function>
          <point name="Q" x="5" y="8"><constrainTo>$g</constrainTo></point><point name="R" x="5" y="4"><constrainTo>$n</constrainTo></point></graph>"#;
        expect { "Q.coords" = (3, 8), "R.coords" = (5, 4) }
        request { "Q.coords" = (2, 8) }
        expect { "Q.coords" = (2, 3) }
        request { "Q.coords" = (6, 8) }
        expect { "Q.coords" = (3, 8) }
    }

    case "a curve that is a function's graph is ridden as the function's" {
        doenet r#"<graph>
                    <curve name="c"><function variables="u">u^2</function></curve>
                    <curve name="d">x^2</curve>
                    <point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point>
                    <point name="Q" x="3" y="5"><constrainTo>$d</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (3, 9), "Q.coords" = (3, 9) }
        request { "P.x" = -2, "Q.x" = -2 }
        expect { "P.coords" = (-2, 4), "Q.coords" = (-2, 4) }
    }

    case "attracted to a function's graph, then to a point on it (CORE-REQUESTS row 228)" {
        doenet r#"<graph>
                    <function name="f">-x^2+3</function><point name="max">$f.maxima[1]</point>
                    <point name="A">(-1.5,0.9)<attractTo>$f</attractTo><attractTo>$max</attractTo></point>
                  </graph>"#;
        expect { "A.coords" = (-1.5, 0.75), "A.constraintUsed" = 1 }
        // Near neither, near the graph and the maximum, near the graph alone.
        request { "A.coords" = (-6, -6) }
        expect { "A.coords" = (-6, -6), "A.constraintUsed" = 0 }
        request { "A.coords" = (0.3, 2.7) }
        expect { "A.coords" = (0, 3) }
        request { "A.coords" = (1, 2.25) }
        expect { "A.coords" = (1, 2) }
    }

    case "a function's graph among a constraint's targets, and after another constraint" {
        doenet r#"<graph>
                    <function name="f">x^2</function><line name="l">y=3</line>
                    <point name="A">(1.2,2.6)<constrainTo>$f $l</constrainTo></point>
                    <point name="B">(1.4,7)<constrainToGrid/><constrainTo>$f</constrainTo></point>
                  </graph>"#;
        expect { "A.coords" = (1.2, 3), "B.coords" = (1, 1) }
        request { "A.coords" = (0.5, 1), "B.coords" = (2.3, 0) }
        expect { "A.coords" = (0.5, 0.25), "B.coords" = (2, 4) }
    }

    case "riding a curve, a point stays in its function's domain" {
        doenet r#"<graph><curve name="c"><function domain="[0,2]">x^2</function></curve>
                  <point name="P" x="1" y="5"><constrainTo>$c</constrainTo></point></graph>"#;
        request { "P.x" = 5 }
        expect { "P.coords" = (2, 4) }
    }

    // #4449: a pair a figure's prop holds is a vector in a point's
    // arithmetic, and a drag writes the coordinates that may change.
    case "a circle's center and a line's point in a point's arithmetic" {
        doenet r#"<graph><circle name="c" center="(3,4)" fixLocation/><line name="l" through="(3,4) (0,0)"/><point name="Q">(5,6)</point>
                    <point name="M">($c.center+$Q)/2</point><point name="N">$l.points[1]+(1,1)</point><point name="R">2$c.center</point>
                    <polygon name="g" vertices="(1,2) (3,4) (5,7)"/><point name="S">($g.vertices[2]+$g.vertices[3])/2</point></graph>"#;
        expect { "M.coords" = (4, 5), "N.coords" = (4, 5), "R.coords" = (6, 8), "S.coords" = (4, 5.5) }
        request { "M.x" = 5, "M.y" = 6 }
        expect { "M.coords" = (5, 6), "Q.coords" = (7, 8), "c.center" = (3, 4) }
        request { "N.x" = 6, "N.y" = 7 }
        expect { "N.coords" = (6, 7), "l.point1" = (5, 6) }
    }

    // Its nearest point, over its parameter from parMin to parMax, here
    // an end of it (#5258).
    case "constrained to a parametric curve, at its nearest point" {
        doenet r#"<graph><curve name="c" variable="t" parMin="-2" parMax="2">(t, 1)</curve><point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point>
                  <curve name="d" parMin="0" parMax="3"><function variables="t">(cos(t), sin(t))</function></curve><point name="Q" x="2" y="-0.5"><constrainTo>$d</constrainTo></point></graph>"#;
        expect { "P.x" = 2, "P.y" = 1, "Q.x" = 1, "Q.y" = 0 }
        request { "P.x" = -4, "P.y" = 7 }
        expect { "P.x" = -2, "P.y" = 1 }
    }

    // Its spline's nearest point, here its last through point (#5258).
    case "constrained to a curve through points, at its nearest point" {
        doenet r#"<graph><curve name="c" through="(1,2) (3,4)"/><point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point></graph>"#;
        expect { "P.x" = 3, "P.y" = 4 }
        request { "P.x" = -1, "P.y" = 0 }
        expect { "P.x" = 1, "P.y" = 2 }
    }

    case "refused: constrained to a copy of a curve that writes its shape anew" {
        doenet r#"<graph><curve name="c">x^2</curve><point name="P" x="3" y="5"><constrainTo><curve extend="$c" through="(1,2) (3,4)"/></constrainTo></point></graph>"#;
        diagnostics["cells-unsupported"]
    }

    // Four coordinates, the fourth `x4`, which its content or `xs` alone
    // gives (#4315).
    case "four coordinates" {
        doenet r#"<graph><point name="P" xs="1 2 3 4"/></graph><point name="Q">(5,6,7,8)</point>"#;
        expect { "P.numDimensions" = 4, "P.x4" = 4, "P.z" = 3, "Q.x4" = 8, "Q.numDimensions" = 4 }
    }

    case "refused: five coordinates" {
        doenet r#"<graph><point name="P" xs="1 2 3 4 5"/></graph>"#;
        diagnostics["cells-unsupported"]
    }

    case "attracted to a line: projected onto it only when near it" {
        doenet r#"<graph>
                    <line name="l" through="(0,0) (1,0)"/>
                    <point name="p" x="3" y="2"><attractTo>$l</attractTo></point>
                    <point name="q" x="3" y="2"><attractTo threshold="3">$l</attractTo></point>
                  </graph>"#;
        expect { "p.coords" = (3, 2), "q.coords" = (3, 0) }
        request { "p.x" = 4, "p.y" = 0.3 }
        expect { "p.coords" = (4, 0) }
        request { "p.x" = 4, "p.y" = -0.6 }
        expect { "p.coords" = (4, -0.6) }
        // Dragged back near the line, attracted again.
        request { "p.x" = -1, "p.y" = 0.4 }
        expect { "p.coords" = (-1, 0) }
    }

    case "a named attraction reads back its attributes, and still attracts (CORE-REQUESTS row 198)" {
        doenet r#"<graph>
                    <line name="ground">y = 0</line>
                    <point name="p">(0, 5)<attractTo name="a" threshold="2">$ground</attractTo></point>
                    <point name="q">(1, 2)<attractTo name="r" relativeToGraphScales>$ground</attractTo></point>
                    <point name="g"><attractToGrid name="grid" xThreshold="0.1" dy="4" yOffset="1"/></point>
                    <polygon name="tri" vertices="(0, 0) (4, 0) (2, 3)"/>
                    <point name="s" coords="(6, -1)">
                      <attractToConstraint name="snap" threshold="0.4"><constrainToInterior>$tri</constrainToInterior></attractToConstraint>
                    </point>
                  </graph>"#;
        expect {
            "a.threshold" = 2, "r.threshold" = 0.02, "r.relativeToGraphScales" = 1,
            "grid.dx" = 1, "grid.dy" = 4, "grid.xOffset" = 0, "grid.yOffset" = 1,
            "grid.xThreshold" = 0.1, "grid.yThreshold" = 0.2, "grid.includeGridlines" = 0,
            "snap.threshold" = 0.4, "p.coords" = (0, 5), "s.coords" = (6, -1),
        }
        request { "p.x" = 3, "p.y" = 1.5 }
        expect { "p.coords" = (3, 0) }
    }

    case "attracted to a point: lands on it only when near it" {
        doenet r#"<graph>
                    <point name="goal">(-4.1, 7.4)</point>
                    <point name="a" x="4.9" y="-1.1"><attractTo>$goal</attractTo></point>
                  </graph>"#;
        expect { "a.coords" = (4.9, -1.1) }
        request { "a.x" = -4, "a.y" = 7.6 }
        expect { "a.coords" = (-4.1, 7.4) }
        request { "a.x" = -3.7, "a.y" = 7 }
        expect { "a.coords" = (-3.7, 7) }
    }

    // #2989: a point of one or three coordinates, from its content, `xs`,
    // `coords`, or `z`; `numDimensions` counts them; a drag keeps the
    // third.
    case "one and three coordinates" {
        doenet r#"<graph>
                    <point name="A">(1, 2, 3)</point>
                    <point name="B" xs="1"/>
                    <point name="C" z="7" xs="1"/>
                    <point name="D">4</point>
                    <point name="E" coords="(5, 6, 7)"/>
                    <point name="F" x="1"/>
                  </graph>"#;
        expect { "A.coords" = (1, 2, 3), "A.z" = 3, "A.numDimensions" = 3,
                 "B.x" = 1, "B.numDimensions" = 1,
                 "C.coords" = (1, 0, 7), "C.numDimensions" = 3,
                 "D.x" = 4, "D.numDimensions" = 1,
                 "E.coords" = (5, 6, 7), "F.numDimensions" = 2 }
        request { "A.x" = -1, "A.y" = -2 }
        expect { "A.coords" = (-1, -2, 3) }
        request { "C.x" = 3, "C.y" = 4 }
        expect { "C.coords" = (3, 4, 7) }
    }

    // `layer` reads back as the current core makes it: a graphical
    // object's an integer, 0 by default and where it is no number, rounded,
    // a reference's followed; a legend's 1 by default; a value's a number.
    // Planned only where read (ADR 0127).
    case "a graphical object's layer reads back" {
        doenet r#"<graph>
                    <point name="A" layer="2.6"/><point name="B"/>
                    <line name="l" layer="abc" through="(1,2) (3,4)"/>
                    <circle name="c" layer="$n.value"/><point name="P" copy="$A"/>
                    <legend name="lg"><label>a</label></legend><math name="m" layer="2.6">x</math>
                  </graph>
                  <mathInput name="n" prefill="1.5"/>
                  <number name="a">$A.layer</number><number name="b">$B.layer</number>
                  <number name="lv">$l.layer</number><number name="cv">$c.layer</number>
                  <number name="p">$P.layer</number><number name="lgv">$lg.layer</number>
                  <number name="mv">$m.layer</number>"#;
        expect { "a.value" = 3, "b.value" = 0, "lv.value" = 0, "cv.value" = 2, "p.value" = 3,
                 "lgv.value" = 1, "mv.value" = 2.6 }
        request { "n.value" = -2.5 }
        expect { "cv.value" = -2 }
    }

    // LISTS-1.7 (CORE-REQUESTS row 12): a coordinate given a list, one
    // reference naming several values, is the blank, with a warning at
    // the reference; one item of it is a value (a number: a math list's
    // entry is read as the number it is, #3818). In an attribute, which is
    // then read as not written, it is 0 (VALUES-1.4, #3311).
    case "a coordinate given a list is as not written, with an error" {
        doenet r#"<list name="l">1 2</list>
                  <graph decorative><point name="P" x="$l" y="3"/><point name="Q" x="$l[2]" y="3"/></graph>
                  <math name="px">$P.x</math><math name="qx">$Q.x</math>"#;
        expect { "P.x" = 0, "P.y" = 3, "Q.x" = 2 }
        diagnostics["doenet-w0203"]
    }

    // A text as a point's content is the math it writes, as `<math>$t</math>`
    // reads it (LISTS-2.8): no stop of the core.
    case "a point of a text reads the tuple it writes" {
        doenet r#"<text name="t">(1,2)</text><point name="P">$t</point>
                  <text name="u">3</text><point name="Q">($u, 2)</point>"#;
        expect { "P.x" = 1, "P.y" = 2, "Q.x" = 3, "Q.y" = 2 }
    }

    // CORE-REQUESTS row 152: a point's coordinates from one text are the
    // math it writes, parsed as it runs, as from one math (#3444); a
    // point extended from a text-valued prop is refused (TYPES-2.1).
    case "a point's coordinates from a text are the math it writes" {
        doenet r#"<textInput name="ti" prefill="(5,6)"/><point name="P" coords="$ti"/><point name="Q">$ti</point>
                  <choiceInput name="c" preselectChoice="2"><label>c</label><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput>
                  <point name="R" coords="$c.selectedValue"/>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input", "cells-position-from-input", "cells-position-from-input"]
        expect { "P.x" = 5, "P.y" = 6, "Q.x" = 5, "Q.y" = 6, "R.x" = 3, "R.y" = 4 }
        request { "ti.value" = "(7,8)" }
        expect { "P.x" = 7, "P.y" = 8, "Q.y" = 8 }
    }

    case "a point extended from a text-valued prop is refused" {
        doenet r#"<choiceInput name="c"><label>c</label><choice><math>(1,2)</math></choice><choice>cat</choice></choiceInput>
                  <point extend="$c.selectedValue"/>"#;
        diagnostics["doenet-e0065"]
    }

    // A list's entry is its item (LISTS-1.2, #4440): a number, or a symbol,
    // which the point keeps.
    case "coordinates that are entries of lists of numbers and maths" {
        doenet r#"<list name="nl" type="number">1 2.5</list><list name="ml" type="math">x 4</list>
                  <point name="P">($nl[1], $ml[1])</point><point name="Q">($ml[2], $nl[2])</point>
                  <text name="t">$P</text>"#;
        expect { "P.x" = 1, "Q.x" = 4, "Q.y" = 2.5, "t.value" = "(1, x)" }
    }

    // point.coordinates: coordinates are one value, a tuple, so a list is a
    // blank, whatever its count, and a `coords` that is one as not written
    // (LISTS-1.3, #3311); its items in brackets or in `xs`.
    case "a list in place of coordinates is a blank, with a warning; in xs, its items" {
        doenet r#"<list name="l">4 5</list><list name="m" type="math">a b 3</list><sequence name="s" to="4"/>
                  <mathInput name="n" prefill="4"><label>n</label></mathInput><sequence name="sn" to="$n"/><polygon name="pg" vertices="(1,1) (2,3) (4,5)"/>
                  <point name="A">$l</point><point name="B" coords="$s"/><point name="C">$sn</point><point name="D">$pg.vertices</point>
                  <vector name="v">$m</vector>
                  <point name="E" xs="$l"/><point name="F" xs="$l 7"/><point name="G" xs="$m"/><vector name="H" xs="$l"/><point name="I" xs="$F.xs"/>
                  <math name="t">($A, $B, $C, $D, $v)</math>"#;
        diagnostics["cells-parameter-may-empty", "doenet-w0203", "doenet-w0203", "doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "t.expr" = "(＿, (0, 0), ＿, ＿, ＿)", "A.numDimensions" = 1, "B.numDimensions" = 2, "v.numDimensions" = 1,
                 "E.coords" = (4, 5), "F.coords" = (4, 5, 7), "G.z" = 3, "H.displacement" = (4, 5), "I.coords" = (4, 5, 7) }
        request { "E.x" = 9 }
        expect { "E.coords" = (9, 5), "F.coords" = (9, 5, 7) }
    }

    case "an input that starts with an array gives a blank coordinate, with an info (#3371)" {
        doenet r#"<mathInput name="mi" prefill="[5,6]"><label>mi</label></mathInput><point name="P">$mi</point><text name="t">$P</text>"#;
        diagnostics["doenet-i0053"]
        expect { "t.value" = "＿" }
    }

    // A coordinate that is no real number is its math (#3373), and a point
    // worked out from maths keeps their symbols (#4400, #4070).
    case "a complex coordinate, and symbols in arithmetic over points, keep their math" {
        doenet r#"<point name="C">(sqrt(-1), 1)</point><point name="D" x="sqrt(-4)" y="2"/>
                  <math name="m">⟨1,2⟩</math><math name="n">(a,2)</math>
                  <point name="E">$m + (1,1)</point><vector name="F">2$n</vector>
                  <graph><polygon name="g" vertices="$m $n+(1,b)"/></graph>
                  <text name="t">$C $D $E $F $g.vertices $E.x</text>"#;
        expect { "E.x" = 2, "E.y" = 3, "t.value" = "(i, 1) (2 i, 2) (2, 3) (2 a, 4) (1, 2), (a + 1, b + 2) 2" }
    }

    case "refused: a list in xs whose count follows a value" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput><sequence name="s" to="$n"/><point name="P" xs="$s"/>"#;
        diagnostics["cells-parameter-may-empty", "cells-unsupported"]
    }
}
