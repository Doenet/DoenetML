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
}
