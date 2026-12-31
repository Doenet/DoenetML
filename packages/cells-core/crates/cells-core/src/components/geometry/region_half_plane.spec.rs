//! `<regionHalfPlane>`: a point constrained to it stays where it is inside
//! it and goes onto its boundary from outside, as the current core's
//! `RegionHalfPlane.js` makes its nearest point.

use crate::spec;

spec! {
    region_half_plane;

    case "its values, by default and as given" {
        doenet r#"<regionHalfPlane name="a"/>
                  <regionHalfPlane name="b" horizontal="false" boundaryValue="3" greaterThan="false"/>"#;
        expect { "a.horizontal" = 1, "a.boundaryValue" = 0, "a.greaterThan" = 1,
                 "b.horizontal" = 0, "b.boundaryValue" = 3, "b.greaterThan" = 0 }
    }

    case "a point constrained to x at least 2" {
        doenet r#"<graph>
                    <regionHalfPlane name="r" boundaryValue="2"/>
                    <point name="P" x="-3" y="1"><constrainTo>$r</constrainTo></point>
                  </graph>"#;
        expect { "P.coords" = (2, 1), "P.constraintUsed" = 1 }
        request { "P.coords" = (5, -4) }
        expect { "P.coords" = (5, -4), "P.constraintUsed" = 0 }
        request { "P.coords" = (1, 7) }
        // Dragged outside, it rests on the boundary, which is inside: as in
        // the current core, the constraint is not used when read again.
        expect { "P.coords" = (2, 7), "P.constraintUsed" = 0 }
    }

    case "a point constrained to y at most a bound value" {
        doenet r#"<number name="v">-1</number>
                  <graph>
                    <regionHalfPlane name="r" horizontal="false" greaterThan="false" boundaryValue="$v"/>
                    <point name="P" x="3" y="4"><constrainTo>$r</constrainTo></point>
                  </graph>
                  <mathInput name="mi" bindValueTo="$v"/>"#;
        // A reader can make `$v` no number (DIAGNOSTICS-2.9, #5180).
        diagnostics["cells-setting-default"]
        expect { "P.coords" = (3, -1) }
        request { "P.coords" = (0, -5) }
        expect { "P.coords" = (0, -5) }
        request { "mi.value" = -6 }
        expect { "P.coords" = (0, -6) }
    }

    case "a bare reference to one makes another, drawn nowhere, as to a pegboard" {
        doenet r#"<graph>
                    <regionHalfPlane name="r" boundaryValue="2"/><pegboard name="b" dx="2"/>
                    <point name="p" x="-3" y="1"><constrainTo>$r</constrainTo></point>
                  </graph>
                  <graph>$r $b</graph>$r"#;
        expect { "p.coords" = (2, 1) }
    }
}
