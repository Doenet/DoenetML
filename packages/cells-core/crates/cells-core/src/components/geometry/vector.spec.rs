//! `<vector>`: its tail, head and displacement from any two of them (or
//! `(a, b)` children for the displacement), and where a drag of one end or
//! both lands. A drag of one end asks for the other where it is, as the
//! renderer's `moveVector` does.

use crate::spec;

spec! {
    vector;

    case "no attributes: from the origin to (1, 0)" {
        doenet r#"<graph><vector name="v"/></graph>"#;
        expect { "v.tail" = (0, 0), "v.head" = (1, 0), "v.displacement" = (1, 0), "v.magnitude" = 1 }
        request { "v.tail" = (1, 1), "v.head" = (4, 5) }
        expect { "v.displacement" = (3, 4), "v.magnitude" = 5 }
    }

    case "children are the displacement" {
        doenet r#"<graph><vector name="v">(3, -4)</vector></graph>"#;
        expect { "v.tail" = (0, 0), "v.head" = (3, -4), "v.x" = 3, "v.x2" = -4 }
        // The head dragged, the tail asked where it is.
        request { "v.tail" = (0, 0), "v.head" = (1, 2) }
        expect { "v.displacement" = (1, 2) }
    }

    case "a displacement and a tail: the head follows" {
        doenet r#"<graph><vector name="v" displacement="(-8,1)" tail="(4,1)"/></graph>"#;
        expect { "v.head" = (-4, 2) }
        // The tail dragged; the head stays.
        request { "v.tail" = (-3, 7), "v.head" = (-4, 2) }
        expect { "v.tail" = (-3, 7), "v.head" = (-4, 2), "v.displacement" = (-1, -5) }
    }

    case "a displacement and a head: the tail follows" {
        doenet r#"<graph><vector name="v" displacement="(-8,1)" head="(-4,2)"/></graph>"#;
        expect { "v.tail" = (4, 1) }
        // The head dragged; the tail stays.
        request { "v.tail" = (4, 1), "v.head" = (3, 5) }
        expect { "v.tail" = (4, 1), "v.displacement" = (-1, 4) }
    }

    case "a head and a tail: the displacement follows, and moves the head" {
        doenet r#"<graph><vector name="v" tail="(1,1)" head="(4,5)"/>
                  <point name="d" extend="$v.displacement"/></graph>"#;
        expect { "v.displacement" = (3, 4) }
        request { "d.coords" = (-1, 0) }
        expect { "v.tail" = (1, 1), "v.head" = (0, 1) }
    }

    case "a head alone: from the origin" {
        doenet r#"<graph><vector name="v" head="(2,3)"/></graph>"#;
        expect { "v.tail" = (0, 0), "v.displacement" = (2, 3) }
    }

    case "the magnitude scales the vector from its tail" {
        doenet r#"<graph><vector name="v" head="(5,4)" tail="(-2,1)"/></graph>
                  <mathInput name="m" bindValueTo="$v.magnitude"/>"#;
        expect { "v.magnitude" = 58f64.sqrt() }
        request { "v.tail" = (2, 1), "v.head" = (5, 5) }
        expect { "v.magnitude" = 5 }
        request { "m.value" = 10 }
        expect { "v.tail" = (2, 1), "v.head" = (8, 9) }
    }

    case "points from points: a drag moves them" {
        doenet r#"<graph>
                    <point name="a">(1, 2)</point><point name="b">(3, 5)</point>
                    <vector name="v" tail="$a" head="$b"/>
                  </graph>"#;
        request { "v.tail" = (2, 2), "v.head" = (4, 5) }
        expect { "a.coords" = (2, 2), "b.coords" = (4, 5) }
    }

    case "all three: the head is ignored" {
        doenet r#"<graph><vector name="v" tail="(1,1)" displacement="(1,2)" head="(9,9)"/></graph>"#;
        diagnostics["doenet-w0007"]
        expect { "v.head" = (2, 3) }
    }

    case "a copy that gives a tail shares the displacement" {
        doenet r#"<graph>
                    <vector name="v">(1, 2)</vector>
                    <vector name="w" extend="$v" tail="(5,5)"/>
                  </graph>"#;
        expect { "w.head" = (6, 7) }
        request { "w.tail" = (5, 5), "w.head" = (5, 8) }
        expect { "v.displacement" = (0, 3), "v.head" = (0, 3) }
    }

    case "an extend of a pair-valued prop is a vector of that displacement" {
        // ADR 0073: the value is the vector's `displacement`; its tail is
        // its own, and a drag writes the displacement back to the source.
        doenet r#"<graph>
                    <vector name="v" tail="(1,2)" head="(3,5)"/>
                    <vector name="d" extend="$v.displacement"/>
                    <vector name="d2" extend="$d"/>
                    <ray name="r" through="(4,1)"/>
                    <vector name="rd" extend="$r.direction"/>
                  </graph>"#;
        expect { "d.tail" = (0, 0), "d.head" = (2, 3), "d.displacement" = (2, 3),
                 "d2.displacement" = (2, 3), "rd.displacement" = (4, 1) }
        request { "d.tail" = (-4, -5), "d.head" = (-2, -8) }
        expect { "d.tail" = (-4, -5), "d.displacement" = (2, -3), "d2.displacement" = (2, -3),
                 "v.tail" = (1, 2), "v.head" = (3, -1) }
        request { "v.tail" = (0, 0), "v.head" = (1, 1) }
        expect { "d.tail" = (-4, -5), "d.head" = (-3, -4) }
    }

    case "an input bound to each part of a vector given by a default" {
        // A tail does not read the displacement (`Pair`'s outputs, ADR
        // 0107): the tuple of the tail's two coordinates reaches it along
        // no path, and a request on the input lands.
        doenet r#"<vector name="v"/><vector name="v2" extend="$v"/>
                  <mathInput name="h" bindValueTo="$v.head"/>
                  <mathInput name="t" bindValueTo="$v.tail"/>
                  <mathInput name="d" bindValueTo="$v.displacement"/>"#;
        request { "h.expr" = "(6,9)" }
        expect { "v.head" = (6, 9), "v.displacement" = (6, 9), "v2.head" = (6, 9) }
        request { "t.expr" = "(-3,7)" }
        expect { "v.tail" = (-3, 7), "v.head" = (3, 16), "v.displacement" = (6, 9) }
        request { "d.expr" = "(-4,1)" }
        expect { "v.tail" = (-3, 7), "v.head" = (-7, 8) }
    }

    // #2989: a vector of one or three coordinates; a drag of two keeps
    // the third.
    case "one and three coordinates" {
        doenet r#"<graph>
                    <vector name="a">1</vector>
                    <vector name="b">(1, 2, 3)</vector>
                    <vector name="c" tail="(1, 1, 1)" head="(2, 3, 4)"/>
                  </graph>"#;
        expect { "a.x" = 1, "a.numDimensions" = 1, "a.head" = 1,
                 "b.displacement" = (1, 2, 3), "b.head" = (1, 2, 3), "b.tail" = (0, 0, 0),
                 "b.numDimensions" = 3,
                 "c.displacement" = (1, 2, 3),
                 "a.magnitude" = 1, "b.magnitude" = 14f64.sqrt(), "c.magnitude" = 14f64.sqrt() }
        request { "b.headX" = 4, "b.headY" = 5 }
        expect { "b.head" = (4, 5, 3) }
    }

    case "pieces of different dimensions: no value, with a warning" {
        doenet r#"<vector name="a" head="(1,2)" tail="(3,4,5)"/>"#;
        diagnostics["doenet-w0008"]
    }
}
