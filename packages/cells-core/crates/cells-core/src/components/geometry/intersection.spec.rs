//! `<intersection>`: where two figures meet, as the current core's tests
//! (`intersection.test.ts`) find it, a capped list whose live length is
//! `numPoints`; more than two items, or what is no figure, is a warning.

use crate::spec;

spec! {
    intersection;

    case "two lines: none when they coincide or are parallel" {
        doenet r#"<graph>
                    <point name="P1">(1,2)</point><point name="P2">(2,2)</point>
                    <point name="P3">(3,2)</point><point name="P4">(4,2)</point>
                    <line name="l1" through="$P1 $P2"/>
                    <line name="l2" through="$P3 $P4"/>
                    <intersection name="int">$l1$l2</intersection>
                  </graph>"#;
        expect { "int.numPoints" = 0 }
        // The first line vertical.
        request { "P1.coords" = (3, 5) }
        request { "P2.coords" = (3, -5) }
        expect { "int.point1" = (3, 2), "int.numPoints" = 1, "int[1].hide" = 0 }
        // Both vertical.
        request { "P3.coords" = (-4, 5) }
        request { "P4.coords" = (-4, -5) }
        expect { "int.numPoints" = 0 }
        request { "P1.coords" = (-8, -7) }
        request { "P2.coords" = (8, 9) }
        request { "P3.coords" = (4, 6) }
        request { "P4.coords" = (-4, -6) }
        expect { "int.point1" = (2, 3), "int.numPoints" = 1 }
    }

    case "segments: none when one stops short" {
        doenet r#"<graph>
                    <point name="A">(-8,-7)</point><point name="B">(0,1)</point>
                    <lineSegment name="s" endpoints="$A $B"/>
                    <line name="l" through="(4,6) (-4,-6)"/>
                    <intersection name="int">$s $l</intersection>
                  </graph>"#;
        expect { "int.numPoints" = 0 }
        request { "B.coords" = (8, 9) }
        expect { "int.point1" = (2, 3), "int.numPoints" = 1 }
    }

    case "hidden by the author" {
        doenet r#"<graph>
                    <line name="l1" through="(0,0) (1,1)"/>
                    <line name="l2" through="(0,2) (1,1)"/>
                    <intersection name="int" hide="$h">$l1 $l2</intersection>
                  </graph>
                  <booleanInput name="h"/>"#;
        expect { "int.point1" = (1, 1), "int.hide" = 0, "int[1].hide" = 0 }
        request { "h.value" = 1 }
        expect { "int.hide" = 1, "int[1].hide" = 1, "int.point1" = (1, 1) }
    }

    case "hidden by the author, in text" {
        doenet r#"<graph>
                    <line name="l1" through="(0,0) (1,1)"/>
                    <line name="l2" through="(0,2) (1,1)"/>
                  </graph>
                  <booleanInput name="h"/>
                  <p>Intersection: <intersection name="int" hide="$h">$l1 $l2</intersection></p>"#;
        expect { "int.hide" = 0, "int[1].hide" = 0 }
        request { "h.value" = 1 }
        expect { "int.hide" = 1, "int[1].hide" = 1 }
    }

    case "a line and a circle: two points, one where tangent" {
        doenet r#"<mathInput name="r" prefill="1"/>
                  <graph>
                    <point name="P">(3,4)</point>
                    <circle name="c" center="$P" radius="$r"/>
                    <point name="A">(4,1)</point><point name="B">(4,-4)</point>
                    <line name="l" through="$A $B"/>
                    <intersection name="int">$l $c</intersection>
                  </graph>"#;
        // A value a reader clears is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "int.numPoints" = 1, "int.point1" = (4, 4), "int[1].hide" = 0 }
        request { "P.coords" = (4, 5) }
        expect { "int.numPoints" = 2, "int.points" = [4, 6, 4, 4], "int[1].hide" = 0, "int[2].hide" = 0 }
        request { "r.value" = 2 }
        expect { "int.points" = [4, 7, 4, 3] }
        request { "A.coords" = (-2, 2) }
        expect { "int.numPoints" = 0 }
    }

    case "two circles: none when they share a center" {
        doenet r#"<graph>
                    <point name="P1">(3,4)</point>
                    <circle name="c1" center="$P1" radius="1"/>
                    <point name="P2">(3,6)</point>
                    <circle name="c2" center="$P2" radius="1"/>
                    <intersection name="int">$c1 $c2</intersection>
                  </graph>"#;
        expect { "int.numPoints" = 1, "int.point1" = (3, 5) }
        request { "P1.coords" = (3, 6) }
        expect { "int.numPoints" = 0 }
    }

    case "two polygons: the edges' crossings, each once" {
        doenet r#"<graph>
                    <triangle name="p1"/>
                    <rectangle name="p2"/>
                    <intersection name="int">$p1$p2</intersection>
                  </graph>"#;
        expect { "int.numPoints" = 3, "int.point1" = (1, 0), "int.point2" = (0, 1), "int.point3" = (0, 0) }
    }

    case "a polygon and a circle" {
        doenet r#"<graph>
                    <circle name="c"/>
                    <triangle name="p"/>
                    <intersection name="int">$p$c</intersection>
                  </graph>"#;
        expect { "int.numPoints" = 2, "int.point1" = (0, 1), "int.point2" = (1, 0) }
    }

    case "a line and a regular polygon (CORE-REQUESTS row 231)" {
        doenet r#"<graph>
                    <line name="l">y=x</line>
                    <regularPolygon name="p" numSides="4" center="(0,0)" vertices="(2,0)"/>
                    <intersection name="int">$l $p</intersection>
                  </graph>"#;
        expect { "int.numPoints" = 2, "int.point1" = (1, 1), "int.point2" = (-1, -1) }
    }

    case "a regular polygon through whose vertices a line goes, with a circle, and with another" {
        doenet r#"<graph>
                    <line name="l">y=0</line><circle name="c" radius="1.2"/>
                    <regularPolygon name="p" numSides="4"/>
                    <regularPolygon name="q" numSides="4" circumRadius="1.2"/>
                    <regularPolygon name="s" numSides="4" center="(1,0)"/>
                    <intersection name="i1">$p $l</intersection>
                    <intersection name="i2">$c $q</intersection>
                    <intersection name="i3">$p $s</intersection>
                  </graph>"#;
        expect {
            "i1.numPoints" = 2, "i1.point1" = (1, 0), "i1.point2" = (-1, 0),
            "i2.numPoints" = 4, "i3.numPoints" = 2,
        }
    }

    case "a polyline and a circle, and a polyline and a line: its last vertex is not joined to its first (CORE-REQUESTS row 231)" {
        doenet r#"<graph>
                    <circle name="c" radius="2"/><polyline name="p" vertices="(-3,0) (0,0) (0,3)"/>
                    <line name="l">y=1</line><polyline name="q" vertices="(-3,0) (0,2) (3,0)"/>
                    <intersection name="i1">$p $c</intersection>
                    <intersection name="i2">$l $q</intersection>
                  </graph>"#;
        expect {
            "i1.numPoints" = 2, "i1.point1" = (-2, 0), "i1.point2" = (0, 2),
            "i2.numPoints" = 2, "i2.point1" = (-1.5, 1), "i2.point2" = (1.5, 1),
        }
    }

    case "one item or none: nothing" {
        doenet r#"<graph>
                    <line name="l" through="(0,0) (1,1)"/>
                    <intersection name="int1">$l</intersection>
                    <intersection name="int2"/>
                  </graph>"#;
        diagnostics["cells-content-needed", "cells-content-needed"]
        expect { "int1.numPoints" = 0, "int2.numPoints" = 0 }
    }

    case "figures written in it, not named" {
        doenet r#"<mathInput name="a" prefill="3"/>
                  <line name="l" through="(0,0) (1,1)"/>
                  <intersection name="two"><line equation="y=$a"/><line name="k" equation="x=1"/></intersection>
                  <intersection name="one">$l<line equation="x=5"/></intersection>
                  <intersection name="c"><circle radius="$a"/><line equation="x=0"/></intersection>"#;
        diagnostics ["cells-position-from-input", "cells-setting-default"]
        expect { "two.points" = [1, 3], "one.points" = [5, 5], "c.numPoints" = 2 }
        request { "a.value" = 2 }
        expect { "two.points" = [1, 2] }
    }

    case "three lines: a warning" {
        doenet r#"<graph>
                    <line name="l1" through="(0,0) (1,1)"/>
                    <line name="l2" through="(0,2) (1,1)"/>
                    <line name="l3" through="(0,3) (1,1)"/>
                    <intersection name="int">$l1 $l2 $l3</intersection>
                  </graph>"#;
        diagnostics["doenet-w0055"]
        expect { "int.numPoints" = 0 }
    }

    case "a point: a warning" {
        doenet r#"<graph>
                    <line name="l" through="(0,0) (1,1)"/>
                    <point name="P"/>
                    <intersection name="int">$l $P</intersection>
                  </graph>"#;
        diagnostics["doenet-w0107"]
        expect { "int.numPoints" = 0 }
    }

    // intersection.items (#5981)
    case "the object of each of two groups or lists, and the two of a list" {
        doenet r#"<graph>
                    <group name="g"><line through="(0,0) (1,1)"/></group><group name="h"><line through="(0,2) (2,0)"/></group>
                    <list name="l"><line through="(0,0) (1,1)"/></list><list name="m"><line through="(0,2) (2,0)"/></list>
                    <list name="b"><line name="b1" through="(0,0) (1,1)"/><line name="b2" through="(0,2) (2,0)"/></list>
                  </graph>
                  <list name="c">$b1 $b2</list>
                  <p><intersection name="i">$g$h</intersection><intersection name="j">$l$m</intersection><intersection name="k">$b</intersection><intersection name="n">$c</intersection></p>"#;
        expect {
            "i.numPoints" = 1, "j.numPoints" = 1, "k.numPoints" = 1, "n.numPoints" = 1,
            "i[1].x" = 1, "j[1].y" = 1, "k[1].x" = 1, "n[1].x" = 1,
        }
    }
}
