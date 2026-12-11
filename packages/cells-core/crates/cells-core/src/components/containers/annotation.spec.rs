//! `<annotation>`: one accessibility annotation of a graph: its `text`, its
//! `speech` (empty unless given) and whether it is sonified or circular.

use crate::spec;

spec! {
    annotation;

    case "its text, its speech and its flags" {
        doenet r#"<graph>
                    <shortDescription>A point</shortDescription>
                    <annotations>
                      <annotation name="a" ref="$P" text="The point" speech="the point" sonify circular/>
                      <annotation name="b" text="Nothing else"/>
                    </annotations>
                    <point name="P"/>
                  </graph>"#;
        expect {
            "a.text" = "The point", "a.speech" = "the point", "a.sonify" = 1, "a.circular" = 1,
            "b.speech" = "", "b.sonify" = 0, "b.circular" = 0,
        }
    }
}
