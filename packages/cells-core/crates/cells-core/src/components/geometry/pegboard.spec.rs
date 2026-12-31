//! `<pegboard>`: its lattice from its attributes, each a value a
//! reference reads (`pegboard.test.ts`).

use crate::spec;

spec! {
    pegboard;

    case "its lattice, by default and as given" {
        doenet r#"<graph>
                    <pegboard name="a"/>
                    <pegboard name="b" dx="0.5" dy="2" xOffset="0.25" yOffset="-1"/>
                  </graph>"#;
        expect { "a.dx" = 1, "a.dy" = 1, "a.xOffset" = 0, "a.yOffset" = 0,
                 "b.dx" = 0.5, "b.dy" = 2, "b.xOffset" = 0.25, "b.yOffset" = -1 }
    }

    case "an attribute from a reference, read by one" {
        doenet r#"<number name="n">3</number>
                  <graph><pegboard name="pb" dx="$n" xOffset="0.5"/></graph>
                  <number name="x">$pb.xOffset</number>"#;
        expect { "pb.dx" = 3, "x.value" = 0.5 }
    }

    // A spacing of 0 or no number is an error at it, and is 1; a reader's
    // is 1 while it is 0, no number or cleared, with an info at load
    // (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9, #5234).
    case "a spacing of 0 or no number is 1" {
        doenet r#"<graph><pegboard name="a" dx="0"/><pegboard name="b" dy="0"/><pegboard name="c" dx="k"/><pegboard name="d" dx="-2"/></graph>"#;
        diagnostics["cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value"]
        expect { "a.dx" = 1, "b.dy" = 1, "c.dx" = 1, "d.dx" = -2 }
    }

    case "a spacing a reader makes 0, no number or nothing is 1 meanwhile" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <graph><pegboard name="a" dx="$n"/></graph>"#;
        diagnostics["cells-setting-default"]
        expect { "a.dx" = 2 }
        request { "n.expr" = "0" }
        expect { "a.dx" = 1 }
        request { "n.expr" = "4" }
        expect { "a.dx" = 4 }
        request { "n.expr" = "k" }
        expect { "a.dx" = 1 }
        request { "n.value" = f64::NAN }
        expect { "a.dx" = 1 }
    }
}
