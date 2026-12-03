//! `<stickyGroup>`: members that snap to one another when dragged. A
//! dragged member whose vertex comes within `threshold` (0.5 by default)
//! of another member's vertex or edge, or whose edge comes that near
//! another's vertex, snaps onto it. With `relativeToGraphScales`, the
//! threshold is a fraction of the graph's width and height. The first case
//! is the current core's "attract polygons and point when translating",
//! step for step.

use crate::spec;

spec! {
    sticky_group;

    case "polygons and a point attract when translated, through every copy" {
        doenet r#"<graph name="g1">
                    <stickyGroup name="sg">
                      <polygon name="pg1" vertices="(1,2) (4,5) (-2,5)" rigid />
                      <polygon name="pg2" vertices="(7,8) (5,4) (9,1) (7,3)" />
                      <point name="A">(-6,2)</point>
                    </stickyGroup>
                  </graph>
                  <graph name="g2">
                    <stickyGroup name="sg">
                      <polygon name="pg1" extend="$g1.sg.pg1" />
                      <polygon name="pg2" extend="$g1.sg.pg2" />
                      <point name="A" extend="$g1.sg.A" />
                    </stickyGroup>
                  </graph>
                  <graph name="g3"><stickyGroup name="sg" extend="$g2.sg" /></graph>
                  <graph name="g4" extend="$g3" />"#;
        expect {
            "g1.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g1.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g1.sg.A.coords" = (-6, 2),
            "g2.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g2.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g2.sg.A.coords" = (-6, 2),
            "g3.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g3.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g3.sg.A.coords" = (-6, 2),
            "g4.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g4.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g4.sg.A.coords" = (-6, 2),
        }
        request { "g1.sg.pg1.vertex1" = (1.8, 0.8), "g1.sg.pg1.vertex2" = (4.8, 3.8), "g1.sg.pg1.vertex3" = (-1.2, 3.8) }
        // pg1's vertex near a vertex of pg2
        expect {
            "g1.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g1.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g1.sg.A.coords" = (-6, 2),
            "g2.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g2.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g2.sg.A.coords" = (-6, 2),
            "g3.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g3.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g3.sg.A.coords" = (-6, 2),
            "g4.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g4.sg.pg2.vertices" = [7, 8, 5, 4, 9, 1, 7, 3], "g4.sg.A.coords" = (-6, 2),
        }
        request { "g2.sg.pg2.vertex1" = (1.8, 5.7), "g2.sg.pg2.vertex2" = (-0.2, 1.7), "g2.sg.pg2.vertex3" = (3.8, -1.3), "g2.sg.pg2.vertex4" = (1.8, 0.7) }
        // pg2's vertex near a vertex of pg1
        expect {
            "g1.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g1.sg.pg2.vertices" = [2, 6, 0, 2, 4, -1, 2, 1], "g1.sg.A.coords" = (-6, 2),
            "g2.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g2.sg.pg2.vertices" = [2, 6, 0, 2, 4, -1, 2, 1], "g2.sg.A.coords" = (-6, 2),
            "g3.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g3.sg.pg2.vertices" = [2, 6, 0, 2, 4, -1, 2, 1], "g3.sg.A.coords" = (-6, 2),
            "g4.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g4.sg.pg2.vertices" = [2, 6, 0, 2, 4, -1, 2, 1], "g4.sg.A.coords" = (-6, 2),
        }
        request { "g3.sg.pg2.vertex1" = (1, 6), "g3.sg.pg2.vertex2" = (-1, 2), "g3.sg.pg2.vertex3" = (3, -1), "g3.sg.pg2.vertex4" = (1, 1) }
        // further left: unstuck
        expect {
            "g1.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g1.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g1.sg.A.coords" = (-6, 2),
            "g2.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g2.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g2.sg.A.coords" = (-6, 2),
            "g3.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g3.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g3.sg.A.coords" = (-6, 2),
            "g4.sg.pg1.vertices" = [2, 1, 5, 4, -1, 4], "g4.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g4.sg.A.coords" = (-6, 2),
        }
        request { "g4.sg.pg1.vertex1" = (-2.8, -0.8), "g4.sg.pg1.vertex2" = (0.2, 2.2), "g4.sg.pg1.vertex3" = (-5.8, 2.2) }
        // pg1's vertex near the point
        expect {
            "g1.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g1.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g1.sg.A.coords" = (-6, 2),
            "g2.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g2.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g2.sg.A.coords" = (-6, 2),
            "g3.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g3.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g3.sg.A.coords" = (-6, 2),
            "g4.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g4.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g4.sg.A.coords" = (-6, 2),
        }
        request { "g1.sg.A.x" = 0.8, "g1.sg.A.y" = 0.8 }
        // the point near a vertex of pg2
        expect {
            "g1.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g1.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g1.sg.A.coords" = (1, 1),
            "g2.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g2.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g2.sg.A.coords" = (1, 1),
            "g3.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g3.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g3.sg.A.coords" = (1, 1),
            "g4.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g4.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g4.sg.A.coords" = (1, 1),
        }
        request { "g2.sg.A.x" = -2, "g2.sg.A.y" = 1 }
        // then away from everything
        expect {
            "g1.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g1.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g1.sg.A.coords" = (-2, 1),
            "g2.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g2.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g2.sg.A.coords" = (-2, 1),
            "g3.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g3.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g3.sg.A.coords" = (-2, 1),
            "g4.sg.pg1.vertices" = [-3, -1, 0, 2, -6, 2], "g4.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g4.sg.A.coords" = (-2, 1),
        }
        request { "g3.sg.pg1.vertex1" = (-1.6, 2), "g3.sg.pg1.vertex2" = (1.4, 5), "g3.sg.pg1.vertex3" = (-4.6, 5) }
        // a vertex of pg1 near an edge of pg2
        expect {
            "g1.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g1.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g1.sg.A.coords" = (-2, 1),
            "g2.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g2.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g2.sg.A.coords" = (-2, 1),
            "g3.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g3.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g3.sg.A.coords" = (-2, 1),
            "g4.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g4.sg.pg2.vertices" = [1, 6, -1, 2, 3, -1, 1, 1], "g4.sg.A.coords" = (-2, 1),
        }
        request { "g4.sg.pg2.vertex1" = (2.2, 7.8), "g4.sg.pg2.vertex2" = (0.2, 3.8), "g4.sg.pg2.vertex3" = (4.2, 0.8), "g4.sg.pg2.vertex4" = (2.2, 2.8) }
        // and the reverse
        expect {
            "g1.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g1.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g1.sg.A.coords" = (-2, 1),
            "g2.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g2.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g2.sg.A.coords" = (-2, 1),
            "g3.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g3.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g3.sg.A.coords" = (-2, 1),
            "g4.sg.pg1.vertices" = [-2, 2, 1, 5, -5, 5], "g4.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g4.sg.A.coords" = (-2, 1),
        }
        request { "g1.sg.pg1.vertex1" = (0.8, 2.2), "g1.sg.pg1.vertex2" = (3.8, 5.2), "g1.sg.pg1.vertex3" = (-2.2, 5.2) }
        // an edge of pg1 near a vertex of pg2
        expect {
            "g1.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g1.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g1.sg.A.coords" = (-2, 1),
            "g2.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g2.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g2.sg.A.coords" = (-2, 1),
            "g3.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g3.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g3.sg.A.coords" = (-2, 1),
            "g4.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g4.sg.pg2.vertices" = [2, 8, 0, 4, 4, 1, 2, 3], "g4.sg.A.coords" = (-2, 1),
        }
        request { "g2.sg.pg2.vertex1" = (4.2, 6), "g2.sg.pg2.vertex2" = (2.2, 2), "g2.sg.pg2.vertex3" = (6.2, -1), "g2.sg.pg2.vertex4" = (4.2, 1) }
        // and the reverse
        expect {
            "g1.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g1.sg.pg2.vertices" = [4, 6, 2, 2, 6, -1, 4, 1], "g1.sg.A.coords" = (-2, 1),
            "g2.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g2.sg.pg2.vertices" = [4, 6, 2, 2, 6, -1, 4, 1], "g2.sg.A.coords" = (-2, 1),
            "g3.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g3.sg.pg2.vertices" = [4, 6, 2, 2, 6, -1, 4, 1], "g3.sg.A.coords" = (-2, 1),
            "g4.sg.pg1.vertices" = [1, 2, 4, 5, -2, 5], "g4.sg.pg2.vertices" = [4, 6, 2, 2, 6, -1, 4, 1], "g4.sg.A.coords" = (-2, 1),
        }
    }

    case "nothing within the threshold: no snap" {
        doenet r#"<graph><stickyGroup>
                    <point name="A">(-5,-5)</point><point name="B">(0,0)</point>
                  </stickyGroup></graph>"#;
        request { "A.x" = 1.5, "A.y" = 1 }
        expect { "A.coords" = (1.5, 1), "B.coords" = (0, 0) }
        request { "A.x" = 0.3, "A.y" = 0.2 }
        expect { "A.coords" = (0, 0) }
    }

    case "a threshold of its own" {
        doenet r#"<graph><stickyGroup threshold="2">
                    <point name="A">(-5,-5)</point><point name="B">(0,0)</point>
                  </stickyGroup></graph>"#;
        request { "A.x" = 1.5, "A.y" = 1 }
        expect { "A.coords" = (0, 0) }
    }

    case "a threshold relative to the graph's scales" {
        doenet r#"<graph xmin="-10" xmax="10" ymin="-10" ymax="10"><stickyGroup threshold="0.1" relativeToGraphScales="1">
                    <point name="A">(-5,-5)</point><point name="B">(0,0)</point>
                  </stickyGroup></graph>"#;
        request { "A.x" = 1.5, "A.y" = 1 }
        expect { "A.coords" = (0, 0) }
    }

    case "members from a repeat attract" {
        doenet r#"<graph>
                    <stickyGroup>
                      <repeatForSequence name="r" from="1" to="3" valueName="k">
                        <point name="q">(1,2)</point>
                      </repeatForSequence>
                      <point name="A">(-5,-5)</point>
                    </stickyGroup>
                  </graph>"#;
        request { "A.x" = 1.2, "A.y" = 1.9 }
        expect { "A.coords" = (1, 2) }
        request { "A.x" = -5, "A.y" = -5 }
        request { "r[3].q.x" = -4.8, "r[3].q.y" = -5.1 }
        expect { "r[3].q.coords" = (-5, -5), "r[2].q.coords" = (1, 2) }
    }

    case "a shape does not stick to its own member vertex" {
        doenet r#"<graph>
                    <stickyGroup>
                      <point name="A">(0,0)</point>
                      <polygon name="pg" vertices="$A (4,0) (0,4)" />
                    </stickyGroup>
                  </graph>"#;
        request { "pg.vertex1" = (0.2, 0.1), "pg.vertex2" = (4.2, 0.1), "pg.vertex3" = (0.2, 4.1) }
        expect { "pg.vertices" = [0.2, 0.1, 4.2, 0.1, 0.2, 4.1], "A.coords" = (0.2, 0.1) }
    }

    case "a drag of a non-member that moves a member does not snap" {
        doenet r#"<graph>
                    <stickyGroup>
                      <point name="A">(0,0)</point>
                      <point name="B">(5,5)</point>
                    </stickyGroup>
                    <point name="P" x="$A.x + 1" y="$A.y" />
                  </graph>"#;
        request { "P.x" = 5.8, "P.y" = 5.1 }
        expect { "A.coords" = (4.8, 5.1) }
    }

    case "a member computed from another member" {
        doenet r#"<graph>
                    <stickyGroup>
                      <point name="A">(0,0)</point>
                      <polygon name="pg" vertices="($A.x+1, $A.y) (4,0) (0,4)" />
                    </stickyGroup>
                  </graph>"#;
        expect { "pg.x1" = 1 }
        request { "pg.vertex1" = (2, 1), "pg.vertex2" = (5, 1), "pg.vertex3" = (1, 5) }
        expect { "A.coords" = (1, 1) }
    }

    case "members inside choices are the active case's and the select's picks" {
        doenet r#"<booleanInput name="b" prefill="true"/>
                  <graph name="g"><stickyGroup name="sg">
                    <point name="A">(0,0)</point>
                    <conditionalContent name="cc"><case condition="$b"><point name="B">(5,5)</point></case></conditionalContent>
                    <select name="s"><option><point name="C">(-5,-5)</point></option></select>
                  </stickyGroup></graph>"#;
        request { "g.sg.A.x" = 4.8, "g.sg.A.y" = 4.9 }
        expect { "g.sg.A.coords" = (5, 5) }
        request { "g.sg.A.x" = -4.8, "g.sg.A.y" = -4.9 }
        expect { "g.sg.A.coords" = (-5, -5) }
        request { "b.value" = 0 }
        request { "g.sg.A.x" = 4.8, "g.sg.A.y" = 4.9 }
        expect { "g.sg.A.coords" = (4.8, 4.9) }
    }
}
