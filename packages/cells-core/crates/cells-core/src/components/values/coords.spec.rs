//! `<coords>`: a math whose tuples are vectors.

use crate::spec;

spec! {
    coords;

    case "a point's coordinates, following it" {
        doenet r#"<graph><point name="P">(-1, 2)</point></graph>
                  <coords name="c" extend="$P.coords"/>
                  <boolean name="b">$c = (-1, 2)</boolean>"#;
        expect { "b.value" = 1 }
    }

    case "written as a tuple" {
        doenet r#"<coords name="c">(-4, 2)</coords>
                  <boolean name="b">$c = (-4, 2)</boolean>"#;
        expect { "b.value" = 1 }
    }

    // coords.value (#5984): a sum of tuples not simplified has no
    // coordinates to name, as in a math.
    case "a sum not simplified has no coordinates, one simplified has" {
        doenet r#"<coords name="c">(1,2)+(3,4)</coords><math name="m">(1,2)+(3,4)</math><coords name="d" simplify>(1,2)+(3,4)</coords>
                  <p>$c.x</p><p>$c[2]</p><p>$m.x</p>
                  <math name="v">$d.x+$d[2]</math>"#;
        diagnostics["doenet-e0106", "cells-no-entry", "doenet-e0106"]
        expect { "v.expr" = "4 + 6" }
    }
}
