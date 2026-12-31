//! `<annotations>`: the accessibility annotations of a graph (its
//! `<annotation>`s), never drawn; a reader announces them.

use crate::spec;

spec! {
    annotations;

    case "a graph's annotations load beside what they annotate" {
        doenet r#"<graph renderer="prefigure">
                    <shortDescription>A point</shortDescription>
                    <annotations>
                      <annotation name="a" ref="$P" text="The point" speech="the point">
                        <annotation name="b" text="Its x coordinate"/>
                      </annotation>
                    </annotations>
                    <point name="P">(1,2)</point>
                  </graph>"#;
        expect { "P.coords" = (1, 2), "a.text" = "The point", "b.text" = "Its x coordinate" }
    }
}
