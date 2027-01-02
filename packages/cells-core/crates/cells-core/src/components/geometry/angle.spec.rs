//! `<angle>`: its measure from radians, degrees, its children or three
//! points, and which of the two angles at the vertex it is.

use crate::fmath;
use crate::spec;
use std::f64::consts::PI;

spec! {
    angle;

    case "three points: the angle at the second, following them" {
        doenet r#"<graph>
                    <point name="p1">(2,2)</point><point name="p2">(2,4)</point><point name="p3">(4,2)</point>
                    <angle name="a" through="$p1 $p2 $p3" chooseReflexAngle="allowed"/>
                  </graph>
                  <number name="d">$a.degrees</number>"#;
        expect { "a.radians" = PI / 4.0, "a.value" = PI / 4.0, "d.value" = 45 }
        request { "p1.coords" = (0, 2) }
        expect { "a.angle" = PI / 2.0 }
        // Counterclockwise from the first ray past a half turn.
        request { "p1.coords" = (4, 4) }
        expect { "a.radians" = 1.75 * PI }
    }

    case "the reflex choice" {
        doenet r#"<angle name="never" through="(-6,5) (0,0) (4,2)"/>
                  <angle name="always" through="(4,2) (0,0) (-6,5)" chooseReflexAngle="always"/>
                  <angle name="allowed" through="(-6,5) (0,0) (4,2)" chooseReflexAngle="allowed"/>"#;
        expect {
            "never.radians" = fmath::atan2(5f64, -6.0) - fmath::atan(0.5f64),
            "always.radians" = 2.0 * PI - (fmath::atan2(5f64, -6.0) - fmath::atan(0.5f64)),
            "allowed.radians" = 2.0 * PI - (fmath::atan2(5f64, -6.0) - fmath::atan(0.5f64)),
        }
    }

    case "a measure in radians, in degrees, or as children" {
        doenet r#"<angle name="r" radians="pi/2"/><angle name="d" degrees="90"/><angle name="c">pi/2</angle>"#;
        expect {
            "r.radians" = PI / 2.0, "r.degrees" = 90,
            "d.radians" = PI / 2.0, "d.degrees" = 90,
            "c.radians" = PI / 2.0, "c.degrees" = 90,
        }
    }

    case "degrees from a number follow it, and an input on them writes it" {
        doenet r#"<number name="n">30</number><angle name="a" degrees="$n"/>
                  <mathInput name="m" bindValueTo="$a.radians"/>"#;
        expect { "a.radians" = PI / 6.0 }
        request { "m.value" = PI / 3.0 }
        expect { "n.value" = 60 }
    }

    case "fewer than three points and no measure: a blank (VALUES-2.3)" {
        doenet r#"<angle name="a"/><angle name="b" through="(1,1) (2,2)"/>"#;
        expect {
            "a.radians" = crate::program::MISSING, "a.degrees" = crate::program::MISSING,
            "b.radians" = crate::program::MISSING,
        }
    }

    case "between two lines: at where they meet, a step along each (ADR 0080)" {
        doenet r#"<line name="l1"/><line name="l2" through="(0,0) (0,1)"/><angle name="a" betweenLines="$l1 $l2"/>"#;
        expect { "a.radians" = PI / 2.0, "a.x2" = 0, "a.y2" = 0, "a.x1" = -1, "a.y3" = 1 }
    }

    case "along one line: at its point nearest the origin, turned by the measure" {
        doenet r#"<line name="l" through="(0,1) (1,1)"/><angle name="a" betweenLines="$l" degrees="90"/>"#;
        expect { "a.x2" = 0, "a.y2" = 1, "a.x1" = 1, "a.y1" = 1, "a.radians" = PI / 2.0 }
    }

    case "between three lines: the third is ignored, with a warning (#5433)" {
        doenet r#"<line name="l1"/><line name="l2" through="(0,0) (0,1)"/><line name="l3" through="(0,0) (1,1)"/>
                  <angle name="a" betweenLines="$l1 $l2 $l3"/>"#;
        diagnostics["cells-attribute-ignored"]
        expect { "a.degrees" = 90 }
    }

    case "a measure written as math is an expression, kept as written (ADR 0043)" {
        doenet r#"<angle name="r" radians="pi/2"/><angle name="a">alpha</angle>
                  <angle name="d" degrees="alpha"/>
                  <math name="m1" simplify>2$r</math><math name="m2" simplify>2$a.degrees</math>"#;
        expect {
            "r.radiansExpr" = "π/2", "r.degreesExpr" = "90", "r.radians" = PI / 2.0,
            "r.degrees" = 90, "a.radiansExpr" = "α", "a.degreesExpr" = "180 α/π",
            "a.radians" = f64::NAN, "d.degreesExpr" = "α", "d.radiansExpr" = "α π/180",
            "m1.expr" = "π", "m2.expr" = "360 α/π",
        }
    }

    case "a number, or points: no expression" {
        doenet r#"<angle name="n" radians="2"/><angle name="t" through="(1,0) (0,0) (0,1)"/>"#;
        expect {
            "n.radiansExpr" = "", "n.radians" = 2, "t.radiansExpr" = "",
            "t.degreesExpr" = "", "t.degrees" = 90,
        }
    }

    case "a reference to an expression: one, following it" {
        doenet r#"<mathInput name="mi" prefill="theta"><label>m</label></mathInput>
                  <angle name="a" radians="$mi"/>"#;
        diagnostics["cells-setting-default"]
        expect { "a.radiansExpr" = "θ", "a.degreesExpr" = "180 θ/π" }
        request { "mi.value" = 1 }
        expect { "a.radians" = 1, "a.degrees" = 180.0 / PI }
    }

    case "its three points: through points, else the third a unit from the vertex at the measure" {
        doenet r#"<angle name="t" through="(2,2) (2,4) (4,2)" radians="1"/>
                  <angle name="r" radians="pi/2"/>
                  <angle name="one" through="(0,3)" degrees="90"/>"#;
        // The measure places `t`'s second side: a warning at `through`
        // (angle.overspecified, #4071).
        diagnostics["cells-attribute-ignored"]
        // A given third point is kept, whatever gives the measure.
        expect { "t.x1" = 2, "t.y1" = 2, "t.x2" = 2, "t.y2" = 4, "t.x3" = 4, "t.y3" = 2 }
        expect { "r.x1" = 1, "r.y1" = 0, "r.x2" = 0, "r.y2" = 0, "r.x3" = 0, "r.y3" = 1 }
        // One through point is the first, the vertex the origin.
        expect { "one.x1" = 0, "one.y1" = 3, "one.x2" = 0, "one.y2" = 0, "one.x3" = -1, "one.y3" = 0 }
    }

    case "along one line of a math value: at its point nearest the origin, following it" {
        doenet r#"<mathInput name="equation" prefill="y=2x+1"/>
                  <graph>
                    <line name="l">$equation</line>
                    <angle name="a" betweenLines="$l"/>
                  </graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "a.x2" = -0.4, "a.y2" = 0.2 }
        request { "equation.expr" = "y=-1/2x+3" }
        expect { "a.x2" = 1.2, "a.y2" = 2.4 }
    }

    case "a number of degrees is in radians a multiple of pi" {
        doenet r#"<angle name="d" degrees="90"/><math name="m" simplify>2$d</math>"#;
        expect { "d.radiansExpr" = "π/2", "d.degreesExpr" = "90", "d.radians" = PI / 2.0, "m.value" = PI }
    }

    case "one made from a value that measures no angle is missing, while it is (#4515)" {
        doenet r#"<math name="m">(1,2)</math><math name="i">[1,2]</math><text name="t">{1,2}</text><math name="s">(1)(x+1)</math>
                  <angle name="a" extend="$m"/><angle name="b" extend="$i"/><angle name="c" extend="$t"/>
                  <angle name="d" extend="$s"/><angle name="e">$m</angle>"#;
        expect {
            "a.radiansExpr" = "＿", "a.degreesExpr" = "＿", "b.radiansExpr" = "＿", "c.radiansExpr" = "＿",
            "d.radiansExpr" = "x + 1", "e.radiansExpr" = "(1, 2)",
        }
        diagnostics["doenet-i0053", "doenet-i0053", "doenet-i0053"]
    }

    case "one made from an input is missing while its value is a tuple" {
        doenet r#"<mathInput name="mi" prefill="pi"><label>m</label></mathInput><angle name="a" extend="$mi"/>
                  <mathInput name="ma" bindValueTo="$a"><label>a</label></mathInput>"#;
        // What a reader types may be no angle: an info at load
        // (REFERENCES-1.4, DIAGNOSTICS-2.9, #5180).
        diagnostics["doenet-i0053"]
        expect { "a.radiansExpr" = "π" }
        request { "mi.expr" = "(1,2)" }
        expect { "a.radiansExpr" = "＿", "a.degreesExpr" = "＿" }
        request { "ma.expr" = "pi/2" }
        expect { "mi.expr" = "π/2", "a.radiansExpr" = "π/2" }
    }

    // Degrees by reference are an expression, as written ones are: the
    // radians a multiple of pi (C5, the comparison of the two cores).
    case "degrees by reference to a number of them give radians as a multiple of pi" {
        doenet r#"<math name="d">90</math><number name="n">60</number>
                  <angle name="ad" degrees="$d"/><angle name="an" degrees="$n"/>
                  <text name="t">$ad.radians</text><text name="u">$an.radians</text>"#;
        expect { "t.value" = "π/2", "u.value" = "π/3" }
    }

    // Which of its two measures it has follows a reference (#5428).
    case "the choice given by a text input" {
        doenet r#"<textInput name="i" prefill="never"/><graph><angle name="a" through="(0,-1) (0,0) (1,0)" chooseReflexAngle="$i"/><angle name="b" through="(1,0) (0,0) (0,-1)" chooseReflexAngle="$i"/></graph>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect { "a.degrees" = 90, "b.degrees" = 90, "a.chooseReflexAngle" = "never" }
        request { "i.value" = "Always" }
        expect { "a.degrees" = 270, "b.degrees" = 270, "a.chooseReflexAngle" = "always" }
        request { "i.value" = "allowed" }
        expect { "a.degrees" = 90, "b.degrees" = 270 }
        request { "i.value" = "other" }
        expect { "a.degrees" = 90, "b.degrees" = 90, "a.chooseReflexAngle" = "never" }
    }
}
