//! `<annotation>`: one accessibility annotation of a graph: its `text`, its
//! `speech` (empty unless given) and whether it is sonified or circular.

use crate::spec;

spec! {
    annotation;

    case "its text, its speech and its flags" {
        doenet r#"<graph renderer="prefigure">
                    <shortDescription>A point</shortDescription>
                    <annotations>
                      <annotation name="a" ref="$P" text="The point" speech="the point" sonify circular>
                        <annotation name="b" text="Nothing else"/>
                      </annotation>
                    </annotations>
                    <point name="P"/>
                  </graph>"#;
        expect {
            "a.text" = "The point", "a.speech" = "the point", "a.sonify" = 1, "a.circular" = 1,
            "b.speech" = "", "b.sonify" = 0, "b.circular" = 0,
        }
    }

    // A text may hold references, as a `<text>`'s content may: it
    // follows what it reads (the docs' annotation example).
    case "its text follows the references in it" {
        doenet r#"<graph renderer="prefigure">
                    <shortDescription>A point</shortDescription>
                    <annotations>
                      <annotation name="a" ref="$P" text="P at $P.x and $P.y." speech="$P"/>
                    </annotations>
                    <point name="P">(1, 2)</point>
                  </graph>"#;
        expect { "a.text" = "P at 1 and 2.", "a.speech" = "(1, 2)" }
        request { "P.x" = 3 }
        expect { "a.text" = "P at 3 and 2.", "a.speech" = "(3, 2)" }
    }
}
